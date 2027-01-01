use std::collections::BTreeMap;

use crate::error::{Result, refused};

/// File operations supplied by the app or the plugin. Paths are relative to the folder that
/// holds `learner_repo/` and `local/`.
pub trait Files {
    /// `None` when there is no such file.
    fn read(&self, path: &str) -> Result<Option<String>>;
    /// Replaces the file completely or not at all, and creates missing folders.
    fn write(&mut self, path: &str, text: &str) -> Result<()>;
    /// Adds whole lines to the end, or creates the file.
    fn append(&mut self, path: &str, lines: &str) -> Result<()>;
    /// Does nothing when there is no such file.
    fn remove(&mut self, path: &str) -> Result<()>;
    /// Files under a folder, at any depth, sorted.
    fn list(&self, folder: &str) -> Result<Vec<String>>;
}

/// Refuses paths that could leave the folder.
pub fn check_path(path: &str) -> Result<()> {
    let plain = |p: &str| !p.is_empty() && p != "." && p != ".." && !p.contains(['\\', '\0', ':']);
    if path.split('/').all(plain) {
        Ok(())
    } else {
        refused(format!("not a path inside the learner folder: {path}"))
    }
}

/// Files held in memory, for tests and for hosts that load everything first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryFiles(pub BTreeMap<String, String>);

impl Files for MemoryFiles {
    fn read(&self, path: &str) -> Result<Option<String>> {
        check_path(path)?;
        Ok(self.0.get(path).cloned())
    }

    fn write(&mut self, path: &str, text: &str) -> Result<()> {
        check_path(path)?;
        self.0.insert(path.to_string(), text.to_string());
        Ok(())
    }

    fn append(&mut self, path: &str, lines: &str) -> Result<()> {
        check_path(path)?;
        self.0.entry(path.to_string()).or_default().push_str(lines);
        Ok(())
    }

    fn remove(&mut self, path: &str) -> Result<()> {
        check_path(path)?;
        self.0.remove(path);
        Ok(())
    }

    fn list(&self, folder: &str) -> Result<Vec<String>> {
        check_path(folder)?;
        let prefix = format!("{folder}/");
        Ok(self
            .0
            .keys()
            .filter(|p| p.starts_with(&prefix))
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_stay_inside() {
        for ok in ["a", "a/b.md", "learner_repo/notes/2027/x.md"] {
            assert!(check_path(ok).is_ok(), "{ok}");
        }
        for bad in ["", "/a", "a//b", "../a", "a/../b", "a/", "C:/x", "a\\b"] {
            assert!(check_path(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn lists_only_below_the_folder() {
        let mut files = MemoryFiles::default();
        for p in ["a/1", "a/b/2", "ab/3"] {
            files.write(p, "").unwrap();
        }
        assert_eq!(files.list("a").unwrap(), ["a/1", "a/b/2"]);
    }
}
