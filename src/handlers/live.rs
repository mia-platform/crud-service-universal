/*
 * Copyright © 2024-present Mia s.r.l.
 * All rights reserved
 */

//! Live reload handler for CRUD configurations
//! 
//! This module provides endpoints for dynamically loading and updating CRUD collection
//! configurations without requiring service restart. It enables:
//! - Accepting new collection configurations via API
//! - Hot-reloading configurations on file changes
//! - Managing configuration sessions with logging and status
//! - Incremental updates to existing configurations

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::fs;
use axum::{
    extract::{Path as AxumPath, State},
    http::StatusCode,
    Json,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use tracing::{info, warn, error};

use crate::errors::AppError;
use crate::services::AppState;
use crate::schema::loader;
use crate::models::collection::CollectionDefinition;

/// Session information for a live configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSession {
    pub session_id: String,
    pub service_name: String,
    pub project_id: Option<String>,
    pub revision_id: Option<String>,
    pub config_dir: PathBuf,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub recent_logs: Vec<String>,
}

/// Request body for rendering/loading new configuration
#[derive(Debug, Deserialize)]
pub struct RenderRequest {
    pub service_name: String,
    pub configurations: HashMap<String, String>, // filename -> content
    pub project_id: Option<String>,
    pub revision_id: Option<String>,
}

/// Request body for updating configuration files
#[derive(Debug, Deserialize)]
pub struct UpdateRequest {
    pub files: HashMap<String, String>, // filename -> content
}

/// Response for render endpoint
#[derive(Debug, Serialize)]
pub struct RenderResponse {
    pub success: bool,
    pub session_id: String,
    pub message: String,
    pub config_url: String,
}

/// Response for status endpoint
#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub success: bool,
    pub session: SessionInfo,
}

#[derive(Debug, Serialize)]
pub struct SessionInfo {
    pub service_name: String,
    pub config_url: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Response for sessions list
#[derive(Debug, Serialize)]
pub struct SessionsResponse {
    pub success: bool,
    pub sessions: Vec<SessionInfo>,
    pub count: usize,
}

/// Response for logs endpoint
#[derive(Debug, Serialize)]
pub struct LogsResponse {
    pub success: bool,
    pub session_id: String,
    pub logs: Vec<String>,
    pub has_errors: bool,
    pub error_count: usize,
}

/// Global session storage
lazy_static::lazy_static! {
    static ref CONFIG_SESSIONS: Arc<RwLock<HashMap<String, ConfigSession>>> = 
        Arc::new(RwLock::new(HashMap::new()));
}

/// POST /api/live/render
/// Accept CRUD configuration files and load them into the service
#[utoipa::path(
    post,
    path = "/api/live/render",
    request_body = RenderRequest,
    responses(
        (status = 200, description = "Configuration loaded successfully", body = RenderResponse),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error")
    ),
    tag = "live-reload"
)]
pub async fn render_config(
    State(app_state): State<AppState>,
    Json(request): Json<RenderRequest>,
) -> Result<impl IntoResponse, AppError> {
    info!("📥 Received configuration for service: {}", request.service_name);
    info!("📦 Number of files: {}", request.configurations.len());

    // Use service name as session ID (reusable)
    let session_id = request.service_name.clone();

    // Check if session exists
    let sessions = CONFIG_SESSIONS.read().await;
    let existing_session = sessions.get(&session_id).cloned();
    drop(sessions);

    // Create preview directory based on service name
    let config_dir = PathBuf::from("previews").join(&session_id);
    fs::create_dir_all(&config_dir).await.map_err(|e| {
        AppError::Internal(format!("Failed to create config directory: {}", e))
    })?;

    // Write configuration files
    for (file_path, content) in &request.configurations {
        let full_path = config_dir.join(file_path);
        
        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).await.map_err(|e| {
                AppError::Internal(format!("Failed to create directory: {}", e))
            })?;
        }

        // Write file
        fs::write(&full_path, content).await.map_err(|e| {
            AppError::Internal(format!("Failed to write file {}: {}", file_path, e))
        })?;
        
        info!("✅ Wrote file: {}", file_path);
    }

    // Try to load the collections from the new configuration
    let collections = match loader::load_collections(&config_dir) {
        Ok(cols) => cols,
        Err(e) => {
            error!("❌ Failed to load collections: {}", e);
            return Err(AppError::BadRequest(format!("Invalid collection configuration: {}", e)));
        }
    };

    let collections_count = collections.len();
    info!("✅ Loaded {} collections from configuration", collections_count);

    // Update app state with new collections
    app_state.update_collections(collections).await;

    // Create/update session
    let session = ConfigSession {
        session_id: session_id.clone(),
        service_name: request.service_name.clone(),
        project_id: request.project_id,
        revision_id: request.revision_id,
        config_dir: config_dir.clone(),
        created_at: existing_session.as_ref().map(|s| s.created_at).unwrap_or_else(Utc::now),
        updated_at: Utc::now(),
        recent_logs: vec![format!("Configuration loaded with {} collections", collections_count)],
    };

    // Store session
    let mut sessions = CONFIG_SESSIONS.write().await;
    sessions.insert(session_id.clone(), session);
    drop(sessions);

    let config_url = format!("/api/collections");
    info!("✅ Configuration available at: {}", config_url);

    Ok(Json(RenderResponse {
        success: true,
        session_id,
        message: "Configuration loaded successfully".to_string(),
        config_url,
    }))
}

