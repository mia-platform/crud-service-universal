use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// API response wrapper for single items
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiResponse<T> {
    pub data: T,
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn new(data: T) -> Self {
        Self {
            data,
            message: None,
        }
    }

    pub fn with_message(data: T, message: String) -> Self {
        Self {
            data,
            message: Some(message),
        }
    }
}

/// API response wrapper for lists with pagination
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ListResponse<T> {
    pub data: Vec<T>,
    pub total: Option<u64>,
    pub limit: Option<u64>,
    pub skip: Option<u64>,
    pub message: Option<String>,
}

impl<T> ListResponse<T> {
    pub fn new(data: Vec<T>) -> Self {
        Self {
            data,
            total: None,
            limit: None,
            skip: None,
            message: None,
        }
    }

    pub fn with_pagination(
        data: Vec<T>,
        total: u64,
        limit: u64,
        skip: u64,
    ) -> Self {
        Self {
            data,
            total: Some(total),
            limit: Some(limit),
            skip: Some(skip),
            message: None,
        }
    }
}

/// Response for bulk operations
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BulkResponse {
    pub inserted: u64,
    pub modified: u64,
    pub deleted: u64,
    pub errors: Vec<BulkError>,
}

impl BulkResponse {
    pub fn new() -> Self {
        Self {
            inserted: 0,
            modified: 0,
            deleted: 0,
            errors: Vec::new(),
        }
    }

    pub fn with_inserted(inserted: u64) -> Self {
        Self {
            inserted,
            modified: 0,
            deleted: 0,
            errors: Vec::new(),
        }
    }

    pub fn with_modified(modified: u64) -> Self {
        Self {
            inserted: 0,
            modified,
            deleted: 0,
            errors: Vec::new(),
        }
    }

    pub fn with_deleted(deleted: u64) -> Self {
        Self {
            inserted: 0,
            modified: 0,
            deleted,
            errors: Vec::new(),
        }
    }
}

impl Default for BulkResponse {
    fn default() -> Self {
        Self::new()
    }
}

/// Individual error in bulk operations
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BulkError {
    pub index: usize,
    pub error: String,
    pub code: Option<i32>,
}

/// Response for count operations
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CountResponse {
    pub count: u64,
}

impl CountResponse {
    pub fn new(count: u64) -> Self {
        Self { count }
    }
}

/// Response for state change operations
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StateChangeResponse {
    pub modified: u64,
    pub errors: Vec<StateChangeError>,
}

impl StateChangeResponse {
    pub fn new(modified: u64) -> Self {
        Self {
            modified,
            errors: Vec::new(),
        }
    }

    pub fn with_errors(modified: u64, errors: Vec<StateChangeError>) -> Self {
        Self { modified, errors }
    }
}

/// Error in state change operations
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StateChangeError {
    pub id: String,
    pub error: String,
    pub current_state: String,
    pub requested_state: String,
}

/// Request for changing document state
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StateChangeRequest {
    pub state: String,
    pub filter: Option<serde_json::Value>,
    pub ids: Option<Vec<String>>,
}

/// Request for bulk operations
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BulkRequest<T> {
    pub operations: Vec<T>,
}

/// Individual bulk operation
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BulkOperation {
    pub operation: BulkOperationType,
    pub document: serde_json::Value,
    pub filter: Option<serde_json::Value>,
}

/// Type of bulk operation
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum BulkOperationType {
    Insert,
    Update,
    Upsert,
    Delete,
}

/// Export format options
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Json,
    Csv,
    Ndjson,
    Xlsx,
}

impl std::str::FromStr for ExportFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "json" => Ok(ExportFormat::Json),
            "csv" => Ok(ExportFormat::Csv),
            "ndjson" => Ok(ExportFormat::Ndjson),
            "xlsx" => Ok(ExportFormat::Xlsx),
            _ => Err(format!("Unsupported export format: {}", s)),
        }
    }
}

