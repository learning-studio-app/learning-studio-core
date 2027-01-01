//! Merges two versions of a page that share an ancestor. Labels and footnotes merge by name;
//! the body merges section by section, block by block.

use std::collections::{HashMap, HashSet};

use super::blocks::{self, Block, Kind, definition, heading_title, refs};
use super::edit::{drop_unused, teacher_definition};

const BOTH: &str = "<!-- both kept -->";

/// A block and the blank lines after it.
#[derive(Debug, Clone)]
struct Unit {
    kind: Kind,
    raw: String,
    gap: String,
}

impl PartialEq for Unit {
    fn eq(&self, other: &Unit) -> bool {
        self.raw.trim_end() == other.raw.trim_end()
    }
}

/// A header label or a footnote definition, by name.
type Entry = (String, String);

#[derive(Default)]
struct Version {
    open: String,
    close: String,
    labels: Vec<Entry>,
    notes: Vec<Entry>,
    /// By heading and how often that heading came before.
    sections: Vec<((String, usize), Vec<Unit>)>,
}

impl Version {
    fn of(text: &str) -> Version {
        let mut v = Version::default();
        let mut seen: HashMap<String, usize> = HashMap::new();
        v.sections.push(Default::default());
        let mut after_note = false;
        for Block { kind, raw } in blocks::blocks(text) {
            match kind {
                Kind::Header => {
                    let lines: Vec<&str> = raw.split_inclusive('\n').collect();
                    v.open = lines[0].to_string();
                    v.close = lines[lines.len() - 1].to_string();
                    for line in &lines[1..lines.len() - 1] {
                        match v.labels.last_mut() {
                            Some(last) if line.starts_with([' ', '\t', '-']) => {
                                last.1.push_str(line)
                            }
                            _ => {
                                let key = line.split(':').next().unwrap_or(line);
                                v.labels.push((key.trim().to_string(), line.to_string()));
                            }
                        }
                    }
                }
                Kind::Definition => {
                    let label = definition(raw).map_or("", |d| d.0);
                    v.notes
                        .push((label.to_string(), raw.trim_end().to_string()));
                }
                Kind::Blank if after_note => {}
                _ => {
                    if let Kind::Heading(_) = kind {
                        let title = heading_title(raw).to_string();
                        let count = seen.entry(title.clone()).or_default();
                        v.sections.push(((title, *count), Vec::new()));
                        *count += 1;
                    }
                    if let Some((_, units)) = v.sections.last_mut() {
                        match units.last_mut() {
                            Some(unit) if kind == Kind::Blank => unit.gap.push_str(raw),
                            _ => units.push(Unit {
                                kind,
                                raw: raw.to_string(),
                                gap: String::new(),
                            }),
                        }
                    }
                }
            }
            after_note = kind == Kind::Definition || after_note && kind == Kind::Blank;
        }
        v
    }

    fn section(&self, key: &(String, usize)) -> &[Unit] {
        let found = self.sections.iter().find(|(k, _)| k == key);
        found.map_or(&[], |(_, units)| units)
    }
}

fn get<'a>(entries: &'a [Entry], name: &str) -> Option<&'a str> {
    entries
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
}

/// Three-way merge of named entries. When both changed one, both stay.
fn merge_entries(base: &[Entry], ours: &[Entry], theirs: &[Entry], both: &str) -> Vec<String> {
    let mut done = HashSet::new();
    let mut merged = Vec::new();
    for (name, _) in ours.iter().chain(theirs) {
        if !done.insert(name) {
            continue;
        }
        let (b, o, t) = (get(base, name), get(ours, name), get(theirs, name));
        let same = |x: Option<&str>, y: Option<&str>| x.map(str::trim_end) == y.map(str::trim_end);
        if same(t, b) || same(o, t) {
            merged.extend(o.map(str::to_string));
        } else if same(o, b) {
            merged.extend(t.map(str::to_string));
        } else {
            merged.extend(o.map(str::to_string));
            if o.is_some() && t.is_some() && !both.is_empty() {
                merged.push(both.to_string());
            }
            merged.extend(t.map(str::to_string));
        }
    }
    merged
}

