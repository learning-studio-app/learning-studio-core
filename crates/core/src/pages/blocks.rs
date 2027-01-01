//! Splits Markdown into blocks without changing a byte.

use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Header,
    Blank,
    Heading(usize),
    /// A code fence; `false` when it runs to the end of the text unclosed.
    Code(bool),
    Comment,
    Definition,
    Item,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block<'a> {
    pub kind: Kind,
    pub raw: &'a str,
}

pub(super) fn eol(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

fn bare(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r'])
}

fn is_rule(line: &str) -> bool {
    bare(line).trim_start_matches('\u{feff}').trim_end() == "---"
}

/// The fence character and length, when the line opens a code fence.
fn fence(line: &str) -> Option<(char, usize)> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let length = line.chars().take_while(|c| *c == mark).count();
    (length >= 3).then_some((mark, length))
}

fn closes(line: &str, (mark, length): (char, usize)) -> bool {
    let line = line.trim();
    line.len() >= length && line.chars().all(|c| c == mark)
}

fn heading(line: &str) -> Option<usize> {
    let level = line.chars().take_while(|c| *c == '#').count();
    let rest = &bare(line)[level..];
    ((1..=6).contains(&level) && (rest.is_empty() || rest.starts_with([' ', '\t'])))
        .then_some(level)
}

pub(super) fn heading_title(line: &str) -> &str {
    line.trim().trim_matches('#').trim()
}

/// Bytes of indent, list marker and the space after it.
pub(super) fn marker(line: &str) -> Option<usize> {
    let rest = line.trim_start_matches([' ', '\t']);
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let after = if digits > 0 {
        rest[digits..].strip_prefix(['.', ')'])?
    } else {
        rest.strip_prefix(['-', '*', '+'])?
    };
    after
        .starts_with([' ', '\t'])
        .then(|| line.len() - after.len() + 1)
}

/// The label of `[^label]: ...` and where its content starts.
pub(super) fn definition(line: &str) -> Option<(&str, usize)> {
    let (label, _) = line.strip_prefix("[^")?.split_once("]:")?;
    is_label(label).then_some((label, label.len() + 4))
}

fn is_label(label: &str) -> bool {
    !label.is_empty() && !label.contains(|c: char| c.is_whitespace() || c == '[' || c == ']')
}

/// Footnote references outside inline code, with their labels.
pub(super) fn refs(text: &str) -> Vec<(Range<usize>, &str)> {
    let bytes = text.as_bytes();
    let ticks = |at: usize| bytes[at..].iter().take_while(|b| **b == b'`').count();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 2,
            b'`' => {
                let open = ticks(at);
                let mut end = at + open;
                while end < bytes.len() && ticks(end) != open {
                    end += ticks(end).max(1);
                }
                // An unmatched run of backticks is just text.
                at = if end < bytes.len() {
                    end + open
                } else {
                    at + open
                };
            }
            b'[' if bytes.get(at + 1) == Some(&b'^') => {
                let label = text[at + 2..].split_once(']').map(|(label, _)| label);
                match label.filter(|l| is_label(l)) {
                    Some(label) => {
                        found.push((at..at + label.len() + 3, label));
                        at += label.len() + 3;
                    }
                    None => at += 2,
                }
            }
            _ => at += 1,
        }
    }
    found
}

/// Whether a line starts something of its own, so it ends the paragraph before it.
fn starts_block(line: &str) -> bool {
    fence(line).is_some()
        || heading(line).is_some()
        || marker(line).is_some()
        || definition(line).is_some()
        || line.trim_start().starts_with("<!--")
        || line.trim().is_empty()
}

pub(super) fn blocks(text: &str) -> Vec<Block<'_>> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut found = Vec::new();
    let mut start = 0;
    let mut offset = 0;
    while start < lines.len() {
        let line = lines[start];
        let rest = &lines[start + 1..];
        let header_end = (start == 0 && is_rule(line))
            .then(|| rest.iter().position(|l| is_rule(l)))
            .flatten();
        let comment_end = line
            .trim_start()
            .starts_with("<!--")
            .then(|| lines[start..].iter().position(|l| l.contains("-->")));
        let (kind, count) = if let Some(end) = header_end {
            (Kind::Header, end + 2)
        } else if line.trim().is_empty() {
            let more = rest.iter().take_while(|l| l.trim().is_empty()).count();
            (Kind::Blank, 1 + more)
        } else if let Some(open) = fence(line) {
            match rest.iter().position(|l| closes(l, open)) {
                Some(end) => (Kind::Code(true), end + 2),
                None => (Kind::Code(false), 1 + rest.len()),
            }
        } else if let Some(Some(end)) = comment_end {
            (Kind::Comment, end + 1)
        } else if let Some(level) = heading(line) {
            (Kind::Heading(level), 1)
        } else if definition(line).is_some() {
            let indented = |l: &&&str| l.starts_with([' ', '\t']) && !l.trim().is_empty();
            (
                Kind::Definition,
                1 + rest.iter().take_while(indented).count(),
            )
        } else {
            let kind = match marker(line) {
                Some(_) => Kind::Item,
                None => Kind::Text,
            };
            let more = rest.iter().take_while(|l| !starts_block(l)).count();
            (kind, 1 + more)
        };
        let length: usize = lines[start..start + count].iter().map(|l| l.len()).sum();
        found.push(Block {
            kind,
            raw: &text[offset..offset + length],
        });
        start += count;
        offset += length;
    }
    found
}
