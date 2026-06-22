use super::AppState;
use crate::result::ResultGrid;

impl AppState {
    pub fn active_result_grid(&self) -> &ResultGrid {
        self.output_results.active_result_grid()
    }

    pub fn active_result_grid_mut(&mut self) -> &mut ResultGrid {
        self.output_results.active_result_grid_mut()
    }

    pub fn create_result_tab(&mut self) -> usize {
        let split_idx = self.active_split;
        let tab_idx = self.focused_split().active_tab;
        self.output_results.find_or_create_result_tab(split_idx, tab_idx)
    }

    pub fn close_result_tab(&mut self, index: usize) -> bool {
        self.output_results.close_result_tab(index)
    }
}
