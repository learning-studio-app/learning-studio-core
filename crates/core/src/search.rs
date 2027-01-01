//! Full-text search over pages, notes, highlights and questions. Built from the files and
//! safe to delete.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use learning_studio_proto::v1::event::What;
use rusqlite::{Connection, params};

use crate::erase::{self, Erased, Erasures};
use crate::error::{Error, Result};
use crate::pages::{self, Page};
use crate::time::Millis;
use crate::{Files, anchors, events, notes};

const VERSION: i32 = 1;

/// `M*` keeps the vowel signs of Indic scripts inside their words.
const SCHEMA: &str = r#"
    DROP TABLE IF EXISTS files;
    DROP TABLE IF EXISTS docs;
    CREATE TABLE files(path TEXT PRIMARY KEY, hash INTEGER NOT NULL);
    CREATE VIRTUAL TABLE docs USING fts5(
        path UNINDEXED, ref UNINDEXED, kind UNINDEXED, title, labels, body,
        tokenize = "unicode61 remove_diacritics 2 categories 'L* N* M* Co'"
    );
    INSERT INTO docs(docs, rank) VALUES('secure-delete', 1);
"#;

/// Marks a break between characters of scripts written without spaces.
const BREAK: char = '\u{200b}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Page,
    Note,
    Highlight,
    Question,
}

impl Kind {
    const ALL: [Kind; 4] = [Kind::Page, Kind::Note, Kind::Highlight, Kind::Question];

