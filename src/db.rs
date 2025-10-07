use mongodb::{
    bson::{doc, Document as BsonDocument},
    options::{ClientOptions, CreateIndexOptions, IndexOptions},
    Client, Collection, Database as MongoDatabase, IndexModel,
};
use std::time::Duration;
use tracing::{info, warn};

use crate::{
    errors::{AppError, AppResult},
    models::collection::{CollectionDefinition, IndexDefinition, IndexType},
};

#[derive(Clone)]
pub struct Database {
    client: Client,
    db: MongoDatabase,
}

impl Database {
    pub async fn new(mongodb_url: &str) -> AppResult<Self> {
        // Parse connection options
        let mut client_options = ClientOptions::parse(mongodb_url).await?;
        
        // Set additional options
        client_options.app_name = Some("crud-service-rust".to_string());
        client_options.max_idle_time = Some(Duration::from_millis(0));
        client_options.server_selection_timeout = Some(Duration::from_secs(30));
        client_options.connect_timeout = Some(Duration::from_secs(10));

        // Create client and connect
        let client = Client::with_options(client_options)?;
        
        // Test the connection
        client
            .database("admin")
            .run_command(doc! {"ping": 1}, None)
            .await?;

        // Extract database name from URL
        let db_name = extract_database_name(mongodb_url)?;
        let db = client.database(&db_name);

        info!("Connected to MongoDB database: {}", db_name);

        Ok(Database { client, db })
    }

    pub fn collection(&self, name: &str) -> Collection<BsonDocument> {
        self.db.collection(name)
    }

    pub async fn create_indexes(&self, collection_def: &CollectionDefinition) -> AppResult<()> {
        let collection = self.collection(&collection_def.name);
        
        // Drop existing indexes except _id (if not starting with preserve_)
        // Handle case where collection doesn't exist yet
        match collection.list_index_names().await {
            Ok(existing_indexes) => {
                for index_name in existing_indexes {
                    if index_name != "_id_" && !index_name.starts_with("preserve_") {
                        match collection.drop_index(&index_name, None).await {
                            Ok(_) => info!("Dropped index: {}", index_name),
                            Err(e) => warn!("Failed to drop index {}: {}", index_name, e),
                        }
                    }
                }
            }
            Err(mongodb_error) => {
                // Check if this is a "namespace not found" error (collection doesn't exist)
                if let mongodb::error::ErrorKind::Command(ref cmd_error) = *mongodb_error.kind {
                    if cmd_error.code == 26 {  // NamespaceNotFound
                        info!("Collection {} doesn't exist yet, will be created with first document", collection_def.name);
                    } else {
                        return Err(mongodb_error.into());
                    }
                } else {
                    return Err(mongodb_error.into());
                }
            }
        }

        // Create new indexes
        let mut index_models = Vec::new();
        
        for index_def in &collection_def.indexes {
            let index_model = create_index_model(index_def)?;
            index_models.push(index_model);
        }

        if !index_models.is_empty() {
            // Creating indexes will implicitly create the collection if it doesn't exist
            match collection.create_indexes(index_models, None).await {
                Ok(_) => {
                    info!("Created {} indexes for collection {}", 
                        collection_def.indexes.len(), collection_def.name);
                }
                Err(mongodb_error) => {
                    // Check if this is a "namespace not found" error again
                    if let mongodb::error::ErrorKind::Command(ref cmd_error) = *mongodb_error.kind {
                        if cmd_error.code == 26 {  // NamespaceNotFound
                            warn!("Cannot create indexes for collection {} that doesn't exist. Indexes will be created when first document is inserted.", collection_def.name);
                        } else {
                            return Err(mongodb_error.into());
                        }
                    } else {
                        return Err(mongodb_error.into());
                    }
                }
            }
        }

        Ok(())
    }

