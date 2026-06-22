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

pub fn render_step2(f: &mut Frame, area: Rect, form: &ConnectForm, theme: &Theme) {
    let label_width: u16 = 12;
    let has_ssl = form.db_type == 0;
    let field_count = 1 + form.fields.len() + if has_ssl { 1 } else { 0 };
    let content_height: u16 =
        (field_count as u16) + 1 + if form.name_conflict { 2 } else { 0 } + 1 + 2;

    let popup_area = centered_rect_bounded(80, 70, 60, content_height.max(12), area);

    let title = " New Connection ";
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(theme.identifier))
        .style(Style::default().bg(theme.editor_bg));

    let inner = block.inner(popup_area);

    let field_height = field_count as u16 + 1;
    let warning_height: u16 = if form.name_conflict { 2 } else { 0 };
    let help_height: u16 = 1;

    let available = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(field_height),
            Constraint::Length(warning_height),
            Constraint::Min(0),
            Constraint::Length(help_height),
        ])
        .split(inner);

    let _spacer = available[0];
    let form_area = available[1];
    let warning_area = if form.name_conflict { Some(available[2]) } else { None };
    let _filler = available[3];
    let help_area = available[4];

    super::render_step2_fields(f, form_area, form, label_width, theme);

    if let Some(warn_area) = warning_area {
        let name = &form.connection_name;
        let warn_spans = vec![
            Span::styled(" ⚠ ", Style::default().fg(Color::Yellow)),
            Span::styled(
                format!(
                    "Connection '{}' already exists. Enter to overwrite, Esc to edit name.",
                    name
                ),
                Style::default().fg(Color::Yellow),
            ),
        ];
        f.render_widget(
            Paragraph::new(Line::from(warn_spans)).style(Style::default().bg(theme.editor_bg)),
            warn_area,
        );
    }

    render_step2_help(f, help_area, form, theme);

    f.render_widget(block, popup_area);
}

pub fn render_step2_fields(
    f: &mut Frame,
    area: Rect,
    form: &ConnectForm,
    label_width: u16,
    theme: &Theme,
) {
    let mut lines: Vec<Line> = Vec::new();

    lines.push(super::render_editable_field(
        "Name",
        &form.connection_name,
        form.connection_name_cursor,
        false,
        false,
        form.active_field == 0,
        label_width,
        area.width,
        None,
        theme,
    ));

    for (i, field) in form.fields.iter().enumerate() {
        let field_idx = i + 1;
        let is_active = form.active_field == field_idx;
        let display_label = if form.db_type == 2 && i == 0 { "File Path" } else { field.label };
        lines.push(super::render_editable_field(
            display_label,
            &field.value,
            field.cursor,
            field.masked,
            field.keychain_loaded,
            is_active,
            label_width,
            area.width,
            None,
            theme,
        ));
    }

    if form.db_type == 0 {
        let ssl_idx = form.fields.len() + 1;
        let is_active = form.active_field == ssl_idx;
        let ssl_value = crate::state::ConnectForm::SSL_MODES[form.ssl_mode];
        let ssl_display = format!("{} ←→", ssl_value);
        lines.push(super::render_editable_field(
            "SSL Mode",
            &ssl_display,
            ssl_display.len(),
            false,
            false,
            is_active,
            label_width,
            area.width,
            Some(ssl_value),
            theme,
        ));
    }

    f.render_widget(Paragraph::new(lines), area);
}

fn render_step2_help(f: &mut Frame, area: Rect, form: &ConnectForm, theme: &Theme) {
    let mut help_spans = vec![
        Span::styled(
            "Tab/↓↑",
            Style::default().fg(theme.statusline_active_bg).add_modifier(Modifier::BOLD),
        ),
        Span::raw(":next  "),
        Span::styled(
            "Esc",
            Style::default().fg(theme.statusline_active_bg).add_modifier(Modifier::BOLD),
        ),
        Span::raw(":back  "),
        Span::styled(
            "Enter",
            Style::default().fg(theme.statusline_active_bg).add_modifier(Modifier::BOLD),
        ),
        Span::raw(":connect"),
    ];
    if form.db_type == 0 {
        help_spans.push(Span::raw("  "));
        help_spans.push(Span::styled(
            "←→",
            Style::default().fg(theme.statusline_active_bg).add_modifier(Modifier::BOLD),
        ));
        help_spans.push(Span::raw(":ssl-mode"));
    }
    let help_paragraph =
        Paragraph::new(Line::from(help_spans)).style(Style::default().bg(theme.editor_bg));
    f.render_widget(help_paragraph, area);
}
