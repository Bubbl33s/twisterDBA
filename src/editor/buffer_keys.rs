use crossterm::event::{KeyCode, KeyEvent};

use super::Direction;
use super::buffer::TextBuffer;

impl TextBuffer {
    pub fn handle_normal_key(&mut self, key: &KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('g') => {
                if self.last_key == Some('g') {
                    self.buffer_start();
                    self.last_key = None;
                } else {
                    self.last_key = Some('g');
                }
                true
            },
            KeyCode::Char('d') => {
                if self.last_key == Some('d') {
                    self.delete_line();
                    self.last_key = None;
                } else {
                    self.last_key = Some('d');
                }
                true
            },
            KeyCode::Char('y') => {
                if self.last_key == Some('y') {
                    self.yank_line();
                    self.last_key = None;
                } else {
                    self.last_key = Some('y');
                }
                true
            },
            other => {
                self.last_key = None;
                match other {
                    KeyCode::Char('h') => {
                        self.move_cursor(Direction::Left);
                        true
                    },
                    KeyCode::Char('j') => {
                        self.move_cursor(Direction::Down);
                        true
                    },
                    KeyCode::Char('k') => {
                        self.move_cursor(Direction::Up);
                        true
                    },
                    KeyCode::Char('l') => {
                        self.move_cursor(Direction::Right);
                        true
                    },
                    KeyCode::Char('w') => {
                        self.word_forward();
                        true
                    },
                    KeyCode::Char('b') => {
                        self.word_back();
                        true
                    },
                    KeyCode::Char('e') => {
                        self.word_end();
                        true
                    },
                    KeyCode::Char('0') => {
                        self.line_start();
                        true
                    },
                    KeyCode::Char('$') => {
                        self.line_end();
                        true
                    },
                    KeyCode::Char('G') => {
                        self.buffer_end();
                        true
                    },
                    KeyCode::Char('p') => {
                        self.paste();
                        true
                    },
                    _ => false,
                }
            },
        }
    }
}
