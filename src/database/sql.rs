use crate::database::DatabaseAdapter;
use crate::errors::{AppError, AppResult};
use crate::models::document::{Document, DocumentState};
use crate::models::query::QueryParams;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{postgres::PgPoolOptions, Pool, Postgres, Row};
use std::collections::HashMap;
use uuid::Uuid;

pub struct PostgreSQLAdapter {
    pool: Pool<Postgres>,
    database_name: String,
}

impl PostgreSQLAdapter {
    pub async fn new(database_url: &str) -> AppResult<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to connect to PostgreSQL: {}", e)))?;

        // Extract database name from URL
        let database_name = extract_database_name_from_url(database_url)?;

        Ok(PostgreSQLAdapter { pool, database_name })
    }

    /// Convert Document to SQL INSERT statement
    fn document_to_insert_sql(&self, table_name: &str, document: &Document) -> (String, Vec<Value>) {
        let mut columns = Vec::new();
        let mut placeholders = Vec::new();
        let mut values = Vec::new();

        for (key, value) in &document.data {
            columns.push(format!("\"{}\"", key));
            placeholders.push(format!("${}", values.len() + 1));
            values.push(value.clone());
        }

        let sql = format!(
            "INSERT INTO \"{}\" ({}) VALUES ({}) RETURNING id",
            table_name,
            columns.join(", "),
            placeholders.join(", ")
        );

        (sql, values)
    }

    /// Convert QueryParams to SQL WHERE clause
    fn build_where_clause(&self, query_params: &QueryParams) -> (String, Vec<Value>) {
        let mut conditions = Vec::new();
        let mut values = Vec::new();

        // Add filter conditions
        for (key, value) in &query_params.filters {
            conditions.push(format!("\"{}\" = ${}", key, values.len() + 1));
            values.push(value.clone());
        }

        // Add state filter (always exclude deleted unless explicitly requested)
        if !query_params.filters.contains_key("__STATE__") {
            conditions.push(format!("\"__STATE__\" != ${}", values.len() + 1));
            values.push(Value::String("DELETED".to_string()));
        }

        let where_clause = if conditions.is_empty() {
            "WHERE 1=1".to_string()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        (where_clause, values)
    }

    /// Convert SortOptions to SQL ORDER BY clause
    fn build_order_clause(&self, query_params: &QueryParams) -> String {
        if let Some(ref sort) = query_params.sort {
            let order_items: Vec<String> = sort
                .iter()
                .map(|(field, direction)| {
                    let dir = if *direction > 0 { "ASC" } else { "DESC" };
                    format!("\"{}\" {}", field, dir)
                })
                .collect();
            format!("ORDER BY {}", order_items.join(", "))
        } else {
            "ORDER BY \"createdAt\" DESC".to_string()
        }
    }

    /// Convert SQL row to Document
    fn row_to_document(&self, row: &sqlx::postgres::PgRow) -> AppResult<Document> {
        let mut data = HashMap::new();

        // Get all column names and values
        for (i, column) in row.columns().iter().enumerate() {
            let column_name = column.name();
            
            // Handle different PostgreSQL types
            let value: Value = match column.type_info().name() {
                "TEXT" | "VARCHAR" => {
                    if let Ok(v) = row.try_get::<String, _>(i) {
                        Value::String(v)
                    } else {
                        Value::Null
                    }
                }
                "INT4" | "INT8" => {
                    if let Ok(v) = row.try_get::<i64, _>(i) {
                        Value::Number(serde_json::Number::from(v))
                    } else {
                        Value::Null
                    }
                }
                "BOOL" => {
                    if let Ok(v) = row.try_get::<bool, _>(i) {
                        Value::Bool(v)
                    } else {
                        Value::Null
                    }
                }
                "JSONB" | "JSON" => {
                    if let Ok(v) = row.try_get::<Value, _>(i) {
                        v
                    } else {
                        Value::Null
                    }
                }
                "TIMESTAMPTZ" => {
                    if let Ok(v) = row.try_get::<DateTime<Utc>, _>(i) {
                        Value::String(v.to_rfc3339())
                    } else {
                        Value::Null
                    }
                }
                _ => {
                    // Try to get as string for unknown types
                    if let Ok(v) = row.try_get::<String, _>(i) {
                        Value::String(v)
                    } else {
                        Value::Null
                    }
                }
            };

            data.insert(column_name.to_string(), value);
        }

        Ok(Document::new(data))
    }
}

