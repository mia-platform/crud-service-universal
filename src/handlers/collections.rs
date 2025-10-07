use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;
use std::collections::HashMap;
use utoipa::OpenApi;

use crate::{
    errors::{AppError, AppResult},
    models::{
        api::{ApiResponse, BulkResponse, CountResponse, ListResponse},
        collection::CollectionDefinition,
        document::{Document, DocumentState},
        query::QueryParams,
    },
    services::AppState,
};

/// Get all available collections
#[utoipa::path(
    get,
    path = "/collections",
    tag = "collections",
    responses(
        (status = 200, description = "List of collections", body = Vec<CollectionDefinition>)
    )
)]
pub async fn get_collections(
    State(state): State<AppState>,
) -> AppResult<Json<Vec<CollectionDefinition>>> {
    Ok(Json(state.collections.as_ref().clone()))
}

/// Create a new document in a collection
#[utoipa::path(
    post,
    path = "/{collection}",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name")
    ),
    request_body = HashMap<String, serde_json::Value>,
    responses(
        (status = 201, description = "Document created", body = Document),
        (status = 400, description = "Invalid request")
    )
)]
pub async fn create_document(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> AppResult<(StatusCode, Json<ApiResponse<Document>>)> {
    use mongodb::bson::oid::ObjectId;
    
    // Find collection definition
    let collection_def = state
        .find_collection(&collection_name)
        .ok_or_else(|| AppError::not_found(format!("Collection '{}' not found", collection_name)))?;

    // Create document with system user ID (in real implementation, extract from auth middleware)
    let mut document = Document::new("system".to_string(), payload);
    
    // Convert to BSON and insert into MongoDB
    let bson_doc = document.to_bson()
        .map_err(|e| AppError::bad_request(format!("Failed to convert document to BSON: {}", e)))?;
    
    let collection = state.database.collection(&collection_name);
    let result = collection.insert_one(bson_doc, None).await
        .map_err(|e| AppError::internal(format!("Failed to insert document: {}", e)))?;
    
    // Set the generated ID on the document
    if let Some(inserted_id) = result.inserted_id.as_object_id() {
        document.id = Some(inserted_id);
    }
    
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::new(document)),
    ))
}

/// Get a document by ID
#[utoipa::path(
    get,
    path = "/{collection}/{id}",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name"),
        ("id" = String, Path, description = "Document ID")
    ),
    responses(
        (status = 200, description = "Document found", body = Document),
        (status = 404, description = "Document not found")
    )
)]
pub async fn get_document(
    State(state): State<AppState>,
    Path((collection_name, document_id)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Document>>> {
    // Find collection definition
    let collection_def = state
        .find_collection(&collection_name)
        .ok_or_else(|| AppError::not_found(format!("Collection '{}' not found", collection_name)))?;

    // TODO: Implement document retrieval logic
    Err(AppError::not_found("Document not found"))
}

/// Update a document by ID
#[utoipa::path(
    patch,
    path = "/{collection}/{id}",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name"),
        ("id" = String, Path, description = "Document ID")
    ),
    request_body = HashMap<String, serde_json::Value>,
    responses(
        (status = 200, description = "Document updated", body = Document),
        (status = 404, description = "Document not found")
    )
)]
pub async fn update_document(
    State(state): State<AppState>,
    Path((collection_name, document_id)): Path<(String, String)>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> AppResult<Json<ApiResponse<Document>>> {
    // TODO: Implement document update logic
    Err(AppError::not_found("Document not found"))
}

/// Delete a document by ID
#[utoipa::path(
    delete,
    path = "/{collection}/{id}",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name"),
        ("id" = String, Path, description = "Document ID")
    ),
    responses(
        (status = 200, description = "Document deleted"),
        (status = 404, description = "Document not found")
    )
)]
pub async fn delete_document(
    State(state): State<AppState>,
    Path((collection_name, document_id)): Path<(String, String)>,
) -> AppResult<StatusCode> {
    // TODO: Implement document deletion logic
    Err(AppError::not_found("Document not found"))
}

