use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] mongodb::error::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("BSON error: {0}")]
    Bson(#[from] bson::ser::Error),

    #[error("BSON deserialization error: {0}")]
    BsonDeserialization(#[from] bson::de::Error),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Authentication error: {0}")]
    Authentication(String),

    #[error("Authorization error: {0}")]
    Authorization(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Internal server error: {0}")]
    Internal(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    Config(#[from] anyhow::Error),

    #[error("JSON Schema validation error: {0}")]
    JsonSchema(String),

    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),

    #[error("Excel error: {0}")]
    Excel(String),

    #[error("HTTP client error: {0}")]
    HttpClient(#[from] reqwest::Error),

    #[error("Join error: {0}")]
    Join(#[from] tokio::task::JoinError),

    #[error("Timeout error")]
    Timeout,

    #[error("Rate limit exceeded")]
    RateLimit,

    #[error("Invalid state transition from {from} to {to}")]
    InvalidStateTransition { from: String, to: String },

    #[error("Duplicate key error: {0}")]
    DuplicateKey(String),

    #[error("Index error: {0}")]
    Index(String),

    #[error("File format not supported: {0}")]
    UnsupportedFormat(String),

    #[error("File too large: {size} bytes (max: {max} bytes)")]
    FileTooLarge { size: usize, max: usize },
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
    pub details: Option<HashMap<String, serde_json::Value>>,
    pub status_code: u16,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_type, details) = match &self {
            AppError::Database(e) => {
                tracing::error!("Database error: {}", e);
                let mut details = HashMap::new();
                
                // Check for specific MongoDB errors - simplified error handling
                let error_msg = e.to_string();
                if error_msg.contains("E11000") || error_msg.contains("duplicate key") {
                    // Duplicate key error
                    details.insert("error_code".to_string(), serde_json::Value::Number(11000.into()));
                    return AppError::DuplicateKey("Duplicate key violation".to_string()).into_response();
                }
                
                details.insert("mongodb_error".to_string(), serde_json::Value::String(e.to_string()));
                (StatusCode::INTERNAL_SERVER_ERROR, "database_error", Some(details))
            }
            AppError::Validation(msg) => {
                (StatusCode::BAD_REQUEST, "validation_error", None)
            }
            AppError::Authentication(msg) => {
                (StatusCode::UNAUTHORIZED, "authentication_error", None)
            }
            AppError::Authorization(msg) => {
                (StatusCode::FORBIDDEN, "authorization_error", None)
            }
            AppError::NotFound(msg) => {
                (StatusCode::NOT_FOUND, "not_found", None)
            }
            AppError::Conflict(msg) => {
                (StatusCode::CONFLICT, "conflict", None)
            }
            AppError::BadRequest(msg) => {
                (StatusCode::BAD_REQUEST, "bad_request", None)
            }
            AppError::DuplicateKey(msg) => {
                let mut details = HashMap::new();
                details.insert("constraint".to_string(), serde_json::Value::String("unique".to_string()));
                (StatusCode::CONFLICT, "duplicate_key", Some(details))
            }
            AppError::InvalidStateTransition { from, to } => {
                let mut details = HashMap::new();
                details.insert("from_state".to_string(), serde_json::Value::String(from.clone()));
                details.insert("to_state".to_string(), serde_json::Value::String(to.clone()));
                (StatusCode::BAD_REQUEST, "invalid_state_transition", Some(details))
            }
            AppError::JsonSchema(msg) => {
                (StatusCode::BAD_REQUEST, "json_schema_validation", None)
            }
            AppError::UnsupportedFormat(format) => {
                let mut details = HashMap::new();
                details.insert("format".to_string(), serde_json::Value::String(format.clone()));
                details.insert("supported_formats".to_string(), 
                    serde_json::Value::Array(vec![
                        serde_json::Value::String("json".to_string()),
                        serde_json::Value::String("csv".to_string()),
                        serde_json::Value::String("ndjson".to_string()),
                        serde_json::Value::String("xlsx".to_string()),
                    ])
                );
                (StatusCode::BAD_REQUEST, "unsupported_format", Some(details))
            }
            AppError::FileTooLarge { size, max } => {
                let mut details = HashMap::new();
                details.insert("file_size".to_string(), serde_json::Value::Number((*size as u64).into()));
                details.insert("max_size".to_string(), serde_json::Value::Number((*max as u64).into()));
                (StatusCode::BAD_REQUEST, "file_too_large", Some(details))
            }
            AppError::RateLimit => {
                (StatusCode::TOO_MANY_REQUESTS, "rate_limit_exceeded", None)
            }
            AppError::Timeout => {
                (StatusCode::REQUEST_TIMEOUT, "timeout", None)
            }
            _ => {
                tracing::error!("Internal server error: {}", self);
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_server_error", None)
            }
        };

        let error_response = ErrorResponse {
            error: error_type.to_string(),
            message: self.to_string(),
            details,
            status_code: status.as_u16(),
        };

        (status, Json(error_response)).into_response()
    }
}

// Result type alias for convenience
pub type AppResult<T> = Result<T, AppError>;

// Custom error for JSON Schema validation
impl From<jsonschema::ValidationError<'_>> for AppError {
    fn from(error: jsonschema::ValidationError) -> Self {
        AppError::JsonSchema(format!("Validation failed: {}", error))
    }
}

// Custom error for validation errors from validator crate
impl From<validator::ValidationErrors> for AppError {
    fn from(errors: validator::ValidationErrors) -> Self {
        let mut messages = Vec::new();
        for (field, field_errors) in errors.field_errors() {
            for error in field_errors {
                if let Some(message) = &error.message {
                    messages.push(format!("{}: {}", field, message));
                } else {
                    messages.push(format!("{}: validation failed", field));
                }
            }
        }
        AppError::Validation(messages.join(", "))
    }
}

// Custom error for BSON raw document conversion errors
impl From<bson::raw::Error> for AppError {
    fn from(error: bson::raw::Error) -> Self {
        AppError::BadRequest(format!("BSON conversion failed: {}", error))
    }
}

// Helper functions for creating specific errors
impl AppError {
    pub fn validation<T: Into<String>>(message: T) -> Self {
        AppError::Validation(message.into())
    }

    pub fn not_found<T: Into<String>>(message: T) -> Self {
        AppError::NotFound(message.into())
    }

    pub fn bad_request<T: Into<String>>(message: T) -> Self {
        AppError::BadRequest(message.into())
    }

    pub fn internal<T: Into<String>>(message: T) -> Self {
        AppError::Internal(message.into())
    }

    pub fn unauthorized<T: Into<String>>(message: T) -> Self {
        AppError::Authentication(message.into())
    }

    pub fn forbidden<T: Into<String>>(message: T) -> Self {
        AppError::Authorization(message.into())
    }

    pub fn conflict<T: Into<String>>(message: T) -> Self {
        AppError::Conflict(message.into())
    }

    pub fn duplicate_key<T: Into<String>>(message: T) -> Self {
        AppError::DuplicateKey(message.into())
    }

    pub fn invalid_state_transition<T: Into<String>>(from: T, to: T) -> Self {
        AppError::InvalidStateTransition {
            from: from.into(),
            to: to.into(),
        }
    }

    pub fn unsupported_format<T: Into<String>>(format: T) -> Self {
        AppError::UnsupportedFormat(format.into())
    }

    pub fn file_too_large(size: usize, max: usize) -> Self {
        AppError::FileTooLarge { size, max }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;

    #[test]
    fn test_app_error_status_codes() {
        assert_eq!(
            AppError::validation("test").into_response().status(),
            StatusCode::BAD_REQUEST
        );
        
        assert_eq!(
            AppError::not_found("test").into_response().status(),
            StatusCode::NOT_FOUND
        );
        
        assert_eq!(
            AppError::unauthorized("test").into_response().status(),
            StatusCode::UNAUTHORIZED
        );
        
        assert_eq!(
            AppError::forbidden("test").into_response().status(),
            StatusCode::FORBIDDEN
        );
        
        assert_eq!(
            AppError::duplicate_key("test").into_response().status(),
            StatusCode::CONFLICT
        );
    }

    #[test]
    fn test_invalid_state_transition_error() {
        let error = AppError::invalid_state_transition("PUBLIC", "DELETED");
        match error {
            AppError::InvalidStateTransition { from, to } => {
                assert_eq!(from, "PUBLIC");
                assert_eq!(to, "DELETED");
            }
            _ => panic!("Expected InvalidStateTransition error"),
        }
    }
}