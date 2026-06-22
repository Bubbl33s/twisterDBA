use crate::db::backend::EngineType;

pub use super::connection_types::{ConnectField, ConnectionEntry, ConnectionStatus, DialogStep};

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectForm {
    pub step: DialogStep,
    pub fields: Vec<ConnectField>,
    pub active_field: usize,
    pub db_type: usize,
    pub connection_name: String,
    pub connection_name_cursor: usize,
    pub ssl_mode: usize,
    pub cursor_position: usize,
    pub name_conflict: bool,
}

impl ConnectForm {
    pub const SSL_MODES: &[&str] =
        &["disable", "allow", "prefer", "require", "verify-ca", "verify-full"];
    pub const ENGINE_COUNT: usize = 3;

    pub fn is_engine_selected(&self) -> bool {
        self.cursor_position < Self::ENGINE_COUNT
    }

    pub fn selected_engine(&self) -> usize {
        self.cursor_position
    }

    pub fn selected_profile_index(&self) -> Option<usize> {
        if self.cursor_position >= Self::ENGINE_COUNT {
            Some(self.cursor_position - Self::ENGINE_COUNT)
        } else {
            None
        }
    }

    pub fn default() -> Self {
        Self {
            step: DialogStep::SelectType,
            fields: Self::fields_for_engine(0),
            active_field: 0,
            db_type: 0,
            connection_name: String::new(),
            connection_name_cursor: 0,
            ssl_mode: 2,
            cursor_position: 0,
            name_conflict: false,
        }
    }

    pub fn fields_for_engine_pub(db_type: usize) -> Vec<ConnectField> {
        Self::fields_for_engine(db_type)
    }

    fn fields_for_engine(db_type: usize) -> Vec<ConnectField> {
        match db_type {
            1 => vec![
                ConnectField {
                    label: "Host",
                    value: "localhost".into(),
                    cursor: 9,
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Port",
                    value: "3306".into(),
                    cursor: 4,
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Database",
                    value: String::new(),
                    cursor: 0,
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "User",
                    value: String::new(),
                    cursor: 0,
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Password",
                    value: String::new(),
                    cursor: 0,
                    masked: true,
                    keychain_loaded: false,
                },
            ],
            2 => vec![ConnectField {
                label: "File Path",
                value: String::new(),
                cursor: 0,
                masked: false,
                keychain_loaded: false,
            }],
            _ => vec![
                ConnectField {
                    label: "Host",
                    value: "localhost".into(),
                    cursor: 9,
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Port",
                    value: "5432".into(),
                    cursor: 4,
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Database",
                    value: String::new(),
                    cursor: 0,
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "User",
                    value: String::new(),
                    cursor: 0,
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Password",
                    value: String::new(),
                    cursor: 0,
                    masked: true,
                    keychain_loaded: false,
                },
            ],
        }
    }

    pub fn from_profile(profile: &crate::config::ConnectionProfile) -> Self {
        let db_type = match profile.db_type.as_str() {
            "mysql" => 1,
            "sqlite" => 2,
            _ => 0,
        };
        let (password_value, keychain_loaded) = if profile.password_is_keychain() {
            match profile.get_password() {
                Ok(pass) => (pass, true),
                Err(_) => (String::new(), false),
            }
        } else {
            (String::new(), false)
        };
        let fields = match db_type {
            2 => vec![ConnectField {
                label: "File Path",
                value: profile.host.clone(),
                cursor: profile.host.len(),
                masked: false,
                keychain_loaded: false,
            }],
            _ => vec![
                ConnectField {
                    label: "Host",
                    value: profile.host.clone(),
                    cursor: profile.host.len(),
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Port",
                    value: profile.port.to_string(),
                    cursor: profile.port.to_string().len(),
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Database",
                    value: profile.database.clone(),
                    cursor: profile.database.len(),
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "User",
                    value: profile.user.clone(),
                    cursor: profile.user.len(),
                    masked: false,
                    keychain_loaded: false,
                },
                ConnectField {
                    label: "Password",
                    value: password_value,
                    cursor: 0,
                    masked: true,
                    keychain_loaded,
                },
            ],
        };
        let connection_name = profile.name.clone();
        Self {
            step: DialogStep::EnterDetails,
            fields,
            active_field: 0,
            db_type,
            connection_name_cursor: connection_name.len(),
            connection_name,
            ssl_mode: 2,
            cursor_position: db_type,
            name_conflict: false,
        }
    }

    #[allow(dead_code)]
    pub fn from_profile_with_name(
        profile: &crate::config::ConnectionProfile,
        name: String,
    ) -> Self {
        let mut form = Self::from_profile(profile);
        form.connection_name = name.clone();
        form.connection_name_cursor = name.len();
        form
    }

    pub fn engine_type(&self) -> EngineType {
        match self.db_type {
            1 => EngineType::Mysql,
            2 => EngineType::Sqlite,
            _ => EngineType::Postgres,
        }
    }

    pub fn auto_generate_name(&self) -> String {
        let engine_prefix = match self.db_type {
            1 => "mysql",
            2 => "sqlite",
            _ => "postgres",
        };
        let host = self.fields.first().map(|f| f.value.as_str()).unwrap_or("localhost");
        if host.is_empty() {
            format!("{}-localhost", engine_prefix)
        } else {
            format!("{}-{}", engine_prefix, host)
        }
    }

    pub fn total_field_count(&self) -> usize {
        let base = 1 + self.fields.len();
        if self.db_type == 0 { base + 1 } else { base }
    }
}
