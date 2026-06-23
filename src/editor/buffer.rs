use crossterm::event::{KeyCode, KeyEvent};
use unicode_segmentation::UnicodeSegmentation;

use super::Direction;

pub struct TextBuffer {
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub scroll_offset: usize,
    yank: Option<String>,
    tab_width: usize,
    pub(super) last_key: Option<char>,
    /// Anchor `(row, col)` of an active visual selection; the other end is the
    /// cursor. `None` when there is no selection.
    pub selection_anchor: Option<(usize, usize)>,
}

impl TextBuffer {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col: 0,
            scroll_offset: 0,
            yank: None,
            tab_width: 4,
            last_key: None,
            selection_anchor: None,
        }
    }

    /// Begin a visual selection anchored at the current cursor position.
    pub fn set_selection_anchor(&mut self) {
        self.selection_anchor = Some((self.cursor_row, self.cursor_col));
    }

    /// Drop any active selection.
    pub fn clear_selection(&mut self) {
        self.selection_anchor = None;
    }

    /// The selection as a normalized `((start_row, start_col), (end_row, end_col))`
    /// pair in document order (`start <= end`), or `None` when no anchor is set.
    pub fn selection_range(&self) -> Option<((usize, usize), (usize, usize))> {
        let anchor = self.selection_anchor?;
        let cursor = (self.cursor_row, self.cursor_col);
        if anchor <= cursor { Some((anchor, cursor)) } else { Some((cursor, anchor)) }
    }

    /// The `(row, col)` grapheme position for a byte offset into the flattened
    /// buffer content. Rows are joined with single `\n` separators.
    pub fn byte_to_position(&self, target: usize) -> (usize, usize) {
        let mut offset = 0;
        for (row, line) in self.lines.iter().enumerate() {
            if target <= offset + line.len() {
                let within = target - offset;
                let col = line.grapheme_indices(true).take_while(|(i, _)| *i < within).count();
                return (row, col);
            }
            offset += line.len() + 1;
        }
        let last = self.lines.len().saturating_sub(1);
        (last, self.line_len(last))
    }

    /// Flat byte offsets `(start, end)` of the current selection over the
    /// joined buffer content, or `None` when there is no selection.
    pub fn selection_byte_range(&self) -> Option<(usize, usize)> {
        let ((sr, sc), (er, ec)) = self.selection_range()?;
        let flat = |row: usize, col: usize| -> usize {
            let mut offset = 0;
            for (i, line) in self.lines.iter().enumerate() {
                if i == row {
                    return offset + Self::byte_offset(line, col);
                }
                offset += line.len() + 1;
            }
            offset
        };
        Some((flat(sr, sc), flat(er, ec)))
    }

    /// The text covered by the current selection, joining multiple lines with
    /// `\n`. Returns `None` when there is no selection or it is zero-width.
    pub fn selected_text(&self) -> Option<String> {
        let ((sr, sc), (er, ec)) = self.selection_range()?;
        if sr == er && sc == ec {
            return None;
        }
        let sb = Self::byte_offset(&self.lines[sr], sc);
        let eb = Self::byte_offset(&self.lines[er], ec);
        if sr == er {
            return Some(self.lines[sr][sb..eb].to_string());
        }
        let mut out = String::new();
        out.push_str(&self.lines[sr][sb..]);
        out.push('\n');
        for line in &self.lines[sr + 1..er] {
            out.push_str(line);
            out.push('\n');
        }
        out.push_str(&self.lines[er][..eb]);
        Some(out)
    }

    /// Replace the half-open byte range `start..end` of the flattened buffer
    /// content with `text` (which may contain newlines). Offsets are snapped to
    /// char boundaries; the cursor is left at the end of the inserted text.
    pub fn replace_range_bytes(&mut self, start: usize, end: usize, text: &str) {
        let mut content = self.get_content();
        let mut s = start.min(content.len());
        let mut e = end.min(content.len());
        if s > e {
            std::mem::swap(&mut s, &mut e);
        }
        while s > 0 && !content.is_char_boundary(s) {
            s -= 1;
        }
        while e < content.len() && !content.is_char_boundary(e) {
            e += 1;
        }
        content.replace_range(s..e, text);
        self.set_content(&content);
    }

    fn grapheme_count(line: &str) -> usize {
        line.graphemes(true).count()
    }

    fn byte_offset(line: &str, grapheme_idx: usize) -> usize {
        line.grapheme_indices(true).nth(grapheme_idx).map(|(i, _)| i).unwrap_or(line.len())
    }

    fn line_len(&self, row: usize) -> usize {
        Self::grapheme_count(&self.lines[row])
    }

    pub fn set_content(&mut self, sql: &str) {
        if sql.is_empty() {
            self.lines = vec![String::new()];
            self.cursor_row = 0;
            self.cursor_col = 0;
            return;
        }
        self.lines = sql.split('\n').map(|s| s.to_string()).collect();
        self.cursor_row = self.lines.len() - 1;
        self.cursor_col = self.line_len(self.cursor_row);
        self.scroll_offset = 0;
    }

    pub fn get_content(&self) -> String {
        self.lines.join("\n")
    }

    /// Move the cursor to the `(row, col)` corresponding to a byte offset into
    /// the flattened buffer content, snapping to the nearest grapheme boundary.
    pub fn move_cursor_to_byte(&mut self, target: usize) {
        let mut offset = 0;
        for (row, line) in self.lines.iter().enumerate() {
            if target <= offset + line.len() {
                let within = target - offset;
                let col = line.grapheme_indices(true).take_while(|(i, _)| *i < within).count();
                self.cursor_row = row;
                self.cursor_col = col;
                if self.cursor_row < self.scroll_offset {
                    self.scroll_offset = self.cursor_row;
                }
                return;
            }
            offset += line.len() + 1;
        }
        self.cursor_row = self.lines.len() - 1;
        self.cursor_col = self.line_len(self.cursor_row);
    }

    pub fn cursor_byte_offset(&self) -> usize {
        let mut offset: usize = 0;
        for (i, line) in self.lines.iter().enumerate() {
            if i == self.cursor_row {
                offset += Self::byte_offset(line, self.cursor_col);
                break;
            }
            offset += line.len() + 1;
        }
        offset
    }

    fn clamp_col(&mut self) {
        let len = self.line_len(self.cursor_row);
        if self.cursor_col > len {
            self.cursor_col = len;
        }
    }

    /// Replace the graphemes from `start_col` up to the current cursor column on
    /// the cursor line with `text`, leaving the cursor after the inserted text.
    /// Used to accept a completion candidate over the typed prefix.
    pub fn replace_current_token(&mut self, start_col: usize, text: &str) {
        let row = self.cursor_row;
        let start = start_col.min(self.cursor_col);
        let start_byte = Self::byte_offset(&self.lines[row], start);
        let end_byte = Self::byte_offset(&self.lines[row], self.cursor_col);
        self.lines[row].replace_range(start_byte..end_byte, text);
        self.cursor_col = start + Self::grapheme_count(text);
    }

    pub fn insert_char(&mut self, c: char) {
        let offset = Self::byte_offset(&self.lines[self.cursor_row], self.cursor_col);
        self.lines[self.cursor_row].insert(offset, c);
        self.cursor_col += 1;
    }

    pub fn delete_backward(&mut self) {
        if self.cursor_col == 0 {
            if self.cursor_row > 0 {
                let current = self.lines.remove(self.cursor_row);
                self.cursor_row -= 1;
                self.cursor_col = self.line_len(self.cursor_row);
                self.lines[self.cursor_row].push_str(&current);
            }
        } else {
            self.cursor_col -= 1;
            let offset = Self::byte_offset(&self.lines[self.cursor_row], self.cursor_col);
            let grapheme =
                self.lines[self.cursor_row].graphemes(true).nth(self.cursor_col).unwrap_or("");
            let end = offset + grapheme.len();
            self.lines[self.cursor_row].replace_range(offset..end, "");
        }
    }

    pub fn delete_forward(&mut self) {
        let len = self.line_len(self.cursor_row);
        if self.cursor_col >= len {
            if self.cursor_row + 1 < self.lines.len() {
                let next = self.lines.remove(self.cursor_row + 1);
                self.lines[self.cursor_row].push_str(&next);
            }
        } else {
            let offset = Self::byte_offset(&self.lines[self.cursor_row], self.cursor_col);
            let grapheme =
                self.lines[self.cursor_row].graphemes(true).nth(self.cursor_col).unwrap_or("");
            let end = offset + grapheme.len();
            self.lines[self.cursor_row].replace_range(offset..end, "");
        }
    }

    pub fn insert_newline(&mut self) {
        let offset = Self::byte_offset(&self.lines[self.cursor_row], self.cursor_col);
        let rest = self.lines[self.cursor_row].split_off(offset);
        self.lines.insert(self.cursor_row + 1, rest);
        self.cursor_row += 1;
        self.cursor_col = 0;
    }

    pub fn insert_newline_below(&mut self) {
        let end = self.line_len(self.cursor_row);
        self.cursor_col = end;
        self.insert_newline();
    }

    pub fn insert_newline_above(&mut self) {
        self.cursor_col = 0;
        self.insert_newline();
        if self.cursor_row > 0 {
            let newline = self.lines.remove(self.cursor_row);
            self.lines.insert(self.cursor_row, newline);
            self.cursor_row -= 1;
            self.cursor_col = 0;
        }
    }

    fn ensure_scroll(&mut self) {
        if self.cursor_row < self.scroll_offset {
            self.scroll_offset = self.cursor_row;
        }
    }

    pub fn move_cursor(&mut self, dir: Direction) {
        match dir {
            Direction::Up => {
                if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.clamp_col();
                    if self.cursor_row < self.scroll_offset {
                        self.scroll_offset = self.cursor_row;
                    }
                }
            },
            Direction::Down => {
                if self.cursor_row + 1 < self.lines.len() {
                    self.cursor_row += 1;
                    self.clamp_col();
                    self.ensure_scroll();
                }
            },
            Direction::Left => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                } else if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.cursor_col = self.line_len(self.cursor_row);
                    if self.cursor_row < self.scroll_offset {
                        self.scroll_offset = self.cursor_row;
                    }
                }
            },
            Direction::Right => {
                let len = self.line_len(self.cursor_row);
                if self.cursor_col < len {
                    self.cursor_col += 1;
                } else if self.cursor_row + 1 < self.lines.len() {
                    self.cursor_row += 1;
                    self.cursor_col = 0;
                    self.ensure_scroll();
                }
            },
        }
    }

    pub fn line_start(&mut self) {
        self.cursor_col = 0;
    }

    pub fn line_end(&mut self) {
        self.cursor_col = self.line_len(self.cursor_row);
    }

    pub fn buffer_start(&mut self) {
        self.cursor_row = 0;
        self.cursor_col = 0;
        self.scroll_offset = 0;
    }

    pub fn buffer_end(&mut self) {
        self.cursor_row = self.lines.len() - 1;
        self.cursor_col = self.line_len(self.cursor_row);
    }

    fn is_word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    pub fn word_forward(&mut self) {
        let line = &self.lines[self.cursor_row];
        let len = Self::grapheme_count(line);
        if self.cursor_col >= len {
            if self.cursor_row + 1 < self.lines.len() {
                self.cursor_row += 1;
                self.cursor_col = 0;
                self.ensure_scroll();
                self.word_forward();
            }
            return;
        }

        let graphemes: Vec<&str> = line.graphemes(true).collect();
        let col = self.cursor_col;

        if col < len {
            let first = graphemes[col].chars().next().unwrap_or(' ');
            if Self::is_word_char(first) {
                self.cursor_col += 1;
                while self.cursor_col < len {
                    let c = graphemes[self.cursor_col].chars().next().unwrap_or(' ');
                    if !Self::is_word_char(c) {
                        break;
                    }
                    self.cursor_col += 1;
                }
            }
            while self.cursor_col < len {
                let c = graphemes[self.cursor_col].chars().next().unwrap_or(' ');
                if Self::is_word_char(c) {
                    break;
                }
                self.cursor_col += 1;
            }
        }
    }

    pub fn word_back(&mut self) {
        let line = &self.lines[self.cursor_row];
        if self.cursor_col == 0 {
            if self.cursor_row > 0 {
                self.cursor_row -= 1;
                self.cursor_col = Self::grapheme_count(&self.lines[self.cursor_row]);
                if self.cursor_row < self.scroll_offset {
                    self.scroll_offset = self.cursor_row;
                }
                self.word_back();
            }
            return;
        }

        let graphemes: Vec<&str> = line.graphemes(true).collect();
        self.cursor_col -= 1;

        while self.cursor_col > 0 {
            let c = graphemes[self.cursor_col].chars().next().unwrap_or(' ');
            let prev = graphemes[self.cursor_col - 1].chars().next().unwrap_or(' ');
            if Self::is_word_char(prev) && !Self::is_word_char(c)
                || !Self::is_word_char(prev) && !Self::is_word_char(c) && prev != c
            {
                break;
            }
            self.cursor_col -= 1;
        }

        if self.cursor_col > 0 {
            let c = graphemes[self.cursor_col].chars().next().unwrap_or(' ');
            if !Self::is_word_char(c) {
                while self.cursor_col < Self::grapheme_count(line) {
                    let d = graphemes[self.cursor_col].chars().next().unwrap_or(' ');
                    if Self::is_word_char(d) {
                        break;
                    }
                    self.cursor_col += 1;
                }
            }
        }
    }

    pub fn word_end(&mut self) {
        let line = &self.lines[self.cursor_row];
        let len = Self::grapheme_count(line);
        if self.cursor_col >= len {
            if self.cursor_row + 1 < self.lines.len() {
                self.cursor_row += 1;
                self.cursor_col = 0;
                self.ensure_scroll();
                self.word_end();
            }
            return;
        }

        let graphemes: Vec<&str> = line.graphemes(true).collect();

        let c = graphemes[self.cursor_col].chars().next().unwrap_or(' ');
        if Self::is_word_char(c) {
            while self.cursor_col + 1 < len {
                let next = graphemes[self.cursor_col + 1].chars().next().unwrap_or(' ');
                if !Self::is_word_char(next) {
                    break;
                }
                self.cursor_col += 1;
            }
            return;
        }

        while self.cursor_col < len {
            let c = graphemes[self.cursor_col].chars().next().unwrap_or(' ');
            if Self::is_word_char(c) {
                break;
            }
            self.cursor_col += 1;
        }
        while self.cursor_col + 1 < len {
            let next = graphemes[self.cursor_col + 1].chars().next().unwrap_or(' ');
            if !Self::is_word_char(next) {
                break;
            }
            self.cursor_col += 1;
        }
    }

    pub fn delete_line(&mut self) {
        self.yank = Some(self.lines[self.cursor_row].clone());
        if self.lines.len() == 1 {
            self.lines[0] = String::new();
            self.cursor_col = 0;
        } else {
            self.lines.remove(self.cursor_row);
            if self.cursor_row >= self.lines.len() {
                self.cursor_row = self.lines.len() - 1;
            }
            self.cursor_col = 0;
        }
    }

    pub fn yank_line(&mut self) {
        self.yank = Some(self.lines[self.cursor_row].clone());
    }

    pub fn paste(&mut self) {
        if let Some(ref text) = self.yank.clone() {
            if self.cursor_row < self.lines.len() {
                self.lines.insert(self.cursor_row + 1, text.clone());
            }
            self.cursor_row = (self.cursor_row + 1).min(self.lines.len() - 1);
            self.cursor_col = 0;
        }
    }

    pub fn handle_insert_key(&mut self, key: &KeyEvent) -> bool {
        match key.code {
            KeyCode::Char(c) => {
                self.insert_char(c);
                true
            },
            KeyCode::Backspace => {
                self.delete_backward();
                true
            },
            KeyCode::Delete => {
                self.delete_forward();
                true
            },
            KeyCode::Enter => {
                self.insert_newline();
                true
            },
            KeyCode::Tab => {
                for _ in 0..self.tab_width {
                    self.insert_char(' ');
                }
                true
            },
            KeyCode::Up => {
                self.move_cursor(Direction::Up);
                true
            },
            KeyCode::Down => {
                self.move_cursor(Direction::Down);
                true
            },
            KeyCode::Left => {
                self.move_cursor(Direction::Left);
                true
            },
            KeyCode::Right => {
                self.move_cursor(Direction::Right);
                true
            },
            KeyCode::Home => {
                self.line_start();
                true
            },
            KeyCode::End => {
                self.line_end();
                true
            },
            _ => false,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn buffer_with(content: &str) -> TextBuffer {
        let mut b = TextBuffer::new();
        b.set_content(content);
        b
    }

    #[test]
    fn selection_forward_single_line() {
        let mut b = buffer_with("SELECT id FROM users");
        b.cursor_row = 0;
        b.cursor_col = 0;
        b.set_selection_anchor();
        b.cursor_col = 9; // after "SELECT id"
        assert_eq!(b.selected_text().as_deref(), Some("SELECT id"));
    }

    #[test]
    fn selection_backward_normalizes() {
        let mut b = buffer_with("SELECT id FROM users");
        b.cursor_col = 9;
        b.set_selection_anchor();
        b.cursor_col = 0; // cursor before anchor
        assert_eq!(b.selected_text().as_deref(), Some("SELECT id"));
    }

    #[test]
    fn selection_multi_line() {
        let mut b = buffer_with("SELECT id\nFROM users\nWHERE id = 1");
        b.cursor_row = 0;
        b.cursor_col = 7; // at "id"
        b.set_selection_anchor();
        b.cursor_row = 2;
        b.cursor_col = 5; // partway into "WHERE"
        assert_eq!(b.selected_text().as_deref(), Some("id\nFROM users\nWHERE"));
    }

    #[test]
    fn selection_partial_first_and_last_line() {
        let mut b = buffer_with("aaa\nbbb");
        b.cursor_row = 0;
        b.cursor_col = 1;
        b.set_selection_anchor();
        b.cursor_row = 1;
        b.cursor_col = 2;
        assert_eq!(b.selected_text().as_deref(), Some("aa\nbb"));
    }

    #[test]
    fn empty_selection_is_none() {
        let mut b = buffer_with("SELECT 1");
        b.cursor_col = 3;
        b.set_selection_anchor();
        // cursor stays put: zero-width selection
        assert_eq!(b.selected_text(), None);
        b.clear_selection();
        assert_eq!(b.selected_text(), None);
    }

    #[test]
    fn replace_range_bytes_across_lines() {
        let mut b = buffer_with("SELECT 1;\nSELECT 2;");
        // Replace "SELECT 1" (bytes 0..8) with "select one".
        b.replace_range_bytes(0, 8, "select one");
        assert_eq!(b.get_content(), "select one;\nSELECT 2;");
    }

    #[test]
    fn byte_to_position_matches_content() {
        let b = buffer_with("ab\ncd");
        assert_eq!(b.byte_to_position(0), (0, 0));
        assert_eq!(b.byte_to_position(2), (0, 2));
        assert_eq!(b.byte_to_position(3), (1, 0)); // after "ab\n"
        assert_eq!(b.byte_to_position(5), (1, 2));
    }
}