/// Import result response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ImportResponse {
    pub processed: u64,
    pub inserted: u64,
    pub updated: u64,
    pub errors: Vec<ImportError>,
}

impl ImportResponse {
    pub fn new() -> Self {
        Self {
            processed: 0,
            inserted: 0,
            updated: 0,
            errors: Vec::new(),
        }
    }
}

impl Default for ImportResponse {
    fn default() -> Self {
        Self::new()
    }
}

/// Individual import error
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ImportError {
    pub line: Option<usize>,
    pub error: String,
    pub data: Option<serde_json::Value>,
}

/// Validation result
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ValidationResponse {
    pub valid: bool,
    pub errors: Vec<ValidationError>,
}

impl ValidationResponse {
    pub fn valid() -> Self {
        Self {
            valid: true,
            errors: Vec::new(),
        }
    }

    pub fn invalid(errors: Vec<ValidationError>) -> Self {
        Self {
            valid: false,
            errors,
        }
    }
}

/// Individual validation error
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
    pub value: Option<serde_json::Value>,
}

/// Health check response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    #[serde(rename = "statusOK")]
    pub status_ok: bool,
    pub message: Option<String>,
    pub version: Option<String>,
    pub uptime: Option<u64>,
}

impl HealthResponse {
    pub fn healthy() -> Self {
        Self {
            status_ok: true,
            message: None,
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            uptime: None,
        }
    }

    pub fn unhealthy(message: String) -> Self {
        Self {
            status_ok: false,
            message: Some(message),
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            uptime: None,
        }
    }
}

/// Metrics response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MetricsResponse {
    pub metrics: String,
    pub format: String,
}

impl MetricsResponse {
    pub fn prometheus(metrics: String) -> Self {
        Self {
            metrics,
            format: "prometheus".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_response() {
        let response = ApiResponse::new("test data");
        assert_eq!(response.data, "test data");
        assert!(response.message.is_none());

        let response_with_msg = ApiResponse::with_message("test data", "Success".to_string());
        assert_eq!(response_with_msg.data, "test data");
        assert_eq!(response_with_msg.message, Some("Success".to_string()));
    }

    #[test]
    fn test_list_response() {
        let data = vec!["item1", "item2"];
        let response = ListResponse::new(data.clone());
        assert_eq!(response.data, data);
        assert!(response.total.is_none());

        let paginated = ListResponse::with_pagination(data.clone(), 100, 10, 20);
        assert_eq!(paginated.data, data);
        assert_eq!(paginated.total, Some(100));
        assert_eq!(paginated.limit, Some(10));
        assert_eq!(paginated.skip, Some(20));
    }

    #[test]
    fn test_bulk_response() {
        let response = BulkResponse::new();
        assert_eq!(response.inserted, 0);
        assert_eq!(response.modified, 0);
        assert_eq!(response.deleted, 0);
        assert!(response.errors.is_empty());

        let inserted_response = BulkResponse::with_inserted(5);
        assert_eq!(inserted_response.inserted, 5);
        assert_eq!(inserted_response.modified, 0);
    }

    #[test]
    fn test_export_format_parsing() {
        assert!(matches!("json".parse::<ExportFormat>().unwrap(), ExportFormat::Json));
        assert!(matches!("csv".parse::<ExportFormat>().unwrap(), ExportFormat::Csv));
        assert!(matches!("ndjson".parse::<ExportFormat>().unwrap(), ExportFormat::Ndjson));
        assert!(matches!("xlsx".parse::<ExportFormat>().unwrap(), ExportFormat::Xlsx));
        
        assert!("invalid".parse::<ExportFormat>().is_err());
    }

    #[test]
    fn test_health_response() {
        let healthy = HealthResponse::healthy();
        assert!(healthy.status_ok);
        assert!(healthy.message.is_none());
        assert!(healthy.version.is_some());

        let unhealthy = HealthResponse::unhealthy("Database connection failed".to_string());
        assert!(!unhealthy.status_ok);
        assert_eq!(unhealthy.message, Some("Database connection failed".to_string()));
    }
}