/// POST /api/live/preview/:sessionId/update
/// Update specific configuration files in an existing session
#[utoipa::path(
    post,
    path = "/api/live/preview/{session_id}/update",
    request_body = UpdateRequest,
    responses(
        (status = 200, description = "Configuration updated successfully"),
        (status = 404, description = "Session not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "live-reload"
)]
pub async fn update_config(
    State(app_state): State<AppState>,
    AxumPath(session_id): AxumPath<String>,
    Json(request): Json<UpdateRequest>,
) -> Result<impl IntoResponse, AppError> {
    info!("🔄 Updating {} file(s) in session: {}", request.files.len(), session_id);

    // Get session
    let sessions = CONFIG_SESSIONS.read().await;
    let session = sessions.get(&session_id).ok_or_else(|| {
        AppError::NotFound(format!("Session {} not found", session_id))
    })?;
    let config_dir = session.config_dir.clone();
    drop(sessions);

    // Write updated files
    for (file_path, content) in &request.files {
        let full_path = config_dir.join(file_path);
        
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).await.map_err(|e| {
                AppError::Internal(format!("Failed to create directory: {}", e))
            })?;
        }

        fs::write(&full_path, content).await.map_err(|e| {
            AppError::Internal(format!("Failed to write file {}: {}", file_path, e))
        })?;
        
        info!("✏️  Updated file: {}", file_path);
    }

    // Reload collections from updated configuration
    let collections = loader::load_collections(&config_dir).map_err(|e| {
        AppError::BadRequest(format!("Invalid collection configuration after update: {}", e))
    })?;

    info!("✅ Reloaded {} collections", collections.len());

    // Update app state
    app_state.update_collections(collections).await;

    // Update session
    let mut sessions = CONFIG_SESSIONS.write().await;
    if let Some(session) = sessions.get_mut(&session_id) {
        session.updated_at = Utc::now();
        session.recent_logs.push(format!("Updated {} files", request.files.len()));
        // Keep only last 100 log entries
        if session.recent_logs.len() > 100 {
            session.recent_logs = session.recent_logs.split_off(session.recent_logs.len() - 100);
        }
    }
    drop(sessions);

    info!("✅ Configuration updated successfully");

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "Configuration updated successfully",
        "files_updated": request.files.len(),
    })))
}

/// GET /api/live/preview/:sessionId/status
/// Get the status of a configuration session
#[utoipa::path(
    get,
    path = "/api/live/preview/{session_id}/status",
    responses(
        (status = 200, description = "Session status", body = StatusResponse),
        (status = 404, description = "Session not found")
    ),
    tag = "live-reload"
)]
pub async fn get_status(
    AxumPath(session_id): AxumPath<String>,
) -> Result<impl IntoResponse, AppError> {
    let sessions = CONFIG_SESSIONS.read().await;
    let session = sessions.get(&session_id).ok_or_else(|| {
        AppError::NotFound(format!("Session {} not found", session_id))
    })?;

    let response = StatusResponse {
        success: true,
        session: SessionInfo {
            service_name: session.service_name.clone(),
            config_url: "/api/collections".to_string(),
            created_at: session.created_at,
            updated_at: session.updated_at,
        },
    };

    Ok(Json(response))
}

/// DELETE /api/live/preview/:sessionId
/// Stop and clean up a configuration session
#[utoipa::path(
    delete,
    path = "/api/live/preview/{session_id}",
    responses(
        (status = 200, description = "Session cleaned up successfully"),
        (status = 404, description = "Session not found"),
        (status = 500, description = "Internal server error")
    ),
    tag = "live-reload"
)]
pub async fn delete_session(
    AxumPath(session_id): AxumPath<String>,
) -> Result<impl IntoResponse, AppError> {
    let mut sessions = CONFIG_SESSIONS.write().await;
    let session = sessions.remove(&session_id).ok_or_else(|| {
        AppError::NotFound(format!("Session {} not found", session_id))
    })?;

    // Clean up the configuration directory
    if let Err(e) = fs::remove_dir_all(&session.config_dir).await {
        warn!("⚠️ Failed to remove config directory: {}", e);
    }

    info!("✅ Session {} cleaned up", session_id);

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "Session stopped and cleaned up",
    })))
}

/// GET /api/live/sessions
/// List all active configuration sessions
#[utoipa::path(
    get,
    path = "/api/live/sessions",
    responses(
        (status = 200, description = "List of active sessions", body = SessionsResponse)
    ),
    tag = "live-reload"
)]
pub async fn list_sessions() -> Result<impl IntoResponse, AppError> {
    let sessions = CONFIG_SESSIONS.read().await;
    
    let session_list: Vec<SessionInfo> = sessions.values().map(|s| SessionInfo {
        service_name: s.service_name.clone(),
        config_url: "/api/collections".to_string(),
        created_at: s.created_at,
        updated_at: s.updated_at,
    }).collect();

    let count = session_list.len();

    Ok(Json(SessionsResponse {
        success: true,
        sessions: session_list,
        count,
    }))
}

/// POST /api/live/preview/:sessionId/check-logs
/// Check configuration logs and return any errors
#[utoipa::path(
    post,
    path = "/api/live/preview/{session_id}/check-logs",
    responses(
        (status = 200, description = "Logs retrieved", body = LogsResponse),
        (status = 404, description = "Session not found")
    ),
    tag = "live-reload"
)]
pub async fn check_logs(
    AxumPath(session_id): AxumPath<String>,
) -> Result<impl IntoResponse, AppError> {
    let sessions = CONFIG_SESSIONS.read().await;
    let session = sessions.get(&session_id).ok_or_else(|| {
        AppError::NotFound(format!("Session {} not found", session_id))
    })?;

    let logs = session.recent_logs.clone();
    
    // Simple error detection - look for error keywords in logs
    let error_count = logs.iter()
        .filter(|log| log.to_lowercase().contains("error") || log.to_lowercase().contains("failed"))
        .count();

    Ok(Json(LogsResponse {
        success: true,
        session_id: session_id.clone(),
        logs,
        has_errors: error_count > 0,
        error_count,
    }))
}