#[async_trait]
impl DatabaseAdapter for PostgreSQLAdapter {
    async fn get_by_id(&self, table_name: &str, id: &str) -> AppResult<Option<Document>> {
        let sql = format!(
            "SELECT * FROM \"{}\" WHERE \"_id\" = $1 AND \"__STATE__\" != 'DELETED'",
            table_name
        );

        let row = sqlx::query(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to query PostgreSQL: {}", e)))?;

        if let Some(row) = row {
            Ok(Some(self.row_to_document(&row)?))
        } else {
            Ok(None)
        }
    }

    async fn insert_one(&self, table_name: &str, mut document: Document) -> AppResult<String> {
        // Ensure required fields
        let now = Utc::now();
        let id = Uuid::new_v4().to_string();

        document.data.insert("_id".to_string(), Value::String(id.clone()));
        document.data.insert("createdAt".to_string(), Value::String(now.to_rfc3339()));
        document.data.insert("updatedAt".to_string(), Value::String(now.to_rfc3339()));
        document.data.insert("__STATE__".to_string(), Value::String("DRAFT".to_string()));

        let (sql, values) = self.document_to_insert_sql(table_name, &document);

        let mut query = sqlx::query(&sql);
        for value in values {
            query = match value {
                Value::String(s) => query.bind(s),
                Value::Number(n) => {
                    if let Some(i) = n.as_i64() {
                        query.bind(i)
                    } else if let Some(f) = n.as_f64() {
                        query.bind(f)
                    } else {
                        query.bind(n.to_string())
                    }
                }
                Value::Bool(b) => query.bind(b),
                Value::Array(_) | Value::Object(_) => query.bind(value),
                Value::Null => query.bind(None::<String>),
            };
        }

        query
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to insert into PostgreSQL: {}", e)))?;

        Ok(id)
    }

    async fn update_by_id(
        &self,
        table_name: &str,
        id: &str,
        mut update: Document,
    ) -> AppResult<Option<Document>> {
        // Add updatedAt timestamp
        let now = Utc::now();
        update.data.insert("updatedAt".to_string(), Value::String(now.to_rfc3339()));

        let mut set_clauses = Vec::new();
        let mut values = Vec::new();

        for (key, value) in &update.data {
            if key != "_id" {
                set_clauses.push(format!("\"{}\" = ${}", key, values.len() + 1));
                values.push(value.clone());
            }
        }

        if set_clauses.is_empty() {
            return Ok(None);
        }

        values.push(Value::String(id.to_string()));

        let sql = format!(
            "UPDATE \"{}\" SET {} WHERE \"_id\" = ${} AND \"__STATE__\" != 'DELETED' RETURNING *",
            table_name,
            set_clauses.join(", "),
            values.len()
        );

        let mut query = sqlx::query(&sql);
        for value in values {
            query = match value {
                Value::String(s) => query.bind(s),
                Value::Number(n) => {
                    if let Some(i) = n.as_i64() {
                        query.bind(i)
                    } else if let Some(f) = n.as_f64() {
                        query.bind(f)
                    } else {
                        query.bind(n.to_string())
                    }
                }
                Value::Bool(b) => query.bind(b),
                Value::Array(_) | Value::Object(_) => query.bind(value),
                Value::Null => query.bind(None::<String>),
            };
        }

        let row = query
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to update PostgreSQL: {}", e)))?;

        if let Some(row) = row {
            Ok(Some(self.row_to_document(&row)?))
        } else {
            Ok(None)
        }
    }

    async fn delete_by_id(&self, table_name: &str, id: &str) -> AppResult<bool> {
        let now = Utc::now();
        let sql = format!(
            "UPDATE \"{}\" SET \"__STATE__\" = 'DELETED', \"updatedAt\" = $1 WHERE \"_id\" = $2 AND \"__STATE__\" != 'DELETED'",
            table_name
        );

        let result = sqlx::query(&sql)
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to delete from PostgreSQL: {}", e)))?;

        Ok(result.rows_affected() > 0)
    }

    async fn find(
        &self,
        table_name: &str,
        query_params: &QueryParams,
        skip: u64,
        limit: u64,
    ) -> AppResult<Vec<Document>> {
        let (where_clause, where_values) = self.build_where_clause(query_params);
        let order_clause = self.build_order_clause(query_params);

        let sql = format!(
            "SELECT * FROM \"{}\" {} {} LIMIT {} OFFSET {}",
            table_name, where_clause, order_clause, limit, skip
        );

        let mut query = sqlx::query(&sql);
        for value in where_values {
            query = match value {
                Value::String(s) => query.bind(s),
                Value::Number(n) => {
                    if let Some(i) = n.as_i64() {
                        query.bind(i)
                    } else if let Some(f) = n.as_f64() {
                        query.bind(f)
                    } else {
                        query.bind(n.to_string())
                    }
                }
                Value::Bool(b) => query.bind(b),
                Value::Array(_) | Value::Object(_) => query.bind(value),
                Value::Null => query.bind(None::<String>),
            };
        }

        let rows = query
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to query PostgreSQL: {}", e)))?;

        let mut documents = Vec::new();
        for row in rows {
            documents.push(self.row_to_document(&row)?);
        }

        Ok(documents)
    }

    async fn count(&self, table_name: &str, query_params: &QueryParams) -> AppResult<u64> {
        let (where_clause, where_values) = self.build_where_clause(query_params);

        let sql = format!("SELECT COUNT(*) FROM \"{}\" {}", table_name, where_clause);

        let mut query = sqlx::query(&sql);
        for value in where_values {
            query = match value {
                Value::String(s) => query.bind(s),
                Value::Number(n) => {
                    if let Some(i) = n.as_i64() {
                        query.bind(i)
                    } else if let Some(f) = n.as_f64() {
                        query.bind(f)
                    } else {
                        query.bind(n.to_string())
                    }
                }
                Value::Bool(b) => query.bind(b),
                Value::Array(_) | Value::Object(_) => query.bind(value),
                Value::Null => query.bind(None::<String>),
            };
        }

        let row = query
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to count PostgreSQL: {}", e)))?;

        let count: i64 = row.get(0);
        Ok(count as u64)
    }

    async fn create_collection(
        &self,
        table_name: &str,
        schema: &Value,
        indexes: &[HashMap<String, Value>],
    ) -> AppResult<()> {
        // Create table with basic CRUD schema
        let create_table_sql = format!(
            r#"
            CREATE TABLE IF NOT EXISTS "{}" (
                "_id" TEXT PRIMARY KEY,
                "creatorId" TEXT,
                "createdAt" TIMESTAMPTZ DEFAULT NOW(),
                "updaterId" TEXT,
                "updatedAt" TIMESTAMPTZ DEFAULT NOW(),
                "__STATE__" TEXT DEFAULT 'DRAFT' CHECK ("__STATE__" IN ('DRAFT', 'PUBLIC', 'TRASH', 'DELETED')),
                "data" JSONB DEFAULT '{{}}'
            )
            "#,
            table_name
        );

        sqlx::query(&create_table_sql)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                AppError::DatabaseError(format!("Failed to create table in PostgreSQL: {}", e))
            })?;

