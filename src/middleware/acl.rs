use axum::{
    extract::Request,
    http::HeaderMap,
    response::Response,
};
use mongodb::bson::{doc, Document as BsonDocument};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};
use tower::{Layer, Service};

use crate::middleware::auth::UserContext;

/// ACL (Access Control List) middleware layer
#[derive(Clone)]
pub struct AclLayer {}

impl AclLayer {
    pub fn new() -> Self {
        Self {}
    }
}

impl<S> Layer<S> for AclLayer {
    type Service = AclMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        AclMiddleware { inner }
    }
}

/// ACL middleware service
#[derive(Clone)]
pub struct AclMiddleware<S> {
    inner: S,
}

impl<S> Service<Request> for AclMiddleware<S>
where
    S: Service<Request, Response = Response> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request) -> Self::Future {
        let clone = self.inner.clone();
        let mut inner = std::mem::replace(&mut self.inner, clone);

        Box::pin(async move {
            let request = process_acl(request).await;
            inner.call(request).await
        })
    }
}

/// Process ACL headers and add constraints to the request
async fn process_acl(mut request: Request) -> Request {
    let headers = request.headers();
    
    // Extract ACL information from headers
    let acl_rows = extract_acl_rows(headers);
    let acl_read_columns = extract_acl_read_columns(headers);
    let acl_write_columns = extract_acl_write_columns(headers);
    
    // Create ACL context
    let acl_context = AclContext {
        row_filter: acl_rows,
        read_columns: acl_read_columns,
        write_columns: acl_write_columns,
    };
    
    // Add ACL context to request extensions
    request.extensions_mut().insert(acl_context);
    
    request
}

/// Extract row-level access control filters
fn extract_acl_rows(headers: &HeaderMap) -> Option<BsonDocument> {
    let header_names = ["acl_rows", "acl-rows", "x-acl-rows"];
    
    for header_name in &header_names {
        if let Some(value) = headers.get(*header_name) {
            if let Ok(value_str) = value.to_str() {
                // Parse the JSON string to a BSON document
                if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(value_str) {
                    if let Ok(bson_doc) = mongodb::bson::to_document(&json_value) {
                        return Some(bson_doc);
                    }
                }
            }
        }
    }
    
    None
}

/// Extract read column restrictions
fn extract_acl_read_columns(headers: &HeaderMap) -> Option<Vec<String>> {
    let header_names = ["acl_read_columns", "acl-read-columns", "x-acl-read-columns"];
    
    for header_name in &header_names {
        if let Some(value) = headers.get(*header_name) {
            if let Ok(value_str) = value.to_str() {
                // Parse the JSON array of column names
                if let Ok(columns) = serde_json::from_str::<Vec<String>>(value_str) {
                    return Some(columns);
                }
            }
        }
    }
    
    None
}

/// Extract write column restrictions
fn extract_acl_write_columns(headers: &HeaderMap) -> Option<Vec<String>> {
    let header_names = ["acl_write_columns", "acl-write-columns", "x-acl-write-columns"];
    
    for header_name in &header_names {
        if let Some(value) = headers.get(*header_name) {
            if let Ok(value_str) = value.to_str() {
                // Parse the JSON array of column names
                if let Ok(columns) = serde_json::from_str::<Vec<String>>(value_str) {
                    return Some(columns);
                }
            }
        }
    }
    
    None
}

/// ACL context containing access control information
#[derive(Debug, Clone)]
pub struct AclContext {
    /// Row-level filter to apply to queries
    pub row_filter: Option<BsonDocument>,
    
    /// Columns that can be read (None means all columns)
    pub read_columns: Option<Vec<String>>,
    
    /// Columns that can be written (None means all columns)
    pub write_columns: Option<Vec<String>>,
}

impl AclContext {
    /// Create an empty ACL context (no restrictions)
    pub fn empty() -> Self {
        Self {
            row_filter: None,
            read_columns: None,
            write_columns: None,
        }
    }
    
    /// Apply row filter to a MongoDB query
    pub fn apply_row_filter(&self, mut filter: BsonDocument) -> BsonDocument {
        if let Some(ref acl_filter) = self.row_filter {
            // Combine the existing filter with ACL row filter using $and
            if filter.is_empty() {
                filter = acl_filter.clone();
            } else {
                filter = doc! {
                    "$and": [
                        filter,
                        acl_filter.clone()
                    ]
                };
            }
        }
        filter
    }
    
    /// Create projection document for read operations
    pub fn create_read_projection(&self) -> Option<BsonDocument> {
        self.read_columns.as_ref().map(|columns| {
            let mut projection = BsonDocument::new();
            
            // Always include metadata fields
            projection.insert("_id", 1);
            projection.insert("creatorId", 1);
            projection.insert("createdAt", 1);
            projection.insert("updaterId", 1);
            projection.insert("updatedAt", 1);
            projection.insert("__STATE__", 1);
            
            // Include allowed columns
            for column in columns {
                projection.insert(column, 1);
            }
            
            projection
        })
    }
    
    /// Filter document fields for read operations
    pub fn filter_read_fields(&self, mut document: HashMap<String, serde_json::Value>) -> HashMap<String, serde_json::Value> {
        if let Some(ref allowed_columns) = self.read_columns {
            // Keep only allowed columns plus metadata fields
            let metadata_fields = [
                "_id", "creatorId", "createdAt", "updaterId", "updatedAt", "__STATE__"
            ];
            
            document.retain(|key, _| {
                metadata_fields.contains(&key.as_str()) || allowed_columns.contains(key)
            });
        }
        document
    }
    