/// For each item of `base`, its partner in `other` along a longest common subsequence.
fn partners(base: &[Unit], other: &[Unit]) -> Vec<Option<usize>> {
    let mut length = vec![vec![0_usize; other.len() + 1]; base.len() + 1];
    for i in (0..base.len()).rev() {
        for j in (0..other.len()).rev() {
            length[i][j] = if base[i] == other[j] {
                length[i + 1][j + 1] + 1
            } else {
                length[i + 1][j].max(length[i][j + 1])
            };
        }
    }
    let mut found = vec![None; base.len()];
    let (mut i, mut j) = (0, 0);
    while i < base.len() && j < other.len() {
        if base[i] == other[j] {
            found[i] = Some(j);
            (i, j) = (i + 1, j + 1);
        } else if length[i + 1][j] >= length[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    found
}

/// A stretch between blocks that all three versions share.
fn merge_chunk(base: &[Unit], ours: &[Unit], theirs: &[Unit], out: &mut Vec<Unit>) {
    if ours == base {
        out.extend_from_slice(theirs);
    } else if theirs == base || ours == theirs {
        out.extend_from_slice(ours);
    } else if base.len() == ours.len() && base.len() == theirs.len() && base.len() > 1 {
        // Neighbouring blocks were each edited: judge them one at a time.
        for i in 0..base.len() {
            merge_chunk(&base[i..=i], &ours[i..=i], &theirs[i..=i], out);
        }
    } else {
        out.extend_from_slice(ours);
        if !base.is_empty() && !ours.is_empty() && !theirs.is_empty() {
            out.push(Unit {
                kind: Kind::Comment,
                raw: BOTH.to_string(),
                gap: String::new(),
            });
        }
        out.extend(theirs.iter().filter(|t| !ours.contains(t)).cloned());
    }
}

fn merge_units(base: &[Unit], ours: &[Unit], theirs: &[Unit], out: &mut Vec<Unit>) {
    let (in_ours, in_theirs) = (partners(base, ours), partners(base, theirs));
    let (mut b, mut o, mut t) = (0, 0, 0);
    for i in 0..base.len() {
        if let (Some(j), Some(k)) = (in_ours[i], in_theirs[i]) {
            merge_chunk(&base[b..i], &ours[o..j], &theirs[t..k], out);
            let mut shared = ours[j].clone();
            // The blank lines after it merge too: a list grows by losing one.
            if shared.gap == base[i].gap {
                shared.gap.clone_from(&theirs[k].gap);
            }
            out.push(shared);
            (b, o, t) = (i + 1, j + 1, k + 1);
        }
    }
    merge_chunk(&base[b..], &ours[o..], &theirs[t..], out);
}

/// Gives a footnote a new label everywhere in a text.
fn relabel(text: &str, names: &HashMap<String, String>) -> String {
    let mut out = String::new();
    for block in blocks::blocks(text) {
        if matches!(block.kind, Kind::Code(_) | Kind::Comment | Kind::Header) {
            out.push_str(block.raw);
            continue;
        }
        let mut copied = 0;
        for (range, label) in refs(block.raw) {
            if let Some(new) = names.get(label) {
                out.push_str(&block.raw[copied..range.start]);
                out.push_str(&format!("[^{new}]"));
                copied = range.end;
            }
        }
        out.push_str(&block.raw[copied..]);
    }
    out
}

/// Both versions may have taken the same footnote number for different events.
fn separate_footnotes(base: &str, ours: &str, theirs: &str) -> (String, String) {
    let (b, o, t) = (Version::of(base), Version::of(ours), Version::of(theirs));
    let teacher = |line: &str| {
        let block = Block {
            kind: Kind::Definition,
            raw: line,
        };
        teacher_definition(&block).is_some()
    };
    let mut used: HashSet<String> = [base, ours, theirs]
        .iter()
        .flat_map(|text| refs(text))
        .map(|(_, label)| label.to_string())
        .collect();
    let (mut in_base, mut in_theirs) = (HashMap::new(), HashMap::new());
    let mut number = 1_u64;
    for (label, line) in &t.notes {
        let Some(mine) = get(&o.notes, label) else {
            continue;
        };
        let clash =
            mine != line && (get(&b.notes, label).is_none() || teacher(mine) && teacher(line));
        if clash {
            while used.contains(&number.to_string()) {
                number += 1;
            }
            let new = number.to_string();
            used.insert(new.clone());
            if get(&b.notes, label) == Some(line) {
                in_base.insert(label.clone(), new.clone());
            }
            in_theirs.insert(label.clone(), new);
        }
    }
    (relabel(base, &in_base), relabel(theirs, &in_theirs))
}

pub fn merge(base: &str, ours: &str, theirs: &str) -> String {
    if ours == base {
        return theirs.to_string();
    }
    if theirs == base || ours == theirs {
        return ours.to_string();
    }
    let eol = blocks::eol(ours);
    let (base, theirs) = separate_footnotes(base, ours, theirs);
    let (b, o, t) = (Version::of(&base), Version::of(ours), Version::of(&theirs));

    let mut parts: Vec<(Kind, String)> = Vec::new();
    let labels = merge_entries(&b.labels, &o.labels, &t.labels, "# both kept");
    let (open, close) = match o.open.is_empty() {
        true => (&t.open, &t.close),
        false => (&o.open, &o.close),
    };
    if !open.is_empty() {
        let mut header = open.clone();
        for label in labels {
            header.push_str(label.trim_end_matches(['\n', '\r']));
            header.push_str(eol);
        }
        header.push_str(close);
        parts.push((Kind::Header, header));
    }

    let mut order: Vec<_> = o.sections.iter().map(|(key, _)| key.clone()).collect();
    let mut after = 0;
    for (key, _) in &t.sections {
        match order.iter().position(|k| k == key) {
            Some(at) => after = at + 1,
            None => {
                order.insert(after, key.clone());
                after += 1;
            }
        }
    }
    let mut units = Vec::new();
    for key in &order {
        merge_units(b.section(key), o.section(key), t.section(key), &mut units);
    }

    let mut last: Option<Kind> = None;
    let mut marked = false;
    for unit in units {
        if let (Some(before), Some((_, text))) = (last, parts.last_mut()) {
            if !text.ends_with('\n') {
                text.push_str(eol);
            }
            // Without a blank line a paragraph would run into the one before.
            let fuses = unit.kind == Kind::Text && matches!(before, Kind::Text | Kind::Item)
                || unit.raw == BOTH
                || marked;
            let blank =
                text.ends_with("\n\n") || text.ends_with("\n\r\n") || text.trim().is_empty();
            if fuses && !blank {
                text.push_str(eol);
            }
        }
        last = Some(unit.kind);
        marked = unit.raw == BOTH;
        parts.push((unit.kind, unit.raw));
        if !unit.gap.is_empty() {
            parts.push((Kind::Blank, unit.gap));
        }
    }

    let notes = merge_entries(&b.notes, &o.notes, &t.notes, "");
    if !notes.is_empty() {
        if let Some((kind, text)) = parts.last_mut() {
            if !text.ends_with('\n') {
                text.push_str(eol);
            }
            if *kind != Kind::Blank {
                parts.push((Kind::Blank, eol.to_string()));
            }
        }
        for note in notes {
            parts.push((Kind::Definition, note + eol));
        }
    }
    drop_unused(&mut parts);

    let mut merged: String = parts.into_iter().map(|(_, raw)| raw).collect();
    if !ours.ends_with('\n') {
        merged.truncate(merged.trim_end_matches(['\n', '\r']).len());
    }
    merged
}