        // Create indexes
        for index in indexes {
            if let Some(fields) = index.get("fields") {
                if let Value::Object(field_map) = fields {
                    let mut index_columns = Vec::new();
                    for (field, _) in field_map {
                        if field == "_id" {
                            continue; // Already indexed as primary key
                        }
                        index_columns.push(format!("\"{}\"", field));
                    }

                    if !index_columns.is_empty() {
                        let index_name = format!("idx_{}_{}", table_name, index_columns.join("_"));
                        let index_sql = format!(
                            "CREATE INDEX IF NOT EXISTS \"{}\" ON \"{}\" ({})",
                            index_name,
                            table_name,
                            index_columns.join(", ")
                        );

                        sqlx::query(&index_sql)
                            .execute(&self.pool)
                            .await
                            .map_err(|e| {
                                AppError::DatabaseError(format!(
                                    "Failed to create index in PostgreSQL: {}",
                                    e
                                ))
                            })?;
                    }
                }
            }
        }

        Ok(())
    }

    async fn collection_exists(&self, table_name: &str) -> AppResult<bool> {
        let sql = "SELECT EXISTS (SELECT FROM information_schema.tables WHERE table_name = $1)";

        let row = sqlx::query(sql)
            .bind(table_name)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| {
                AppError::DatabaseError(format!("Failed to check table existence in PostgreSQL: {}", e))
            })?;

        let exists: bool = row.get(0);
        Ok(exists)
    }

    async fn aggregate(&self, table_name: &str, pipeline: &[Value]) -> AppResult<Vec<Document>> {
        // For PostgreSQL, we need to convert MongoDB aggregation pipeline to SQL
        // This is a simplified implementation - complex pipelines would need more work
        
        // For now, just return basic find all
        let sql = format!("SELECT * FROM \"{}\" WHERE \"__STATE__\" != 'DELETED'", table_name);
        
        let rows = sqlx::query(&sql)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to aggregate PostgreSQL: {}", e)))?;

        let mut documents = Vec::new();
        for row in rows {
            documents.push(self.row_to_document(&row)?);
        }

        Ok(documents)
    }

    async fn health_check(&self) -> AppResult<()> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("PostgreSQL health check failed: {}", e)))?;

        Ok(())
    }

    fn database_name(&self) -> &str {
        &self.database_name
    }

    fn database_type(&self) -> &str {
        "postgresql"
    }
}

pub struct MySQLAdapter {
    // Similar implementation for MySQL
}

pub struct SQLiteAdapter {
    // Similar implementation for SQLite
}

fn extract_database_name_from_url(url: &str) -> AppResult<String> {
    // Parse PostgreSQL URL to extract database name
    // Format: postgresql://user:password@host:port/database_name
    let url_parts: Vec<&str> = url.split('/').collect();
    if url_parts.len() < 4 {
        return Err(AppError::bad_request(
            "Invalid PostgreSQL URL format".to_string(),
        ));
    }

    let db_part = url_parts[3];
    let db_name = db_part.split('?').next().unwrap_or(db_part);

    if db_name.is_empty() {
        return Err(AppError::bad_request(
            "Database name not found in PostgreSQL URL".to_string(),
        ));
    }

    Ok(db_name.to_string())
}