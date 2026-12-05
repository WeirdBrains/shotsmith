//! Undo and redo for front ends: a bounded stack of whole-project snapshots.
//!
//! Projects are small (a few kilobytes of JSON), so snapshots are simpler and more robust than a command
//! log: every edit, however it was made, can be undone. Front ends decide when an edit ends (for example
//! when a drag is released or a text field loses focus) and record the state from before it.

use crate::project::Project;

/// Default number of undo steps kept.
pub const DEFAULT_LIMIT: usize = 200;

/// Undo and redo stacks.
#[derive(Clone, Debug)]
pub struct History {
    undo: Vec<Project>,
    redo: Vec<Project>,
    limit: usize,
}

impl Default for History {
    fn default() -> Self {
        History::new(DEFAULT_LIMIT)
    }
}

impl History {
    /// Empty history keeping at most `limit` undo steps (at least 1).
    pub fn new(limit: usize) -> Self {
        History { undo: Vec::new(), redo: Vec::new(), limit: limit.max(1) }
    }

    /// Records `before`, the project as it was before an edit. Clears the redo stack.
    pub fn record(&mut self, before: Project) {
        if self.undo.last() == Some(&before) {
            return;
        }
        self.undo.push(before);
        if self.undo.len() > self.limit {
            let extra = self.undo.len() - self.limit;
            self.undo.drain(..extra);
        }
        self.redo.clear();
    }

    /// Steps back: replaces `current` with the previous state. Returns false if there is nothing to undo.
    pub fn undo(&mut self, current: &mut Project) -> bool {
        match self.undo.pop() {
            Some(prev) => {
                self.redo.push(std::mem::replace(current, prev));
                true
            }
            None => false,
        }
    }

    /// Steps forward again after an undo. Returns false if there is nothing to redo.
    pub fn redo(&mut self, current: &mut Project) -> bool {
        match self.redo.pop() {
            Some(next) => {
                self.undo.push(std::mem::replace(current, next));
                true
            }
            None => false,
        }
    }

    /// True if [`History::undo`] would do something.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// True if [`History::redo`] would do something.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Forgets everything (for example after opening another project).
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(n: &str) -> Project {
        Project::new(n)
    }

    #[test]
    fn undo_and_redo_walk_the_snapshots() {
        let mut h = History::default();
        let mut cur = named("a");
        h.record(cur.clone());
        cur = named("b");
        h.record(cur.clone());
        cur = named("c");
        assert!(h.undo(&mut cur));
        assert_eq!(cur.name, "b");
        assert!(h.undo(&mut cur));
        assert_eq!(cur.name, "a");
        assert!(!h.undo(&mut cur));
        assert!(h.redo(&mut cur));
        assert!(h.redo(&mut cur));
        assert_eq!(cur.name, "c");
        assert!(!h.redo(&mut cur));
    }

    #[test]
    fn a_new_edit_clears_redo_and_duplicates_are_ignored() {
        let mut h = History::default();
        let mut cur = named("a");
        h.record(cur.clone());
        h.record(cur.clone());
        cur = named("b");
        assert!(h.undo(&mut cur));
        assert!(!h.can_undo());
        assert!(h.can_redo());
        h.record(cur.clone());
        assert!(!h.can_redo());
    }

    #[test]
    fn the_limit_drops_the_oldest_steps() {
        let mut h = History::new(2);
        let mut cur = named("0");
        for i in 1..5 {
            h.record(cur.clone());
            cur = named(&i.to_string());
        }
        assert!(h.undo(&mut cur));
        assert!(h.undo(&mut cur));
        assert!(!h.undo(&mut cur));
        assert_eq!(cur.name, "2");
    }
}
