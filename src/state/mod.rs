pub mod connection;
mod connection_types;
pub mod dsn;
pub mod events;
pub mod find;
pub mod handlers;
pub mod mode;
pub mod output;
pub mod popup;
pub mod results;
pub mod session;
pub mod splits;

mod navigation;

use std::collections::VecDeque;

use tokio::sync::mpsc;

use crate::config::Config;
use crate::db::client::DbCommand;
use crate::editor::SqlEditor;
use crate::editor::complete::CompletionEngine;
use crate::explorer::{DbSource, SchemaExplorer};
use crate::lua::LuaRuntime;
use crate::theme::Theme;

pub use connection::{ConnectField, ConnectForm, ConnectionEntry, ConnectionStatus, DialogStep};
pub use handlers::command::mask_raw_dsn;
pub use mode::{Mode, SplitDirection, Window};
pub use output::{CellPopupState, OutputPaneState, OutputResultsState};
pub use popup::PopupState;
pub use session::{load_session_from_disk, save_session_to_disk};

pub struct EditorSplit {
    pub tabs: Vec<SqlEditor>,
    pub active_tab: usize,
}

impl EditorSplit {
    pub fn new() -> Self {
        Self { tabs: vec![SqlEditor::new()], active_tab: 0 }
    }

    pub fn active_editor(&self) -> &SqlEditor {
        &self.tabs[self.active_tab]
    }

    pub fn active_editor_mut(&mut self) -> &mut SqlEditor {
        &mut self.tabs[self.active_tab]
    }
}

pub struct AppState {
    pub mode: Mode,
    pub focused_window: Window,
    pub should_quit: bool,
    pub connections: Vec<ConnectionEntry>,
    pub active_connection: Option<String>,
    pub spinner_frame: usize,
    pub db_tx: Option<mpsc::UnboundedSender<DbCommand>>,
    pub explorer: SchemaExplorer,
    pub editor_splits: Vec<EditorSplit>,
    pub active_split: usize,
    pub split_direction: SplitDirection,
    pub output_results: OutputResultsState,
    pub last_query_error: Option<String>,
    pub cell_popup: Option<CellPopupState>,
    pub popup: PopupState,
    pub command_history: VecDeque<String>,
    pub history_index: Option<usize>,
    pub config: Config,
    pub status_message: Option<String>,
    pub theme: Theme,
    pub lua_runtime: Option<LuaRuntime>,
    pub completion: CompletionEngine,
    pub(crate) completion_pending: bool,
    pub(crate) pending_prefix: Option<char>,
    pub(crate) pending_space: bool,
    pub(crate) cell_edit_new_value: Option<String>,
    pub(crate) cell_edit_row: usize,
    pub(crate) cell_edit_col: usize,
    pub(crate) pending_keychain_password: Option<String>,
    pub(crate) pending_profile_name: Option<String>,
    /// Remaining statements queued by a multi-statement script execution; each
    /// is submitted once the previous one completes so results land in order.
    pub(crate) script_queue: VecDeque<String>,
    /// When set, the next `QueryStarted` opens a fresh result tab instead of
    /// reusing the editor's tab — used to give each script statement its own tab.
    pub(crate) script_force_new_tab: bool,
    /// Incremental find/replace state; populated while in `Mode::Find`.
    pub(crate) find: find::FindState,
}

const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const SPINNER_LEN: usize = 10;

impl AppState {
    pub fn new() -> Self {
        Self {
            mode: Mode::Normal,
            focused_window: Window::SchemaExplorer,
            should_quit: false,
            connections: Vec::new(),
            active_connection: None,
            spinner_frame: 0,
            db_tx: None,
            explorer: SchemaExplorer::new(),
            editor_splits: vec![EditorSplit::new()],
            active_split: 0,
            split_direction: SplitDirection::Vertical,
            output_results: OutputResultsState::new(),
            last_query_error: None,
            cell_popup: None,
            popup: PopupState::None,
            command_history: VecDeque::with_capacity(100),
            history_index: None,
            config: Config::load(),
            status_message: None,
            theme: Theme::darcula(),
            lua_runtime: None,
            completion: CompletionEngine::new(),
            completion_pending: false,
            pending_prefix: None,
            pending_space: false,
            cell_edit_new_value: None,
            cell_edit_row: 0,
            cell_edit_col: 0,
            pending_keychain_password: None,
            pending_profile_name: None,
            script_queue: VecDeque::new(),
            script_force_new_tab: false,
            find: find::FindState::new(),
        }
    }

    pub fn tick(&mut self) {
        self.spinner_frame = (self.spinner_frame + 1) % SPINNER_LEN;
    }

    pub fn close_popup(&mut self) {
        self.popup = PopupState::None;
    }

    pub fn focused_split(&self) -> &EditorSplit {
        &self.editor_splits[self.active_split]
    }

    pub fn focused_split_mut(&mut self) -> &mut EditorSplit {
        &mut self.editor_splits[self.active_split]
    }

    pub fn focused_editor(&self) -> &SqlEditor {
        self.focused_split().active_editor()
    }

    pub fn focused_editor_mut(&mut self) -> &mut SqlEditor {
        self.focused_split_mut().active_editor_mut()
    }

