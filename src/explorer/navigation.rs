use super::SchemaExplorer;
use super::node::SchemaNode;

enum NodePath {
    Source(usize),
    Tree(usize, Vec<usize>),
}

impl SchemaExplorer {
    pub fn select_next(&mut self) {
        if self.flat_view.is_empty() {
            return;
        }
        self.selected_idx = (self.selected_idx + 1).min(self.flat_view.len() - 1);
    }

    pub fn select_prev(&mut self) {
        self.selected_idx = self.selected_idx.saturating_sub(1);
    }

    pub fn expand_node(&mut self, flat_idx: usize) {
        if flat_idx >= self.flat_view.len() {
            return;
        }
        let node_path = self.resolve_node_path(flat_idx);
        match node_path {
            Some(NodePath::Source(src_idx)) => {
                self.sources[src_idx].expanded = true;
            },
            Some(NodePath::Tree(src_idx, path)) => {
                if let Some(target) = Self::get_node_mut(&mut self.sources[src_idx].tree, &path) {
                    match target {
                        SchemaNode::Schema { expanded, .. } => *expanded = true,
                        SchemaNode::Table { expanded, .. } => *expanded = true,
                        SchemaNode::Database { expanded, .. } => *expanded = true,
                        SchemaNode::ObjectFolder { expanded, .. } => *expanded = true,
                        _ => {},
                    }
                }
            },
            None => {},
        }
        self.rebuild_flat_view();
    }

    pub fn collapse_node(&mut self, flat_idx: usize) {
        if flat_idx >= self.flat_view.len() {
            return;
        }
        let node_path = self.resolve_node_path(flat_idx);
        match node_path {
            Some(NodePath::Source(src_idx)) => {
                self.sources[src_idx].expanded = false;
            },
            Some(NodePath::Tree(src_idx, path)) => {
                if let Some(target) = Self::get_node_mut(&mut self.sources[src_idx].tree, &path) {
                    match target {
                        SchemaNode::Schema { expanded, children, .. } => {
                            *expanded = false;
                            Self::collapse_recursive(children);
                        },
                        SchemaNode::Table { expanded, .. } => {
                            *expanded = false;
                        },
                        SchemaNode::Database { expanded, children, .. } => {
                            *expanded = false;
                            Self::collapse_recursive(children);
                        },
                        SchemaNode::ObjectFolder { expanded, .. } => {
                            *expanded = false;
                        },
                        _ => {},
                    }
                }
            },
            None => {},
        }
        self.rebuild_flat_view();
    }

    pub(super) fn collapse_recursive(nodes: &mut [SchemaNode]) {
        for node in nodes.iter_mut() {
            match node {
                SchemaNode::Schema { expanded, children, .. } => {
                    *expanded = false;
                    Self::collapse_recursive(children);
                },
                SchemaNode::Table { expanded, .. } => {
                    *expanded = false;
                },
                SchemaNode::Database { expanded, children, .. } => {
                    *expanded = false;
                    Self::collapse_recursive(children);
                },
                SchemaNode::ObjectFolder { expanded, .. } => {
                    *expanded = false;
                },
                _ => {},
            }
        }
    }

    fn resolve_node_path(&self, flat_idx: usize) -> Option<NodePath> {
        let mut count = 0;
        for (src_idx, source) in self.sources.iter().enumerate() {
            if count == flat_idx {
                return Some(NodePath::Source(src_idx));
            }
            count += 1;
            if source.expanded {
                let mut tree_path = Vec::new();
                if Self::build_path(&source.tree, flat_idx, &mut count, &mut tree_path) {
                    return Some(NodePath::Tree(src_idx, tree_path));
                }
            }
        }
        None
    }

    fn build_path(
        nodes: &[SchemaNode],
        target_idx: usize,
        count: &mut usize,
        path: &mut Vec<usize>,
    ) -> bool {
        for (i, node) in nodes.iter().enumerate() {
            if *count == target_idx {
                path.push(i);
                return true;
            }
            *count += 1;

            match node {
                SchemaNode::Schema { expanded, children, .. } => {
                    if *expanded {
                        path.push(i);
                        if Self::build_path(children, target_idx, count, path) {
                            return true;
                        }
                        path.pop();
                    }
                },
                SchemaNode::Table { expanded: true, children, .. } => {
                    path.push(i);
                    if Self::build_path(children, target_idx, count, path) {
                        return true;
                    }
                    path.pop();
                },
                SchemaNode::Table { .. } => {},
                SchemaNode::Database { expanded, children, .. } => {
                    if *expanded {
                        path.push(i);
                        if Self::build_path(children, target_idx, count, path) {
                            return true;
                        }
                        path.pop();
                    }
                },
                SchemaNode::ObjectFolder { expanded: true, children, .. } => {
                    path.push(i);
                    if Self::build_path(children, target_idx, count, path) {
                        return true;
                    }
                    path.pop();
                },
                SchemaNode::ObjectFolder { .. } => {},
                _ => {},
            }
        }
        false
    }

    pub(super) fn get_node_mut<'a>(
        nodes: &'a mut [SchemaNode],
        path: &[usize],
    ) -> Option<&'a mut SchemaNode> {
        if path.is_empty() {
            return None;
        }
        let idx = path[0];
        let node = nodes.get_mut(idx)?;
        if path.len() == 1 {
            Some(node)
        } else {
            match node {
                SchemaNode::Schema { children, .. } => Self::get_node_mut(children, &path[1..]),
                SchemaNode::Table { children, .. } => Self::get_node_mut(children, &path[1..]),
                SchemaNode::Database { children, .. } => Self::get_node_mut(children, &path[1..]),
                SchemaNode::ObjectFolder { children, .. } => {
                    Self::get_node_mut(children, &path[1..])
                },
                _ => None,
            }
        }
    }
}
