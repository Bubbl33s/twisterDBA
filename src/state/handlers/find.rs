use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::state::AppState;

impl AppState {
    pub(crate) fn handle_find_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => self.find_exit(),
            KeyCode::Down => self.find_next(),
            KeyCode::Up => self.find_prev(),
            KeyCode::Char('n') if ctrl => self.find_next(),
            KeyCode::Char('p') if ctrl => self.find_prev(),
            KeyCode::Char('a') if ctrl => self.find_replace_all(),
            KeyCode::Tab => self.find.editing_replace = !self.find.editing_replace,
            KeyCode::Enter => {
                if self.find.editing_replace && !self.find.replace.is_empty() {
                    self.find_replace_current();
                } else {
                    self.find_next();
                }
            },
            KeyCode::Backspace => {
                if self.find.editing_replace {
                    self.find.replace.pop();
                } else {
                    self.find.query.pop();
                    self.find_recompute();
                }
            },
            KeyCode::Char(c) => {
                if self.find.editing_replace {
                    self.find.replace.push(c);
                } else {
                    self.find.query.push(c);
                    self.find_recompute();
                }
            },
            _ => {},
        }
    }
}
