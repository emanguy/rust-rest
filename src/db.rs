use std::time::Duration;

use crate::domain::config::Database;
use sqlx::postgres::PgPoolOptions;

/// Connects to a PostgreSQL database with the given `db_url`, returning a connection pool for accessing it
pub async fn connect_sqlx(db_connection: &Database) -> sqlx::PgPool {
    PgPoolOptions::new()
        .acquire_timeout(Duration::from_secs(2))
        .idle_timeout(Duration::from_secs(30))
        .max_connections(32)
        .min_connections(4)
        .connect(db_connection.url().as_str())
        .await
        .expect("Could not connect to the database")
}
