//! These types comprise the raw format parsed from various configuration
//! sources. They are parsed and compiled into "domain" config types for
//! better correctness and ease of use in the actual program.

use crate::domain;
use crate::domain::config::DebugSensitive;
use serde::Deserialize;
use validator::Validate;

#[derive(Deserialize, Validate)]
/// Authentication and host information for a database.
pub struct DatabaseConnection {
    #[validate(length(min = 1))]
    pub username: String,
    #[validate(length(min = 1))]
    pub password: String,
    #[validate(length(min = 1))]
    pub host: String,
}

impl From<DatabaseConnection> for domain::config::DatabaseConnection {
    fn from(value: DatabaseConnection) -> Self {
        Self {
            username: value.username,
            password: DebugSensitive::new(value.password),
            host: value.host,
        }
    }
}

#[derive(Deserialize, Validate)]
/// Information for connecting to a specific database schema.
pub struct Database {
    #[serde(flatten)]
    #[validate(nested)]
    pub connection: DatabaseConnection,
    #[validate(length(min = 1))]
    pub schema: String,
}

impl From<Database> for domain::config::Database {
    fn from(value: Database) -> Self {
        Self {
            connection: value.connection.into(),
            schema: value.schema,
        }
    }
}

#[derive(Deserialize, Validate)]
/// Configuration for publishing tracing and metric data.
pub struct Tracing {
    /// OpenTelemetry span export URL. Should be http://localhost:4317 by default, as the service should
    /// have an OpenTelemetry collector sidecar which directs metrics to the correct place
    #[validate(url, length(min = 1))]
    pub span_url: Option<String>,
    /// OpenTelemetry metrics export URL. Should be http://localhost:4317 by default, as the service should
    /// have an OpenTelemetry collector sidecar which directs metrics to the correct place
    #[validate(url, length(min = 1))]
    pub metric_url: Option<String>,
}

impl From<Tracing> for domain::config::Tracing {
    fn from(value: Tracing) -> Self {
        Self {
            span_url: value
                .span_url
                .unwrap_or_else(|| String::from("http://localhost:4317")),
            metric_url: value
                .metric_url
                .unwrap_or_else(|| String::from("http://localhost:4317")),
        }
    }
}

#[derive(Deserialize, Validate)]
/// Application root config.
pub struct Config {
    pub log_level: Option<String>,
    #[serde(default)]
    pub log_sensitive: bool,
    #[validate(nested)]
    pub database: Database,
    #[validate(nested)]
    pub tracing: Option<Tracing>,

    #[cfg(test)]
    #[validate(nested)]
    pub test_database: Option<DatabaseConnection>,
}

impl From<Config> for domain::config::Config {
    fn from(value: Config) -> Self {
        let database_cfg = domain::config::Database::from(value.database);
        Self {
            log_level: value.log_level.unwrap_or_else(|| String::from("info")),
            log_sensitive: value.log_sensitive,
            database: database_cfg.clone(),
            tracing: value
                .tracing
                .map(domain::config::Tracing::from)
                .unwrap_or_else(|| {
                    Tracing {
                        span_url: None,
                        metric_url: None,
                    }
                    .into()
                }),

            #[cfg(test)]
            test_database: value
                .test_database
                .map(From::from)
                .unwrap_or_else(|| database_cfg.connection),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::DebugSensitive;

    #[test]
    fn fills_options_properly() {
        let partial_config = Config {
            log_level: None,
            log_sensitive: false,
            database: Database {
                connection: DatabaseConnection {
                    username: String::from("user"),
                    password: String::from("password"),
                    host: String::from("host"),
                },
                schema: String::from("schema"),
            },
            tracing: None,
            test_database: None,
        };
        let expected_config = domain::config::Config {
            log_level: String::from("info"),
            log_sensitive: false,
            database: domain::config::Database {
                connection: domain::config::DatabaseConnection {
                    username: String::from("user"),
                    password: DebugSensitive::new(String::from("password")),
                    host: String::from("host"),
                },
                schema: String::from("schema"),
            },
            tracing: domain::config::Tracing {
                span_url: String::from("http://localhost:4317"),
                metric_url: String::from("http://localhost:4317"),
            },
            test_database: domain::config::DatabaseConnection {
                username: String::from("user"),
                password: DebugSensitive::new(String::from("password")),
                host: String::from("host"),
            },
        };

        let domain_cfg = domain::config::Config::from(partial_config);
        assert_eq!(domain_cfg, expected_config);
    }
}
