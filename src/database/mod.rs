use crate::errors::AppResult;
use crate::models::document::Document;
use crate::models::query::QueryParams;
use bson::Bson;
use serde_json::Value;
use std::collections::HashMap;

pub mod mongodb;
#[cfg(feature = "sql")]
pub mod sql;
#[cfg(feature = "redis")]
pub mod redis;
#[cfg(feature = "elasticsearch")]
pub mod elasticsearch;
#[cfg(feature = "dynamodb")]
pub mod dynamodb;
#[cfg(feature = "odbc")]
pub mod odbc;

/// Trait for database operations across different database types
#[async_trait::async_trait]
pub trait DatabaseAdapter: Send + Sync {
    /// Get a single document by ID
    async fn get_by_id(&self, collection: &str, id: &str) -> AppResult<Option<Document>>;

    /// Insert a new document
    async fn insert_one(&self, collection: &str, document: Document) -> AppResult<String>;

    /// Update a document by ID
    async fn update_by_id(
        &self,
        collection: &str,
        id: &str,
        update: Document,
    ) -> AppResult<Option<Document>>;

    /// Delete a document by ID (soft delete by setting __STATE__ to DELETED)
    async fn delete_by_id(&self, collection: &str, id: &str) -> AppResult<bool>;

    /// Find documents with query parameters
    async fn find(
        &self,
        collection: &str,
        query_params: &QueryParams,
        skip: u64,
        limit: u64,
    ) -> AppResult<Vec<Document>>;

    /// Count documents matching query
    async fn count(&self, collection: &str, query_params: &QueryParams) -> AppResult<u64>;

    /// Create or update collection/table schema
    async fn create_collection(
        &self,
        collection_name: &str,
        schema: &Value,
        indexes: &[HashMap<String, Value>],
    ) -> AppResult<()>;

    /// Check if collection/table exists
    async fn collection_exists(&self, collection_name: &str) -> AppResult<bool>;

    /// Execute aggregation pipeline (for MongoDB) or equivalent complex query
    async fn aggregate(&self, collection: &str, pipeline: &[Value]) -> AppResult<Vec<Document>>;

    /// Health check for database connection
    async fn health_check(&self) -> AppResult<()>;

    /// Get database name
    fn database_name(&self) -> &str;

    /// Get database type
    fn database_type(&self) -> &str;
}

/// Factory for creating database adapters based on configuration
pub async fn create_database_adapter(
    database_type: &crate::config::DatabaseType,
    url: &str,
    database_name: Option<&str>,
    options: &HashMap<String, String>,
) -> AppResult<Box<dyn DatabaseAdapter>> {
    match database_type {
        crate::config::DatabaseType::MongoDB | crate::config::DatabaseType::DocumentDB => {
            let adapter = mongodb::MongoAdapter::new(url, database_name).await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "sql")]
        crate::config::DatabaseType::PostgreSQL => {
            let adapter = sql::PostgreSQLAdapter::new(url).await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "sql")]
        crate::config::DatabaseType::MySQL | crate::config::DatabaseType::MariaDB => {
            let adapter = sql::MySQLAdapter::new(url).await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "sql")]
        crate::config::DatabaseType::SQLite => {
            let adapter = sql::SQLiteAdapter::new(url).await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "redis")]
        crate::config::DatabaseType::Redis => {
            let adapter = redis::RedisAdapter::new(url).await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "elasticsearch")]
        crate::config::DatabaseType::Elasticsearch => {
            let adapter = elasticsearch::ElasticsearchAdapter::new(url).await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "dynamodb")]
        crate::config::DatabaseType::DynamoDB => {
            let adapter = dynamodb::DynamoDBAdapter::new(url, options).await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "odbc")]
        crate::config::DatabaseType::SQLServer => {
            let adapter = odbc::OdbcAdapter::new(url, database_name, "sqlserver").await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "odbc")]
        crate::config::DatabaseType::DB2 => {
            let adapter = odbc::OdbcAdapter::new(url, database_name, "db2").await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "odbc")]
        crate::config::DatabaseType::SapHana => {
            let adapter = odbc::OdbcAdapter::new(url, database_name, "saphana").await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "odbc")]
        crate::config::DatabaseType::Teradata => {
            let adapter = odbc::OdbcAdapter::new(url, database_name, "teradata").await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "odbc")]
        crate::config::DatabaseType::Snowflake => {
            let adapter = odbc::OdbcAdapter::new(url, database_name, "snowflake").await?;
            Ok(Box::new(adapter))
        }
        #[cfg(feature = "odbc")]
        crate::config::DatabaseType::Odbc => {
            let adapter = odbc::OdbcAdapter::new(url, database_name, "odbc").await?;
            Ok(Box::new(adapter))
        }
        _ => {
            return Err(crate::errors::AppError::bad_request(format!(
                "Database type {:?} is not yet implemented",
                database_type
            )));
        }
    }
}

/// Mock database adapter for testing
#[cfg(test)]
pub struct MockDatabaseAdapter {
    db_name: String,
}

#[cfg(test)]
impl MockDatabaseAdapter {
    pub fn new() -> Self {
        Self {
            db_name: "mock_test_db".to_string(),
        }
    }
}

#[cfg(test)]
#[async_trait::async_trait]
impl DatabaseAdapter for MockDatabaseAdapter {
    async fn get_by_id(&self, _collection: &str, _id: &str) -> AppResult<Option<Document>> {
        Ok(None)
    }

    async fn insert_one(&self, _collection: &str, _document: Document) -> AppResult<String> {
        Ok("mock_id".to_string())
    }

    async fn update_by_id(
        &self,
        _collection: &str,
        _id: &str,
        _update: Document,
    ) -> AppResult<Option<Document>> {
        Ok(None)
    }

    async fn delete_by_id(&self, _collection: &str, _id: &str) -> AppResult<bool> {
        Ok(true)
    }

    async fn find(
        &self,
        _collection: &str,
        _query_params: &QueryParams,
        _skip: u64,
        _limit: u64,
    ) -> AppResult<Vec<Document>> {
        Ok(Vec::new())
    }

    async fn count(&self, _collection: &str, _query_params: &QueryParams) -> AppResult<u64> {
        Ok(0)
    }

    async fn create_collection(
        &self,
        _collection_name: &str,
        _schema: &Value,
        _indexes: &[HashMap<String, Value>],
    ) -> AppResult<()> {
        Ok(())
    }

    async fn collection_exists(&self, _collection_name: &str) -> AppResult<bool> {
        Ok(true)
    }

    async fn aggregate(&self, _collection: &str, _pipeline: &[Value]) -> AppResult<Vec<Document>> {
        Ok(Vec::new())
    }

    async fn health_check(&self) -> AppResult<()> {
        Ok(())
    }

    fn database_name(&self) -> &str {
        &self.db_name
    }

    fn database_type(&self) -> &str {
        "mock"
    }
}