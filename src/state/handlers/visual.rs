use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::editor::Direction;
use crate::state::{Mode, Window};

impl super::super::AppState {
    pub(crate) fn handle_visual_key(&mut self, key: KeyEvent) {
        // Visual selection only applies to the editor; elsewhere Visual is a
        // no-op mode that Esc exits.
        if self.focused_window != Window::QueryEditor {
            if key.code == KeyCode::Esc {
                self.mode = Mode::Normal;
            }
            return;
        }

        if key.code == KeyCode::Esc {
            self.focused_editor_mut().buffer.clear_selection();
            self.mode = Mode::Normal;
            return;
        }

        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        // Execute the current selection verbatim.
        if ctrl && key.code == KeyCode::Char('e') {
            self.execute_selection();
            return;
        }
        // Execute the selection as a multi-statement script.
        if ctrl && key.code == KeyCode::Char('r') {
            self.execute_script();
            return;
        }

        // Enter command mode while keeping the selection so `:format` (and other
        // selection-aware commands) can act on it.
        if key.code == KeyCode::Char(':') {
            self.mode = Mode::Command { buffer: String::new() };
            return;
        }

        // Movement keys extend the selection (the anchor stays put).
        let buffer = &mut self.focused_editor_mut().buffer;
        match key.code {
            KeyCode::Char('h') | KeyCode::Left => buffer.move_cursor(Direction::Left),
            KeyCode::Char('j') | KeyCode::Down => buffer.move_cursor(Direction::Down),
            KeyCode::Char('k') | KeyCode::Up => buffer.move_cursor(Direction::Up),
            KeyCode::Char('l') | KeyCode::Right => buffer.move_cursor(Direction::Right),
            KeyCode::Char('w') => buffer.word_forward(),
            KeyCode::Char('b') => buffer.word_back(),
            KeyCode::Char('e') => buffer.word_end(),
            KeyCode::Char('0') | KeyCode::Home => buffer.line_start(),
            KeyCode::Char('$') | KeyCode::End => buffer.line_end(),
            KeyCode::Char('g') => buffer.buffer_start(),
            KeyCode::Char('G') => buffer.buffer_end(),
            _ => {},
        }
    }
}
