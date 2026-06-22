use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::state::ConnectForm;
use crate::theme::Theme;
use crate::ui::utils::centered_rect_bounded;

pub(super) const ENGINE_NAMES: &[&str] = &["PostgreSQL", "MySQL", "SQLite"];
pub(super) const ENGINE_ICONS: &[&str] = &["\u{F06FC}", "\u{F07C0}", "\u{F021A}"];

pub fn render_step1(
    f: &mut Frame,
    area: Rect,
    form: &ConnectForm,
    profiles: &[crate::config::ConnectionProfile],
    theme: &Theme,
) {
    let profile_count = profiles.len();
    let content_height: u16 = {
        let engines: u16 = ConnectForm::ENGINE_COUNT as u16;
        let separator: u16 = if profile_count > 0 { 2 } else { 0 };
        let prof_rows: u16 = profile_count as u16;
        let help: u16 = 1;
        let padding: u16 = 2;
        engines + separator + prof_rows + help + padding
    };

    let popup_area = centered_rect_bounded(80, 70, 50, content_height.max(12), area);

    let title = " New Connection ";
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(theme.identifier))
        .style(Style::default().bg(theme.editor_bg));

    let inner = block.inner(popup_area);

    let engines_height = ConnectForm::ENGINE_COUNT as u16;
    let separator_height: u16 = if profile_count > 0 { 2 } else { 0 };
    let profile_rows: u16 = profile_count as u16;
    let help_height: u16 = 1;

    let constraints = if profile_count > 0 {
        vec![
            Constraint::Length(1),
            Constraint::Length(engines_height),
            Constraint::Length(separator_height),
            Constraint::Length(profile_rows),
            Constraint::Min(0),
            Constraint::Length(help_height),
        ]
    } else {
        vec![
            Constraint::Length(1),
            Constraint::Length(engines_height),
            Constraint::Min(0),
            Constraint::Length(help_height),
        ]
    };

    let available =
        Layout::default().direction(Direction::Vertical).constraints(constraints).split(inner);

    let mut idx = 0;
    let _spacer = available[idx];
    idx += 1;
    let engine_area = available[idx];
    idx += 1;

    if profile_count > 0 {
        let sep_area = available[idx];
        idx += 1;
        let sep_line = Paragraph::new(Line::from(Span::styled(
            " ──────────────────────────────",
            Style::default().fg(Color::DarkGray),
        )))
        .style(Style::default().bg(theme.editor_bg));
        f.render_widget(sep_line, sep_area);

        let profile_area = available[idx];
        super::render_profile_list_vertical(f, engine_area, profile_area, form, profiles, theme);
    } else {
        super::render_engine_list(f, engine_area, form, theme);
    }

    let help_area = available[available.len() - 1];
    render_step1_help(f, help_area, theme);

    f.render_widget(block, popup_area);
}

pub fn render_engine_list(f: &mut Frame, area: Rect, form: &ConnectForm, theme: &Theme) {
    let mut lines: Vec<Line> = Vec::new();

    for i in 0..ConnectForm::ENGINE_COUNT {
        let is_selected = form.cursor_position == i;
        let icon = ENGINE_ICONS[i];
        let name = ENGINE_NAMES[i];

        let icon_color = match i {
            0 => theme.icons.postgres.1,
            1 => theme.icons.mysql.1,
            _ => theme.icons.sqlite.1,
        };

        let bg = if is_selected { theme.dialog_type_selected_bg } else { theme.editor_bg };
        let fg = if is_selected { Color::White } else { Color::Gray };

        let mut spans = vec![
            Span::styled(
                format!("{} ", if is_selected { ">" } else { " " }),
                Style::default().fg(fg).bg(bg),
            ),
            Span::styled(format!("{} ", icon), Style::default().fg(icon_color).bg(bg)),
            Span::styled(
                name.to_string(),
                Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD),
            ),
        ];

        let remaining = area.width as usize;
        let current_len: usize = spans.iter().map(|s| s.content.len()).sum();
        if current_len < remaining {
            spans.push(Span::styled(" ".repeat(remaining - current_len), Style::default().bg(bg)));
        }

        lines.push(Line::from(spans));
    }

    f.render_widget(Paragraph::new(lines), area);
}

pub fn render_profile_list_vertical(
    f: &mut Frame,
    engine_area: Rect,
    profile_area: Rect,
    form: &ConnectForm,
    profiles: &[crate::config::ConnectionProfile],
    theme: &Theme,
) {
    render_engine_list(f, engine_area, form, theme);

    let mut lines: Vec<Line> = Vec::new();

    lines.push(Line::from(Span::styled(
        " Saved Connections:",
        Style::default().fg(theme.identifier).add_modifier(Modifier::BOLD).bg(theme.editor_bg),
    )));

    for (i, p) in profiles.iter().enumerate() {
        let cursor_pos = ConnectForm::ENGINE_COUNT + i;
        let is_selected = form.cursor_position == cursor_pos;
        let engine_idx = match p.db_type.as_str() {
            "mysql" => 1,
            "sqlite" => 2,
            _ => 0,
        };
        let icon = ENGINE_ICONS[engine_idx];
        let icon_color = match engine_idx {
            0 => theme.icons.postgres.1,
            1 => theme.icons.mysql.1,
            _ => theme.icons.sqlite.1,
        };

        let bg = if is_selected { theme.dialog_type_selected_bg } else { theme.editor_bg };
        let name_style = if is_selected {
            Style::default().fg(Color::White).bg(bg)
        } else {
            Style::default().fg(Color::Gray).bg(bg)
        };

        let mut spans = vec![
            Span::styled(
                format!("{} ", if is_selected { ">" } else { " " }),
                Style::default().fg(if is_selected { Color::White } else { Color::Gray }).bg(bg),
            ),
            Span::styled(format!("{} ", icon), Style::default().fg(icon_color).bg(bg)),
            Span::styled(format!("{} ", p.name), name_style),
            Span::styled(format!("({})", p.host), Style::default().fg(Color::DarkGray).bg(bg)),
        ];

        let remaining = profile_area.width as usize;
        let current_len: usize = spans.iter().map(|s| s.content.len()).sum();
        if current_len < remaining {
            spans.push(Span::styled(" ".repeat(remaining - current_len), Style::default().bg(bg)));
        }

        lines.push(Line::from(spans));
    }

    f.render_widget(Paragraph::new(lines), profile_area);
}

fn render_step1_help(f: &mut Frame, area: Rect, theme: &Theme) {
    let help_spans = vec![
        Span::styled(
            "↑↓/jk",
            Style::default().fg(theme.statusline_active_bg).add_modifier(Modifier::BOLD),
        ),
        Span::raw(":navigate  "),
        Span::styled(
            "Enter",
            Style::default().fg(theme.statusline_active_bg).add_modifier(Modifier::BOLD),
        ),
        Span::raw(":select  "),
        Span::styled(
            "Esc",
            Style::default().fg(theme.statusline_active_bg).add_modifier(Modifier::BOLD),
        ),
        Span::raw(":cancel"),
    ];
    let help_paragraph =
        Paragraph::new(Line::from(help_spans)).style(Style::default().bg(theme.editor_bg));
    f.render_widget(help_paragraph, area);
}
