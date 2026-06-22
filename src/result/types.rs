use std::cell::Cell;

#[derive(Debug, Clone, PartialEq)]
pub enum CellEditState {
    None,
    Editing { row: usize, col: usize, value: String, cursor: usize },
}

#[derive(Debug, Clone)]
pub struct ColumnMeta {
    pub name: String,
    #[allow(dead_code)]
    pub data_type: String,
    pub is_primary_key: bool,
}

#[derive(Debug)]
pub struct ScrollState {
    pub row_offset: usize,
    pub col_offset: usize,
    pub viewport_height: Cell<usize>,
    pub viewport_width: Cell<usize>,
}
