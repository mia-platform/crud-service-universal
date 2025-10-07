use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;

/// Collection definition structure matching the Node.js version
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CollectionDefinition {
    /// Unique identifier for the collection
    pub id: Option<String>,
    
    /// The endpoint path for CRUD operations
    #[serde(rename = "endpointBasePath")]
    pub endpoint_base_path: String,
    
    /// The MongoDB collection name
    pub name: String,
    
    /// Default state for new documents
    #[serde(rename = "defaultState", default = "default_state")]
    pub default_state: String,
    
    /// Default sorting for queries
    #[serde(rename = "defaultSorting")]
    pub default_sorting: Option<HashMap<String, i32>>,
    
    /// JSON Schema for validation (new format)
    pub schema: Option<JsonSchema>,
    
    /// Fields definition (legacy format)
    pub fields: Option<Vec<FieldDefinition>>,
    
    /// Index definitions
    pub indexes: Vec<IndexDefinition>,
    
    /// Tags for OpenAPI grouping
    #[serde(default)]
    pub tags: Vec<String>,
    
    /// Collection type (collection or view)
    #[serde(rename = "type", default = "default_type")]
    pub collection_type: String,
}

fn default_state() -> String {
    "DRAFT".to_string()
}

fn default_type() -> String {
    "collection".to_string()
}

/// JSON Schema definition for collection validation
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct JsonSchema {
    #[serde(rename = "type")]
    pub schema_type: String,
    
    pub properties: HashMap<String, PropertySchema>,
    
    #[serde(default)]
    pub required: Vec<String>,
    
    #[serde(rename = "additionalProperties", default)]
    pub additional_properties: bool,
}

/// Individual property schema within JSON Schema
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PropertySchema {
    #[serde(rename = "type")]
    pub property_type: Option<String>,
    
    pub format: Option<String>,
    
    pub description: Option<String>,
    
    #[serde(rename = "enum")]
    pub enum_values: Option<Vec<serde_json::Value>>,
    
    pub minimum: Option<f64>,
    
    pub maximum: Option<f64>,
    
    #[serde(rename = "minLength")]
    pub min_length: Option<usize>,
    
    #[serde(rename = "maxLength")]
    pub max_length: Option<usize>,
    
    pub pattern: Option<String>,
    
    pub items: Option<Box<PropertySchema>>,
    
    pub properties: Option<HashMap<String, PropertySchema>>,
    
    #[serde(rename = "additionalProperties")]
    pub additional_properties: Option<bool>,
    
    pub required: Option<Vec<String>>,
    
    pub nullable: Option<bool>,
    
    /// Mia Platform specific configuration
    #[serde(rename = "__mia_configuration")]
    pub mia_configuration: Option<MiaConfiguration>,
}

/// Mia Platform specific field configuration
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MiaConfiguration {
    #[serde(rename = "type")]
    pub field_type: String,
}

/// Legacy field definition structure
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FieldDefinition {
    pub name: String,
    
    #[serde(rename = "type")]
    pub field_type: String,
    
    pub description: Option<String>,
    
    #[serde(default)]
    pub required: bool,
    
    #[serde(default)]
    pub nullable: bool,
    
    /// For Array types
    pub items: Option<Box<FieldDefinition>>,
    
    /// For RawObject types with schema
    pub schema: Option<JsonSchema>,
    
    /// Additional field configurations
    #[serde(flatten)]
    pub additional: HashMap<String, serde_json::Value>,
}

/// Index definition structure
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IndexDefinition {
    pub name: String,
    
    #[serde(rename = "type")]
    pub index_type: IndexType,
    
    #[serde(default)]
    pub unique: bool,
    
    /// Fields for compound indexes
    #[serde(default)]
    pub fields: Vec<IndexField>,
    
    /// Single field for geo indexes
    pub field: Option<String>,
    
    /// Weights for text indexes
    pub weights: Option<HashMap<String, i32>>,
    
    /// TTL for time-based expiration
    #[serde(rename = "expireAfterSeconds")]
    pub expire_after_seconds: Option<i32>,
    
    /// Partial filter
    #[serde(rename = "usePartialFilter", default)]
    pub use_partial_filter: bool,
    
    /// Partial filter expression
    #[serde(rename = "partialFilterExpression")]
    pub partial_filter_expression: Option<String>,
}

/// Index type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum IndexType {
    Normal,
    Text,
    Geo,
    Hashed,
}

/// Individual field in a compound index
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IndexField {
    pub name: String,
    pub order: i32, // 1 for ascending, -1 for descending
}

impl CollectionDefinition {
    /// Get the endpoint path for this collection
    pub fn endpoint_path(&self) -> &str {
        &self.endpoint_base_path
    }

    /// Check if this collection uses the new JSON Schema format
    pub fn uses_json_schema(&self) -> bool {
        self.schema.is_some()
    }

