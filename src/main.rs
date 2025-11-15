use std::net::SocketAddr;
use std::collections::HashMap;

use axum::{
    extract::Extension,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
    compression::CompressionLayer,
};
use tracing::{info, warn};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod config;
mod database;
mod db;
mod errors;
mod handlers;
mod middleware;
mod models;
mod schema;
mod services;
mod utils;

use config::AppConfig;
use db::Database;
use errors::AppError;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::health::health_check,
        handlers::health::readiness_check,
        handlers::collections::get_collections,
        handlers::collections::create_document,
        handlers::collections::get_document,
        handlers::collections::update_document,
        handlers::collections::delete_document,
        handlers::collections::list_documents,
        handlers::collections::count_documents,
        handlers::collections::bulk_create,
        handlers::collections::bulk_update,
        handlers::collections::bulk_delete,
        handlers::collections::change_state,
        handlers::collections::export_collection,
        handlers::collections::import_collection,
        handlers::live::render_config,
        handlers::live::update_config,
        handlers::live::get_status,
        handlers::live::delete_session,
        handlers::live::list_sessions,
        handlers::live::check_logs,
    ),
    components(
        schemas(
            models::document::Document,
            models::document::DocumentState,
            models::collection::CollectionDefinition,
            models::api::ApiResponse<serde_json::Value>,
            models::api::BulkResponse,
            models::api::CountResponse,
            errors::ErrorResponse,
        )
    ),
    tags(
        (name = "health", description = "Health check endpoints"),
        (name = "collections", description = "Collection CRUD operations"),
        (name = "views", description = "View operations"),
        (name = "import-export", description = "Import and export operations"),
        (name = "live-reload", description = "Live configuration reload endpoints"),
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "crud_service_rust=debug,tower_http=debug".into()),
        )
        .json()
        .init();

    info!("Starting CRUD Service Rust");

    // Load configuration
    let config = AppConfig::load()?;
    info!("Configuration loaded successfully");

    // Initialize database connection
    let database = database::create_database_adapter(
        &config.database.database_type,
        &config.database.url,
        config.database.database_name.as_deref(),
        &config.database.options,
    ).await?;
    info!("Database connection established");
    
    // Perform health check
    database.health_check().await?;
    info!("Database health check passed");

    // Load collection and view definitions
    let collections = schema::loader::load_collections(&config.collection_definition_folder)?;
    let views = if let Some(ref views_folder) = config.views_definition_folder {
        schema::loader::load_views(views_folder)?
    } else {
        Vec::new()
    };

    info!("Loaded {} collections and {} views", collections.len(), views.len());

    // Create indexes for collections
    if !config.disable_index_management {
        for collection_def in &collections {
            // Convert collection definition to the format expected by database adapter
            let schema = serde_json::to_value(&collection_def.schema)?;
            
            // Convert indexes to the expected format
            let indexes: Vec<HashMap<String, serde_json::Value>> = collection_def.indexes
                .iter()
                .map(|index| {
                    let mut index_map = HashMap::new();
                    
                    // Convert index fields to the expected format
                    let mut keys = HashMap::new();
                    for field in &index.fields {
                        keys.insert(field.name.clone(), serde_json::Value::Number(field.order.into()));
                    }
                    index_map.insert("keys".to_string(), serde_json::to_value(keys).unwrap_or_default());
                    
                    // Add other index properties if needed
                    if index.unique {
                        index_map.insert("unique".to_string(), serde_json::Value::Bool(true));
                    }
                    
                    index_map
                })
                .collect();
                
            database.create_collection(&collection_def.name, &schema, &indexes).await?;
        }
        info!("Collections and indexes created for all collections");
    }

    // Build application state
    let app_state = services::AppState::new(database, collections, views, config.clone());

    // Create the router
    let app = create_router(app_state);

    // Start the server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    info!("Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app)
        .await
        .map_err(|e| AppError::Internal(format!("Server error: {}", e)))?;

    Ok(())
}

fn create_router(app_state: services::AppState) -> Router {
    let api_routes = Router::new()
        // Health endpoints
        .route("/health", get(handlers::health::health_check))
        .route("/ready", get(handlers::health::readiness_check))
        
        // Live reload endpoints
        .route("/api/live/render", post(handlers::live::render_config))
        .route("/api/live/sessions", get(handlers::live::list_sessions))
        .route("/api/live/preview/:session_id/update", post(handlers::live::update_config))
        .route("/api/live/preview/:session_id/status", get(handlers::live::get_status))
        .route("/api/live/preview/:session_id/check-logs", post(handlers::live::check_logs))
        .route("/api/live/preview/:session_id", axum::routing::delete(handlers::live::delete_session))
        
        // Collection endpoints
        .route("/collections", get(handlers::collections::get_collections))
        .route("/:collection", post(handlers::collections::create_document))
        .route("/:collection", get(handlers::collections::list_documents))
        .route("/:collection/count", get(handlers::collections::count_documents))
        .route("/:collection/export", get(handlers::collections::export_collection))
        .route("/:collection/import", post(handlers::collections::import_collection))
        .route("/:collection/bulk", post(handlers::collections::bulk_create))
        .route("/:collection/bulk", axum::routing::patch(handlers::collections::bulk_update))
        .route("/:collection/bulk", axum::routing::delete(handlers::collections::bulk_delete))
        .route("/:collection/state", post(handlers::collections::change_state))
        .route("/:collection/upsert-one", post(handlers::collections::upsert_document))
        .route("/:collection/validate", post(handlers::collections::validate_document))
        .route("/:collection/:id", get(handlers::collections::get_document))
        .route("/:collection/:id", axum::routing::patch(handlers::collections::update_document))
        .route("/:collection/:id", axum::routing::delete(handlers::collections::delete_document))
        .route("/:collection/:id/state", post(handlers::collections::change_document_state))
        
        // View endpoints
        .route("/views/:view", get(handlers::views::get_view_data))
        .route("/views/:view/count", get(handlers::views::count_view_data))
        .route("/views/:view/export", get(handlers::views::export_view))
        
        // Join endpoints
        .route("/join/:type/:from/:to/export", get(handlers::joins::export_join))
        
        // Schema endpoints (helper routes)
        .route("/-/schemas", get(handlers::helpers::get_schemas))
        .route("/-/schemas/:collection", get(handlers::helpers::get_collection_schema))
        .route("/-/metrics", get(handlers::helpers::get_metrics));

    Router::new()
        .merge(
            SwaggerUi::new("/documentation")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
        )
        .nest("/", api_routes)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(CorsLayer::permissive())
                .layer(middleware::auth::AuthLayer::new())
                .layer(middleware::acl::AclLayer::new())
                .layer(middleware::request_id::RequestIdLayer::new())
        )
        .with_state(app_state)
}