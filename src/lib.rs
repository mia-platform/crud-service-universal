//! CRUD Service Rust Library
//! 
//! This library provides high-performance HTTP interfaces for MongoDB collections
//! defined via JSON Schema, with ODBC support for other databases.

pub mod config;
pub mod database;
pub mod db;
pub mod errors;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod schema;
pub mod services;
pub mod utils;

// Re-export commonly used types
pub use config::{AppConfig, DatabaseConfig, DatabaseType};
pub use database::{DatabaseAdapter, create_database_adapter};
pub use errors::{AppError, AppResult};
pub use models::{
    api::{ApiResponse, ListResponse},
    collection::CollectionDefinition,
    document::{Document, DocumentState},
    query::QueryParams,
    view::ViewDefinition,
};
pub use services::AppState;