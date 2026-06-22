pub mod flatten;
pub mod navigation;
mod node;
pub mod search;

use std::time::Instant;

use crate::events::TableDetails;
use crate::state::ConnectionStatus;
use crate::theme::IconMap;

pub use node::{DbSource, FlatNode, FolderKind, NodeKind, SchemaNode};

pub struct SchemaExplorer {
    pub sources: Vec<DbSource>,
    pub flat_view: Vec<FlatNode>,
    pub selected_idx: usize,
    pub(super) icons: IconMap,
    pub search_query: String,
    pub search_active: bool,
    pub(super) last_key_time: Instant,
    pub all_flat_nodes: Vec<FlatNode>,
}

impl SchemaExplorer {
    pub fn new() -> Self {
        Self {
            sources: Vec::new(),
            flat_view: Vec::new(),
            selected_idx: 0,
            icons: IconMap::darcula(),
            search_query: String::new(),
            search_active: false,
            last_key_time: Instant::now(),
            all_flat_nodes: Vec::new(),
        }
    }

    pub fn add_source(&mut self, source: DbSource) {
        if self.sources.iter().any(|s| s.name == source.name) {
            return;
        }
        self.sources.push(source);
        self.rebuild_flat_view();
    }

    pub fn remove_source(&mut self, name: &str) {
        self.sources.retain(|s| s.name != name);
        self.rebuild_flat_view();
    }

    pub fn set_source_status(&mut self, name: &str, status: ConnectionStatus) {
        if let Some(source) = self.sources.iter_mut().find(|s| s.name == name) {
            source.status = status;
            self.rebuild_flat_view();
        }
    }

    pub fn expand_source(&mut self, name: &str) {
        if let Some(source) = self.sources.iter_mut().find(|s| s.name == name) {
            source.expanded = true;
            self.rebuild_flat_view();
        }
    }

    pub fn collapse_source(&mut self, name: &str) {
        if let Some(source) = self.sources.iter_mut().find(|s| s.name == name) {
            source.expanded = false;
            self.rebuild_flat_view();
        }
    }

    pub fn source(&self, name: &str) -> Option<&DbSource> {
        self.sources.iter().find(|s| s.name == name)
    }

    pub fn set_tree_for_source(&mut self, name: &str, nodes: Vec<SchemaNode>) {
        if let Some(source) = self.sources.iter_mut().find(|s| s.name == name) {
            source.tree = nodes;
            self.search_query.clear();
            self.search_active = false;
            self.rebuild_flat_view();
        }
    }

    pub fn insert_columns(
        &mut self,
        source_name: &str,
        schema: &str,
        table: &str,
        columns: Vec<SchemaNode>,
    ) {
        if let Some(source) = self.sources.iter_mut().find(|s| s.name == source_name) {
            Self::insert_columns_into(&mut source.tree, schema, table, columns);
            self.rebuild_flat_view();
        }
    }

    fn insert_columns_into(
        nodes: &mut [SchemaNode],
        schema: &str,
        table: &str,
        columns: Vec<SchemaNode>,
    ) -> bool {
        for node in nodes.iter_mut() {
            match node {
                SchemaNode::Table { schema: s, name: t, loaded, children, .. }
                    if s == schema && t == table =>
                {
                    *loaded = true;
                    *children = columns;
                    return true;
                },
                SchemaNode::Schema { children, .. } => {
                    if Self::insert_columns_into(children, schema, table, columns.clone()) {
                        return true;
                    }
                },
                SchemaNode::Database { children, .. } => {
                    if Self::insert_columns_into(children, schema, table, columns.clone()) {
                        return true;
                    }
                },
                SchemaNode::Table { children, .. } => {
                    if Self::insert_columns_into(children, schema, table, columns.clone()) {
                        return true;
                    }
                },
                SchemaNode::ObjectFolder { children, .. } => {
                    if Self::insert_columns_into(children, schema, table, columns.clone()) {
                        return true;
                    }
                },
                _ => {},
            }
        }
        false
    }

    pub fn set_loading_child(&mut self, source_name: &str, schema: &str, table: &str) {
        if let Some(source) = self.sources.iter_mut().find(|s| s.name == source_name) {
            Self::set_loading_in(&mut source.tree, schema, table);
            self.rebuild_flat_view();
        }
    }

    fn set_loading_in(nodes: &mut [SchemaNode], schema: &str, table: &str) -> bool {
        for node in nodes.iter_mut() {
            match node {
                SchemaNode::Table { schema: s, name: t, children, .. }
                    if s == schema && t == table =>
                {
                    *children = vec![SchemaNode::Loading {
                        schema: schema.to_string(),
                        table: table.to_string(),
                    }];
                    return true;
                },
                SchemaNode::Schema { children, .. } => {
                    if Self::set_loading_in(children, schema, table) {
                        return true;
                    }
                },
                SchemaNode::Database { children, .. } => {
                    if Self::set_loading_in(children, schema, table) {
                        return true;
                    }
                },
                SchemaNode::Table { children, .. } => {
                    if Self::set_loading_in(children, schema, table) {
                        return true;
                    }
                },
                SchemaNode::ObjectFolder { children, .. } => {
                    if Self::set_loading_in(children, schema, table) {
                        return true;
                    }
                },
                _ => {},
            }
        }
        false
    }

