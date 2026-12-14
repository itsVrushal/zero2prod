//! Application configuration loading and database connection settings.

use secrecy::ExposeSecret;
use secrecy::Secret;

/// Top-level application settings loaded from configuration.
#[derive(serde::Deserialize)]
pub struct Settings {
    pub database: DatabaseSettings,
    pub application_port: u16,
}

/// PostgreSQL connection configuration.
#[derive(serde::Deserialize, Clone)]
pub struct DatabaseSettings {
    pub username: String,
    pub port: u16,
    pub host: String,
    pub database_name: String,
    pub password: Secret<String>,
}

/// Reads application settings from `configuration.yaml`.
pub fn get_configuration() -> Result<Settings, config::ConfigError> {
    let settings = config::Config::builder()
        .add_source(config::File::new(
            "configuration.yaml",
            config::FileFormat::Yaml,
        ))
        .build()?;

    settings.try_deserialize::<Settings>()
}

impl DatabaseSettings {
    /// Builds a PostgreSQL connection string wrapped in a `Secret`.
    pub fn connection_string(&self) -> Secret<String> {
        Secret::new(format!(
            "postgres://{}:{}@{}:{}/{}",
            self.username,
            self.password.expose_secret(),
            self.host,
            self.port,
            self.database_name
        ))
    }
}
