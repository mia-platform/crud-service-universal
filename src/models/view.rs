use mongodb::bson::Document as BsonDocument;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;

/// View definition structure
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ViewDefinition {
    /// View name and identifier
    pub name: String,
    
    /// Source collection for the view
    pub source: String,
    
    /// Type should be "view"
    #[serde(rename = "type")]
    pub view_type: String,
    
    /// MongoDB aggregation pipeline
    pub pipeline: Vec<serde_json::Value>,
    
    /// Whether to enable lookup operations
    #[serde(rename = "enableLookup", default)]
    pub enable_lookup: bool,
    
    /// Tags for OpenAPI grouping
    #[serde(default)]
    pub tags: Vec<String>,
    
    /// Optional endpoint base path (defaults to view name)
    #[serde(rename = "endpointBasePath")]
    pub endpoint_base_path: Option<String>,
}

impl ViewDefinition {
    /// Get the endpoint path for this view
    pub fn endpoint_path(&self) -> String {
        self.endpoint_base_path
            .clone()
            .unwrap_or_else(|| format!("/{}", self.name))
    }

    /// Convert pipeline to BSON documents
    pub fn get_bson_pipeline(&self) -> Result<Vec<BsonDocument>, mongodb::bson::ser::Error> {
        self.pipeline
            .iter()
            .map(|stage| mongodb::bson::to_document(stage))
            .collect()
    }

    /// Validate the view definition
    pub fn validate(&self) -> Result<(), String> {
        // Check required fields
        if self.name.is_empty() {
            return Err("View name cannot be empty".to_string());
        }

        if self.source.is_empty() {
            return Err("View source collection cannot be empty".to_string());
        }

        if self.view_type != "view" {
            return Err("View type must be 'view'".to_string());
        }

        if self.pipeline.is_empty() {
            return Err("View pipeline cannot be empty".to_string());
        }

        // Validate that pipeline stages are valid MongoDB operations
        for (i, stage) in self.pipeline.iter().enumerate() {
            if !stage.is_object() {
                return Err(format!("Pipeline stage {} must be an object", i));
            }

            let stage_obj = stage.as_object().unwrap();
            if stage_obj.len() != 1 {
                return Err(format!(
                    "Pipeline stage {} must have exactly one operation", i
                ));
            }

            let operation = stage_obj.keys().next().unwrap();
            if !is_valid_aggregation_stage(operation) {
                return Err(format!(
                    "Invalid aggregation stage '{}' at position {}", operation, i
                ));
            }
        }

        Ok(())
    }

    /// Check if the view has lookup capabilities enabled
    pub fn has_lookup_enabled(&self) -> bool {
        self.enable_lookup
    }

    /// Get lookup configurations if any exist in the pipeline
    pub fn get_lookup_stages(&self) -> Vec<LookupStage> {
        let mut lookups = Vec::new();
        
        for stage in &self.pipeline {
            if let Some(stage_obj) = stage.as_object() {
                if let Some(lookup_value) = stage_obj.get("$lookup") {
                    if let Ok(lookup) = serde_json::from_value::<LookupStage>(lookup_value.clone()) {
                        lookups.push(lookup);
                    }
                }
            }
        }
        
        lookups
    }
}

/// MongoDB $lookup stage definition
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LookupStage {
    /// Collection to join with
    pub from: String,
    
    /// Field from input documents
    #[serde(rename = "localField")]
    pub local_field: String,
    
    /// Field from documents in "from" collection
    #[serde(rename = "foreignField")]
    pub foreign_field: String,
    
    /// Output array field name
    #[serde(rename = "as")]
    pub as_field: String,
    
    /// Optional pipeline for complex lookups
    pub pipeline: Option<Vec<serde_json::Value>>,
    
    /// Optional let variables
    #[serde(rename = "let")]
    pub let_vars: Option<HashMap<String, serde_json::Value>>,
}

/// Writable view configuration
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct WritableViewConfig {
    /// Base view definition
    #[serde(flatten)]
    pub view: ViewDefinition,
    
    /// Field mappings for write operations
    pub field_mappings: HashMap<String, String>,
    
    /// Lookup configurations for referenced collections
    pub lookup_configs: Vec<LookupConfig>,
}

/// Configuration for lookup operations in writable views
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LookupConfig {
    /// Field name in the view
    pub field: String,
    
    /// Referenced collection name
    pub collection: String,
    
    /// Foreign key field in the referenced collection
    pub foreign_key: String,
    
    /// Display field from the referenced collection
    pub display_field: String,
    
    /// Whether this lookup is required
    #[serde(default)]
    pub required: bool,
}

