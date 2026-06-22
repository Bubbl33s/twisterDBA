use crate::editor::tree::TsParser;
use crate::state::AppState;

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
}
