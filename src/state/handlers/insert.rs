use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::key_matches_config;

impl super::super::AppState {
    pub(crate) fn handle_insert_key(&mut self, key: KeyEvent) {
        // While the completion popup is open, let it claim navigation/accept keys.
        if matches!(self.popup, crate::state::PopupState::Completion { .. })
            && self.handle_completion_key(&key)
        {
            return;
        }
        if key.code == KeyCode::Esc {
            self.mode = super::super::Mode::Normal;
            return;
        }
        if self.focused_window == crate::state::Window::QueryEditor {
            // Ctrl+Space: explicit completion trigger.
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char(' ') {
                self.trigger_completion(true);
                return;
            }

            let execute_binding = self.config.keybindings.get("execute_query");
            let cancel_binding = self.config.keybindings.get("cancel_query");

            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('e') {
                if let Some(tx) = self.db_tx.clone()
                    && let Some(ref conn_name) = self.active_connection.clone()
                    && !self.focused_editor_mut().execute(&tx, conn_name)
                {
                    self.status_message = Some("No statement under cursor".into());
                }
                return;
            }
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                self.focused_editor_mut().cancel_query();
                return;
            }
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('r') {
                self.execute_script();
                return;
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
            self.focused_editor_mut().handle_insert_key(&key);

            // Refresh completion after edits (so the popup tracks the typed
            // prefix) or after any key while the popup is open (so it closes when
            // nothing matches).
            if matches!(key.code, KeyCode::Char(_) | KeyCode::Backspace | KeyCode::Delete)
                || matches!(self.popup, crate::state::PopupState::Completion { .. })
            {
                self.trigger_completion(false);
            }
        }
    }
}