    pub fn node_at(&self, flat_idx: usize) -> Option<&FlatNode> {
        self.flat_view.get(flat_idx)
    }

    pub fn node_kind_at(&self, flat_idx: usize) -> Option<NodeKind> {
        self.node_at(flat_idx).map(|n| n.kind.clone())
    }

    pub fn node_loaded_at(&self, flat_idx: usize) -> bool {
        self.node_at(flat_idx).is_some_and(|n| n.loaded)
    }

    pub fn node_expanded_at(&self, flat_idx: usize) -> bool {
        self.node_at(flat_idx).is_some_and(|n| n.expanded)
    }

    pub fn node_schema_at(&self, flat_idx: usize) -> Option<String> {
        self.node_at(flat_idx).and_then(|n| n.schema.clone())
    }

    pub fn node_table_at(&self, flat_idx: usize) -> Option<String> {
        self.node_at(flat_idx).and_then(|n| n.table.clone())
    }

    pub fn node_source_name_at(&self, flat_idx: usize) -> Option<String> {
        self.node_at(flat_idx).and_then(|n| n.source_name.clone())
    }

    pub fn insert_table_details(
        &mut self,
        source_name: &str,
        schema: &str,
        table: &str,
        details: TableDetails,
    ) {
        if let Some(source) = self.sources.iter_mut().find(|s| s.name == source_name) {
            Self::insert_table_details_into(&mut source.tree, schema, table, details);
            self.rebuild_flat_view();
        }
    }

    fn insert_table_details_into(
        nodes: &mut [SchemaNode],
        schema: &str,
        table: &str,
        details: TableDetails,
    ) -> bool {
        for node in nodes.iter_mut() {
            match node {
                SchemaNode::Table { schema: s, name: t, loaded, children, .. }
                    if s == schema && t == table =>
                {
                    *loaded = true;
                    let mut folders = Vec::new();

                    let column_nodes: Vec<SchemaNode> = details
                        .columns
                        .iter()
                        .map(|c| SchemaNode::Column {
                            name: c.name.clone(),
                            data_type: c.data_type.clone(),
                            nullable: c.nullable,
                            is_primary_key: c.is_primary_key,
                        })
                        .collect();
                    if !column_nodes.is_empty() {
                        folders.push(SchemaNode::ObjectFolder {
                            kind: FolderKind::Columns,
                            expanded: false,
                            loaded: true,
                            children: column_nodes,
                        });
                    }

                    let key_nodes: Vec<SchemaNode> = details
                        .keys
                        .iter()
                        .map(|k| SchemaNode::Key {
                            name: k.name.clone(),
                            columns: k.columns.clone(),
                        })
                        .collect();
                    if !key_nodes.is_empty() {
                        folders.push(SchemaNode::ObjectFolder {
                            kind: FolderKind::Keys,
                            expanded: false,
                            loaded: true,
                            children: key_nodes,
                        });
                    }

                    let fk_nodes: Vec<SchemaNode> = details
                        .foreign_keys
                        .iter()
                        .map(|fk| SchemaNode::ForeignKey {
                            name: fk.name.clone(),
                            columns: fk.columns.clone(),
                            ref_table: fk.ref_table.clone(),
                            ref_columns: fk.ref_columns.clone(),
                        })
                        .collect();
                    if !fk_nodes.is_empty() {
                        folders.push(SchemaNode::ObjectFolder {
                            kind: FolderKind::ForeignKeys,
                            expanded: false,
                            loaded: true,
                            children: fk_nodes,
                        });
                    }

                    let index_nodes: Vec<SchemaNode> = details
                        .indexes
                        .iter()
                        .map(|idx| SchemaNode::Index {
                            name: idx.name.clone(),
                            columns: idx.columns.clone(),
                            is_unique: idx.is_unique,
                            is_primary: idx.is_primary,
                        })
                        .collect();
                    if !index_nodes.is_empty() {
                        folders.push(SchemaNode::ObjectFolder {
                            kind: FolderKind::Indexes,
                            expanded: false,
                            loaded: true,
                            children: index_nodes,
                        });
                    }

                    *children = folders;
                    return true;
                },
                SchemaNode::Schema { children, .. } => {
                    if Self::insert_table_details_into(children, schema, table, details.clone()) {
                        return true;
                    }
                },
                SchemaNode::Database { children, .. } => {
                    if Self::insert_table_details_into(children, schema, table, details.clone()) {
                        return true;
                    }
                },
                SchemaNode::ObjectFolder { children, .. } => {
                    if Self::insert_table_details_into(children, schema, table, details.clone()) {
                        return true;
                    }
                },
                SchemaNode::Table { children, .. } => {
                    if Self::insert_table_details_into(children, schema, table, details.clone()) {
                        return true;
                    }
                },
                _ => {},
            }
        }
        false
    }
}
