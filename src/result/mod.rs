mod edit;
mod navigation;
mod types;

use std::cell::Cell;
use std::collections::VecDeque;
use unicode_width::UnicodeWidthStr;

use types::ScrollState;

pub use types::{CellEditState, ColumnMeta};

const MAX_COLUMN_WIDTH: u16 = 40;
const DEFAULT_MAX_ROWS: usize = 50000;
const WIDTH_RECALC_EVERY: usize = 200;

pub struct ResultGrid {
    pub columns: Vec<ColumnMeta>,
    pub rows: VecDeque<Vec<String>>,
    pub total_rows_received: usize,
    pub scroll: ScrollState,
    pub column_widths: Vec<u16>,
    pub is_streaming: bool,
    pub selected_row: usize,
    pub selected_col: usize,
    pub max_rows: usize,
    pub last_key: Option<char>,
    pub visual_mode: bool,
    pub visual_start: Option<(usize, usize)>,
    pub null_display: String,
    #[allow(dead_code)]
    pub current_page: usize,
    pub has_more: bool,
    pub source_schema: Option<String>,
    pub source_table: Option<String>,
    pub rows_before_fetch: usize,
    pub cell_edit: CellEditState,
    rows_since_recalc: usize,
}

impl ResultGrid {
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            rows: VecDeque::new(),
            total_rows_received: 0,
            scroll: ScrollState {
                row_offset: 0,
                col_offset: 0,
                viewport_height: Cell::new(0),
                viewport_width: Cell::new(0),
            },
            column_widths: Vec::new(),
            is_streaming: false,
            selected_row: 0,
            selected_col: 0,
            max_rows: DEFAULT_MAX_ROWS,
            last_key: None,
            visual_mode: false,
            visual_start: None,
            null_display: "∅".into(),
            current_page: 0,
            has_more: false,
            source_schema: None,
            source_table: None,
            rows_before_fetch: 0,
            cell_edit: CellEditState::None,
            rows_since_recalc: 0,
        }
    }

    pub fn set_columns(&mut self, columns: Vec<ColumnMeta>) {
        self.column_widths =
            columns.iter().map(|c| (c.name.len() as u16).min(MAX_COLUMN_WIDTH)).collect();
        self.columns = columns;
        self.rows_since_recalc = 0;
    }

    pub fn add_row(&mut self, cells: Vec<String>) {
        self.total_rows_received += 1;
        while self.rows.len() >= self.max_rows {
            self.rows.pop_front();
            if self.selected_row > 0 {
                self.selected_row -= 1;
            }
            if self.scroll.row_offset > 0 {
                self.scroll.row_offset -= 1;
            }
        }
        self.rows.push_back(cells);
        self.rows_since_recalc += 1;
        if self.rows_since_recalc.is_multiple_of(WIDTH_RECALC_EVERY) {
            self.recalculate_widths();
        }
    }

    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.columns.clear();
        self.rows.clear();
        self.total_rows_received = 0;
        self.column_widths.clear();
        self.scroll.row_offset = 0;
        self.scroll.col_offset = 0;
        self.selected_row = 0;
        self.selected_col = 0;
        self.visual_mode = false;
        self.visual_start = None;
        self.current_page = 0;
        self.has_more = false;
        self.source_schema = None;
        self.source_table = None;
        self.cell_edit = CellEditState::None;
        self.rows_since_recalc = 0;
    }

    pub fn recalculate_widths(&mut self) {
        if self.columns.is_empty() {
            return;
        }
        let sample_count = (200usize).min(self.rows.len());
        self.column_widths = self
            .columns
            .iter()
            .enumerate()
            .map(|(i, col)| {
                let header_w = col.name.len();
                let content_w = self
                    .rows
                    .iter()
                    .take(sample_count)
                    .map(|row| {
                        row.get(i)
                            .map(|cell| {
                                if cell.is_empty() {
                                    self.null_display.width()
                                } else {
                                    cell.width()
                                }
                            })
                            .unwrap_or(0)
                    })
                    .max()
                    .unwrap_or(0);
                (header_w.max(content_w) as u16).min(MAX_COLUMN_WIDTH)
            })
            .collect();
    }
}
