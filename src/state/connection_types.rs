use crate::db::backend::EngineType;

#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionStatus {
    Disconnected,
    Connecting { dsn: String, masked: String },
    Connected { dsn: String, masked: String },
    Error(String),
}

#[derive(Debug, Clone)]
pub struct ConnectionEntry {
    pub name: String,
    #[allow(dead_code)]
    pub engine_type: EngineType,
    pub status: ConnectionStatus,
    pub masked_dsn: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectField {
    pub label: &'static str,
    pub value: String,
    pub cursor: usize,
    pub masked: bool,
    pub keychain_loaded: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DialogStep {
    SelectType,
    EnterDetails,
}
