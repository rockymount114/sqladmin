pub mod loader;

use crate::models::connection::{AuthType, ConnectionConfig};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Global application configuration schema.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub default_profile: Option<String>,
    pub profiles: HashMap<String, ProfileConfig>,
    pub output_format: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut profiles = HashMap::new();
        profiles.insert(
            "default".to_string(),
            ProfileConfig {
                server: "localhost".to_string(),
                port: 1433,
                database: Some("master".to_string()),
                username: Some("sa".to_string()),
                password: None,
                trust_cert: true,
                encrypt: false,
                timeout_seconds: 30,
            },
        );

        Self {
            default_profile: Some("default".to_string()),
            profiles,
            output_format: Some("human".to_string()),
        }
    }
}

/// Profile configuration parameters.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfileConfig {
    pub server: String,
    pub port: u16,
    pub database: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub trust_cert: bool,
    pub encrypt: bool,
    pub timeout_seconds: u64,
}

impl ProfileConfig {
    /// Convert ProfileConfig into ConnectionConfig with optional overrides.
    pub fn to_connection_config(
        &self,
        override_server: Option<String>,
        override_database: Option<String>,
        override_user: Option<String>,
        override_password: Option<String>,
    ) -> ConnectionConfig {
        let server = override_server.unwrap_or_else(|| {
            if self.server.is_empty() {
                "localhost".to_string()
            } else {
                self.server.clone()
            }
        });
        let database = override_database.or_else(|| self.database.clone());
        let username = override_user
            .or_else(|| self.username.clone())
            .unwrap_or_else(|| "sa".to_string());
        let password = override_password.or_else(|| self.password.clone());

        let port = if self.port == 0 { 1433 } else { self.port };
        let timeout_seconds = if self.timeout_seconds == 0 {
            30
        } else {
            self.timeout_seconds
        };

        ConnectionConfig {
            server,
            port,
            database,
            auth: AuthType::Sql { username, password },
            trust_cert: self.trust_cert,
            encrypt: self.encrypt,
            connection_timeout: timeout_seconds,
        }
    }
}
