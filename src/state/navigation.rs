use super::AppState;
use crate::editor::Direction;
use crate::state::Window;

impl AppState {
    pub fn navigate_window(&mut self, direction: Direction) {
        if self.focused_window == Window::QueryEditor && self.editor_splits.len() > 1 {
            self.navigate_within_query_editor(direction);
            return;
        }
        if let Some(window) = self.window_target(self.focused_window, direction) {
            if window == Window::QueryEditor && self.editor_splits.len() > 1 {
                self.active_split = match (self.focused_window, direction) {
                    (Window::SchemaExplorer, Direction::Left) => self.editor_splits.len() - 1,
                    (Window::SchemaExplorer, Direction::Right) => 0,
                    (Window::OutputResults, Direction::Up) => {
                        self.active_split.min(self.editor_splits.len() - 1)
                    },
                    _ => self.active_split.min(self.editor_splits.len() - 1),
                };
                self.sync_output_to_editor_focus();
            }
            self.focused_window = window;
        }
    }

    fn navigate_within_query_editor(&mut self, direction: Direction) {
        let n = self.editor_splits.len();
        let cur = self.active_split.min(n - 1);
        match direction {
            Direction::Left => {
                if cur > 0 {
                    self.active_split = cur - 1;
                } else {
                    self.focused_window = Window::SchemaExplorer;
                }
                self.sync_output_to_editor_focus();
            },
            Direction::Right => {
                if cur + 1 < n {
                    self.active_split = cur + 1;
                } else {
                    self.focused_window = Window::OutputResults;
                }
                self.sync_output_to_editor_focus();
            },
            Direction::Up => {
                self.focused_window = Window::SchemaExplorer;
            },
            Direction::Down => {
                self.focused_window = Window::OutputResults;
            },
        }
    }

    fn window_target(&self, from: Window, direction: Direction) -> Option<Window> {
        match (from, direction) {
            (Window::SchemaExplorer, Direction::Left) => Some(Window::QueryEditor),
            (Window::SchemaExplorer, Direction::Right) => Some(Window::QueryEditor),
            (Window::SchemaExplorer, Direction::Up) => Some(Window::OutputResults),
            (Window::SchemaExplorer, Direction::Down) => Some(Window::OutputResults),
            (Window::QueryEditor, Direction::Left) => Some(Window::SchemaExplorer),
            (Window::QueryEditor, Direction::Right) => Some(Window::OutputResults),
            (Window::QueryEditor, Direction::Up) => Some(Window::SchemaExplorer),
            (Window::QueryEditor, Direction::Down) => Some(Window::OutputResults),
            (Window::OutputResults, Direction::Left) => Some(Window::SchemaExplorer),
            (Window::OutputResults, Direction::Right) => Some(Window::SchemaExplorer),
            (Window::OutputResults, Direction::Up) => Some(Window::QueryEditor),
            (Window::OutputResults, Direction::Down) => Some(Window::SchemaExplorer),
        }
    }

    pub fn cycle_windows(&mut self) {
        self.focused_window = match self.focused_window {
            Window::SchemaExplorer => Window::QueryEditor,
            Window::QueryEditor => Window::OutputResults,
            Window::OutputResults => Window::SchemaExplorer,
        };
    }
}
