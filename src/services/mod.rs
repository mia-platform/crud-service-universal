use std::sync::Arc;

use crate::{
    config::AppConfig,
    database::DatabaseAdapter,
    models::{collection::CollectionDefinition, view::ViewDefinition},
};

/// Application state that holds shared resources
#[derive(Clone)]
pub struct AppState {
    pub database: Arc<dyn DatabaseAdapter>,
    pub collections: Arc<Vec<CollectionDefinition>>,
    pub views: Arc<Vec<ViewDefinition>>,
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
            collections: Arc::new(collections),
            views: Arc::new(views),
            config,
        }
    }

    /// Find a collection definition by name
    pub fn find_collection(&self, name: &str) -> Option<&CollectionDefinition> {
        self.collections.iter().find(|c| c.name == name)
    }

    /// Find a collection definition by endpoint path
    pub fn find_collection_by_endpoint(&self, endpoint: &str) -> Option<&CollectionDefinition> {
        self.collections
            .iter()
            .find(|c| c.endpoint_base_path == endpoint)
    }

    /// Find a view definition by name
    pub fn find_view(&self, name: &str) -> Option<&ViewDefinition> {
        self.views.iter().find(|v| v.name == name)
    }

    /// Find a view definition by endpoint path
    pub fn find_view_by_endpoint(&self, endpoint: &str) -> Option<&ViewDefinition> {
        self.views
            .iter()
            .find(|v| v.endpoint_path() == endpoint)
    }

    /// Get all collection names
    pub fn collection_names(&self) -> Vec<String> {
        self.collections.iter().map(|c| c.name.clone()).collect()
    }

    /// Get all view names
    pub fn view_names(&self) -> Vec<String> {
        self.views.iter().map(|v| v.name.clone()).collect()
    }
}