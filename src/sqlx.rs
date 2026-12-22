//! Minimal local facade over `sqlx-core` + `sqlx-postgres`.

pub mod types {
    pub use sqlx_core::types::Json;
}

pub mod postgres {
    pub use sqlx_postgres::{PgPoolOptions, PgRow};
}

pub use sqlx_core::error::Error;
pub use sqlx_core::query::query;
pub use sqlx_core::query_scalar::query_scalar;
pub use sqlx_core::raw_sql::raw_sql;
pub use sqlx_core::row::Row;
pub use sqlx_core::transaction::Transaction;
pub use sqlx_postgres::{PgPool, Postgres};