/// List documents in a collection
#[utoipa::path(
    get,
    path = "/{collection}",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name"),
        QueryParams
    ),
    responses(
        (status = 200, description = "List of documents", body = ListResponse<Document>)
    )
)]
pub async fn list_documents(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Query(query): Query<QueryParams>,
) -> AppResult<Json<ListResponse<Document>>> {
    use mongodb::bson::{doc, Document as BsonDocument};
    use futures::stream::TryStreamExt;
    
    // Find collection definition
    let _collection_def = state
        .find_collection(&collection_name)
        .ok_or_else(|| AppError::not_found(format!("Collection '{}' not found", collection_name)))?;

    let collection = state.database.collection(&collection_name);
    
    // Build query filter
    let mut filter = BsonDocument::new();
    
    // Add state filter if specified, otherwise use default visible states
    if let Some(ref state_param) = query.state {
        if let Ok(doc_state) = state_param.parse::<DocumentState>() {
            filter.insert("__STATE__", doc_state.to_string());
        }
    } else {
        // Default: show PUBLIC and DRAFT documents
        filter.insert("__STATE__", doc! {
            "$in": ["PUBLIC", "DRAFT"]
        });
    }
    
    // Add custom filters from query parameters
    if let Some(ref search_text) = query.additional.get("q") {
        if let Some(q) = search_text.as_str() {
            // Simple text search across all fields (basic implementation)
            filter.insert("$or", mongodb::bson::bson!([
                {"name": {"$regex": q, "$options": "i"}},
                {"email": {"$regex": q, "$options": "i"}},
                {"orderNumber": {"$regex": q, "$options": "i"}}
            ]));
        }
    }
    
    // Build find options
    let limit = query.limit.unwrap_or(25).min(200) as i64; // Cap at 200
    let skip = query.skip.unwrap_or(0); // u64 as expected by MongoDB
    
    let find_options = mongodb::options::FindOptions::builder()
        .limit(limit)
        .skip(skip)
        .build();
    
    // Execute query
    let mut cursor = collection.find(filter, find_options).await
        .map_err(|e| AppError::internal(format!("Failed to query documents: {}", e)))?;
    
    // Collect results
    let mut documents = Vec::new();
    while let Some(bson_doc) = cursor.try_next().await
        .map_err(|e| AppError::internal(format!("Failed to read document: {}", e)))? {
        
        match Document::from_bson(bson_doc) {
            Ok(document) => documents.push(document),
            Err(e) => {
                tracing::warn!("Failed to parse document from BSON: {}", e);
                // Continue with other documents instead of failing the entire request
            }
        }
    }
    
    Ok(Json(ListResponse::new(documents)))
}

/// Count documents in a collection
#[utoipa::path(
    get,
    path = "/{collection}/count",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name"),
        QueryParams
    ),
    responses(
        (status = 200, description = "Document count", body = CountResponse)
    )
)]
pub async fn count_documents(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Query(query): Query<QueryParams>,
) -> AppResult<Json<CountResponse>> {
    // TODO: Implement document counting logic
    Ok(Json(CountResponse::new(0)))
}

/// Bulk create documents
#[utoipa::path(
    post,
    path = "/{collection}/bulk",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name")
    ),
    request_body = Vec<HashMap<String, serde_json::Value>>,
    responses(
        (status = 200, description = "Bulk operation result", body = BulkResponse)
    )
)]
pub async fn bulk_create(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<Vec<HashMap<String, serde_json::Value>>>,
) -> AppResult<Json<BulkResponse>> {
    // TODO: Implement bulk create logic
    Ok(Json(BulkResponse::with_inserted(payload.len() as u64)))
}

/// Bulk update documents
#[utoipa::path(
    patch,
    path = "/{collection}/bulk",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name")
    ),
    request_body = Vec<HashMap<String, serde_json::Value>>,
    responses(
        (status = 200, description = "Bulk operation result", body = BulkResponse)
    )
)]
pub async fn bulk_update(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<Vec<HashMap<String, serde_json::Value>>>,
) -> AppResult<Json<BulkResponse>> {
    // TODO: Implement bulk update logic
    Ok(Json(BulkResponse::with_modified(payload.len() as u64)))
}

