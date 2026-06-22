use super::AppState;
use super::EditorSplit;
use crate::editor::SqlEditor;

impl AppState {
    pub fn push_editor(&mut self, _direction: crate::state::SplitDirection) {
        self.editor_splits.push(EditorSplit::new());
        self.active_split = self.editor_splits.len() - 1;
        self.sync_output_to_editor_focus();
    }

    pub fn close_editor(&mut self, index: usize) -> bool {
        if self.editor_splits.len() <= 1 {
            return false;
        }
        let to_close: Vec<(usize, usize)> =
            self.editor_splits[index].tabs.iter().enumerate().map(|(ti, _)| (index, ti)).collect();
        for (si, ti) in &to_close {
            self.remove_linked_results(*si, *ti);
        }
        self.editor_splits.remove(index);
        if self.active_split >= self.editor_splits.len() {
            self.active_split = self.editor_splits.len() - 1;
        }
        self.sync_output_to_editor_focus();
        true
    }

    pub fn close_other_editors(&mut self, index: usize) {
        while self.editor_splits.len() > 1 {
            let close_idx = if index == 0 { 1 } else { 0 };
            self.close_editor(close_idx);
        }
    }

    pub fn focus_editor(&mut self, index: usize) {
        if index < self.editor_splits.len() {
            self.active_split = index;
            self.sync_output_to_editor_focus();
        }
    }

    pub fn push_tab(&mut self) {
        let split = self.focused_split_mut();
        split.tabs.push(SqlEditor::new());
        split.active_tab = split.tabs.len() - 1;
        self.sync_output_to_editor_focus();
    }

    pub fn close_tab(&mut self) -> bool {
        let tab_idx = self.focused_split().active_tab;
        if self.focused_split().tabs.len() <= 1 {
            return false;
        }
        let split_idx = self.active_split;
        self.remove_linked_results(split_idx, tab_idx);
        let split = self.focused_split_mut();
        split.tabs.remove(tab_idx);
        if split.active_tab >= split.tabs.len() {
            split.active_tab = split.tabs.len() - 1;
        }
        self.sync_output_to_editor_focus();
        true
    }

    pub fn next_tab(&mut self) {
        let split = self.focused_split_mut();
        if !split.tabs.is_empty() {
            split.active_tab = (split.active_tab + 1) % split.tabs.len();
        }
        self.sync_output_to_editor_focus();
    }

    pub fn prev_tab(&mut self) {
        let split = self.focused_split_mut();
        if !split.tabs.is_empty() {
            split.active_tab =
                if split.active_tab == 0 { split.tabs.len() - 1 } else { split.active_tab - 1 };
        }
        self.sync_output_to_editor_focus();
    }

    pub fn move_tab_left(&mut self) {
        let split = self.focused_split_mut();
        if split.active_tab > 0 {
            split.tabs.swap(split.active_tab, split.active_tab - 1);
            split.active_tab -= 1;
        }
    }

    pub fn move_tab_right(&mut self) {
        let split = self.focused_split_mut();
        if split.active_tab + 1 < split.tabs.len() {
            split.tabs.swap(split.active_tab, split.active_tab + 1);
            split.active_tab += 1;
        }
    }

    pub(crate) fn remove_linked_results(&mut self, split_idx: usize, tab_idx: usize) {
        let output = &mut self.output_results;
        let to_remove: Vec<usize> = output
            .result_tabs
            .iter()
            .enumerate()
            .filter(|(_, rt)| rt.source_split == Some(split_idx) && rt.source_tab == Some(tab_idx))
            .map(|(i, _)| i)
            .collect();
        for idx in to_remove.into_iter().rev() {
            output.close_result_tab(idx);
        }
    }

    pub(crate) fn sync_output_to_editor_focus(&mut self) {
        if self.focused_window != crate::state::Window::QueryEditor {
            return;
        }
        let split_idx = self.active_split;
        let tab_idx = self.focused_split().active_tab;
        if let Some(idx) = self
            .output_results
            .result_tabs
            .iter()
            .position(|t| t.source_split == Some(split_idx) && t.source_tab == Some(tab_idx))
        {
            self.output_results.active_tab = idx + 1;
        }
    }
}