    /// Get all field names from either schema or fields definition
    pub fn get_field_names(&self) -> Vec<String> {
        if let Some(ref schema) = self.schema {
            schema.properties.keys().cloned().collect()
        } else if let Some(ref fields) = self.fields {
            fields.iter().map(|f| f.name.clone()).collect()
        } else {
            Vec::new()
        }
    }

    /// Get required field names
    pub fn get_required_fields(&self) -> Vec<String> {
        if let Some(ref schema) = self.schema {
            schema.required.clone()
        } else if let Some(ref fields) = self.fields {
            fields
                .iter()
                .filter(|f| f.required)
                .map(|f| f.name.clone())
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Validate that the collection definition is correct
    pub fn validate(&self) -> Result<(), String> {
        // Check that either schema or fields is provided
        if self.schema.is_none() && self.fields.is_none() {
            return Err("Collection must have either 'schema' or 'fields' defined".to_string());
        }

        // Validate endpoint path
        if self.endpoint_base_path.is_empty() {
            return Err("endpointBasePath cannot be empty".to_string());
        }

        if !self.endpoint_base_path.starts_with('/') {
            return Err("endpointBasePath must start with '/'".to_string());
        }

        // Validate collection name
        if self.name.is_empty() {
            return Err("Collection name cannot be empty".to_string());
        }

        // Validate default state
        if !["PUBLIC", "DRAFT", "TRASH", "DELETED"].contains(&self.default_state.as_str()) {
            return Err(format!("Invalid default state: {}", self.default_state));
        }

        // Validate indexes
        for (i, index) in self.indexes.iter().enumerate() {
            if let Err(e) = index.validate() {
                return Err(format!("Index {} is invalid: {}", i, e));
            }
        }

        Ok(())
    }
}

impl IndexDefinition {
    /// Validate the index definition
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Index name cannot be empty".to_string());
        }

        match self.index_type {
            IndexType::Normal | IndexType::Text | IndexType::Hashed => {
                if self.fields.is_empty() {
                    return Err("Normal, text, and hashed indexes require at least one field".to_string());
                }
            }
            IndexType::Geo => {
                if self.field.is_none() && self.fields.is_empty() {
                    return Err("Geo index requires either 'field' or 'fields' to be specified".to_string());
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collection_definition_validation() {
        let mut collection = CollectionDefinition {
            id: None,
            endpoint_base_path: "/test".to_string(),
            name: "test_collection".to_string(),
            default_state: "DRAFT".to_string(),
            default_sorting: None,
            schema: Some(JsonSchema {
                schema_type: "object".to_string(),
                properties: HashMap::new(),
                required: Vec::new(),
                additional_properties: false,
            }),
            fields: None,
            indexes: Vec::new(),
            tags: Vec::new(),
            collection_type: "collection".to_string(),
        };

        assert!(collection.validate().is_ok());

        // Test invalid endpoint path
        collection.endpoint_base_path = "invalid".to_string();
        assert!(collection.validate().is_err());

        // Test empty name
        collection.endpoint_base_path = "/test".to_string();
        collection.name = "".to_string();
        assert!(collection.validate().is_err());
    }

    #[test]
    fn test_index_definition_validation() {
        let index = IndexDefinition {
            name: "test_index".to_string(),
            index_type: IndexType::Normal,
            unique: false,
            fields: vec![IndexField {
                name: "field1".to_string(),
                order: 1,
            }],
            field: None,
            weights: None,
            expire_after_seconds: None,
            use_partial_filter: false,
            partial_filter_expression: None,
        };

        assert!(index.validate().is_ok());

        // Test geo index with field
        let geo_index = IndexDefinition {
            name: "geo_index".to_string(),
            index_type: IndexType::Geo,
            unique: false,
            fields: Vec::new(),
            field: Some("location".to_string()),
            weights: None,
            expire_after_seconds: None,
            use_partial_filter: false,
            partial_filter_expression: None,
        };

        assert!(geo_index.validate().is_ok());
    }

    #[test]
    fn test_collection_field_names() {
        let mut properties = HashMap::new();
        properties.insert("name".to_string(), PropertySchema {
            property_type: Some("string".to_string()),
            format: None,
            description: None,
            enum_values: None,
            minimum: None,
            maximum: None,
            min_length: None,
            max_length: None,
            pattern: None,
            items: None,
            properties: None,
            additional_properties: None,
            required: None,
            nullable: None,
            mia_configuration: None,
        });

        let collection = CollectionDefinition {
            id: None,
            endpoint_base_path: "/test".to_string(),
            name: "test".to_string(),
            default_state: "DRAFT".to_string(),
            default_sorting: None,
            schema: Some(JsonSchema {
                schema_type: "object".to_string(),
                properties,
                required: vec!["name".to_string()],
                additional_properties: false,
            }),
            fields: None,
            indexes: Vec::new(),
            tags: Vec::new(),
            collection_type: "collection".to_string(),
        };

        let field_names = collection.get_field_names();
        assert_eq!(field_names, vec!["name"]);

        let required_fields = collection.get_required_fields();
        assert_eq!(required_fields, vec!["name"]);
    }
}