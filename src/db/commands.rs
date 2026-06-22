use crate::db::backend::EngineType;
use secrecy::SecretString;
use tokio_util::sync::CancellationToken;

pub enum DbCommand {
    Connect {
        connection_name: String,
        dsn: SecretString,
        engine_type: EngineType,
    },
    Disconnect {
        connection_name: String,
    },
    LoadSchema {
        connection_name: String,
    },
    #[allow(dead_code)]
    LoadColumns {
        connection_name: String,
        schema: String,
        table: String,
    },
    LoadTableDetails {
        connection_name: String,
        schema: String,
        table: String,
    },
    LoadTableInfo {
        connection_name: String,
        schema: String,
        table: String,
    },
    #[allow(dead_code)]
    ExecuteQuery {
        connection_name: String,
        sql: String,
        cancel: CancellationToken,
        auto_paginate: bool,
        page_size: usize,
    },
    #[allow(dead_code)]
    FetchNextPage {
        connection_name: String,
        page: usize,
        sql: String,
        cancel: CancellationToken,
    },
}
