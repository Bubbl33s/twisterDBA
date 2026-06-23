use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph},
};
use unicode_segmentation::UnicodeSegmentation;

use crate::editor;
use crate::state::{AppState, Mode, Window};
use crate::theme::Theme;

/// A find match mapped to `(start_pos, end_pos, is_current)` where each
/// position is a `(row, col)` grapheme coordinate.
type MatchSpan = ((usize, usize), (usize, usize), bool);

/// Grapheme column range `[start, end)` covered on `row` by a normalized
/// selection, or `None` when the row is outside the selection.
fn selection_cols_for_row(
    sel: ((usize, usize), (usize, usize)),
    row: usize,
    line_graphemes: usize,
) -> Option<(usize, usize)> {
    let ((sr, sc), (er, ec)) = sel;
    if row < sr || row > er {
        return None;
    }
    let start = if row == sr { sc } else { 0 };
    let end = if row == er { ec } else { line_graphemes };
    if end > start { Some((start, end)) } else { None }
}

/// Overlay background/emphasis `Style`s onto `spans` for the given grapheme
/// column ranges, preserving the underlying syntax highlighting. Later ranges
/// patch over earlier ones (used so the current find match wins).
fn apply_overlay(
    spans: Vec<Span<'static>>,
    overlays: &[(usize, usize, Style)],
) -> Vec<Span<'static>> {
    if overlays.is_empty() {
        return spans;
    }
    let mut out: Vec<Span<'static>> = Vec::new();
    let mut col = 0usize;
    for span in spans {
        for g in span.content.graphemes(true) {
            let mut style = span.style;
            for (s, e, ov) in overlays {
                if col >= *s && col < *e {
                    style = style.patch(*ov);
                }
            }
            if let Some(last) = out.last_mut()
                && last.style == style
            {
                last.content.to_mut().push_str(g);
                col += 1;
                continue;
            }
            out.push(Span::styled(g.to_string(), style));
            col += 1;
        }
    }
    out
}

pub fn render_single_editor(
    f: &mut Frame,
    area: Rect,
    state: &AppState,
    editor_idx: usize,
    theme: &Theme,
) {
    let editor = &state.editor_splits[editor_idx].active_editor();
    let is_focused = editor_idx == state.active_split;

    let show_tab_bar = state.editor_splits[editor_idx].tabs.len() > 1;
    let chunks = if show_tab_bar {
        ratatui::layout::Layout::default()
            .direction(ratatui::layout::Direction::Vertical)
            .constraints([
                ratatui::layout::Constraint::Length(1),
                ratatui::layout::Constraint::Min(0),
            ])
            .split(area)
    } else {
        ratatui::layout::Layout::default()
            .direction(ratatui::layout::Direction::Vertical)
            .constraints([
                ratatui::layout::Constraint::Length(0),
                ratatui::layout::Constraint::Min(0),
            ])
            .split(area)
    };
    if show_tab_bar {
        render_editor_tab_bar(f, chunks[0], state, editor_idx, theme);
    }

    let editor_title = if editor.executing {
        format!(" SQL Editor {} [running...] ", editor_idx + 1)
    } else {
        format!(" SQL Editor {} ", editor_idx + 1)
    };

    render_sql_editor(f, chunks[1], state, editor_idx, is_focused, &editor_title, theme);
}

pub fn render_editor_tab_bar(
    f: &mut Frame,
    area: Rect,
    state: &AppState,
    editor_idx: usize,
    theme: &Theme,
) {
    let split = &state.editor_splits[editor_idx];
    let is_split_focused =
        state.focused_window == Window::QueryEditor && state.active_split == editor_idx;
    let mut spans: Vec<Span> = Vec::new();
    for (i, tab) in split.tabs.iter().enumerate() {
        let is_active = is_split_focused && i == split.active_tab;
        let label = editor_tab_label(tab, i);
        let style = if is_active {
            Style::default().fg(Color::Black).bg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray).bg(theme.editor_bg)
        };
        if i > 0 {
            spans.push(Span::styled(" ", Style::default().bg(theme.editor_bg)));
        }
        spans.push(Span::styled(format!(" {} ", label), style));
    }
    let used_width: usize = spans.iter().map(|s| s.content.len()).sum();
    spans.push(Span::styled(
        " ".repeat(area.width.saturating_sub(used_width as u16) as usize),
        Style::default().bg(theme.editor_bg),
    ));
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn editor_tab_label(tab: &crate::editor::SqlEditor, idx: usize) -> String {
    let first_line =
        tab.buffer.get_content().lines().next().map(str::trim).unwrap_or("").to_string();
    if first_line.is_empty() {
        format!("Query {}", idx + 1)
    } else {
        let max_chars = 24;
        let truncated: String = first_line.chars().take(max_chars).collect();
        if first_line.chars().count() > max_chars { format!("{}…", truncated) } else { truncated }
    }
}

