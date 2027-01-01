//! Topic pages and `about-me.md`: loose Markdown with a label header. A page is held as its
//! text, so nothing the learner typed is ever reformatted.

mod blocks;
mod edit;
mod merge;

use std::collections::BTreeMap;

pub use blocks::{Block, Kind};
pub use edit::{MAX_SENTENCE_LENGTH, MAX_TEACHER_SENTENCES, Sentence};
pub use merge::merge;

use crate::Files;
use crate::error::{Result, refused};
use crate::topics::check_topic_id;

pub const WIKI: &str = "learner_repo/knowledge/wiki";
pub const ABOUT_ME: &str = "about-me";

pub fn path(id: &str) -> Result<String> {
    check_topic_id(id)?;
    Ok(if id == ABOUT_ME {
        format!("{WIKI}/{ABOUT_ME}.md")
    } else {
        format!("{WIKI}/topics/{id}.md")
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    text: String,
}

impl Page {
    pub fn parse(text: impl Into<String>) -> Page {
        Page { text: text.into() }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// The parts of the page; joined they are the text again.
    pub fn blocks(&self) -> Vec<Block<'_>> {
        blocks::blocks(&self.text)
    }

    /// The text after the header.
    pub fn body(&self) -> &str {
        match self.blocks().first() {
            Some(b) if b.kind == Kind::Header => &self.text[b.raw.len()..],
            _ => &self.text,
        }
    }

    /// Header labels in order. A list, inline or on its own lines, gives several values.
    pub fn labels(&self) -> Vec<(String, Vec<String>)> {
        let blocks = self.blocks();
        let Some(header) = blocks.first().filter(|b| b.kind == Kind::Header) else {
            return Vec::new();
        };
        let lines: Vec<&str> = header.raw.lines().collect();
        let mut labels: Vec<(String, Vec<String>)> = Vec::new();
        for line in &lines[1..lines.len() - 1] {
            let unquoted = |v: &str| v.trim().trim_matches(['"', '\'']).to_string();
            if let Some(item) = line.trim_start().strip_prefix("- ") {
                if let Some((_, values)) = labels.last_mut() {
                    values.push(unquoted(item));
                }
            } else if let Some((key, value)) = line.split_once(':') {
                let value = value.trim();
                let list = value.strip_prefix('[').and_then(|v| v.strip_suffix(']'));
                let values = match list {
                    Some(list) => list.split(',').map(unquoted).collect(),
                    None => vec![unquoted(value)],
                };
                let values = values.into_iter().filter(|v| !v.is_empty()).collect();
                labels.push((key.trim().to_string(), values));
            }
        }
        labels
    }

    pub fn values(&self, key: &str) -> Vec<String> {
        let labels = self.labels().into_iter();
        labels
            .filter(|(k, _)| k == key)
            .flat_map(|(_, v)| v)
            .collect()
    }

    pub fn label(&self, key: &str) -> Option<String> {
        self.values(key).into_iter().next()
    }

    pub fn id(&self) -> Option<String> {
        self.label("id")
    }

    /// Sets one header line, adding the header if there is none. The body is not touched.
    pub fn set_label(&mut self, key: &str, value: &str) -> Result<()> {
        if key.trim() != key || key.is_empty() || key.contains([':', '\n', '\r']) {
            return refused(format!("not a label name: {key:?}"));
        }
        if value.contains(['\n', '\r']) {
            return refused("a label is one line");
        }
        let eol = blocks::eol(&self.text);
        let line = format!("{key}: {value}{eol}");
        let blocks = self.blocks();
        let Some(header) = blocks.first().filter(|b| b.kind == Kind::Header) else {
            self.text.insert_str(0, &format!("---{eol}{line}---{eol}"));
            return Ok(());
        };
        let lines: Vec<&str> = header.raw.split_inclusive('\n').collect();
        let (inner, close) = (&lines[1..lines.len() - 1], lines[lines.len() - 1]);
        let mut out = lines[0].to_string();
        let mut replacing = false;
        let mut done = false;
        for old in inner {
            let continues = old.starts_with([' ', '\t', '-']);
            if !continues {
                replacing = old.split_once(':').is_some_and(|(k, _)| k.trim() == key);
                if replacing && !done {
                    out.push_str(&line);
                    done = true;
                }
            }
            if !replacing {
                out.push_str(old);
            }
        }
        if !done {
            out.push_str(&line);
        }
        out.push_str(close);
        let length = header.raw.len();
        self.text.replace_range(..length, &out);
        Ok(())
    }
}

pub fn load(files: &dyn Files, id: &str) -> Result<Option<Page>> {
    Ok(files.read(&path(id)?)?.map(Page::parse))
}

/// Refuses a page whose header `id` is not `id`.
pub fn save(files: &mut dyn Files, id: &str, page: &Page) -> Result<()> {
    if page.id().as_deref() != Some(id) {
        return refused(format!("the page's id must stay {id}"));
    }
    files.write(&path(id)?, page.text())
}

/// A new page with a header and a title. Refused when there is one already.
pub fn create(files: &mut dyn Files, id: &str, name: &str, area: &str) -> Result<Page> {
    if load(files, id)?.is_some() {
        return refused(format!("there is already a page for {id}"));
    }
    let name = name.trim();
    if name.is_empty() {
        return refused("a page needs a name");
    }
    let mut page = Page::parse(format!("---\nid: {id}\n---\n\n# {name}\n"));
    page.set_label("name", name)?;
    if !area.is_empty() {
        page.set_label("area", area)?;
    }
    save(files, id, &page)?;
    Ok(page)
}

/// The name a page goes by: its label, its title, or else its id.
pub fn title(page: &Page, id: &str) -> String {
    let heading = || {
        let blocks = page.blocks();
        let title = blocks.iter().find(|b| b.kind == Kind::Heading(1))?;
        Some(blocks::heading_title(title.raw).to_string())
    };
    page.label("name")
        .or_else(heading)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| id.to_string())
}

/// Writes `index.md`: every topic page, by area and name.
pub fn write_index(files: &mut dyn Files) -> Result<()> {
    let folder = format!("{WIKI}/topics");
    let mut areas: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for file in files.list(&folder)? {
        let Some(id) = file
            .strip_prefix(&format!("{folder}/"))
            .and_then(|f| f.strip_suffix(".md"))
            .filter(|id| check_topic_id(id).is_ok())
        else {
            continue;
        };
        let page = Page::parse(files.read(&file)?.unwrap_or_default());
        let area = page.label("area").unwrap_or_else(|| "Other".to_string());
        let name = title(&page, id).replace(['[', ']'], "");
        areas.entry(area).or_default().push((name, id.to_string()));
    }
    let mut text = "<!-- generated: changes here are overwritten -->\n\n# Topics\n".to_string();
    for (area, mut topics) in areas {
        text.push_str(&format!("\n## {area}\n\n"));
        topics.sort();
        for (name, id) in topics {
            text.push_str(&format!("- [{name}](topics/{id}.md)\n"));
        }
    }
    files.write(&format!("{WIKI}/index.md"), &text)
}
