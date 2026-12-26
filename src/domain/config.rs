use crate::config::config;
use derive_more::with_trait::Deref;
use std::fmt::Debug;

/// Hides sensitive information when printed
/// with the [Debug] trait
#[derive(Clone, Deref)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub struct DebugSensitive<T: Debug + Clone>(T);

impl<T: Debug + Clone> DebugSensitive<T> {
    pub fn new(s: T) -> Self {
        Self(s)
    }
}

impl<T: Debug + Clone> Debug for DebugSensitive<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cfg = config();
        if cfg.log_sensitive {
            write!(f, "{:?}", self.0)
        } else {
            write!(f, "< SENSITIVE >")
        }
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub struct DatabaseConnection {
    pub username: String,
    pub password: DebugSensitive<String>,
    pub host: String,
}

impl DatabaseConnection {
    /// Generates a SQLx-readable base URL for a database.
    pub fn url(&self) -> String {
        format!(
            "postgres://{}:{}@{}",
            self.username, *self.password, self.host
        )
    }

    #[allow(unused)]
    /// Upgrades to a [Database] configuration targeted at
    /// a specific schema.
    pub fn with_schema(self, schema: &str) -> Database {
        Database {
            connection: self,
            schema: schema.to_string(),
        }
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub struct Database {
    pub connection: DatabaseConnection,
    pub schema: String,
}

impl Database {
    /// Generates a SQLx-readable URL for connecting to a specific database schema.
    pub fn url(&self) -> String {
        let mut url = self.connection.url();
        url.push_str(&format!("/{}", self.schema));
        url
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub struct Tracing {
    pub span_url: String,
    pub metric_url: String,
}

#[derive(Debug)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub struct Config {
    pub log_level: String,
    pub log_sensitive: bool,
    pub database: Database,
    pub tracing: Tracing,

    #[cfg(test)]
    pub test_database: DatabaseConnection,
}