/// Check if a string is a valid MongoDB aggregation stage
fn is_valid_aggregation_stage(stage: &str) -> bool {
    matches!(
        stage,
        "$addFields" | "$bucket" | "$bucketAuto" | "$count" | "$facet" |
        "$geoNear" | "$graphLookup" | "$group" | "$indexStats" | "$limit" |
        "$lookup" | "$match" | "$out" | "$project" | "$redact" | "$replaceRoot" |
        "$sample" | "$skip" | "$sort" | "$sortByCount" | "$unwind" | "$densify" |
        "$fill" | "$setWindowFields" | "$merge" | "$unionWith" | "$search" |
        "$searchMeta" | "$set" | "$unset"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_view_definition_validation() {
        let mut view = ViewDefinition {
            name: "test_view".to_string(),
            source: "test_collection".to_string(),
            view_type: "view".to_string(),
            pipeline: vec![
                json!({
                    "$match": {
                        "status": "active"
                    }
                }),
                json!({
                    "$project": {
                        "name": 1,
                        "email": 1
                    }
                })
            ],
            enable_lookup: false,
            tags: Vec::new(),
            endpoint_base_path: None,
        };

        assert!(view.validate().is_ok());

        // Test empty name
        view.name = "".to_string();
        assert!(view.validate().is_err());

        // Test invalid type
        view.name = "test_view".to_string();
        view.view_type = "collection".to_string();
        assert!(view.validate().is_err());

        // Test empty pipeline
        view.view_type = "view".to_string();
        view.pipeline = Vec::new();
        assert!(view.validate().is_err());
    }

    #[test]
    fn test_view_endpoint_path() {
        let view = ViewDefinition {
            name: "test_view".to_string(),
            source: "test_collection".to_string(),
            view_type: "view".to_string(),
            pipeline: vec![json!({"$match": {"status": "active"}})],
            enable_lookup: false,
            tags: Vec::new(),
            endpoint_base_path: None,
        };

        assert_eq!(view.endpoint_path(), "/test_view");

        let view_with_custom_path = ViewDefinition {
            endpoint_base_path: Some("/custom/path".to_string()),
            ..view
        };

        assert_eq!(view_with_custom_path.endpoint_path(), "/custom/path");
    }

    #[test]
    fn test_get_lookup_stages() {
        let view = ViewDefinition {
            name: "test_view".to_string(),
            source: "orders".to_string(),
            view_type: "view".to_string(),
            pipeline: vec![
                json!({
                    "$lookup": {
                        "from": "customers",
                        "localField": "customerId",
                        "foreignField": "_id",
                        "as": "customer"
                    }
                }),
                json!({
                    "$unwind": "$customer"
                }),
                json!({
                    "$lookup": {
                        "from": "products",
                        "localField": "productId",
                        "foreignField": "_id",
                        "as": "product"
                    }
                })
            ],
            enable_lookup: true,
            tags: Vec::new(),
            endpoint_base_path: None,
        };

        let lookups = view.get_lookup_stages();
        assert_eq!(lookups.len(), 2);
        assert_eq!(lookups[0].from, "customers");
        assert_eq!(lookups[1].from, "products");
    }

    #[test]
    fn test_is_valid_aggregation_stage() {
        assert!(is_valid_aggregation_stage("$match"));
        assert!(is_valid_aggregation_stage("$project"));
        assert!(is_valid_aggregation_stage("$group"));
        assert!(is_valid_aggregation_stage("$lookup"));
        assert!(is_valid_aggregation_stage("$sort"));
        
        assert!(!is_valid_aggregation_stage("$invalid"));
        assert!(!is_valid_aggregation_stage("match"));
        assert!(!is_valid_aggregation_stage(""));
    }

    #[test]
    fn test_bson_pipeline_conversion() {
        let view = ViewDefinition {
            name: "test_view".to_string(),
            source: "test_collection".to_string(),
            view_type: "view".to_string(),
            pipeline: vec![
                json!({
                    "$match": {
                        "status": "active"
                    }
                })
            ],
            enable_lookup: false,
            tags: Vec::new(),
            endpoint_base_path: None,
        };

        let bson_pipeline = view.get_bson_pipeline().unwrap();
        assert_eq!(bson_pipeline.len(), 1);
        assert!(bson_pipeline[0].contains_key("$match"));
    }
}