    pub fn spinner_char(&self) -> &'static str {
        SPINNER_FRAMES[self.spinner_frame]
    }

    pub fn connection_by_name(&self, name: &str) -> Option<&ConnectionEntry> {
        self.connections.iter().find(|c| c.name == name)
    }

    pub fn connection_by_name_mut(&mut self, name: &str) -> Option<&mut ConnectionEntry> {
        self.connections.iter_mut().find(|c| c.name == name)
    }

    pub fn active_source(&self) -> Option<&DbSource> {
        let name = self.active_connection.as_ref()?;
        self.explorer.sources.iter().find(|s| s.name == *name)
    }

    #[allow(dead_code)]
    pub fn set_active_source(&mut self, name: &str) {
        if self.explorer.sources.iter().any(|s| s.name == name) {
            self.active_connection = Some(name.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Direction;

    #[test]
    fn split_creates_independent_result_tabs() {
        let mut state = AppState::new();
        assert_eq!(state.editor_splits.len(), 1);
        assert_eq!(state.active_split, 0);
        assert_eq!(state.output_results.result_tabs.len(), 1);
        assert!(state.output_results.result_tabs[0].source_split.is_none());

        state.push_editor(SplitDirection::Vertical);
        assert_eq!(state.editor_splits.len(), 2);
        assert_eq!(state.active_split, 1);

        state.focus_editor(0);
        state.create_result_tab();
        assert_eq!(state.output_results.result_tabs.len(), 1);
        assert_eq!(state.output_results.result_tabs[0].source_split, Some(0));
        assert_eq!(state.output_results.active_tab, 1);

        state.focus_editor(1);
        state.create_result_tab();
        assert_eq!(state.output_results.result_tabs.len(), 2);
        assert_eq!(state.output_results.result_tabs[0].source_split, Some(0));
        assert_eq!(state.output_results.result_tabs[1].source_split, Some(1));
        assert_eq!(state.output_results.active_tab, 2);
        assert_eq!(state.output_results.result_tabs[1].title, "Result 2");
    }

    #[test]
    fn navigation_cycles_editor_splits() {
        let mut state = AppState::new();
        state.push_editor(SplitDirection::Vertical);
        state.focused_window = Window::QueryEditor;
        state.active_split = 1;

        state.navigate_window(Direction::Left);
        assert_eq!(state.active_split, 0);
        assert_eq!(state.focused_window, Window::QueryEditor);

        state.navigate_window(Direction::Right);
        assert_eq!(state.active_split, 1);
        assert_eq!(state.focused_window, Window::QueryEditor);

        state.navigate_window(Direction::Right);
        assert_eq!(state.focused_window, Window::OutputResults);
    }

    #[test]
    fn navigation_window_wrap_around() {
        let mut state = AppState::new();
        state.focused_window = Window::SchemaExplorer;

        state.navigate_window(Direction::Left);
        assert_eq!(state.focused_window, Window::QueryEditor);
        assert_eq!(state.active_split, 0);

        state.navigate_window(Direction::Left);
        assert_eq!(state.focused_window, Window::SchemaExplorer);

        state.navigate_window(Direction::Right);
        assert_eq!(state.focused_window, Window::QueryEditor);
        assert_eq!(state.active_split, 0);

        state.navigate_window(Direction::Right);
        assert_eq!(state.focused_window, Window::OutputResults);

        state.navigate_window(Direction::Up);
        assert_eq!(state.focused_window, Window::QueryEditor);

        state.navigate_window(Direction::Up);
        assert_eq!(state.focused_window, Window::SchemaExplorer);

        state.navigate_window(Direction::Down);
        assert_eq!(state.focused_window, Window::OutputResults);

        state.navigate_window(Direction::Down);
        assert_eq!(state.focused_window, Window::SchemaExplorer);
    }

    #[test]
    fn navigation_window_with_multiple_editors() {
        let mut state = AppState::new();
        state.push_editor(SplitDirection::Vertical);
        state.push_editor(SplitDirection::Vertical);

        state.focused_window = Window::SchemaExplorer;

        state.navigate_window(Direction::Left);
        assert_eq!(state.focused_window, Window::QueryEditor);
        assert_eq!(state.active_split, 2);

        state.navigate_window(Direction::Left);
        assert_eq!(state.active_split, 1);

        state.navigate_window(Direction::Left);
        assert_eq!(state.active_split, 0);

        state.navigate_window(Direction::Left);
        assert_eq!(state.focused_window, Window::SchemaExplorer);

        state.navigate_window(Direction::Right);
        assert_eq!(state.focused_window, Window::QueryEditor);
        assert_eq!(state.active_split, 0);

        state.navigate_window(Direction::Right);
        assert_eq!(state.active_split, 1);

        state.navigate_window(Direction::Right);
        assert_eq!(state.active_split, 2);

        state.navigate_window(Direction::Right);
        assert_eq!(state.focused_window, Window::OutputResults);

        state.navigate_window(Direction::Up);
        assert_eq!(state.focused_window, Window::QueryEditor);
        assert_eq!(state.active_split, 2);

        state.navigate_window(Direction::Up);
        assert_eq!(state.focused_window, Window::SchemaExplorer);

        state.navigate_window(Direction::Down);
        assert_eq!(state.focused_window, Window::OutputResults);

        state.navigate_window(Direction::Down);
        assert_eq!(state.focused_window, Window::SchemaExplorer);
    }
}
