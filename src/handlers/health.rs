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
    let db_healthy = state.database.health_check().await?;
    
    if db_healthy {
        Ok(Json(HealthResponse::healthy()))
    } else {
        Err(AppError::Internal("Database health check failed".to_string()))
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
    if state.collections.is_empty() {
        return Ok(Json(HealthResponse::unhealthy(
            "No collections loaded".to_string(),
        )));
    }
    
    // Check database connectivity
    let db_healthy = state.database.health_check().await?;
    
    if db_healthy {
        Ok(Json(HealthResponse::healthy()))
    } else {
        Ok(Json(HealthResponse::unhealthy(
            "Database connection failed".to_string(),
        )))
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
            mongodb_url: "mongodb://localhost:27017/test".to_string(),
            collection_definition_folder: collections_dir,
            user_id_header_key: "userid".to_string(),
            ..Default::default()
        };

        // Note: In real tests, you would use a test database
        // For this example, we'll create a mock state
        let collections = vec![];
        let views = vec![];

        // This would fail in real tests without a MongoDB instance
        // You would typically use a test container or mock database
        AppState {
            database: Database::new(&config.mongodb_url).await.unwrap(),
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