    pub async fn health_check(&self) -> AppResult<bool> {
        match self.client
            .database("admin")
            .run_command(doc! {"ping": 1}, None)
            .await 
        {
            Ok(_) => Ok(true),
            Err(e) => {
                warn!("Health check failed: {}", e);
                Ok(false)
            }
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn database(&self) -> &MongoDatabase {
        &self.db
    }
}

fn extract_database_name(mongodb_url: &str) -> AppResult<String> {
    // Parse the MongoDB URL to extract the database name
    // Format: mongodb://[username:password@]host[:port]/database[?options]
    
    let url_parts: Vec<&str> = mongodb_url.split('/').collect();
    if url_parts.len() < 4 {
        return Err(AppError::Config(anyhow::anyhow!(
            "Invalid MongoDB URL format: missing database name"
        )));
    }

    let db_part = url_parts[3];
    let db_name = db_part.split('?').next().unwrap_or(db_part);
    
    if db_name.is_empty() {
        return Err(AppError::Config(anyhow::anyhow!(
            "Database name is empty in MongoDB URL"
        )));
    }

    Ok(db_name.to_string())
}

fn create_index_model(index_def: &IndexDefinition) -> AppResult<IndexModel> {
    let mut keys = BsonDocument::new();
    let mut options = IndexOptions::default();

    // Set index name
    options.name = Some(index_def.name.clone());

    // Set unique constraint
    if index_def.unique {
        options.unique = Some(true);
    }

    // Set TTL
    if let Some(expire_after) = index_def.expire_after_seconds {
        options.expire_after = Some(Duration::from_secs(expire_after as u64));
    }

    // Set partial filter expression
    if let Some(ref filter) = index_def.partial_filter_expression {
        let filter_doc: BsonDocument = serde_json::from_str(filter)
            .map_err(|e| AppError::bad_request(format!("Invalid partial filter expression: {}", e)))?;
        options.partial_filter_expression = Some(filter_doc);
    }

    match &index_def.index_type {
        IndexType::Normal => {
            // Create compound index from fields
            for field in &index_def.fields {
                keys.insert(&field.name, field.order);
            }
        }
        IndexType::Text => {
            // Create text index
            for field in &index_def.fields {
                keys.insert(&field.name, "text");
            }
            
            // Set text index weights if provided
            if let Some(ref weights) = index_def.weights {
                let weights_doc: BsonDocument = weights
                    .iter()
                    .map(|(k, v)| (k.clone(), bson::Bson::Int32(*v)))
                    .collect();
                options.weights = Some(weights_doc);
            }
        }
        IndexType::Geo => {
            // Create 2dsphere index for geospatial data
            if let Some(ref field) = index_def.field {
                keys.insert(field, "2dsphere");
            } else if !index_def.fields.is_empty() {
                keys.insert(&index_def.fields[0].name, "2dsphere");
            } else {
                return Err(AppError::bad_request(
                    "Geo index requires either 'field' or 'fields' to be specified"
                ));
            }
        }
        IndexType::Hashed => {
            // Create hashed index
            if !index_def.fields.is_empty() {
                keys.insert(&index_def.fields[0].name, "hashed");
            } else {
                return Err(AppError::bad_request(
                    "Hashed index requires at least one field"
                ));
            }
        }
    }

    Ok(IndexModel::builder()
        .keys(keys)
        .options(options)
        .build())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_database_name() {
        // Test valid URLs
        assert_eq!(
            extract_database_name("mongodb://localhost:27017/testdb").unwrap(),
            "testdb"
        );
        
        assert_eq!(
            extract_database_name("mongodb://user:pass@localhost:27017/mydb?authSource=admin").unwrap(),
            "mydb"
        );

        // Test invalid URLs
        assert!(extract_database_name("mongodb://localhost:27017/").is_err());
        assert!(extract_database_name("mongodb://localhost:27017").is_err());
        assert!(extract_database_name("invalid-url").is_err());
    }

    #[test]
    fn test_create_index_model() {
        let index_def = IndexDefinition {
            name: "test_index".to_string(),
            index_type: IndexType::Normal,
            unique: true,
            fields: vec![
                crate::models::collection::IndexField {
                    name: "field1".to_string(),
                    order: 1,
                }
            ],
            field: None,
            weights: None,
            expire_after_seconds: None,
            use_partial_filter: false,
            partial_filter_expression: None,
        };

        let model = create_index_model(&index_def).unwrap();
        assert!(model.options.is_some());
        
        let options = model.options.unwrap();
        assert_eq!(options.name, Some("test_index".to_string()));
        assert_eq!(options.unique, Some(true));
    }
}