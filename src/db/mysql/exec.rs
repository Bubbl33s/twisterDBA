use crate::events::{AppEvent, DbEvent};
use crate::result::ColumnMeta;
use futures_util::StreamExt;
use sqlx::{Column, MySqlPool, Row, TypeInfo};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

pub async fn execute_mysql_query(
    pool: &MySqlPool,
    sql: String,
    cancel: CancellationToken,
    tx: &mpsc::UnboundedSender<AppEvent>,
    connection_name: &str,
) {
    let _ = tx.send(AppEvent::DbEvent(DbEvent::QueryStarted {
        connection_name: connection_name.to_string(),
    }));

    let start = std::time::Instant::now();
    let mut rows_affected: u64 = 0;
    let mut columns_sent = false;
    let mut stream = sqlx::raw_sql(sqlx::AssertSqlSafe(sql.as_str())).fetch(pool);

    loop {
        tokio::select! {
            _ = cancel.cancelled() => {
                let _ = tx.send(AppEvent::DbEvent(DbEvent::QueryCancelled {
                    connection_name: connection_name.to_string(),
                }));
                return;
            }
            result = stream.next() => {
                match result {
                    Some(Ok(row)) => {
                        if !columns_sent {
                            let col_meta: Vec<ColumnMeta> = row.columns()
                                .iter()
                                .map(|c| ColumnMeta {
                                    name: c.name().to_string(),
                                    data_type: c.type_info().name().to_string(),
                                    is_primary_key: false,
                                })
                                .collect();
                            let _ = tx.send(AppEvent::DbEvent(
                                DbEvent::ResultColumns {
                                    connection_name: connection_name.to_string(),
                                    columns: col_meta,
                                },
                            ));
                            columns_sent = true;
                        }

                        let columns = row.columns();
                        let values: Vec<String> = columns
                            .iter()
                            .enumerate()
                            .map(|(i, _col)| {
                                row.try_get::<String, _>(i)
                                    .unwrap_or_else(|_| "?".into())
                            })
                            .collect();
                        let _ = tx.send(AppEvent::DbEvent(DbEvent::QueryRow {
                            connection_name: connection_name.to_string(),
                            cells: values,
                        }));
                        rows_affected += 1;
                    }
                    Some(Err(e)) => {
                        let _ = tx.send(AppEvent::DbEvent(
                            DbEvent::QueryError {
                                connection_name: connection_name.to_string(),
                                message: format!("MySQL: {e}"),
                            },
                        ));
                        return;
                    }
                    None => {
                        let duration_ms = start.elapsed().as_millis() as u64;
                        let _ = tx.send(AppEvent::DbEvent(DbEvent::QueryCompleted {
                            connection_name: connection_name.to_string(),
                            _rows_affected: rows_affected,
                            _duration_ms: duration_ms,
                        }));
                        return;
                    }
                }
            }
        }
    }
}
