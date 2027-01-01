//! Who wrote which sentence, and the only way the teacher may change a page.

use std::collections::HashSet;

use learning_studio_proto::v1::{Event, PageEdit, event::What};

use super::Page;
use super::blocks::{self, Block, Kind, definition, heading_title, marker, refs};
use crate::error::{Result, refused};
use crate::topics::check_id;

pub const MAX_TEACHER_SENTENCES: usize = 12;
/// In characters, without its footnotes.
pub const MAX_SENTENCE_LENGTH: usize = 140;

/// A paragraph or list item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sentence {
    /// The heading it is under, or `""` above the first one.
    pub section: String,
    /// Without list marker and closing footnotes, with white space made single.
    pub text: String,
    pub teacher: bool,
}

pub(super) fn one_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A footnote definition the teacher wrote: a number and one line of event ids.
pub(super) fn teacher_definition(block: &Block) -> Option<String> {
    let line = block.raw.trim_end();
    let (label, content) = definition(line)?;
    let ids = line.get(content..)?.trim().strip_prefix("event ")?;
    // A learner's `[^x]: event horizon` must not be mistaken for one.
    let numbered = label.bytes().all(|b| b.is_ascii_digit());
    (numbered && ids.split(',').all(|id| check_id(id.trim()).is_ok())).then(|| label.to_string())
}

/// The words of a block that ends in teacher footnotes.
fn footnoted(block: &Block, teachers: &HashSet<String>) -> Option<String> {
    let (words, labels) = split_footnotes(block)?;
    let ours = !labels.is_empty() && labels.iter().all(|l| teachers.contains(*l));
    ours.then_some(words)
}

fn split_footnotes<'a>(block: &Block<'a>) -> Option<(String, Vec<&'a str>)> {
    let prefix = match block.kind {
        Kind::Item => marker(block.raw)?,
        // Quotes, tables and indented code are never the teacher's.
        Kind::Text
            if !block.raw.starts_with(['>', '|', '\t']) && !block.raw.starts_with("    ") =>
        {
            0
        }
        _ => return None,
    };
    let content = block.raw[prefix..].trim_end();
    let mut end = content.len();
    let mut labels = Vec::new();
    for (range, label) in refs(content).into_iter().rev() {
        if range.end != content[..end].trim_end().len() {
            break;
        }
        labels.push(label);
        end = range.start;
    }
    Some((one_space(&content[..end]), labels))
}

/// What the teacher's sentences on a page read now, by replaying its edits in id order.
fn written(page_id: &str, events: &[Event]) -> Vec<String> {
    let mut edits: Vec<(&str, &PageEdit)> = events
        .iter()
        .filter_map(|e| match &e.what {
            Some(What::PageEdit(edit)) if edit.page_id == page_id => {
                Some((e.event_id.as_str(), edit))
            }
            _ => None,
        })
        .collect();
    edits.sort_by_key(|(id, _)| *id);
    edits.dedup_by_key(|(id, _)| *id);
    let mut sentences: Vec<String> = Vec::new();
    for (_, edit) in edits {
        if let Some(at) = sentences.iter().position(|s| *s == edit.old_text) {
            sentences.remove(at);
        }
        if !edit.new_text.is_empty() {
            sentences.push(edit.new_text.clone());
        }
    }
    sentences
}

/// Every paragraph and list item with its section and block number.
fn sentences(blocks: &[Block], written: &[String]) -> Vec<(usize, Sentence)> {
    let teachers: HashSet<String> = blocks.iter().filter_map(teacher_definition).collect();
    let mut section = String::new();
    let mut found = Vec::new();
    for (at, block) in blocks.iter().enumerate() {
        if let Kind::Heading(_) = block.kind {
            section = heading_title(block.raw).to_string();
        } else if matches!(block.kind, Kind::Text | Kind::Item) {
            let by_teacher = footnoted(block, &teachers).filter(|w| written.contains(w));
            let teacher = by_teacher.is_some();
            let text = by_teacher.unwrap_or_else(|| {
                one_space(
                    &block.raw[marker(block.raw)
                        .filter(|_| block.kind == Kind::Item)
                        .unwrap_or(0)..],
                )
            });
            let section = section.clone();
            found.push((
                at,
                Sentence {
                    section,
                    text,
                    teacher,
                },
            ));
        }
    }
    found
}

type Parts = Vec<(Kind, String)>;

fn borrowed(parts: &Parts) -> Vec<Block<'_>> {
    parts
        .iter()
        .map(|(kind, raw)| Block { kind: *kind, raw })
        .collect()
}

fn end_line(raw: &mut String, eol: &str) {
    if !raw.ends_with('\n') {
        raw.push_str(eol);
    }
}

