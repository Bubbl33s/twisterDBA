use std::ops::Range;

use crate::state::{AppState, Mode};

/// Incremental find/replace state, active while the editor is in [`Mode::Find`].
/// Matches are byte ranges over the flattened buffer content and are
/// case-sensitive literal substrings of `query`.
#[derive(Default)]
pub struct FindState {
    pub query: String,
    pub replace: String,
    /// Whether keystrokes edit the replacement field instead of the query.
    pub editing_replace: bool,
    pub matches: Vec<Range<usize>>,
    pub current: usize,
}

impl FindState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.query.clear();
        self.replace.clear();
        self.editing_replace = false;
        self.matches.clear();
        self.current = 0;
    }

    /// The current match range, if any.
    pub fn current_match(&self) -> Option<Range<usize>> {
        self.matches.get(self.current).cloned()
    }
}

impl AppState {
    /// Enter find mode with a clean state.
    pub(crate) fn find_start(&mut self) {
        self.find.reset();
        self.mode = Mode::Find;
    }

    /// Leave find mode, clearing match highlights.
    pub(crate) fn find_exit(&mut self) {
        self.find.reset();
        self.mode = Mode::Normal;
    }

    /// Recompute matches for the current query and position the current match at
    /// the first occurrence at or after the cursor's byte offset.
    pub(crate) fn find_recompute(&mut self) {
        let content = self.focused_editor().buffer.get_content();
        let cursor_byte = self.focused_editor().buffer.cursor_byte_offset();
        let query = self.find.query.clone();
        let mut matches = Vec::new();
        if !query.is_empty() {
            let bytes = content.as_bytes();
            let qbytes = query.as_bytes();
            let mut i = 0;
            while i + qbytes.len() <= bytes.len() {
                if &bytes[i..i + qbytes.len()] == qbytes {
                    matches.push(i..i + qbytes.len());
                    i += qbytes.len();
                } else {
                    i += 1;
                }
            }
        }
        let current = matches.iter().position(|m| m.start >= cursor_byte).unwrap_or(0);
        let had_matches = !matches.is_empty();
        self.find.matches = matches;
        self.find.current = current;
        if had_matches {
            self.move_cursor_to_current_match();
        }
    }

    fn move_cursor_to_current_match(&mut self) {
        if let Some(m) = self.find.current_match() {
            self.focused_editor_mut().buffer.move_cursor_to_byte(m.start);
        }
    }

    /// Advance to the next match, wrapping around the end of the buffer.
    pub(crate) fn find_next(&mut self) {
        if self.find.matches.is_empty() {
            return;
        }
        self.find.current = (self.find.current + 1) % self.find.matches.len();
        self.move_cursor_to_current_match();
    }

    /// Move to the previous match, wrapping around the start of the buffer.
    pub(crate) fn find_prev(&mut self) {
        if self.find.matches.is_empty() {
            return;
        }
        self.find.current = if self.find.current == 0 {
            self.find.matches.len() - 1
        } else {
            self.find.current - 1
        };
        self.move_cursor_to_current_match();
    }

    /// Replace the current match with the replacement text and advance to the
    /// next match.
    pub(crate) fn find_replace_current(&mut self) {
        let m = match self.find.current_match() {
            Some(m) => m,
            None => return,
        };
        let repl = self.find.replace.clone();
        let new_cursor = m.start + repl.len();
        self.focused_editor_mut().buffer.replace_range_bytes(m.start, m.end, &repl);
        self.focused_editor_mut().buffer.move_cursor_to_byte(new_cursor);
        self.find_recompute();
    }

    /// Replace every match with the replacement text. Replacements are applied
    /// from last to first so earlier offsets stay valid.
    pub(crate) fn find_replace_all(&mut self) {
        if self.find.matches.is_empty() {
            return;
        }
        let repl = self.find.replace.clone();
        let matches = self.find.matches.clone();
        for m in matches.iter().rev() {
            self.focused_editor_mut().buffer.replace_range_bytes(m.start, m.end, &repl);
        }
        self.focused_editor_mut().buffer.move_cursor_to_byte(0);
        self.find_recompute();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn state_with(content: &str) -> AppState {
        let mut state = AppState::new();
        state.focused_editor_mut().buffer.set_content(content);
        state.focused_editor_mut().buffer.move_cursor_to_byte(0);
        state
    }

    #[test]
    fn finds_all_matches() {
        let mut state = state_with("SELECT id FROM users WHERE id = 1");
        state.find_start();
        state.find.query = "id".to_string();
        state.find_recompute();
        assert_eq!(state.find.matches.len(), 2);
        assert_eq!(state.find.current, 0);
    }

    #[test]
    fn no_matches_leaves_cursor() {
        let mut state = state_with("SELECT 1");
        state.focused_editor_mut().buffer.move_cursor_to_byte(3);
        state.find_start();
        state.find.query = "zzz".to_string();
        state.find_recompute();
        assert!(state.find.matches.is_empty());
        assert_eq!(state.focused_editor().buffer.cursor_byte_offset(), 3);
    }

    #[test]
    fn case_sensitive_match() {
        let mut state = state_with("SELECT select");
        state.find_start();
        state.find.query = "select".to_string();
        state.find_recompute();
        assert_eq!(state.find.matches.len(), 1);
        assert_eq!(state.find.matches[0].start, 7);
    }

    #[test]
    fn next_prev_wraps() {
        let mut state = state_with("a a a");
        state.find_start();
        state.find.query = "a".to_string();
        state.find_recompute();
        assert_eq!(state.find.current, 0);
        state.find_next();
        assert_eq!(state.find.current, 1);
        state.find_next();
        assert_eq!(state.find.current, 2);
        state.find_next();
        assert_eq!(state.find.current, 0);
        state.find_prev();
        assert_eq!(state.find.current, 2);
    }

    #[test]
    fn replace_current_advances() {
        let mut state = state_with("SELECT a, a, a");
        state.find_start();
        state.find.query = "a".to_string();
        state.find.replace = "b".to_string();
        state.find_recompute();
        state.find_replace_current();
        assert_eq!(state.focused_editor().buffer.get_content(), "SELECT b, a, a");
        // current now points at the next remaining "a"
        assert_eq!(state.find.matches.len(), 2);
    }

    #[test]
    fn replace_all() {
        let mut state = state_with("id, id, id");
        state.find_start();
        state.find.query = "id".to_string();
        state.find.replace = "pk".to_string();
        state.find_recompute();
        state.find_replace_all();
        assert_eq!(state.focused_editor().buffer.get_content(), "pk, pk, pk");
    }

    #[test]
    fn replace_all_no_match_is_noop() {
        let mut state = state_with("SELECT 1");
        state.find_start();
        state.find.query = "zzz".to_string();
        state.find.replace = "x".to_string();
        state.find_recompute();
        state.find_replace_all();
        assert_eq!(state.focused_editor().buffer.get_content(), "SELECT 1");
    }
}
