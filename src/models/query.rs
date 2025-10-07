use mongodb::bson::{doc, Document as BsonDocument};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::{ToSchema, IntoParams};

use crate::errors::{AppError, AppResult};

/// Query parameters for filtering, sorting, and pagination
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, IntoParams)]
pub struct QueryParams {
    /// MongoDB query filter
    pub filter: Option<serde_json::Value>,
    
    /// Sorting specification
    pub sort: Option<HashMap<String, i32>>,
    
    /// Fields to project (include/exclude)
    pub projection: Option<HashMap<String, i32>>,
    
    /// Number of documents to skip
    pub skip: Option<u64>,
    
    /// Maximum number of documents to return
    pub limit: Option<u64>,
    
    /// Document state filter
    pub state: Option<String>,
    
    /// Use estimated document count (faster but less accurate)
    #[serde(rename = "useEstimate")]
    pub use_estimate: Option<bool>,
    
    /// Additional query parameters
    #[serde(flatten)]
    pub additional: HashMap<String, serde_json::Value>,
}

impl QueryParams {
    pub fn new() -> Self {
        Self {
            filter: None,
            sort: None,
            projection: None,
            skip: None,
            limit: None,
            state: None,
            use_estimate: None,
            additional: HashMap::new(),
        }
    }

    /// Apply default limits to prevent resource exhaustion
    pub fn apply_limits(&mut self, max_limit: u64) -> AppResult<()> {
        // Apply maximum limit
        if let Some(limit) = self.limit {
            if limit > max_limit {
                return Err(AppError::bad_request(format!(
                    "Limit {} exceeds maximum allowed limit of {}",
                    limit, max_limit
                )));
            }
        } else {
            self.limit = Some(max_limit.min(200)); // Default limit
        }

        // Ensure skip is not negative (handled by type system, but good to validate)
        if let Some(skip) = self.skip {
            if skip > 1_000_000 {
                return Err(AppError::bad_request(
                    "Skip value is too large (max: 1,000,000)"
                ));
            }
        }

        Ok(())
    }

    /// Convert to MongoDB find options
    pub fn to_find_options(&self) -> mongodb::options::FindOptions {
        let mut options = mongodb::options::FindOptions::default();
        
        if let Some(limit) = self.limit {
            options.limit = Some(limit as i64);
        }
        
        if let Some(skip) = self.skip {
            options.skip = Some(skip);
        }
        
        if let Some(ref sort) = self.sort {
            let sort_doc = sort
                .iter()
                .map(|(k, v)| (k.clone(), mongodb::bson::Bson::Int32(*v)))
                .collect();
            options.sort = Some(sort_doc);
        }
        
        if let Some(ref projection) = self.projection {
            let projection_doc = projection
                .iter()
                .map(|(k, v)| (k.clone(), mongodb::bson::Bson::Int32(*v)))
                .collect();
            options.projection = Some(projection_doc);
        }

        options
    }

    /// Build MongoDB filter document
    pub fn build_filter(&self) -> AppResult<BsonDocument> {
        let mut filter = BsonDocument::new();

        // Add custom filter
        if let Some(ref custom_filter) = self.filter {
            let custom_doc = mongodb::bson::to_document(custom_filter)
                .map_err(|e| AppError::bad_request(format!("Invalid filter: {}", e)))?;
            
            for (key, value) in custom_doc {
                filter.insert(key, value);
            }
        }

        // Add state filter
        if let Some(ref state) = self.state {
            filter.insert("__STATE__", state);
        } else {
            // Default state filter (exclude DELETED documents)
            filter.insert(
                "__STATE__",
                doc! {
                    "$ne": "DELETED"
                },
            );
        }

        Ok(filter)
    }
}

impl Default for QueryParams {
    fn default() -> Self {
        Self::new()
    }
}

/// Query builder for complex MongoDB operations
pub struct QueryBuilder {
    filter: BsonDocument,
    sort: Option<BsonDocument>,
    projection: Option<BsonDocument>,
    limit: Option<i64>,
    skip: Option<u64>,
}

impl QueryBuilder {
    pub fn new() -> Self {
        Self {
            filter: BsonDocument::new(),
            sort: None,
            projection: None,
            limit: None,
            skip: None,
        }
    }

    pub fn filter(mut self, key: &str, value: mongodb::bson::Bson) -> Self {
        self.filter.insert(key, value);
        self
    }

    pub fn filter_doc(mut self, doc: BsonDocument) -> Self {
        for (key, value) in doc {
            self.filter.insert(key, value);
        }
        self
    }

    pub fn sort(mut self, field: &str, direction: i32) -> Self {
        let sort_doc = self.sort.get_or_insert_with(BsonDocument::new);
        sort_doc.insert(field, direction);
        self
    }

    pub fn sort_doc(mut self, sort: BsonDocument) -> Self {
        self.sort = Some(sort);
        self
    }

    pub fn project(mut self, field: &str, include: bool) -> Self {
        let projection_doc = self.projection.get_or_insert_with(BsonDocument::new);
        projection_doc.insert(field, if include { 1 } else { 0 });
        self
    }

