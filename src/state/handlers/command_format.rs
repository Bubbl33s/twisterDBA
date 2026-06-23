use sqlformat::{FormatOptions, QueryParams, format};

use crate::editor::tree::TsParser;
use crate::state::AppState;

/// Format a SQL string with the default formatter options.
fn format_sql_string(sql: &str) -> String {
    format(sql, &QueryParams::None, &FormatOptions::default())
}

pub(super) fn collect_keyword_nodes(
    node: &tree_sitter::Node,
    source: &str,
    toggles: &mut Vec<(usize, usize, String)>,
    upper: bool,
) {
    if node.kind() == "keyword" || node.kind().starts_with("keyword_") {
        let text = &source[node.start_byte()..node.end_byte()];
        let toggled = if upper { text.to_uppercase() } else { text.to_lowercase() };
        if toggled != text {
            toggles.push((node.start_byte(), node.end_byte(), toggled));
        }
    }
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            collect_keyword_nodes(&child, source, toggles, upper);
        }
    }
}

impl AppState {
    pub(crate) fn toggle_keyword_case(&mut self, upper: bool) {
        let editor = self.focused_editor_mut();
        let source = editor.buffer.get_content();
        if source.is_empty() {
            return;
        }

        let mut parser = TsParser::new();
        let tree = match parser.parse(&source) {
            Some(t) => t,
            None => {
                self.status_message = Some("Failed to parse SQL".into());
                return;
            },
        };

        let root = tree.root_node();
        let mut toggles: Vec<(usize, usize, String)> = Vec::new();
        collect_keyword_nodes(&root, &source, &mut toggles, upper);

        toggles.reverse();

        let mut modified = source.clone();
        for (start, end, replacement) in &toggles {
            modified.replace_range(*start..*end, replacement);
        }

        editor.buffer.set_content(&modified);
        self.status_message =
            Some(if upper { "Keywords uppercased".into() } else { "Keywords lowercased".into() });
    }

    /// Reformat SQL in place. When the editor has an active (non-empty) visual
    /// selection only that range is reformatted; otherwise the whole buffer is.
    pub(crate) fn format_sql(&mut self) {
        let selection = self.focused_editor().buffer.selection_byte_range().filter(|&(s, e)| {
            let content = self.focused_editor().buffer.get_content();
            content.get(s..e).map(|t| !t.trim().is_empty()).unwrap_or(false)
        });

        if let Some((start, end)) = selection {
            let content = self.focused_editor().buffer.get_content();
            let text = content.get(start..end).unwrap_or("").to_string();
            let formatted = format_sql_string(&text);
            self.focused_editor_mut().buffer.replace_range_bytes(start, end, &formatted);
            self.focused_editor_mut().buffer.clear_selection();
            self.status_message = Some("Formatted selection".into());
            return;
        }

        self.focused_editor_mut().buffer.clear_selection();
        let content = self.focused_editor().buffer.get_content();
        if content.trim().is_empty() {
            return;
        }
        let formatted = format_sql_string(&content);
        self.focused_editor_mut().buffer.set_content(&formatted);
        self.status_message = Some("Formatted".into());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::state::AppState;

    fn state_with(content: &str) -> AppState {
        let mut state = AppState::new();
        state.focused_editor_mut().buffer.set_content(content);
        state
    }

    #[test]
    fn format_reindents_flat_query() {
        let mut state = state_with("select id,name from users where id=1");
        state.format_sql();
        let out = state.focused_editor().buffer.get_content();
        assert!(out.contains('\n'), "expected multi-line output, got: {out}");
        assert!(out.to_lowercase().contains("from"));
    }

    #[test]
    fn format_is_idempotent() {
        let mut state = state_with("select id, name from users where id = 1");
        state.format_sql();
        let once = state.focused_editor().buffer.get_content();
        state.format_sql();
        let twice = state.focused_editor().buffer.get_content();
        assert_eq!(once, twice);
    }

    #[test]
    fn format_empty_buffer_is_noop() {
        let mut state = state_with("");
        state.format_sql();
        assert_eq!(state.focused_editor().buffer.get_content(), "");
    }

    #[test]
    fn format_preserves_string_literal() {
        let mut state = state_with("select 'select from' as x");
        state.format_sql();
        let out = state.focused_editor().buffer.get_content();
        assert!(out.contains("'select from'"), "literal altered: {out}");
    }

    #[test]
    fn format_selection_only() {
        let mut state = state_with("select 1;\nselect a,b from t");
        // Select the second statement (from row 1, col 0 to end of row 1).
        state.focused_editor_mut().buffer.cursor_row = 1;
        state.focused_editor_mut().buffer.cursor_col = 0;
        state.focused_editor_mut().buffer.set_selection_anchor();
        state.focused_editor_mut().buffer.line_end();
        state.format_sql();
        let out = state.focused_editor().buffer.get_content();
        assert!(out.starts_with("select 1;\n"), "first statement changed: {out}");
        assert!(out.contains("from"), "selection not formatted: {out}");
    }
}