    /// Validate write operations against ACL
    pub fn validate_write_fields(&self, fields: &HashMap<String, serde_json::Value>) -> Result<(), String> {
        if let Some(ref allowed_columns) = self.write_columns {
            for field_name in fields.keys() {
                // Skip metadata fields as they are managed by the system
                if matches!(field_name.as_str(), 
                    "_id" | "creatorId" | "createdAt" | "updaterId" | "updatedAt" | "__STATE__"
                ) {
                    continue;
                }
                
                if !allowed_columns.contains(field_name) {
                    return Err(format!("Write access denied for field: {}", field_name));
                }
            }
        }
        Ok(())
    }
    
    /// Check if user can read a specific field
    pub fn can_read_field(&self, field_name: &str) -> bool {
        // Metadata fields are always readable
        if matches!(field_name, 
            "_id" | "creatorId" | "createdAt" | "updaterId" | "updatedAt" | "__STATE__"
        ) {
            return true;
        }
        
        // If no read restrictions, allow all
        self.read_columns.as_ref()
            .map_or(true, |columns| columns.contains(&field_name.to_string()))
    }
    
    /// Check if user can write to a specific field
    pub fn can_write_field(&self, field_name: &str) -> bool {
        // Metadata fields cannot be directly written (managed by system)
        if matches!(field_name, 
            "_id" | "creatorId" | "createdAt" | "updaterId" | "updatedAt" | "__STATE__"
        ) {
            return false;
        }
        
        // If no write restrictions, allow all
        self.write_columns.as_ref()
            .map_or(true, |columns| columns.contains(&field_name.to_string()))
    }
}

/// Utility function to extract ACL context from request extensions
pub fn get_acl_context(request: &Request) -> AclContext {
    request
        .extensions()
        .get::<AclContext>()
        .cloned()
        .unwrap_or_else(AclContext::empty)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn test_extract_acl_rows() {
        let mut headers = HeaderMap::new();
        
        // Test valid ACL rows filter
        let filter_json = r#"{"status": "active", "userId": "123"}"#;
        headers.insert("acl_rows", HeaderValue::from_str(filter_json).unwrap());
        
        let result = extract_acl_rows(&headers);
        assert!(result.is_some());
        
        let filter = result.unwrap();
        assert_eq!(filter.get_str("status").unwrap(), "active");
        assert_eq!(filter.get_str("userId").unwrap(), "123");
    }

    #[test]
    fn test_extract_acl_read_columns() {
        let mut headers = HeaderMap::new();
        
        // Test valid read columns
        let columns_json = r#"["name", "email", "status"]"#;
        headers.insert("acl_read_columns", HeaderValue::from_str(columns_json).unwrap());
        
        let result = extract_acl_read_columns(&headers);
        assert!(result.is_some());
        
        let columns = result.unwrap();
        assert_eq!(columns, vec!["name", "email", "status"]);
    }

    #[test]
    fn test_acl_context_row_filter() {
        let acl_filter = doc! { "userId": "123" };
        let acl_context = AclContext {
            row_filter: Some(acl_filter.clone()),
            read_columns: None,
            write_columns: None,
        };
        
        // Test with empty filter
        let empty_filter = BsonDocument::new();
        let result = acl_context.apply_row_filter(empty_filter);
        assert_eq!(result.get_str("userId").unwrap(), "123");
        
        // Test with existing filter
        let existing_filter = doc! { "status": "active" };
        let result = acl_context.apply_row_filter(existing_filter);
        assert!(result.contains_key("$and"));
    }

    #[test]
    fn test_acl_context_read_projection() {
        let acl_context = AclContext {
            row_filter: None,
            read_columns: Some(vec!["name".to_string(), "email".to_string()]),
            write_columns: None,
        };
        
        let projection = acl_context.create_read_projection().unwrap();
        
        // Check metadata fields are included
        assert_eq!(projection.get_i32("_id").unwrap(), 1);
        assert_eq!(projection.get_i32("creatorId").unwrap(), 1);
        
        // Check allowed fields are included
        assert_eq!(projection.get_i32("name").unwrap(), 1);
        assert_eq!(projection.get_i32("email").unwrap(), 1);
    }

    #[test]
    fn test_acl_context_validate_write_fields() {
        let acl_context = AclContext {
            row_filter: None,
            read_columns: None,
            write_columns: Some(vec!["name".to_string(), "email".to_string()]),
        };
        
        let mut fields = HashMap::new();
        fields.insert("name".to_string(), serde_json::Value::String("John".to_string()));
        fields.insert("email".to_string(), serde_json::Value::String("john@example.com".to_string()));
        
        // Should succeed for allowed fields
        assert!(acl_context.validate_write_fields(&fields).is_ok());
        
        // Should fail for disallowed field
        fields.insert("secret".to_string(), serde_json::Value::String("forbidden".to_string()));
        assert!(acl_context.validate_write_fields(&fields).is_err());
    }

    #[test]
    fn test_field_access_checks() {
        let acl_context = AclContext {
            row_filter: None,
            read_columns: Some(vec!["name".to_string()]),
            write_columns: Some(vec!["name".to_string()]),
        };
        
        // Metadata fields
        assert!(acl_context.can_read_field("_id"));
        assert!(acl_context.can_read_field("creatorId"));
        assert!(!acl_context.can_write_field("_id"));
        assert!(!acl_context.can_write_field("createdAt"));
        
        // Regular fields
        assert!(acl_context.can_read_field("name"));
        assert!(!acl_context.can_read_field("email"));
        assert!(acl_context.can_write_field("name"));
        assert!(!acl_context.can_write_field("email"));
    }
}