    fn name(self) -> &'static str {
        match self {
            Kind::Page => "page",
            Kind::Note => "note",
            Kind::Highlight => "highlight",
            Kind::Question => "question",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub kind: Kind,
    /// Page, note, anchor or event id.
    pub id: String,
    pub path: String,
    pub title: String,
    /// The matching words are between `[` and `]`.
    pub snippet: String,
}

struct Doc {
    kind: Kind,
    id: String,
    title: String,
    labels: String,
    body: String,
}

fn failed(e: rusqlite::Error) -> Error {
    Error::Files(format!("search index: {e}"))
}

/// Chinese, Japanese and Thai have no spaces, so each character is its own word.
fn unspaced(c: char) -> bool {
    matches!(c, '\u{0e00}'..='\u{0eff}' | '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}')
}

fn split_words(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().filter(|c| *c != BREAK) {
        if unspaced(c) {
            out.extend([BREAK, c, BREAK]);
        } else {
            out.push(c);
        }
    }
    out
}

/// Every word typed becomes a quoted prefix, so nothing is read as FTS5 syntax.
fn match_query(input: &str) -> String {
    let words = input.split(|c: char| c.is_whitespace() || c.is_control());
    words
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .map(|w| format!("\"{}\"*", split_words(w).replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" ")
}

fn page_doc(kind: Kind, id: &str, page: &Page) -> Doc {
    let labels = page.labels().into_iter().flat_map(|(_, values)| values);
    Doc {
        kind,
        id: id.to_string(),
        title: pages::title(page, id),
        labels: labels.collect::<Vec<_>>().join(", "),
        body: page.body().to_string(),
    }
}

fn plain_doc(kind: Kind, id: String, body: String) -> Doc {
    Doc {
        kind,
        id,
        title: String::new(),
        labels: String::new(),
        body,
    }
}

fn documents(path: &str, text: &str, erasures: &Erasures) -> Vec<Doc> {
    let stem = path.rsplit('/').next().unwrap_or(path);
    let stem = stem.rsplit_once('.').map_or(stem, |s| s.0);
    if path.starts_with(events::FOLDER) {
        let questions = events::parse_kept(text, erasures).items.into_iter();
        questions
            .filter_map(|e| match e.what {
                Some(What::Question(q)) => Some(plain_doc(Kind::Question, e.event_id, q.text)),
                _ => None,
            })
            .collect()
    } else if path.starts_with(anchors::FOLDER) {
        let marked = anchors::parse(text).items.into_iter();
        marked
            .filter(|a| !a.quote.is_empty())
            .map(|a| plain_doc(Kind::Highlight, a.anchor_id, a.quote))
            .collect()
    } else if path.starts_with(notes::FOLDER) {
        vec![page_doc(Kind::Note, stem, &Page::parse(text))]
    } else {
        let page = Page::parse(text);
        let current = !erasures.stale_page(stem, &page);
        current
            .then(|| page_doc(Kind::Page, stem, &page))
            .into_iter()
            .collect()
    }
}

/// The files that are searched. The generated `index.md` is not one.
fn sources(files: &dyn Files) -> Result<Vec<String>> {
    let mut found = Vec::new();
    let markdown = |p: &String| p.ends_with(".md");
    found.extend(
        files
            .list(&format!("{}/topics", pages::WIKI))?
            .into_iter()
            .filter(markdown),
    );
    let about = pages::path(pages::ABOUT_ME)?;
    if files.read(&about)?.is_some() {
        found.push(about);
    }
    let notes = files.list(notes::FOLDER)?.into_iter();
    found.extend(notes.filter(|p| markdown(p) || p.starts_with(anchors::FOLDER)));
    let events = files.list(events::FOLDER)?.into_iter();
    found.extend(events.filter(|p| p.ends_with(".jsonl")));
    Ok(found)
}

pub struct Index {
    db: Connection,
}

impl Index {
    pub fn in_memory() -> Result<Index> {
        Index::prepare(Connection::open_in_memory().map_err(failed)?)
    }

    /// Usually `local/index.sqlite`, as a real path.
    pub fn open(path: &Path) -> Result<Index> {
        Index::prepare(Connection::open(path).map_err(failed)?)
    }

    fn prepare(db: Connection) -> Result<Index> {
        // Erased text must not linger in free pages.
        db.pragma_update(None, "secure_delete", true)
            .map_err(failed)?;
        let version: i32 = db
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(failed)?;
        let mut index = Index { db };
        if version != VERSION {
            index.clear()?;
        }
        Ok(index)
    }

    fn clear(&mut self) -> Result<()> {
        self.db.execute_batch(SCHEMA).map_err(failed)?;
        self.db
            .pragma_update(None, "user_version", VERSION)
            .map_err(failed)
    }

    pub fn rebuild(&mut self, files: &dyn Files) -> Result<()> {
        self.clear()?;
        self.update(files)
    }

    /// Indexes the files whose text changed and forgets the ones that are gone.
    pub fn update(&mut self, files: &dyn Files) -> Result<()> {
        let change = self.db.transaction().map_err(failed)?;
        let mut known: HashMap<String, i64> = change
            .prepare("SELECT path, hash FROM files")
            .and_then(|mut all| {
                all.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect()
            })
            .map_err(failed)?;
        let forget = |path: &str| -> rusqlite::Result<()> {
            change.execute("DELETE FROM docs WHERE path = ?1", [path])?;
            change.execute("DELETE FROM files WHERE path = ?1", [path])?;
            Ok(())
        };
        let erasures = erase::erasures(files)?;
        let record = files.read(erase::RECORD)?;
        for path in sources(files)? {
            let Some(text) = files.read(&path)? else {
                continue;
            };
            let mut hasher = DefaultHasher::new();
            text.hash(&mut hasher);
            // An erasure changes what an unchanged event file may show.
            if path.starts_with(events::FOLDER) {
                record.hash(&mut hasher);
            }
            let hash = hasher.finish() as i64;
            if known.remove(&path) == Some(hash) {
                continue;
            }
            forget(&path).map_err(failed)?;
            for doc in documents(&path, &text, &erasures) {
                change
                    .execute(
                        "INSERT INTO docs VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![
                            path,
                            doc.id,
                            doc.kind.name(),
                            split_words(&doc.title),
                            split_words(&doc.labels),
                            split_words(&doc.body),
                        ],
                    )
                    .map_err(failed)?;
            }
            change
                .execute("INSERT INTO files VALUES (?1, ?2)", params![path, hash])
                .map_err(failed)?;
        }
        for path in known.keys() {
            forget(path).map_err(failed)?;
        }
        change.commit().map_err(failed)
    }

    /// Best matches first. Every word must match the start of a word. An empty `kinds`
    /// means all of them.
    pub fn search(&self, input: &str, kinds: &[Kind], limit: usize) -> Result<Vec<Hit>> {
        let query = match_query(input);
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let kinds = if kinds.is_empty() { &Kind::ALL } else { kinds };
        // The names come from `Kind`, never from the user.
        let wanted: Vec<String> = kinds.iter().map(|k| format!("'{}'", k.name())).collect();
        let sql = format!(
            "SELECT kind, ref, path, title, snippet(docs, -1, '[', ']', '…', 16)
             FROM docs WHERE docs MATCH ?1 AND kind IN ({})
             ORDER BY bm25(docs, 0, 0, 0, 8, 4, 1), path, ref LIMIT ?2",
            wanted.join(",")
        );
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut statement = self.db.prepare(&sql).map_err(failed)?;
        let rows = statement.query_map(params![query, limit], |row| {
            let text =
                |i| -> rusqlite::Result<String> { Ok(row.get::<_, String>(i)?.replace(BREAK, "")) };
            let name: String = row.get(0)?;
            let kind = Kind::ALL.into_iter().find(|k| k.name() == name);
            Ok(Hit {
                kind: kind.unwrap_or(Kind::Page),
                id: row.get(1)?,
                path: row.get(2)?,
                title: text(3)?,
                snippet: text(4)?,
            })
        });
        rows.and_then(Iterator::collect).map_err(failed)
    }

    /// Erases the topic from the files and from this index.
    pub fn erase_topic(&mut self, files: &mut dyn Files, id: &str, now: Millis) -> Result<Erased> {
        let erased = erase::topic(files, id, now)?;
        self.update(files)?;
        Ok(erased)
    }
}
