use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};

use crate::theme::Theme;

#[allow(clippy::too_many_arguments)]
pub fn render_editable_field(
    label: &str,
    value: &str,
    cursor: usize,
    masked: bool,
    keychain_loaded: bool,
    is_active: bool,
    label_width: u16,
    total_width: u16,
    _ssl_value: Option<&str>,
    theme: &Theme,
) -> Line<'static> {
    let label_str =
        format!(" {:>width$} ", label, width = (label_width as usize).saturating_sub(2));
    let label_span = Span::styled(
        label_str,
        if is_active {
            Style::default().fg(Color::White).bg(theme.dialog_field_active_bg)
        } else {
            Style::default().fg(Color::DarkGray)
        },
    );

    let display_value = if masked { "•".repeat(value.len()) } else { value.to_string() };

    let keychain_note = if keychain_loaded { " [from keychain]" } else { "" };

    let field_bg = if is_active { theme.dialog_field_active_bg } else { theme.editor_bg };
    let field_fg = if is_active { Color::White } else { Color::Gray };

    let mut field_spans: Vec<Span> = Vec::new();

    if is_active && display_value.is_empty() {
        field_spans.push(Span::styled(
            "\u{258C}",
            Style::default().fg(theme.dialog_cursor_bg).bg(theme.dialog_cursor_fg),
        ));
    } else {
        for (ci, ch) in display_value.chars().enumerate() {
            if is_active && ci == cursor && ci < display_value.len() {
                field_spans.push(Span::styled(
                    ch.to_string(),
                    Style::default().fg(theme.dialog_cursor_bg).bg(theme.dialog_cursor_fg),
                ));
            } else {
                field_spans
                    .push(Span::styled(ch.to_string(), Style::default().fg(field_fg).bg(field_bg)));
            }
        }
        if is_active && cursor >= display_value.len() {
            field_spans.push(Span::styled(
                " ",
                Style::default().fg(theme.dialog_cursor_bg).bg(theme.dialog_cursor_fg),
            ));
        }
    }

    let remaining = total_width.saturating_sub(label_width + 1) as usize;
    let current_len: usize = field_spans.iter().map(|s| s.content.len()).sum();
    if current_len < remaining {
        let fill = remaining - current_len;
        field_spans.push(Span::styled(" ".repeat(fill), Style::default().bg(field_bg)));
    }

    let mut spans = vec![label_span, Span::raw(" ")];
    spans.extend(field_spans);
    if !keychain_note.is_empty() {
        spans.push(Span::styled(keychain_note, Style::default().fg(Color::DarkGray)));
    }
    Line::from(spans)
}
