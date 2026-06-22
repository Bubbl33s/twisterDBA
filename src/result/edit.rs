use super::ResultGrid;
use super::types::{CellEditState, ColumnMeta};

impl ResultGrid {
    pub fn selected_cell_value(&self) -> Option<&str> {
        self.rows
            .get(self.selected_row)
            .and_then(|row| row.get(self.selected_col))
            .map(|s| s.as_str())
    }

    pub fn selected_row_tsv(&self) -> String {
        match self.rows.get(self.selected_row) {
            Some(row) => row.join("\t"),
            None => String::new(),
        }
    }

    pub fn visual_range(&self) -> Option<((usize, usize), (usize, usize))> {
        let start = self.visual_start?;
        let end = (self.selected_row, self.selected_col);
        let r1 = start.0.min(end.0);
        let r2 = start.0.max(end.0);
        let c1 = start.1.min(end.1);
        let c2 = start.1.max(end.1);
        Some(((r1, c1), (r2, c2)))
    }

    pub fn visual_range_tsv(&self) -> Option<String> {
        let ((r1, c1), (r2, c2)) = self.visual_range()?;
        let mut lines = Vec::new();
        for row in r1..=r2 {
            if let Some(cells) = self.rows.get(row) {
                let slice: Vec<&str> = cells[c1..=c2.min(cells.len().saturating_sub(1))]
                    .iter()
                    .map(|s| s.as_str())
                    .collect();
                lines.push(slice.join("\t"));
            }
        }
        if lines.is_empty() { None } else { Some(lines.join("\n")) }
    }

    #[allow(dead_code)]
    pub fn visible_rows(&self) -> impl Iterator<Item = (usize, &Vec<String>)> {
        let start = self.scroll.row_offset;
        let end = (start + self.scroll.viewport_height.get().max(1)).min(self.rows.len());
        self.rows.iter().skip(start).take(end - start).enumerate()
    }

    pub fn visible_col_range(&self) -> (usize, usize) {
        if self.columns.is_empty() {
            return (0, 0);
        }
        let mut used: u16 = 0;
        let mut end = self.scroll.col_offset;
        let max_width = self.scroll.viewport_width.get().max(1) as u16;

        for (i, w) in self.column_widths.iter().enumerate().skip(self.scroll.col_offset) {
            if used + w > max_width && end > self.scroll.col_offset {
                break;
            }
            used += w;
            end = i + 1;
        }
        (self.scroll.col_offset, end)
    }

    pub fn enter_edit(&mut self, row: usize, col: usize, current_value: &str) {
        self.cell_edit = CellEditState::Editing {
            row,
            col,
            value: current_value.to_string(),
            cursor: current_value.len(),
        };
    }

    pub fn edit_insert_char(&mut self, c: char) {
        if let CellEditState::Editing { ref mut value, ref mut cursor, .. } = self.cell_edit {
            value.insert(*cursor, c);
            *cursor += 1;
        }
    }

    pub fn edit_delete_backward(&mut self) {
        if let CellEditState::Editing { ref mut value, ref mut cursor, .. } = self.cell_edit
            && *cursor > 0
        {
            *cursor -= 1;
            value.remove(*cursor);
        }
    }

    pub fn edit_move_cursor(&mut self, right: bool) {
        if let CellEditState::Editing { ref mut cursor, ref value, .. } = self.cell_edit {
            if right {
                if *cursor < value.len() {
                    *cursor += 1;
                }
            } else if *cursor > 0 {
                *cursor -= 1;
            }
        }
    }

    pub fn commit_edit(&self) -> Option<(&str, &str)> {
        match &self.cell_edit {
            CellEditState::Editing { row, col, value, .. } => {
                let old_value = self.rows.get(*row)?.get(*col)?;
                Some((old_value.as_str(), value.as_str()))
            },
            CellEditState::None => None,
        }
    }

    pub fn cancel_edit(&mut self) {
        self.cell_edit = CellEditState::None;
    }

    pub fn is_editing(&self) -> bool {
        !matches!(self.cell_edit, CellEditState::None)
    }

    pub fn pk_where_clause(
        &self,
        row_idx: usize,
        columns: &[ColumnMeta],
    ) -> Option<Vec<(String, String)>> {
        let row = self.rows.get(row_idx)?;
        let mut clauses = Vec::new();
        for (i, col) in columns.iter().enumerate() {
            if col.is_primary_key {
                let col_name = col.name.clone();
                let value = row.get(i).cloned().unwrap_or_default();
                clauses.push((col_name, value));
            }
        }
        if clauses.is_empty() { None } else { Some(clauses) }
    }
}