    pub fn projection_doc(mut self, projection: BsonDocument) -> Self {
        self.projection = Some(projection);
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn skip(mut self, skip: u64) -> Self {
        self.skip = Some(skip);
        self
    }

    pub fn exclude_deleted(mut self) -> Self {
        self.filter.insert(
            "__STATE__",
            doc! {
                "$ne": "DELETED"
            },
        );
        self
    }

    pub fn only_public(mut self) -> Self {
        self.filter.insert("__STATE__", "PUBLIC");
        self
    }

    pub fn state_in(mut self, states: Vec<&str>) -> Self {
        self.filter.insert(
            "__STATE__",
            doc! {
                "$in": states
            },
        );
        self
    }

    pub fn build_find_options(self) -> mongodb::options::FindOptions {
        let mut options = mongodb::options::FindOptions::default();
        
        if let Some(sort) = self.sort {
            options.sort = Some(sort);
        }
        
        if let Some(projection) = self.projection {
            options.projection = Some(projection);
        }
        
        if let Some(limit) = self.limit {
            options.limit = Some(limit);
        }
        
        if let Some(skip) = self.skip {
            options.skip = Some(skip);
        }

        options
    }

    pub fn build_filter(self) -> BsonDocument {
        self.filter
    }
}

impl Default for QueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Text search query parameters
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TextSearchParams {
    /// Search text
    pub text: String,
    
    /// Language for text search
    pub language: Option<String>,
    
    /// Case sensitivity
    #[serde(rename = "caseSensitive")]
    pub case_sensitive: Option<bool>,
    
    /// Diacritic sensitivity
    #[serde(rename = "diacriticSensitive")]
    pub diacritic_sensitive: Option<bool>,
}

impl TextSearchParams {
    pub fn to_text_query(&self) -> BsonDocument {
        let mut search_doc = doc! {
            "$text": {
                "$search": &self.text
            }
        };

        if let Some(ref language) = self.language {
            search_doc
                .get_document_mut("$text")
                .unwrap()
                .insert("$language", language);
        }

        if let Some(case_sensitive) = self.case_sensitive {
            search_doc
                .get_document_mut("$text")
                .unwrap()
                .insert("$caseSensitive", case_sensitive);
        }

        if let Some(diacritic_sensitive) = self.diacritic_sensitive {
            search_doc
                .get_document_mut("$text")
                .unwrap()
                .insert("$diacriticSensitive", diacritic_sensitive);
        }

        search_doc
    }
}

/// Aggregation pipeline builder
pub struct AggregationBuilder {
    pipeline: Vec<BsonDocument>,
}

impl AggregationBuilder {
    pub fn new() -> Self {
        Self {
            pipeline: Vec::new(),
        }
    }

    pub fn match_stage(mut self, filter: BsonDocument) -> Self {
        self.pipeline.push(doc! { "$match": filter });
        self
    }

    pub fn sort_stage(mut self, sort: BsonDocument) -> Self {
        self.pipeline.push(doc! { "$sort": sort });
        self
    }

    pub fn project_stage(mut self, projection: BsonDocument) -> Self {
        self.pipeline.push(doc! { "$project": projection });
        self
    }

    pub fn limit_stage(mut self, limit: i64) -> Self {
        self.pipeline.push(doc! { "$limit": limit });
        self
    }

    pub fn skip_stage(mut self, skip: u64) -> Self {
        self.pipeline.push(doc! { "$skip": skip as i64 });
        self
    }

    pub fn group_stage(mut self, group: BsonDocument) -> Self {
        self.pipeline.push(doc! { "$group": group });
        self
    }

    pub fn lookup_stage(
        mut self,
        from: &str,
        local_field: &str,
        foreign_field: &str,
        as_field: &str,
    ) -> Self {
        self.pipeline.push(doc! {
            "$lookup": {
                "from": from,
                "localField": local_field,
                "foreignField": foreign_field,
                "as": as_field
            }
        });
        self
    }

    pub fn unwind_stage(mut self, field: &str, preserve_null: bool) -> Self {
        self.pipeline.push(doc! {
            "$unwind": {
                "path": format!("${}", field),
                "preserveNullAndEmptyArrays": preserve_null
            }
        });
        self
    }

    pub fn add_stage(mut self, stage: BsonDocument) -> Self {
        self.pipeline.push(stage);
        self
    }

    pub fn build(self) -> Vec<BsonDocument> {
        self.pipeline
    }
}

impl Default for AggregationBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_params_apply_limits() {
        let mut params = QueryParams::new();
        params.limit = Some(1000);
        
        assert!(params.apply_limits(500).is_err());
        
        params.limit = Some(100);
        assert!(params.apply_limits(500).is_ok());
        
        // Test default limit
        params.limit = None;
        assert!(params.apply_limits(500).is_ok());
        assert_eq!(params.limit, Some(200));
    }

    #[test]
    fn test_query_builder() {
        let filter = QueryBuilder::new()
            .filter("name", mongodb::bson::Bson::String("test".to_string()))
            .sort("createdAt", -1)
            .limit(10)
            .exclude_deleted()
            .build_filter();

        assert!(filter.contains_key("name"));
        assert!(filter.contains_key("__STATE__"));
    }

    #[test]
    fn test_text_search_params() {
        let params = TextSearchParams {
            text: "search term".to_string(),
            language: Some("en".to_string()),
            case_sensitive: Some(true),
            diacritic_sensitive: Some(false),
        };

        let query = params.to_text_query();
        assert!(query.contains_key("$text"));
        
        let text_doc = query.get_document("$text").unwrap();
        assert_eq!(text_doc.get_str("$search").unwrap(), "search term");
        assert_eq!(text_doc.get_str("$language").unwrap(), "en");
        assert_eq!(text_doc.get_bool("$caseSensitive").unwrap(), true);
        assert_eq!(text_doc.get_bool("$diacriticSensitive").unwrap(), false);
    }

    #[test]
    fn test_aggregation_builder() {
        let pipeline = AggregationBuilder::new()
            .match_stage(doc! { "status": "active" })
            .sort_stage(doc! { "createdAt": -1 })
            .limit_stage(10)
            .build();

        assert_eq!(pipeline.len(), 3);
        assert!(pipeline[0].contains_key("$match"));
        assert!(pipeline[1].contains_key("$sort"));
        assert!(pipeline[2].contains_key("$limit"));
    }
}