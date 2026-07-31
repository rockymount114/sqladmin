use serde::{Deserialize, Serialize};

/// Connection authentication mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthType {
    /// SQL Server Authentication
    Sql {
        username: String,
        password: Option<String>,
    },
    /// Integrated Windows Authentication
    Windows,
}

/// SQL Server connection parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    pub server: String,
    pub port: u16,
    pub database: Option<String>,
    pub auth: AuthType,
    pub trust_cert: bool,
    pub encrypt: bool,
    pub connection_timeout: u64,
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            server: "localhost".to_string(),
            port: 1433,
            database: Some("master".to_string()),
            auth: AuthType::Sql {
                username: "sa".to_string(),
                password: None,
            },
            trust_cert: true,
            encrypt: false,
            connection_timeout: 30,
        }
    }
}
