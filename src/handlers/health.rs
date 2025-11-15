use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use utoipa::OpenApi;

use crate::{
    errors::{AppError, AppResult},
    models::api::HealthResponse,
    services::AppState,
};

/// Health check endpoint
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Service is healthy", body = HealthResponse),
        (status = 503, description = "Service is unhealthy", body = HealthResponse)
    )
)]
pub async fn health_check(State(state): State<AppState>) -> AppResult<Json<HealthResponse>> {
    match state.database.health_check().await {
        Ok(_) => Ok(Json(HealthResponse::healthy())),
        Err(_) => Err(AppError::Internal("Database health check failed".to_string())),
    }
}

/// Readiness check endpoint
#[utoipa::path(
    get,
    path = "/ready",
    tag = "health",
    responses(
        (status = 200, description = "Service is ready", body = HealthResponse),
        (status = 503, description = "Service is not ready", body = HealthResponse)
    )
)]
pub async fn readiness_check(State(state): State<AppState>) -> AppResult<Json<HealthResponse>> {
    // Check if collections are loaded
    if state.collections.read().await.is_empty() {
        return Ok(Json(HealthResponse::unhealthy(
            "No collections loaded".to_string(),
        )));
    }
    
    // Check database connectivity
    match state.database.health_check().await {
        Ok(_) => Ok(Json(HealthResponse::healthy())),
        Err(_) => Ok(Json(HealthResponse::unhealthy(
            "Database connection failed".to_string(),
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::AppConfig,
        db::Database,
        models::collection::CollectionDefinition,
    };
    use std::path::PathBuf;
    use tempfile::TempDir;

    async fn create_test_state() -> AppState {
        let temp_dir = TempDir::new().unwrap();
        let collections_dir = temp_dir.path().join("collections");
        std::fs::create_dir(&collections_dir).unwrap();

        let config = AppConfig {
            database: crate::config::DatabaseConfig {
                database_type: crate::config::DatabaseType::MongoDB,
                url: "mongodb://localhost:27017/test".to_string(),
                database_name: Some("test".to_string()),
                max_idle_time_ms: 60000,
                pool_size: Some(10),
                connection_timeout_secs: 30,
                options: std::collections::HashMap::new(),
            },
            collection_definition_folder: collections_dir,
            views_definition_folder: Some(temp_dir.path().join("views")),
            user_id_header_key: "userid".to_string(),
            crud_limit_constraint_enabled: true,
            crud_max_limit: 200,
            enable_strict_output_validation: false,
            max_multipart_file_bytes: 10485760,
            trusted_proxies: "127.0.0.1".to_string(),
            open_api_specification: crate::config::OpenApiSpec::OpenApi,
            allow_disk_use_in_queries: false,
            helpers_prefix: "/-/".to_string(),
            disable_index_management: false,
            port: 3000,
            log_level: "info".to_string(),
            kms_provider: crate::config::KmsProvider::Local,
            key_vault_namespace: None,
            local_master_key_path: None,
            crypt_shared_lib_path: None,
            kms_gcp_email: None,
            kms_gcp_project_id: None,
            kms_gcp_location: None,
            kms_gcp_key_ring: None,
            kms_gcp_key_name: None,
            kms_gcp_private_key_path: None,
            jwt_secret: None,
            jwt_expiration: 3600,
        };

        // Note: In real tests, you would use a test database
        // For this example, we'll create a mock state
        let collections = vec![];
        let views = vec![];

        // Create database adapter using the factory
        let database: std::sync::Arc<dyn crate::database::DatabaseAdapter> = 
            std::sync::Arc::new(crate::database::MockDatabaseAdapter::new());

        AppState {
            database,
            collections: std::sync::Arc::new(collections),
            views: std::sync::Arc::new(views),
            config,
        }
    }

    // Note: These tests would require a running MongoDB instance
    // In a real project, you would use integration tests with test containers
    
    #[tokio::test]
    #[ignore] // Ignore by default since it requires MongoDB
    async fn test_health_check() {
        let state = create_test_state().await;
        let result = health_check(State(state)).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    #[ignore] // Ignore by default since it requires MongoDB
    async fn test_readiness_check() {
        let state = create_test_state().await;
        let result = readiness_check(State(state)).await;
        assert!(result.is_ok());
    }
}