use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::sleep;

/// Test utilities for database integration tests
pub struct TestUtils;

impl TestUtils {
    /// Create a test schema for users collection
    pub fn user_schema() -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 100
                },
                "email": {
                    "type": "string",
                    "format": "email",
                    "maxLength": 255
                },
                "age": {
                    "type": "integer",
                    "minimum": 0,
                    "maximum": 150
                },
                "active": {
                    "type": "boolean",
                    "default": true
                },
                "tags": {
                    "type": "array",
                    "items": {
                        "type": "string"
                    }
                },
                "profile": {
                    "type": "object",
                    "properties": {
                        "bio": {"type": "string"},
                        "website": {"type": "string", "format": "uri"}
                    }
                },
                "metadata": {
                    "type": "object",
                    "additionalProperties": true
                }
            },
            "required": ["name", "email"],
            "additionalProperties": false
        })
    }

    /// Create a test schema for products collection
    pub fn product_schema() -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 200
                },
                "description": {
                    "type": "string",
                    "maxLength": 1000
                },
                "price": {
                    "type": "number",
                    "minimum": 0
                },
                "currency": {
                    "type": "string",
                    "enum": ["USD", "EUR", "GBP", "JPY"]
                },
                "category": {
                    "type": "string"
                },
                "tags": {
                    "type": "array",
                    "items": {
                        "type": "string"
                    }
                },
                "inStock": {
                    "type": "boolean",
                    "default": true
                },
                "specifications": {
                    "type": "object",
                    "additionalProperties": true
                }
            },
            "required": ["name", "price", "currency"],
            "additionalProperties": false
        })
    }

    /// Create indexes for user collection
    pub fn user_indexes() -> Vec<HashMap<String, Value>> {
        vec![
            {
                let mut index = HashMap::new();
                index.insert("keys".to_string(), json!({"email": 1}));
                index.insert("unique".to_string(), json!(true));
                index.insert("name".to_string(), json!("email_unique"));
                index
            },
            {
                let mut index = HashMap::new();
                index.insert("keys".to_string(), json!({"name": 1}));
                index.insert("name".to_string(), json!("name_index"));
                index
            },
            {
                let mut index = HashMap::new();
                index.insert("keys".to_string(), json!({"age": 1, "active": 1}));
                index.insert("name".to_string(), json!("age_active_compound"));
                index
            }
        ]
    }

    /// Create indexes for product collection
    pub fn product_indexes() -> Vec<HashMap<String, Value>> {
        vec![
            {
                let mut index = HashMap::new();
                index.insert("keys".to_string(), json!({"name": 1}));
                index.insert("name".to_string(), json!("name_index"));
                index
            },
            {
                let mut index = HashMap::new();
                index.insert("keys".to_string(), json!({"category": 1, "price": 1}));
                index.insert("name".to_string(), json!("category_price_compound"));
                index
            },
            {
                let mut index = HashMap::new();
                index.insert("keys".to_string(), json!({"price": 1}));
                index.insert("name".to_string(), json!("price_index"));
                index
            }
        ]
    }

    /// Wait for database to be ready
    pub async fn wait_for_database_ready(
        adapter: &Box<dyn crud_service_rust::database::DatabaseAdapter>,
        max_retries: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for attempt in 1..=max_retries {
            match adapter.health_check().await {
                Ok(()) => {
                    println!("    Database ready after {} attempt(s)", attempt);
                    return Ok(());
                }
                Err(e) => {
                    if attempt < max_retries {
                        println!("    Database not ready (attempt {}), retrying...", attempt);
                        sleep(Duration::from_secs(2)).await;
                    } else {
                        return Err(format!("Database not ready after {} attempts: {}", max_retries, e).into());
                    }
                }
            }
        }
        Ok(())
    }

    /// Clean up test collections
    pub async fn cleanup_test_collections(
        adapter: &Box<dyn crud_service_rust::database::DatabaseAdapter>,
        collections: &[&str],
    ) -> Result<(), Box<dyn std::error::Error>> {
        for collection in collections {
            if adapter.collection_exists(collection).await? {
                // Note: drop_collection method would need to be added to DatabaseAdapter trait
                println!("    Collection {} exists, should be cleaned up", collection);
            }
        }
        Ok(())
    }

    /// Create comprehensive test data
    pub fn create_test_users_data(count: usize) -> Vec<HashMap<String, Value>> {
        let mut users = Vec::new();
        
        for i in 0..count {
            let mut user = HashMap::new();
            user.insert("name".to_string(), json!(format!("User {}", i)));
            user.insert("email".to_string(), json!(format!("user{}@example.com", i)));
            user.insert("age".to_string(), json!(25 + (i % 30) as i32));
            user.insert("active".to_string(), json!(i % 2 == 0));
            user.insert("tags".to_string(), json!(vec![
                format!("tag{}", i % 3),
                "test".to_string()
            ]));
            user.insert("profile".to_string(), json!({
                "bio": format!("Biography for user {}", i),
                "website": format!("https://user{}.example.com", i)
            }));
            user.insert("metadata".to_string(), json!({
                "generation": "test",
                "batch": i / 10,
                "priority": i % 5
            }));
            
            users.push(user);
        }
        
        users
    }

    /// Create comprehensive test products data
    pub fn create_test_products_data(count: usize) -> Vec<HashMap<String, Value>> {
        let mut products = Vec::new();
        let categories = vec!["Electronics", "Clothing", "Books", "Home", "Sports"];
        let currencies = vec!["USD", "EUR", "GBP", "JPY"];
        
        for i in 0..count {
            let mut product = HashMap::new();
            product.insert("name".to_string(), json!(format!("Product {}", i)));
            product.insert("description".to_string(), json!(format!("Description for product {}", i)));
            product.insert("price".to_string(), json!((i as f64 + 1.0) * 10.99));
            product.insert("currency".to_string(), json!(currencies[i % currencies.len()]));
            product.insert("category".to_string(), json!(categories[i % categories.len()]));
            product.insert("tags".to_string(), json!(vec![
                categories[i % categories.len()].to_lowercase(),
                "test".to_string()
            ]));
            product.insert("inStock".to_string(), json!(i % 3 != 0));
            product.insert("specifications".to_string(), json!({
                "weight": format!("{} kg", (i % 10) + 1),
                "color": format!("Color{}", i % 8),
                "material": if i % 2 == 0 { "Metal" } else { "Plastic" }
            }));
            
            products.push(product);
        }
        
        products
    }

    /// Get environment variables for test databases
    pub fn get_test_database_urls() -> HashMap<String, String> {
        let mut urls = HashMap::new();
        
        // Default test URLs if not set
        if let Ok(url) = std::env::var("MONGODB_URL") {
            urls.insert("mongodb".to_string(), url);
        } else {
            urls.insert("mongodb".to_string(), "mongodb://admin:password@localhost:27017/crud_test?authSource=admin".to_string());
        }
        
        if let Ok(url) = std::env::var("POSTGRESQL_URL") {
            urls.insert("postgresql".to_string(), url);
        } else {
            urls.insert("postgresql".to_string(), "postgresql://postgres:password@localhost:5432/crud_test".to_string());
        }
        
        if let Ok(url) = std::env::var("MYSQL_URL") {
            urls.insert("mysql".to_string(), url);
        } else {
            urls.insert("mysql".to_string(), "mysql://root:password@localhost:3306/crud_test".to_string());
        }
        
        if let Ok(url) = std::env::var("MARIADB_URL") {
            urls.insert("mariadb".to_string(), url);
        } else {
            urls.insert("mariadb".to_string(), "mysql://root:password@localhost:3307/crud_test".to_string());
        }
        
        if let Ok(url) = std::env::var("REDIS_URL") {
            urls.insert("redis".to_string(), url);
        } else {
            urls.insert("redis".to_string(), "redis://:password@localhost:6379".to_string());
        }
        
        if let Ok(url) = std::env::var("ELASTICSEARCH_URL") {
            urls.insert("elasticsearch".to_string(), url);
        } else {
            urls.insert("elasticsearch".to_string(), "http://elastic:password@localhost:9200".to_string());
        }
        
        if let Ok(url) = std::env::var("SQLSERVER_URL") {
            urls.insert("sqlserver".to_string(), url);
        } else {
            urls.insert("sqlserver".to_string(), "DRIVER={ODBC Driver 18 for SQL Server};SERVER=localhost,1433;DATABASE=crud_test;UID=sa;PWD=Password123!;TrustServerCertificate=yes".to_string());
        }
        
        urls
    }

    /// Validate document structure after CRUD operations
    pub fn validate_document_structure(doc: &crud_service_rust::models::document::Document) -> Result<(), String> {
        // Check required metadata fields
        if doc.creator_id.is_empty() {
            return Err("Document missing creator_id".to_string());
        }
        
        // DateTime fields are always populated, so we just validate they exist
        // (which they always do since they're not Option types)
        
        if doc.updater_id.is_empty() {
            return Err("Document missing updater_id".to_string());
        }
        
        // Check state is valid
        match doc.state {
            crud_service_rust::models::document::DocumentState::Draft |
            crud_service_rust::models::document::DocumentState::Public |
            crud_service_rust::models::document::DocumentState::Trash |
            crud_service_rust::models::document::DocumentState::Deleted => {},
        }
        
        Ok(())
    }

    /// Performance test helper
    pub async fn measure_operation<F, T>(operation: F) -> (T, Duration)
    where
        F: std::future::Future<Output = T>,
    {
        let start = std::time::Instant::now();
        let result = operation.await;
        let duration = start.elapsed();
        (result, duration)
    }
}