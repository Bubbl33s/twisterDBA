use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph},
};

use crate::editor::complete::{Candidate, CompletionKind};
use crate::keymap_help;
use crate::state::{AppState, CellPopupState, Mode, Window};
use crate::theme::Theme;
use crate::ui::utils::{centered_rect, format_count, render_help_footer};

/// Render the completion popup anchored to the cursor within the editor text area.
///
/// `inner` is the editor's text rectangle, `scroll` its vertical scroll offset,
/// and `anchor_row`/`anchor_col` the buffer position of the token being completed.
#[allow(clippy::too_many_arguments)]
pub fn render_completion(
    f: &mut Frame,
    inner: Rect,
    scroll: usize,
    items: &[Candidate],
    selected: usize,
    anchor_row: usize,
    anchor_col: usize,
    theme: &Theme,
) {
    if items.is_empty() || anchor_row < scroll {
        return;
    }

    const MAX_VISIBLE: usize = 8;
    let visible = items.len().min(MAX_VISIBLE);
    let content_width = items.iter().map(|c| c.text.chars().count()).max().unwrap_or(0) + 4;
    let width = (content_width as u16).clamp(12, inner.width.max(12)).min(inner.width.max(1));
    let height = visible as u16 + 2;

    // Anchor screen position of the token start.
    let anchor_y = inner.y + (anchor_row - scroll) as u16;
    let anchor_x = inner.x + anchor_col.min(inner.width as usize) as u16;

    // Prefer placing the list below the cursor line; flip above if it would overflow.
    let below = anchor_y + 1;
    let y = if below + height <= inner.y + inner.height {
        below
    } else {
        anchor_y.saturating_sub(height)
    };
    let x = anchor_x.min(inner.x + inner.width.saturating_sub(width));

    let area = Rect { x, y, width, height };

    // Scroll the list so the selected item stays visible.
    let first = if selected >= visible { selected - visible + 1 } else { 0 };

    let lines: Vec<Line> = items
        .iter()
        .enumerate()
        .skip(first)
        .take(visible)
        .map(|(i, c)| {
            let marker = match c.kind {
                CompletionKind::Relation => "▣",
                CompletionKind::Column => "▸",
                CompletionKind::Keyword => "◇",
            };
            let style = if i == selected {
                Style::default().fg(Color::Black).bg(Color::Cyan).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.identifier)
            };
            Line::from(Span::styled(format!(" {} {} ", marker, c.text), style))
        })
        .collect();

    let block =
        Block::default().borders(Borders::ALL).style(Style::default().bg(Color::Rgb(40, 42, 46)));
    f.render_widget(Clear, area);
    f.render_widget(Paragraph::new(Text::from(lines)).block(block), area);
}

pub fn render_cell_popup(f: &mut Frame, area: Rect, popup: &CellPopupState) {
    let popup_area = centered_rect(80, 80, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" Cell: {} ", popup.col_name))
        .style(Style::default().bg(Color::Black));

    let inner_inner = block.inner(popup_area);
    let viewport_height = inner_inner.height.saturating_sub(2) as usize;

    let lines: Vec<Line> = popup
        .value
        .split('\n')
        .skip(popup.scroll)
        .take(viewport_height)
        .map(|s| Line::from(Span::raw(s.to_string())))
        .collect();

    let help_spans = vec![
        Span::styled("j/k", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(":scroll  "),
        Span::styled("Esc/q/Enter", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(":close"),
    ];

    let content = Paragraph::new(Text::from(lines));

    f.render_widget(content.block(block), popup_area);
    render_help_footer(f, popup_area, help_spans);
}

#[allow(clippy::too_many_arguments)]
pub fn render_quick_doc(
    f: &mut Frame,
    area: Rect,
    schema: &str,
    table: &str,
    ddl: Option<&str>,
    row_count: Option<u64>,
    table_size: Option<&str>,
    loading: bool,
    scroll: usize,
    state: &AppState,
) {
    let popup_area = centered_rect(70, 60, area);

    let title =
        format!(" {} — {}.{} ", if loading { "Loading..." } else { "Quick Doc" }, schema, table);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .style(Style::default().bg(Color::Black));

    let inner = block.inner(popup_area);
    let viewport_height = inner.height.saturating_sub(2) as usize;

    let mut all_lines: Vec<Line> = Vec::new();

    if let Some(rc) = row_count {
        all_lines.push(Line::from(Span::styled(
            format!(" Row count: {}", format_count(rc)),
            Style::default().fg(Color::Cyan),
        )));
    }
    if let Some(ts) = table_size {
        all_lines.push(Line::from(Span::styled(
            format!(" Table size: {}", ts),
            Style::default().fg(Color::Cyan),
        )));
    }
    if row_count.is_some() || table_size.is_some() {
        all_lines.push(Line::from(""));
    }

    if loading {
        let spinner = state.spinner_char();
        all_lines.push(Line::from(Span::styled(
            format!(" {} Loading table info...", spinner),
            Style::default().fg(Color::Yellow),
        )));
    } else if let Some(ddl_str) = ddl {
        for ddl_line in ddl_str.lines() {
            all_lines.push(Line::from(Span::raw(ddl_line.to_string())));
        }
    } else {
        all_lines.push(Line::from(Span::raw("(no DDL available)")));
    }

    let scroll_top = scroll;
    let end = (scroll_top + viewport_height).min(all_lines.len());
    let visible: Vec<Line> =
        all_lines.into_iter().skip(scroll_top).take(end - scroll_top).collect();

    let help_spans = vec![
        Span::styled("j/k", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(":scroll  "),
        Span::styled("g/G", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(":top/bottom  "),
        Span::styled("Esc/q", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(":close"),
    ];

    let content = Paragraph::new(Text::from(visible));
    f.render_widget(content.block(block), popup_area);
    render_help_footer(f, popup_area, help_spans);
}

pub fn render_keymap_help(f: &mut Frame, area: Rect, window: &Window, mode: &Mode, scroll: usize) {
    let popup_area = centered_rect(60, 60, area);

    let mode_str = match mode {
        Mode::Normal => "NORMAL",
        Mode::Insert => "INSERT",
        Mode::Command { .. } => "COMMAND",
        Mode::ConnectDialog { .. } => "CONNECT",
        Mode::Visual => "VISUAL",
        Mode::Find => "FIND",
    };
    let panel_str = match window {
        Window::SchemaExplorer => "Schema Explorer",
        Window::QueryEditor => "Query Editor",
        Window::OutputResults => "Output / Results",
    };
    let title = format!(" Keymap Help — {} [{}] ", panel_str, mode_str);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .style(Style::default().bg(Color::Black));

    let inner = block.inner(popup_area);
    let viewport_height = inner.height.saturating_sub(4) as usize;

    let mut all_lines: Vec<Line> = Vec::new();

    let bindings = keymap_help::get_keybindings(window, mode);
    for binding in bindings {
        let line = Line::from(vec![
            Span::styled(
                format!(" {:>14} ", binding.keys),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::raw(binding.description),
        ]);
        all_lines.push(line);
    }

    let scroll_top = scroll;
    let end = (scroll_top + viewport_height).min(all_lines.len());
    let visible: Vec<Line> =
        all_lines.into_iter().skip(scroll_top).take(end - scroll_top).collect();

    let help_spans = vec![
        Span::styled("j/k", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(":scroll  "),
        Span::styled("Esc/q/?", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(":close"),
    ];

    let content = Paragraph::new(Text::from(visible));
    f.render_widget(content.block(block), popup_area);
    render_help_footer(f, popup_area, help_spans);
}