/// Puts a block at `at` with a blank line on both sides. Returns the index after it.
fn insert(parts: &mut Parts, mut at: usize, kind: Kind, raw: String, eol: &str) -> usize {
    if at > 0 {
        end_line(&mut parts[at - 1].1, eol);
        if parts[at - 1].0 != Kind::Blank {
            parts.insert(at, (Kind::Blank, eol.to_string()));
            at += 1;
        }
    }
    parts.insert(at, (kind, raw + eol));
    if parts.get(at + 1).is_some_and(|p| p.0 != Kind::Blank) {
        parts.insert(at + 1, (Kind::Blank, eol.to_string()));
    }
    at + 1
}

/// Where the text before `end` stops, ahead of blank lines and footnote definitions.
fn content_end(parts: &Parts, end: usize) -> usize {
    let trailing = |p: &&(Kind, String)| matches!(p.0, Kind::Blank | Kind::Definition);
    end - parts[..end].iter().rev().take_while(trailing).count()
}

/// Removes definitions the teacher wrote that nothing refers to any more.
pub(super) fn drop_unused(parts: &mut Parts) {
    let used: HashSet<String> = parts
        .iter()
        .filter(|p| !matches!(p.0, Kind::Code(_) | Kind::Comment | Kind::Header))
        .flat_map(|(kind, raw)| {
            let skip = match kind {
                Kind::Definition => definition(raw).map_or(0, |d| d.1),
                _ => 0,
            };
            refs(raw.get(skip..).unwrap_or_default())
        })
        .map(|(_, label)| label.to_string())
        .collect();
    let mut at = 0;
    while at < parts.len() {
        let block = Block {
            kind: parts[at].0,
            raw: &parts[at].1,
        };
        let unused = block.kind == Kind::Definition
            && teacher_definition(&block).is_some_and(|label| !used.contains(&label));
        if unused {
            remove(parts, at);
        } else {
            at += 1;
        }
    }
}

/// Removes a block without leaving two blank lines where it was.
fn remove(parts: &mut Parts, at: usize) {
    parts.remove(at);
    let blank = |i: usize| parts.get(i).is_some_and(|p| p.0 == Kind::Blank);
    if at > 0 && blank(at - 1) && (blank(at) || at == parts.len()) {
        parts.remove(at - 1);
    }
}

fn unused_label(parts: &Parts) -> String {
    let used: HashSet<&str> = parts
        .iter()
        .flat_map(|(_, raw)| refs(raw))
        .map(|(_, label)| label)
        .collect();
    let mut number = 1_u64;
    while used.contains(number.to_string().as_str()) {
        number += 1;
    }
    number.to_string()
}

/// The level words of R30.10: fluency labels, status words and judgements. English only.
const LEVEL_WORDS: &[&str] = &[
    "new to me",
    "i've met it",
    "i use it",
    "i could teach it",
    "no observations yet",
    "developing",
    "proficient",
    "mastered",
    "open gap",
    "in review",
    "beginner",
    "expert",
    "weak",
    "strong",
    "slow",
    "lazy",
    "careless",
];

/// After "weak" or "strong", these make the name of a piece of mathematics or computing.
const TERMS: &[&str] = &[
    "consistency",
    "convergence",
    "convexity",
    "derivative",
    "duality",
    "induction",
    "law",
    "scaling",
    "typing",
    "wolfe",
];

fn level_word(sentence: &str) -> Option<&'static str> {
    let text = sentence.to_lowercase().replace('’', "'");
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.trim_matches('\''))
        .filter(|w| !w.is_empty())
        .collect();
    LEVEL_WORDS.iter().copied().find(|level| {
        let level_words: Vec<&str> = level.split(' ').collect();
        words.windows(level_words.len()).enumerate().any(|(at, w)| {
            let term = matches!(*level, "weak" | "strong")
                && words.get(at + 1).is_some_and(|next| TERMS.contains(next));
            w == level_words && !term
        })
    })
}

/// One plain sentence: nothing that would start another block or carry its own footnotes.
fn check_sentence(new: &str) -> Result<()> {
    let parsed = blocks::blocks(new);
    let plain = matches!(parsed.as_slice(), [b] if b.kind == Kind::Text);
    if new.is_empty()
        || plain
            && refs(new).is_empty()
            && !new.starts_with(['>', '|'])
            && !new.starts_with("---")
            && !new.contains("<!--")
    {
        Ok(())
    } else {
        refused("write one plain sentence, without list marks, headings or footnotes")
    }
}

impl Page {
    /// `events` must hold this page's earlier `PageEdit`s; others are ignored.
    pub fn sentences(&self, events: &[Event]) -> Vec<Sentence> {
        let written = written(&self.id().unwrap_or_default(), events);
        sentences(&self.blocks(), &written)
            .into_iter()
            .map(|(_, s)| s)
            .collect()
    }

