use ratatui::style::Color;

use super::SchemaExplorer;
use super::node::{FlatNode, NodeKind, SchemaNode};
use crate::db::backend::EngineType;
use crate::theme::IconMap;

impl SchemaExplorer {
    pub fn rebuild_flat_view(&mut self) {
        let mut all_nodes = Vec::new();
        for source in &self.sources {
            let engine_icon = self.engine_icon(source.engine_type);
            all_nodes.push(FlatNode {
                depth: 0,
                kind: NodeKind::Source,
                name: source.name.clone(),
                source_name: Some(source.name.clone()),
                schema: None,
                table: None,
                data_type: None,
                nullable: false,
                is_primary_key: false,
                expanded: source.expanded,
                loaded: true,
                expandable: true,
                icon: Some(engine_icon),
                folder_kind: None,
                columns: None,
                ref_table: None,
                ref_columns: None,
                is_unique: false,
                child_count: 0,
            });
            if source.expanded {
                Self::flatten(&source.tree, 1, &mut all_nodes, &self.icons);
            }
        }
        self.all_flat_nodes = all_nodes;
        self.apply_search();
    }

    pub(super) fn engine_icon(&self, engine_type: EngineType) -> (char, Color) {
        match engine_type {
            EngineType::Postgres => self.icons.postgres,
            EngineType::Mysql => self.icons.mysql,
            EngineType::Sqlite => self.icons.sqlite,
        }
    }

    pub(super) fn flatten(
        nodes: &[SchemaNode],
        depth: usize,
        output: &mut Vec<FlatNode>,
        icons: &IconMap,
    ) {
        for node in nodes {
            match node {
                SchemaNode::Schema { name, expanded, children } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::Schema,
                        name: name.clone(),
                        source_name: None,
                        schema: Some(name.clone()),
                        table: None,
                        data_type: None,
                        nullable: false,
                        is_primary_key: false,
                        expanded: *expanded,
                        loaded: true,
                        expandable: true,
                        icon: Some(icons.schema),
                        folder_kind: None,
                        columns: None,
                        ref_table: None,
                        ref_columns: None,
                        is_unique: false,
                        child_count: children.len(),
                    });
                    if *expanded {
                        Self::flatten(children, depth + 1, output, icons);
                    }
                },
                SchemaNode::Table { schema, name, expanded, loaded, children } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::Table,
                        name: name.clone(),
                        source_name: None,
                        schema: Some(schema.clone()),
                        table: Some(name.clone()),
                        data_type: None,
                        nullable: false,
                        is_primary_key: false,
                        expanded: *expanded,
                        loaded: *loaded,
                        expandable: true,
                        icon: Some(icons.table),
                        folder_kind: None,
                        columns: None,
                        ref_table: None,
                        ref_columns: None,
                        is_unique: false,
                        child_count: children.len(),
                    });
                    if *expanded {
                        Self::flatten(children, depth + 1, output, icons);
                    }
                },
                SchemaNode::View { schema, name } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::View,
                        name: name.clone(),
                        source_name: None,
                        schema: Some(schema.clone()),
                        table: Some(name.clone()),
                        data_type: None,
                        nullable: false,
                        is_primary_key: false,
                        expanded: false,
                        loaded: true,
                        expandable: false,
                        icon: Some(icons.view),
                        folder_kind: None,
                        columns: None,
                        ref_table: None,
                        ref_columns: None,
                        is_unique: false,
                        child_count: 0,
                    });
                },
                SchemaNode::Column { name, data_type, nullable, is_primary_key } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::Column,
                        name: name.clone(),
                        source_name: None,
                        schema: None,
                        table: None,
                        data_type: Some(data_type.clone()),
                        nullable: *nullable,
                        is_primary_key: *is_primary_key,
                        expanded: false,
                        loaded: true,
                        expandable: false,
                        icon: Some(icons.column),
                        folder_kind: None,
                        columns: None,
                        ref_table: None,
                        ref_columns: None,
                        is_unique: false,
                        child_count: 0,
                    });
                },
                SchemaNode::Loading { schema, table } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::Loading,
                        name: "...".into(),
                        source_name: None,
                        schema: Some(schema.clone()),
                        table: Some(table.clone()),
                        data_type: None,
                        nullable: false,
                        is_primary_key: false,
                        expanded: false,
                        loaded: false,
                        expandable: false,
                        icon: None,
                        folder_kind: None,
                        columns: None,
                        ref_table: None,
                        ref_columns: None,
                        is_unique: false,
                        child_count: 0,
                    });
                },
                SchemaNode::Database { name, expanded, children } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::Database,
                        name: name.clone(),
                        source_name: None,
                        schema: None,
                        table: None,
                        data_type: None,
                        nullable: false,
                        is_primary_key: false,
                        expanded: *expanded,
                        loaded: true,
                        expandable: true,
                        icon: Some(icons.database),
                        folder_kind: None,
                        columns: None,
                        ref_table: None,
                        ref_columns: None,
                        is_unique: false,
                        child_count: children.len(),
                    });
                    if *expanded {
                        Self::flatten(children, depth + 1, output, icons);
                    }
                },
                SchemaNode::ObjectFolder { kind, expanded, loaded, children } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::Folder,
                        name: kind.label().to_string(),
                        source_name: None,
                        schema: None,
                        table: None,
                        data_type: None,
                        nullable: false,
                        is_primary_key: false,
                        expanded: *expanded,
                        loaded: *loaded,
                        expandable: true,
                        icon: Some(icons.folder),
                        folder_kind: Some(kind.clone()),
                        columns: None,
                        ref_table: None,
                        ref_columns: None,
                        is_unique: false,
                        child_count: children.len(),
                    });
                    if *expanded {
                        Self::flatten(children, depth + 1, output, icons);
                    }
                },
                SchemaNode::Index { name, columns, is_unique, is_primary } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::Index,
                        name: name.clone(),
                        source_name: None,
                        schema: None,
                        table: None,
                        data_type: None,
                        nullable: false,
                        is_primary_key: *is_primary,
                        expanded: false,
                        loaded: true,
                        expandable: false,
                        icon: Some(icons.index),
                        folder_kind: None,
                        columns: Some(columns.clone()),
                        ref_table: None,
                        ref_columns: None,
                        is_unique: *is_unique,
                        child_count: 0,
                    });
                },
                SchemaNode::ForeignKey { name, columns, ref_table, ref_columns } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::ForeignKey,
                        name: name.clone(),
                        source_name: None,
                        schema: None,
                        table: None,
                        data_type: None,
                        nullable: false,
                        is_primary_key: false,
                        expanded: false,
                        loaded: true,
                        expandable: false,
                        icon: Some(icons.foreign_key),
                        folder_kind: None,
                        columns: Some(columns.clone()),
                        ref_table: Some(ref_table.clone()),
                        ref_columns: Some(ref_columns.clone()),
                        is_unique: false,
                        child_count: 0,
                    });
                },
                SchemaNode::Key { name, columns } => {
                    output.push(FlatNode {
                        depth,
                        kind: NodeKind::Key,
                        name: name.clone(),
                        source_name: None,
                        schema: None,
                        table: None,
                        data_type: None,
                        nullable: false,
                        is_primary_key: true,
                        expanded: false,
                        loaded: true,
                        expandable: false,
                        icon: Some(icons.key),
                        folder_kind: None,
                        columns: Some(columns.clone()),
                        ref_table: None,
                        ref_columns: None,
                        is_unique: false,
                        child_count: 0,
                    });
                },
            }
        }
    }
}
