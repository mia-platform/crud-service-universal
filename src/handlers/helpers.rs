use axum::{
    extract::{Path, State},
    response::Json,
};

use crate::{
    errors::AppResult,
    models::{api::MetricsResponse, collection::CollectionDefinition},
    services::AppState,
};

/// Get all schemas
pub async fn get_schemas(
    State(state): State<AppState>,
) -> AppResult<Json<Vec<CollectionDefinition>>> {
    Ok(Json(state.get_collections().await))
}

/// Get schema for a specific collection
pub async fn get_collection_schema(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
) -> AppResult<Json<CollectionDefinition>> {
    let collection = state
        .find_collection(&collection_name)
        .await
        .ok_or_else(|| crate::errors::AppError::not_found("Collection not found"))?;
    
    Ok(Json(collection))
}

/// Get metrics in Prometheus format
pub async fn get_metrics(
    State(state): State<AppState>,
) -> AppResult<Json<MetricsResponse>> {
    // TODO: Implement metrics collection
    // This would gather various metrics like:
    // - Request counts by collection
    // - Response times
    // - Error rates
    // - Database connection status
    // - Active connections
    
    let metrics = format!(
        "# HELP crud_service_collections_total Total number of collections loaded\n\
         # TYPE crud_service_collections_total gauge\n\
         crud_service_collections_total {}\n\
         # HELP crud_service_views_total Total number of views loaded\n\
         # TYPE crud_service_views_total gauge\n\
         crud_service_views_total {}\n",
        state.collections.read().await.len(),
        state.views.read().await.len()
    );
    
    Ok(Json(MetricsResponse::prometheus(metrics)))
}