/// Bulk delete documents
#[utoipa::path(
    delete,
    path = "/{collection}/bulk",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name")
    ),
    request_body = Vec<String>,
    responses(
        (status = 200, description = "Bulk operation result", body = BulkResponse)
    )
)]
pub async fn bulk_delete(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(ids): Json<Vec<String>>,
) -> AppResult<Json<BulkResponse>> {
    // TODO: Implement bulk delete logic
    Ok(Json(BulkResponse::with_deleted(ids.len() as u64)))
}

/// Change document state
#[utoipa::path(
    post,
    path = "/{collection}/state",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name")
    ),
    responses(
        (status = 200, description = "State change result")
    )
)]
pub async fn change_state(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
) -> AppResult<StatusCode> {
    // TODO: Implement state change logic
    Ok(StatusCode::OK)
}

/// Change document state by ID
#[utoipa::path(
    post,
    path = "/{collection}/{id}/state",
    tag = "collections",
    params(
        ("collection" = String, Path, description = "Collection name"),
        ("id" = String, Path, description = "Document ID")
    ),
    responses(
        (status = 200, description = "State change result")
    )
)]
pub async fn change_document_state(
    State(state): State<AppState>,
    Path((collection_name, document_id)): Path<(String, String)>,
) -> AppResult<StatusCode> {
    // TODO: Implement document state change logic
    Ok(StatusCode::OK)
}

/// Export collection data
#[utoipa::path(
    get,
    path = "/{collection}/export",
    tag = "import-export",
    params(
        ("collection" = String, Path, description = "Collection name")
    ),
    responses(
        (status = 200, description = "Exported data")
    )
)]
pub async fn export_collection(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
) -> AppResult<String> {
    // TODO: Implement export logic
    Ok("Export not implemented yet".to_string())
}

/// Import collection data
#[utoipa::path(
    post,
    path = "/{collection}/import",
    tag = "import-export",
    params(
        ("collection" = String, Path, description = "Collection name")
    ),
    responses(
        (status = 200, description = "Import result")
    )
)]
pub async fn import_collection(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
) -> AppResult<StatusCode> {
    // TODO: Implement import logic
    Ok(StatusCode::OK)
}

/// Upsert a document (insert or update)
pub async fn upsert_document(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> AppResult<Json<ApiResponse<Document>>> {
    // TODO: Implement upsert logic
    let document = Document::new("system".to_string(), payload);
    Ok(Json(ApiResponse::new(document)))
}

/// Validate a document against collection schema
pub async fn validate_document(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<HashMap<String, serde_json::Value>>,
) -> AppResult<StatusCode> {
    // TODO: Implement validation logic
    Ok(StatusCode::OK)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use std::sync::Arc;
    use tempfile::TempDir;

    fn create_test_state() -> AppState {
        let temp_dir = TempDir::new().unwrap();
        let collections_dir = temp_dir.path().join("collections");
        std::fs::create_dir(&collections_dir).unwrap();

        let config = AppConfig {
            mongodb_url: "mongodb://localhost:27017/test".to_string(),
            collection_definition_folder: collections_dir,
            user_id_header_key: "userid".to_string(),
            ..Default::default()
        };

        let collections = vec![
            CollectionDefinition {
                id: None,
                endpoint_base_path: "/test".to_string(),
                name: "test_collection".to_string(),
                default_state: "DRAFT".to_string(),
                default_sorting: None,
                schema: None,
                fields: None,
                indexes: Vec::new(),
                tags: Vec::new(),
                collection_type: "collection".to_string(),
            }
        ];

        AppState {
            database: todo!(), // Would need mock database for testing
            collections: Arc::new(collections),
            views: Arc::new(Vec::new()),
            config,
        }
    }

    #[tokio::test]
    #[ignore] // Ignore by default since it requires proper setup
    async fn test_get_collections() {
        let state = create_test_state();
        let result = get_collections(State(state)).await;
        assert!(result.is_ok());
    }
}