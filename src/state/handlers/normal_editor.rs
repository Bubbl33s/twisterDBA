use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::key_matches_config;
use crate::state::{AppState, Mode};

impl AppState {
    pub(crate) fn handle_editor_normal_key(&mut self, key: KeyEvent) {
        let execute_binding = self.config.keybindings.get("execute_query");
        let cancel_binding = self.config.keybindings.get("cancel_query");

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('e') => {
                    if let Some(tx) = self.db_tx.clone()
                        && let Some(ref conn_name) = self.active_connection.clone()
                        && !self.focused_editor_mut().execute(&tx, conn_name)
                    {
                        self.status_message = Some("No statement under cursor".into());
                    }
                    return;
                },
                KeyCode::Char('c') => {
                    self.focused_editor_mut().cancel_query();
                    return;
                },
                KeyCode::Char('r') => {
                    self.execute_script();
                    return;
                },
                KeyCode::Char('p') => {
                    let current = self.focused_editor_mut().buffer.get_content();
                    if let Some(sql) = self.focused_editor_mut().history.navigate_previous(&current)
                    {
                        self.focused_editor_mut().buffer.set_content(&sql);
                    }
                    return;
                },
                KeyCode::Char('n') => {
                    if let Some(sql) = self.focused_editor_mut().history.navigate_next() {
                        self.focused_editor_mut().buffer.set_content(&sql);
                    }
                    return;
                },
                KeyCode::Char('t') => {
                    self.toggle_auto_paginate();
                    return;
                },
                _ => {},
            }

            if let Some(binding) = execute_binding
                && key_matches_config(&key, binding)
            {
                if let Some(tx) = self.db_tx.clone()
                    && let Some(ref conn_name) = self.active_connection.clone()
                    && !self.focused_editor_mut().execute(&tx, conn_name)
                {
                    self.status_message = Some("No statement under cursor".into());
                }
                return;
            }
            if let Some(binding) = cancel_binding
                && key_matches_config(&key, binding)
            {
                self.focused_editor_mut().cancel_query();
                return;
            }
        }

        match key.code {
            KeyCode::Char('A') => {
                self.focused_editor_mut().buffer.line_end();
                self.mode = Mode::Insert;
            },
            KeyCode::Char('o') => {
                self.focused_editor_mut().buffer.insert_newline_below();
                self.mode = Mode::Insert;
            },
            KeyCode::Char('O') => {
                self.focused_editor_mut().buffer.insert_newline_above();
                self.mode = Mode::Insert;
            },
            KeyCode::Char('/') => {
                self.find_start();
            },
            KeyCode::Tab => {
                self.next_tab();
            },
            KeyCode::BackTab => {
                self.prev_tab();
            },
            _ => {
                self.focused_editor_mut().handle_normal_key(&key);
            },
        }
    }
}
