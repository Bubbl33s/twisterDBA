use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::db::client::DbCommand;
use crate::editor::complete::{self, AnalysisContext};
use crate::editor::tree::TsParser;
use crate::state::{PopupState, Window};

impl super::super::AppState {
    /// Compute completions for the current cursor context and open/refresh the
    /// popup. `manual` is true for an explicit trigger (Ctrl+Space), which shows
    /// candidates even without a typed prefix.
    pub(crate) fn trigger_completion(&mut self, manual: bool) {
        if self.focused_window != Window::QueryEditor {
            return;
        }
        let Some(conn) = self.active_connection.clone() else {
            if manual {
                self.status_message = Some("Not connected".into());
            }
            return;
        };

        let already_open = matches!(self.popup, PopupState::Completion { .. });

        let (line, cursor_col, cursor_row, content, cursor_byte) = {
            let buffer = &self.focused_editor().buffer;
            (
                buffer.lines[buffer.cursor_row].clone(),
                buffer.cursor_col,
                buffer.cursor_row,
                buffer.get_content(),
                buffer.cursor_byte_offset(),
            )
        };

        let (stmt, cursor_in_stmt) = match TsParser::new().find_statement_at(&content, cursor_byte)
        {
            Some(range) => {
                let end = range.end.min(content.len());
                let start = range.start.min(end);
                (content[start..end].to_string(), cursor_byte.saturating_sub(start))
            },
            None => (content.clone(), cursor_byte),
        };

        let analysis = complete::analyze(&line, cursor_col, &stmt, cursor_in_stmt);

        let prefix_len = analysis.prefix.chars().count();
        let dotted = matches!(analysis.context, AnalysisContext::QualifiedColumn(_));
        if !manual && !already_open && !dotted && prefix_len < complete::AUTO_MIN_PREFIX {
            return;
        }

        // Lazily request columns we need but do not have yet.
        let mut fired = false;
        match &analysis.context {
            AnalysisContext::QualifiedColumn(q) => {
                let key =
                    analysis.aliases.get(&q.to_lowercase()).cloned().unwrap_or_else(|| q.clone());
                if let Some((schema, table)) = self.completion.needs_columns(&conn, &key) {
                    self.request_columns(&conn, &schema, &table);
                    fired = true;
                }
            },
            AnalysisContext::Column => {
                for table in &analysis.scope_tables {
                    if let Some((schema, table)) = self.completion.needs_columns(&conn, table) {
                        self.request_columns(&conn, &schema, &table);
                        fired = true;
                    }
                }
            },
            AnalysisContext::Relation => {},
        }

        let items = self.completion.candidates(
            &conn,
            &analysis.context,
            &analysis.prefix,
            &analysis.aliases,
            &analysis.scope_tables,
        );

        if items.is_empty() {
            self.close_popup();
            if fired {
                self.completion_pending = true;
            } else if manual {
                self.status_message = Some("No completions".into());
            }
            return;
        }

        self.completion_pending = fired;
        self.popup = PopupState::Completion {
            items,
            selected: 0,
            anchor_row: cursor_row,
            anchor_col: analysis.anchor_col,
        };
    }

    fn request_columns(&self, conn: &str, schema: &str, table: &str) {
        if let Some(tx) = self.db_tx.clone() {
            let _ = tx.send(DbCommand::LoadColumns {
                connection_name: conn.to_string(),
                schema: schema.to_string(),
                table: table.to_string(),
            });
        }
    }

    /// Recompute the completion popup after lazily loaded columns arrive.
    pub(crate) fn refresh_completion(&mut self) {
        if self.completion_pending || matches!(self.popup, PopupState::Completion { .. }) {
            self.completion_pending = false;
            self.trigger_completion(false);
        }
    }

    /// Handle a key while the completion popup is open. Returns true if consumed.
    pub(crate) fn handle_completion_key(&mut self, key: &KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => {
                self.close_popup();
                self.completion_pending = false;
                true
            },
            KeyCode::Tab | KeyCode::Enter => {
                self.accept_completion();
                true
            },
            KeyCode::Down => {
                self.move_completion(1);
                true
            },
            KeyCode::Up => {
                self.move_completion(-1);
                true
            },
            KeyCode::Char('n') if ctrl => {
                self.move_completion(1);
                true
            },
            KeyCode::Char('p') if ctrl => {
                self.move_completion(-1);
                true
            },
            _ => false,
        }
    }

    fn move_completion(&mut self, delta: i32) {
        if let PopupState::Completion { items, selected, .. } = &mut self.popup {
            let len = items.len() as i32;
            if len == 0 {
                return;
            }
            *selected = (((*selected as i32 + delta) % len + len) % len) as usize;
        }
    }

    fn accept_completion(&mut self) {
        if let PopupState::Completion { items, selected, anchor_row, anchor_col } = &self.popup
            && let Some(candidate) = items.get(*selected)
        {
            let text = candidate.text.clone();
            let (anchor_row, anchor_col) = (*anchor_row, *anchor_col);
            let buffer = &mut self.focused_editor_mut().buffer;
            if buffer.cursor_row == anchor_row {
                buffer.replace_current_token(anchor_col, &text);
            }
        }
        self.close_popup();
        self.completion_pending = false;
    }
}
