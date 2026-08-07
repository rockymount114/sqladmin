use crate::models::connection::{AuthType, ConnectionConfig};
use anyhow::{Context, Result};
use tiberius::{AuthMethod, Client, Config};
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncReadCompatExt};
use tracing::{debug, info};

pub type SqlClient = Client<Compat<TcpStream>>;

/// Establish a connection to SQL Server instance using tiberius.
pub async fn connect_db(config: &ConnectionConfig) -> Result<SqlClient> {
    info!(
        "Connecting to SQL Server at {}:{} (DB: {:?})",
        config.server, config.port, config.database
    );

    let mut tib_config = Config::new();
    tib_config.host(&config.server);
    tib_config.port(config.port);

    if let Some(ref db) = config.database {
        tib_config.database(db);
    }

    match &config.auth {
        AuthType::Sql { username, password } => {
            let pass = password.clone().unwrap_or_default();
            tib_config.authentication(AuthMethod::sql_server(username, pass));
        }
        AuthType::Windows => {
            // Default to empty SQL auth or standard authentication fallback
            tib_config.authentication(AuthMethod::sql_server("", ""));
        }
    }

    if config.trust_cert {
        tib_config.trust_cert();
    }

    let tcp = TcpStream::connect(tib_config.get_addr())
        .await
        .with_context(|| {
            format!(
                "Failed to establish TCP connection to {}:{}",
                config.server, config.port
            )
        })?;

    tcp.set_nodelay(true)?;

    let client = Client::connect(tib_config, tcp.compat())
        .await
        .map_err(|e| {
            let err_str = e.to_string();
            let db_name = config.database.as_deref().unwrap_or("master");
            let username = match &config.auth {
                AuthType::Sql { username, .. } => username.as_str(),
                _ => "sa",
            };

            if err_str.contains("Login failed") || err_str.contains("18456") {
                anyhow::anyhow!(
                    "Authentication failed for user '{}' on server '{}:{}'. Please specify password via '-p <PASSWORD>' or set 'password' in ~/.config/sqladmin/config.toml (Original Error: {})",
                    username,
                    config.server,
                    config.port,
                    e
                )
            } else if err_str.contains("Cannot open database") || err_str.contains("4060") {
                anyhow::anyhow!(
                    "Database '{}' does not exist on SQL Server '{}:{}'",
                    db_name,
                    config.server,
                    config.port
                )
            } else {
                anyhow::anyhow!(
                    "Failed to complete SQL Server login for {}:{}: {}",
                    config.server,
                    config.port,
                    e
                )
            }
        })?;

    debug!("Successfully connected to SQL Server");
    Ok(client)
}