    /// The teacher's only way to change a page. An empty `old_text` adds a sentence and an
    /// empty `new_text` removes one. The caller appends the returned edit as an event;
    /// without it the new sentence counts as the learner's.
    pub fn edit(
        &mut self,
        section: &str,
        old_text: &str,
        new_text: &str,
        evidence: &[String],
        events: &[Event],
    ) -> Result<PageEdit> {
        let Some(page_id) = self.id() else {
            return refused("the page has no id in its header");
        };
        let section = section.trim();
        if section.is_empty() || section.contains(['\n', '\r']) || heading_title(section) != section
        {
            return refused("name the section by its heading text");
        }
        if new_text.trim().contains(['\n', '\r']) {
            return refused("write one sentence at a time");
        }
        let (old, new) = (one_space(old_text), one_space(new_text));
        if old == new {
            return refused("there is nothing to change");
        }
        check_sentence(&new)?;
        if let Some(word) = level_word(&new) {
            return refused(format!(
                "\"{word}\" reads as a level; say what happened, with a date or a count"
            ));
        }
        if new.chars().count() > MAX_SENTENCE_LENGTH {
            return refused(format!(
                "keep the sentence to {MAX_SENTENCE_LENGTH} characters"
            ));
        }
        if evidence.is_empty() {
            return refused("name the events this comes from");
        }
        let known: HashSet<&str> = events.iter().map(|e| e.event_id.as_str()).collect();
        if let Some(missing) = evidence
            .iter()
            .find(|id| check_id(id).is_err() || !known.contains(id.as_str()))
        {
            return refused(format!("there is no event {missing}"));
        }

        let eol = blocks::eol(self.text());
        let blocks = self.blocks();
        if blocks.last().is_some_and(|b| b.kind == Kind::Code(false)) {
            return refused("the page ends inside an unclosed code block");
        }
        let all = sentences(&blocks, &written(&page_id, events));
        let mine = || all.iter().filter(|(_, s)| s.teacher);
        let target = mine()
            .find(|(_, s)| s.section == section && s.text == old)
            .map(|(at, _)| *at);
        if !old.is_empty() && target.is_none() {
            return refused(
                "that is not a sentence you wrote in this section; the learner's words stay theirs",
            );
        }
        if old.is_empty() && mine().count() >= MAX_TEACHER_SENTENCES {
            return refused(format!(
                "the page already has {MAX_TEACHER_SENTENCES} of your sentences; replace one"
            ));
        }
        if !new.is_empty() && mine().any(|(_, s)| s.text == new) {
            return refused("the page says that already");
        }

        let mut parts: Parts = blocks.iter().map(|b| (b.kind, b.raw.to_string())).collect();
        let label = unused_label(&parts);
        let sentence = format!("{new}[^{label}]");
        match target {
            Some(at) if new.is_empty() => remove(&mut parts, at),
            Some(at) => {
                let raw = &parts[at].1;
                let prefix = match parts[at].0 {
                    Kind::Item => marker(raw).unwrap_or(0),
                    _ => 0,
                };
                let end = &raw[raw.trim_end_matches(['\n', '\r']).len()..];
                parts[at].1 = format!("{}{sentence}{end}", &raw[..prefix]);
            }
            None => {
                let heading = borrowed(&parts).iter().position(|b| {
                    matches!(b.kind, Kind::Heading(_)) && heading_title(b.raw) == section
                });
                let at = match heading {
                    Some(at) => {
                        let next = parts[at + 1..]
                            .iter()
                            .position(|p| matches!(p.0, Kind::Heading(_)));
                        content_end(&parts, next.map_or(parts.len(), |n| at + 1 + n))
                    }
                    None => {
                        let at = content_end(&parts, parts.len());
                        let title = format!("## {section}");
                        insert(&mut parts, at, Kind::Heading(2), title, eol)
                    }
                };
                insert(&mut parts, at, Kind::Text, sentence, eol);
            }
        }
        if !new.is_empty() {
            let note = format!("[^{label}]: event {}{eol}", evidence.join(", "));
            if let Some(last) = parts.last_mut() {
                end_line(&mut last.1, eol);
                if !matches!(last.0, Kind::Blank | Kind::Definition) {
                    parts.push((Kind::Blank, eol.to_string()));
                }
            }
            parts.push((Kind::Definition, note));
        }
        drop_unused(&mut parts);
        self.text = parts.into_iter().map(|(_, raw)| raw).collect();
        Ok(PageEdit {
            page_id,
            old_text: old,
            new_text: new,
            evidence: evidence.to_vec(),
        })
    }
}
