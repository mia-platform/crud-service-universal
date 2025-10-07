use crate::database::DatabaseAdapter;
use crate::db::Database;
use crate::errors::AppResult;
use crate::models::document::Document;
use crate::models::query::QueryParams;
use async_trait::async_trait;
use bson::{doc, oid::ObjectId, Bson, Document as BsonDocument};
use chrono::Utc;
use serde_json::Value;
use std::collections::HashMap;

pub struct MongoAdapter {
    database: Database,
    database_name: String,
}

impl MongoAdapter {
    pub async fn new(url: &str, database_name: Option<&str>) -> AppResult<Self> {
        let database = Database::new(url).await?;
        
        // Extract database name from URL if not provided
        let db_name = if let Some(name) = database_name {
            name.to_string()
        } else {
            extract_database_name_from_url(url)?
        };

        Ok(MongoAdapter {
            database,
            database_name: db_name,
        })
    }
}

#[async_trait]
impl DatabaseAdapter for MongoAdapter {
    async fn get_by_id(&self, collection: &str, id: &str) -> AppResult<Option<Document>> {
        let collection = self.database.collection(collection);
        
        // Try to parse as ObjectId first, then as string
        let filter = if let Ok(object_id) = ObjectId::parse_str(id) {
            doc! { "_id": object_id }
        } else {
            doc! { "_id": id }
        };
        
        let doc = collection.find_one(filter, None).await?;
        
        if let Some(bson_doc) = doc {
            let document = Document::from_bson(bson_doc)?;
            Ok(Some(document))
        } else {
            Ok(None)
        }
    }

    async fn insert_one(&self, collection: &str, document: Document) -> AppResult<String> {
        let collection = self.database.collection(collection);
        let bson_doc = document.to_bson()?;
        
        let result = collection.insert_one(bson_doc, None).await?;
        
        // Extract ObjectId and return as hex string
        if let mongodb::bson::Bson::ObjectId(object_id) = result.inserted_id {
            Ok(object_id.to_hex())
        } else {
            Ok(result.inserted_id.to_string())
        }
    }

    async fn update_by_id(
        &self,
        collection: &str,
        id: &str,
        update: Document,
    ) -> AppResult<Option<Document>> {
        let collection = self.database.collection(collection);
        
        // Try to parse as ObjectId first, then as string
        let filter = if let Ok(object_id) = ObjectId::parse_str(id) {
            doc! { "_id": object_id }
        } else {
            doc! { "_id": id }
        };
        
        let update_doc = doc! { "$set": update.to_bson()? };
        let options = mongodb::options::FindOneAndUpdateOptions::builder()
            .return_document(mongodb::options::ReturnDocument::After)
            .build();
            
        let result = collection.find_one_and_update(filter, update_doc, options).await?;
        
        if let Some(bson_doc) = result {
            let document = Document::from_bson(bson_doc)?;
            Ok(Some(document))
        } else {
            Ok(None)
        }
    }

    async fn delete_by_id(&self, collection: &str, id: &str) -> AppResult<bool> {
        let collection = self.database.collection(collection);
        
        // Try to parse as ObjectId first, then as string
        let filter = if let Ok(object_id) = ObjectId::parse_str(id) {
            doc! { "_id": object_id }
        } else {
            doc! { "_id": id }
        };
        
        // Soft delete by setting __STATE__ to DELETED
        let update_doc = doc! { 
            "$set": { 
                "__STATE__": "DELETED",
                "updatedAt": chrono::Utc::now()
            } 
        };
        
        let result = collection.update_one(filter, update_doc, None).await?;
        Ok(result.modified_count > 0)
    }

    async fn find(
        &self,
        collection: &str,
        query_params: &QueryParams,
        skip: u64,
        limit: u64,
    ) -> AppResult<Vec<Document>> {
        let collection = self.database.collection(collection);
        
        let filter = query_params.build_filter()?;
        let mut find_options = query_params.to_find_options();
        
        // Override skip and limit from parameters
        find_options.skip = Some(skip);
        find_options.limit = Some(limit as i64);
        
        let mut cursor = collection.find(filter, find_options).await?;
        let mut documents = Vec::new();
        
        while cursor.advance().await? {
            let bson_doc = cursor.current();
            // Convert RawDocument to BsonDocument
            let bson_document: BsonDocument = bson_doc.try_into()?;
            let document = Document::from_bson(bson_document)?;
            documents.push(document);
        }
        
        Ok(documents)
    }

    async fn count(&self, collection: &str, query_params: &QueryParams) -> AppResult<u64> {
        let collection = self.database.collection(collection);
        let filter = query_params.build_filter()?;
        let count = collection.count_documents(filter, None).await?;
        Ok(count)
    }

    async fn create_collection(
        &self,
        collection_name: &str,
        schema: &Value,
        indexes: &[HashMap<String, Value>],
    ) -> AppResult<()> {
        // MongoDB creates collections automatically on first insert
        // Here we'll create the indexes
        let collection = self.database.collection(collection_name);
        
        let mut index_models = Vec::new();
        for index in indexes {
            if let Some(fields) = index.get("keys") {
                let keys = mongodb::bson::to_document(fields)?;
                let index_model = mongodb::IndexModel::builder()
                    .keys(keys)
                    .build();
                index_models.push(index_model);
            }
        }
        
        if !index_models.is_empty() {
            collection.create_indexes(index_models, None).await?;
        }
        
        Ok(())
    }

    async fn collection_exists(&self, collection_name: &str) -> AppResult<bool> {
        let collection_names = self.database.database().list_collection_names(None).await?;
        Ok(collection_names.contains(&collection_name.to_string()))
    }

    async fn aggregate(&self, collection: &str, pipeline: &[Value]) -> AppResult<Vec<Document>> {
        let collection = self.database.collection(collection);
        
        // Convert JSON pipeline to BSON documents
        let bson_pipeline: Result<Vec<BsonDocument>, _> = pipeline
            .iter()
            .map(|stage| mongodb::bson::to_document(stage))
            .collect();
        let bson_pipeline = bson_pipeline?;
        
        let mut cursor = collection.aggregate(bson_pipeline, None).await?;
        let mut documents = Vec::new();
        
        while cursor.advance().await? {
            let bson_doc = cursor.current();
            // Convert RawDocument to BsonDocument
            let bson_document: BsonDocument = bson_doc.try_into()?;
            let document = Document::from_bson(bson_document)?;
            documents.push(document);
        }
        
        Ok(documents)
    }

    async fn health_check(&self) -> AppResult<()> {
        // Ping the database
        self.database.client()
            .database("admin")
            .run_command(doc! { "ping": 1 }, None)
            .await?;
        Ok(())
    }

    fn database_name(&self) -> &str {
        &self.database_name
    }

    fn database_type(&self) -> &str {
        "mongodb"
    }
}

fn extract_database_name_from_url(url: &str) -> AppResult<String> {
    // Simple URL parsing to extract database name
    let url_parts: Vec<&str> = url.split('/').collect();
    if url_parts.len() < 4 {
        return Err(crate::errors::AppError::bad_request(
            "Invalid MongoDB URL format".to_string(),
        ));
    }

    let db_part = url_parts[3];
    let db_name = db_part.split('?').next().unwrap_or(db_part);

    if db_name.is_empty() {
        return Err(crate::errors::AppError::bad_request(
            "Database name not found in MongoDB URL".to_string(),
        ));
    }

    Ok(db_name.to_string())
}