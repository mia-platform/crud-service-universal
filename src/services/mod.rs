use std::sync::Arc;
use tokio::sync::RwLock;

use crate::{
    config::AppConfig,
    database::DatabaseAdapter,
    models::{collection::CollectionDefinition, view::ViewDefinition},
};

/// Application state that holds shared resources
#[derive(Clone)]
pub struct AppState {
    pub database: Arc<dyn DatabaseAdapter>,
    pub collections: Arc<RwLock<Vec<CollectionDefinition>>>,
    pub views: Arc<RwLock<Vec<ViewDefinition>>>,
    pub config: AppConfig,
}

impl AppState {
    pub fn new(
        database: Box<dyn DatabaseAdapter>,
        collections: Vec<CollectionDefinition>,
        views: Vec<ViewDefinition>,
        config: AppConfig,
    ) -> Self {
        Self {
            database: Arc::from(database),
            collections: Arc::new(RwLock::new(collections)),
            views: Arc::new(RwLock::new(views)),
            config,
        }
    }

    /// Find a collection definition by name
    pub async fn find_collection(&self, name: &str) -> Option<CollectionDefinition> {
        let collections = self.collections.read().await;
        collections.iter().find(|c| c.name == name).cloned()
    }

    /// Find a collection definition by endpoint path
    pub async fn find_collection_by_endpoint(&self, endpoint: &str) -> Option<CollectionDefinition> {
        let collections = self.collections.read().await;
        collections
            .iter()
            .find(|c| c.endpoint_base_path == endpoint)
            .cloned()
    }

    /// Find a view definition by name
    pub async fn find_view(&self, name: &str) -> Option<ViewDefinition> {
        let views = self.views.read().await;
        views.iter().find(|v| v.name == name).cloned()
    }

    /// Find a view definition by endpoint path
    pub async fn find_view_by_endpoint(&self, endpoint: &str) -> Option<ViewDefinition> {
        let views = self.views.read().await;
        views
            .iter()
            .find(|v| v.endpoint_path() == endpoint)
            .cloned()
    }

    /// Get all collection names
    pub async fn collection_names(&self) -> Vec<String> {
        let collections = self.collections.read().await;
        collections.iter().map(|c| c.name.clone()).collect()
    }

    /// Get all view names
    pub async fn view_names(&self) -> Vec<String> {
        let views = self.views.read().await;
        views.iter().map(|v| v.name.clone()).collect()
    }

    /// Update collections dynamically (for live reload)
    pub async fn update_collections(&self, new_collections: Vec<CollectionDefinition>) {
        let mut collections = self.collections.write().await;
        *collections = new_collections;
    }

    /// Update views dynamically (for live reload)
    pub async fn update_views(&self, new_views: Vec<ViewDefinition>) {
        let mut views = self.views.write().await;
        *views = new_views;
    }

    /// Get all collections (cloned)
    pub async fn get_collections(&self) -> Vec<CollectionDefinition> {
        let collections = self.collections.read().await;
        collections.clone()
    }

    /// Get all views (cloned)
    pub async fn get_views(&self) -> Vec<ViewDefinition> {
        let views = self.views.read().await;
        views.clone()
    }
}