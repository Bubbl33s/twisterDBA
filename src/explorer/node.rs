use ratatui::style::Color;

use crate::db::backend::EngineType;
use crate::state::ConnectionStatus;

#[derive(Debug, Clone)]
pub enum SchemaNode {
    Schema { name: String, expanded: bool, children: Vec<SchemaNode> },
    Table { schema: String, name: String, expanded: bool, loaded: bool, children: Vec<SchemaNode> },
    View { schema: String, name: String },
    Column { name: String, data_type: String, nullable: bool, is_primary_key: bool },
    Loading { schema: String, table: String },
    Database { name: String, expanded: bool, children: Vec<SchemaNode> },
    ObjectFolder { kind: FolderKind, expanded: bool, loaded: bool, children: Vec<SchemaNode> },
    Index { name: String, columns: Vec<String>, is_unique: bool, is_primary: bool },
    ForeignKey { name: String, columns: Vec<String>, ref_table: String, ref_columns: Vec<String> },
    Key { name: String, columns: Vec<String> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum FolderKind {
    Tables,
    Views,
    Columns,
    Keys,
    ForeignKeys,
    Indexes,
}

impl FolderKind {
    pub fn label(&self) -> &'static str {
        match self {
            FolderKind::Tables => "tables",
            FolderKind::Views => "views",
            FolderKind::Columns => "columns",
            FolderKind::Keys => "keys",
            FolderKind::ForeignKeys => "foreign_keys",
            FolderKind::Indexes => "indexes",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    Source,
    Schema,
    Table,
    View,
    Column,
    Loading,
    Database,
    Folder,
    Index,
    ForeignKey,
    Key,
}

#[derive(Debug, Clone)]
pub struct DbSource {
    pub name: String,
    pub engine_type: EngineType,
    pub status: ConnectionStatus,
    #[allow(dead_code)]
    pub masked_dsn: String,
    pub tree: Vec<SchemaNode>,
    pub expanded: bool,
}

#[derive(Debug, Clone)]
pub struct FlatNode {
    pub depth: usize,
    pub kind: NodeKind,
    pub name: String,
    pub source_name: Option<String>,
    pub schema: Option<String>,
    pub table: Option<String>,
    pub data_type: Option<String>,
    pub nullable: bool,
    #[allow(dead_code)]
    pub is_primary_key: bool,
    pub expanded: bool,
    pub loaded: bool,
    pub expandable: bool,
    pub icon: Option<(char, Color)>,
    #[allow(dead_code)]
    pub folder_kind: Option<FolderKind>,
    pub columns: Option<Vec<String>>,
    pub ref_table: Option<String>,
    pub ref_columns: Option<Vec<String>>,
    pub is_unique: bool,
    pub child_count: usize,
}
