use super::ResultGrid;

impl ResultGrid {
    pub fn move_selection(&mut self, down: i32, right: i32) {
        if self.rows.is_empty() {
            return;
        }

        if down != 0 {
            let new_row = if down > 0 {
                (self.selected_row + down as usize).min(self.rows.len().saturating_sub(1))
            } else {
                self.selected_row.saturating_sub((-down) as usize)
            };
            self.selected_row = new_row;
        }

        if right != 0 && !self.columns.is_empty() {
            let new_col = if right > 0 {
                (self.selected_col + right as usize).min(self.columns.len().saturating_sub(1))
            } else {
                self.selected_col.saturating_sub((-right) as usize)
            };
            self.selected_col = new_col;
        }

        self.scroll_to_selection();
    }

    pub fn needs_next_page(&self) -> bool {
        if !self.has_more || self.rows.is_empty() {
            return false;
        }
        let last_visible =
            self.scroll.row_offset + self.scroll.viewport_height.get().saturating_sub(1);
        self.selected_row >= last_visible.min(self.rows.len().saturating_sub(1))
    }

    pub fn page_down(&mut self) {
        let rows = self.scroll.viewport_height.get().max(1);
        self.selected_row = (self.selected_row + rows).min(self.rows.len().saturating_sub(1));
        self.scroll.row_offset =
            (self.scroll.row_offset + rows).min(self.rows.len().saturating_sub(1));
        self.scroll_to_selection();
    }

    pub fn page_up(&mut self) {
        let rows = self.scroll.viewport_height.get().max(1);
        self.selected_row = self.selected_row.saturating_sub(rows);
        self.scroll.row_offset = self.scroll.row_offset.saturating_sub(rows);
        self.scroll_to_selection();
    }

    pub fn first_row(&mut self) {
        self.selected_row = 0;
        self.scroll.row_offset = 0;
    }

    pub fn last_row(&mut self) {
        if !self.rows.is_empty() {
            let last = self.rows.len() - 1;
            self.selected_row = last;
            self.scroll.row_offset =
                last.saturating_sub(self.scroll.viewport_height.get().max(1) - 1);
        }
    }

    pub fn first_col(&mut self) {
        self.selected_col = 0;
        self.scroll.col_offset = 0;
    }

    pub fn last_col(&mut self) {
        if !self.columns.is_empty() {
            self.selected_col = self.columns.len() - 1;
        }
    }

    pub(super) fn scroll_to_selection(&mut self) {
        let vh = self.scroll.viewport_height.get().max(1);

        if self.selected_row < self.scroll.row_offset {
            self.scroll.row_offset = self.selected_row;
        }
        if self.selected_row >= self.scroll.row_offset + vh {
            self.scroll.row_offset = self.selected_row.saturating_sub(vh - 1);
        }

        if self.selected_col < self.scroll.col_offset {
            self.scroll.col_offset = self.selected_col;
        }
        self.ensure_col_visible();
    }

    fn ensure_col_visible(&mut self) {
        loop {
            if self.selected_col < self.scroll.col_offset {
                if self.scroll.col_offset > 0 {
                    self.scroll.col_offset -= 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }
}