pub fn render_sql_editor(
    f: &mut Frame,
    area: Rect,
    state: &AppState,
    editor_idx: usize,
    is_focused: bool,
    title: &str,
    theme: &Theme,
) {
    let block = Block::default().title(title).style(Style::default().bg(theme.editor_bg));
    let inner = block.inner(area);
    let viewport_height = inner.height as usize;

    let editor = &state.editor_splits[editor_idx].active_editor();
    let buffer = &editor.buffer;
    let total_lines = buffer.lines.len();

    let editor_focused = state.focused_window == Window::QueryEditor && is_focused;
    let show_cursor = matches!(state.mode, Mode::Insert | Mode::Normal | Mode::Visual | Mode::Find)
        && editor_focused;

    // Visual selection range (if this editor owns the active selection).
    let selection = if editor_focused && matches!(state.mode, Mode::Visual) {
        buffer.selection_range()
    } else {
        None
    };

    // Find matches mapped to `(start_pos, end_pos, is_current)` row/col pairs.
    let find_matches: Vec<MatchSpan> = if editor_focused && matches!(state.mode, Mode::Find) {
        state
            .find
            .matches
            .iter()
            .enumerate()
            .map(|(i, m)| {
                (
                    buffer.byte_to_position(m.start),
                    buffer.byte_to_position(m.end),
                    i == state.find.current,
                )
            })
            .collect()
    } else {
        Vec::new()
    };

    let sel_style = Style::default().bg(Color::Rgb(55, 75, 110));
    let match_style = Style::default().bg(Color::Rgb(80, 80, 35));
    let current_match_style =
        Style::default().bg(Color::Rgb(200, 160, 0)).fg(Color::Black).add_modifier(Modifier::BOLD);

    let scroll = buffer.scroll_offset;
    let end = (scroll + viewport_height).min(total_lines);

    let highlight_cache: Vec<Vec<Span<'static>>> = editor.highlight_lines();

    let mut lines: Vec<Line> = Vec::with_capacity(end - scroll);
    for row in scroll..end {
        let line_str = &buffer.lines[row];
        let glen = line_str.graphemes(true).count();
        let spans =
            highlight_cache.get(row).cloned().unwrap_or_else(|| vec![Span::raw(line_str.clone())]);

        let mut overlays: Vec<(usize, usize, Style)> = Vec::new();
        if let Some(sel) = selection
            && let Some((a, b)) = selection_cols_for_row(sel, row, glen)
        {
            overlays.push((a, b, sel_style));
        }
        for (s, e, is_current) in &find_matches {
            if s.0 <= row && row <= e.0 {
                let a = if s.0 == row { s.1 } else { 0 };
                let b = if e.0 == row { e.1 } else { glen };
                let style = if *is_current { current_match_style } else { match_style };
                overlays.push((a, b, style));
            }
        }

        let spans = apply_overlay(spans, &overlays);
        if show_cursor && row == buffer.cursor_row {
            lines.push(editor::render_line_with_cursor(line_str, buffer.cursor_col, spans));
        } else {
            lines.push(Line::from(spans));
        }
    }

    if total_lines > viewport_height && end < total_lines {
        lines.push(Line::from(Span::styled("↓ more...", Style::default().fg(Color::DarkGray))));
    }

    f.render_widget(Paragraph::new(Text::from(lines)).block(block), area);

    // Completion popup is anchored to this editor's text area and cursor.
    if is_focused
        && state.focused_window == Window::QueryEditor
        && let crate::state::PopupState::Completion { items, selected, anchor_row, anchor_col } =
            &state.popup
    {
        super::popup::render_completion(
            f,
            inner,
            buffer.scroll_offset,
            items,
            *selected,
            *anchor_row,
            *anchor_col,
            theme,
        );
    }
}
