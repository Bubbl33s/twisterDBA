use std::collections::VecDeque;

use crate::editor::tree::TsParser;
use crate::state::{AppState, Mode};

impl AppState {
    /// Execute the current visual selection verbatim, then return to Normal mode.
    pub(crate) fn execute_selection(&mut self) {
        let sql = match self.focused_editor().buffer.selected_text() {
            Some(s) if !s.trim().is_empty() => s,
            _ => {
                self.focused_editor_mut().buffer.clear_selection();
                self.mode = Mode::Normal;
                return;
            },
        };
        let (tx, conn) = match (self.db_tx.clone(), self.active_connection.clone()) {
            (Some(tx), Some(conn)) => (tx, conn),
            _ => {
                self.status_message = Some("Not connected".into());
                self.focused_editor_mut().buffer.clear_selection();
                self.mode = Mode::Normal;
                return;
            },
        };
        if !self.focused_editor_mut().execute_sql(&tx, &conn, &sql) {
            self.status_message = Some("Query already running".into());
        }
        self.focused_editor_mut().buffer.clear_selection();
        self.mode = Mode::Normal;
    }

    /// Split the active buffer (or the current selection) into top-level
    /// statements and run them in order, each into its own result tab.
    pub(crate) fn execute_script(&mut self) {
        if self.focused_editor().executing {
            self.status_message = Some("Query already running".into());
            return;
        }
        let source = match self.focused_editor().buffer.selected_text() {
            Some(s) if !s.trim().is_empty() => s,
            _ => self.focused_editor().buffer.get_content(),
        };
        let mut parser = TsParser::new();
        let mut statements: VecDeque<String> = parser
            .split_statements(&source)
            .iter()
            .map(|r| source[r.start..r.end].trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if statements.is_empty() {
            self.status_message = Some("No statements to execute".into());
            return;
        }
        let (tx, conn) = match (self.db_tx.clone(), self.active_connection.clone()) {
            (Some(tx), Some(conn)) => (tx, conn),
            _ => {
                self.status_message = Some("Not connected".into());
                return;
            },
        };
        self.focused_editor_mut().buffer.clear_selection();
        self.mode = Mode::Normal;
        let first = statements.pop_front().unwrap_or_default();
        self.script_queue = statements;
        // The first statement reuses the editor's result tab; subsequent ones
        // each get a fresh tab (see `advance_script_queue`).
        self.script_force_new_tab = false;
        self.focused_editor_mut().execute_sql(&tx, &conn, &first);
    }

    /// Submit the next queued script statement, if any, into a fresh result tab.
    /// Called when a script statement finishes (completed, errored, or, in the
    /// cancel path, after the queue is cleared).
    pub(crate) fn advance_script_queue(&mut self) {
        let next = match self.script_queue.pop_front() {
            Some(s) => s,
            None => return,
        };
        let (tx, conn) = match (self.db_tx.clone(), self.active_connection.clone()) {
            (Some(tx), Some(conn)) => (tx, conn),
            _ => {
                self.script_queue.clear();
                return;
            },
        };
        self.script_force_new_tab = true;
        self.focused_editor_mut().execute_sql(&tx, &conn, &next);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::db::client::DbCommand;
    use crate::state::{AppState, Mode};
    use tokio::sync::mpsc;

    fn connected_state(content: &str) -> (AppState, mpsc::UnboundedReceiver<DbCommand>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let mut state = AppState::new();
        state.db_tx = Some(tx);
        state.active_connection = Some("conn".to_string());
        state.focused_editor_mut().buffer.set_content(content);
        (state, rx)
    }

    fn drain_sql(rx: &mut mpsc::UnboundedReceiver<DbCommand>) -> Vec<String> {
        let mut out = Vec::new();
        while let Ok(cmd) = rx.try_recv() {
            if let DbCommand::ExecuteQuery { sql, .. } = cmd {
                out.push(sql);
            }
        }
        out
    }

    #[test]
    fn execute_selection_submits_verbatim() {
        let (mut state, mut rx) = connected_state("SELECT id, name FROM users WHERE id = 1;");
        state.focused_editor_mut().buffer.move_cursor_to_byte(0);
        state.focused_editor_mut().buffer.set_selection_anchor();
        // select "SELECT id" (9 bytes)
        state.focused_editor_mut().buffer.move_cursor_to_byte(9);
        // keep anchor by re-setting cursor only
        state.mode = Mode::Visual;
        state.execute_selection();
        let sqls = drain_sql(&mut rx);
        assert_eq!(sqls, vec!["SELECT id"]);
        assert_eq!(state.mode, Mode::Normal);
    }

    #[test]
    fn execute_selection_empty_is_noop() {
        let (mut state, mut rx) = connected_state("SELECT 1");
        state.mode = Mode::Visual;
        // no anchor set -> no selection
        state.execute_selection();
        assert!(drain_sql(&mut rx).is_empty());
        assert_eq!(state.mode, Mode::Normal);
    }

    #[test]
    fn execute_script_runs_first_and_queues_rest() {
        let (mut state, mut rx) = connected_state("SELECT 1; SELECT 2; SELECT 3;");
        state.execute_script();
        let sqls = drain_sql(&mut rx);
        assert_eq!(sqls, vec!["SELECT 1;"]);
        assert_eq!(state.script_queue.len(), 2);
        assert_eq!(state.script_queue[0], "SELECT 2;");
        assert_eq!(state.script_queue[1], "SELECT 3;");
    }

    #[test]
    fn execute_script_single_statement_no_queue() {
        let (mut state, mut rx) = connected_state("SELECT 1");
        state.execute_script();
        assert_eq!(drain_sql(&mut rx), vec!["SELECT 1"]);
        assert!(state.script_queue.is_empty());
    }

    #[test]
    fn execute_script_semicolon_in_string() {
        let (mut state, mut rx) = connected_state("SELECT ';' AS a; SELECT 2;");
        state.execute_script();
        let first = drain_sql(&mut rx);
        assert_eq!(first, vec!["SELECT ';' AS a;"]);
        assert_eq!(state.script_queue.len(), 1);
        assert_eq!(state.script_queue[0], "SELECT 2;");
    }

    #[test]
    fn advance_script_queue_submits_next_with_new_tab() {
        let (mut state, mut rx) = connected_state("SELECT 1; SELECT 2;");
        state.execute_script();
        let _ = drain_sql(&mut rx);
        // simulate completion of the first statement
        state.focused_editor_mut().mark_completed();
        state.advance_script_queue();
        assert!(state.script_force_new_tab);
        assert_eq!(drain_sql(&mut rx), vec!["SELECT 2;"]);
        assert!(state.script_queue.is_empty());
    }
}
