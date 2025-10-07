use chrono::{DateTime, Utc};
use mongodb::bson::{doc, oid::ObjectId, Document as BsonDocument};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;

/// Document states that control visibility and modification permissions
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum DocumentState {
    /// Document is publicly visible and can be modified
    Public,
    /// Document is in draft state, not publicly visible
    Draft,
    /// Document is in trash, can be restored or permanently deleted
    Trash,
    /// Document is marked for deletion, cannot be modified
    Deleted,
}

impl DocumentState {
    /// Check if a state transition is valid
    pub fn can_transition_to(&self, new_state: &DocumentState) -> bool {
        use DocumentState::*;
        
        match (self, new_state) {
            // From PUBLIC
            (Public, Public) => true,  // Allow setting same state (updates metadata)
            (Public, Draft) => true,
            (Public, Trash) => true,
            (Public, Deleted) => false,
            
            // From DRAFT
            (Draft, Draft) => true,
            (Draft, Public) => true,
            (Draft, Trash) => true,
            (Draft, Deleted) => false,
            
            // From TRASH
            (Trash, Trash) => true,
            (Trash, Public) => true,
            (Trash, Draft) => true,
            (Trash, Deleted) => true,
            
            // From DELETED
            (Deleted, Deleted) => true,
            (Deleted, Trash) => true,
            (Deleted, Public) => false,
            (Deleted, Draft) => false,
        }
    }

    /// Get the default query filter for this state
    pub fn get_default_filter() -> BsonDocument {
        doc! {
            "__STATE__": { 
                "$in": [
                    DocumentState::Public.to_string(),
                    DocumentState::Draft.to_string() 
                ]
            }
        }
    }

    /// Convert to string for MongoDB queries
    pub fn to_string(&self) -> String {
        match self {
            DocumentState::Public => "PUBLIC".to_string(),
            DocumentState::Draft => "DRAFT".to_string(),
            DocumentState::Trash => "TRASH".to_string(),
            DocumentState::Deleted => "DELETED".to_string(),
        }
    }
}

impl std::str::FromStr for DocumentState {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "PUBLIC" => Ok(DocumentState::Public),
            "DRAFT" => Ok(DocumentState::Draft),
            "TRASH" => Ok(DocumentState::Trash),
            "DELETED" => Ok(DocumentState::Deleted),
            _ => Err(format!("Invalid document state: {}", s)),
        }
    }
}

impl Default for DocumentState {
    fn default() -> Self {
        DocumentState::Draft
    }
}

/// Core document structure with metadata fields
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Document {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    
    /// User ID who created the document
    #[serde(rename = "creatorId")]
    pub creator_id: String,
    
    /// Timestamp when the document was created
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    
    /// User ID who last updated the document
    #[serde(rename = "updaterId")]
    pub updater_id: String,
    
    /// Timestamp when the document was last updated
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    
    /// Current state of the document
    #[serde(rename = "__STATE__")]
    pub state: DocumentState,
    
    /// Additional fields as dynamic content
    #[serde(flatten)]
    pub fields: HashMap<String, serde_json::Value>,
}

impl Document {
    /// Create a new document with the given creator ID and fields
    pub fn new(creator_id: String, fields: HashMap<String, serde_json::Value>) -> Self {
        let now = Utc::now();
        
        Self {
            id: None,
            creator_id: creator_id.clone(),
            created_at: now,
            updater_id: creator_id,
            updated_at: now,
            state: DocumentState::Draft,
            fields,
        }
    }

    /// Update the document with new fields and updater information
    pub fn update(&mut self, updater_id: String, fields: HashMap<String, serde_json::Value>) {
        self.updater_id = updater_id;
        self.updated_at = Utc::now();
        
        // Merge new fields with existing ones
        for (key, value) in fields {
            self.fields.insert(key, value);
        }
    }

    /// Change the document state
    pub fn change_state(&mut self, new_state: DocumentState, updater_id: String) -> Result<(), String> {
        if !self.state.can_transition_to(&new_state) {
            return Err(format!(
                "Invalid state transition from {} to {}",
                self.state.to_string(),
                new_state.to_string()
            ));
        }

        self.state = new_state;
        self.updater_id = updater_id;
        self.updated_at = Utc::now();
        
        Ok(())
    }

    /// Convert to BSON document for MongoDB operations
    pub fn to_bson(&self) -> Result<BsonDocument, mongodb::bson::ser::Error> {
        let mut doc = BsonDocument::new();
        
        // Add metadata fields
        if let Some(id) = &self.id {
            doc.insert("_id", id);
        }
        doc.insert("creatorId", &self.creator_id);
        doc.insert("createdAt", self.created_at);
        doc.insert("updaterId", &self.updater_id);
        doc.insert("updatedAt", self.updated_at);
        doc.insert("__STATE__", self.state.to_string());
        
        // Add custom fields
        for (key, value) in &self.fields {
            let bson_value = mongodb::bson::to_bson(value)?;
            doc.insert(key, bson_value);
        }
        
        Ok(doc)
    }

    /// Create from BSON document
    pub fn from_bson(mut doc: BsonDocument) -> Result<Self, mongodb::bson::de::Error> {
        // Extract metadata fields
        let id = doc.remove("_id")
            .and_then(|v| v.as_object_id());
        
        let creator_id = doc.remove("creatorId")
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_default();
            
        let created_at = doc.remove("createdAt")
            .and_then(|v| v.as_datetime().copied())
            .map(|dt| DateTime::from_timestamp_millis(dt.timestamp_millis()).unwrap_or_default())
            .unwrap_or_else(Utc::now);
            
        let updater_id = doc.remove("updaterId")
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| creator_id.clone());
            
        let updated_at = doc.remove("updatedAt")
            .and_then(|v| v.as_datetime().copied())
            .map(|dt| DateTime::from_timestamp_millis(dt.timestamp_millis()).unwrap_or_default())
            .unwrap_or_else(Utc::now);
            
        let state = doc.remove("__STATE__")
            .and_then(|v| v.as_str().map(|s| s.parse().unwrap_or_default()))
            .unwrap_or_default();

        // Convert remaining fields
        let mut fields = HashMap::new();
        for (key, value) in doc {
            let json_value = mongodb::bson::from_bson(value)?;
            fields.insert(key, json_value);
        }

        Ok(Document {
            id,
            creator_id,
            created_at,
            updater_id,
            updated_at,
            state,
            fields,
        })
    }

    /// Get a field value by name
    pub fn get_field(&self, name: &str) -> Option<&serde_json::Value> {
        self.fields.get(name)
    }

    /// Set a field value
    pub fn set_field(&mut self, name: String, value: serde_json::Value) {
        self.fields.insert(name, value);
    }

    /// Remove a field
    pub fn remove_field(&mut self, name: &str) -> Option<serde_json::Value> {
        self.fields.remove(name)
    }

    /// Check if document is in a publicly visible state
    pub fn is_public(&self) -> bool {
        matches!(self.state, DocumentState::Public)
    }

    /// Check if document can be modified
    pub fn can_modify(&self) -> bool {
        !matches!(self.state, DocumentState::Deleted)
    }
}

/// Metadata-only document structure for bulk operations
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DocumentMetadata {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    
    #[serde(rename = "creatorId")]
    pub creator_id: String,
    
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    
    #[serde(rename = "updaterId")]
    pub updater_id: String,
    
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    
    #[serde(rename = "__STATE__")]
    pub state: DocumentState,
}

impl From<&Document> for DocumentMetadata {
    fn from(doc: &Document) -> Self {
        Self {
            id: doc.id.unwrap_or_else(ObjectId::new),
            creator_id: doc.creator_id.clone(),
            created_at: doc.created_at,
            updater_id: doc.updater_id.clone(),
            updated_at: doc.updated_at,
            state: doc.state.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_state_transitions() {
        use DocumentState::*;
        
        // Test valid transitions from PUBLIC
        assert!(Public.can_transition_to(&Public));
        assert!(Public.can_transition_to(&Draft));
        assert!(Public.can_transition_to(&Trash));
        assert!(!Public.can_transition_to(&Deleted));
        
        // Test valid transitions from DRAFT
        assert!(Draft.can_transition_to(&Draft));
        assert!(Draft.can_transition_to(&Public));
        assert!(Draft.can_transition_to(&Trash));
        assert!(!Draft.can_transition_to(&Deleted));
        
        // Test valid transitions from TRASH
        assert!(Trash.can_transition_to(&Trash));
        assert!(Trash.can_transition_to(&Public));
        assert!(Trash.can_transition_to(&Draft));
        assert!(Trash.can_transition_to(&Deleted));
        
        // Test valid transitions from DELETED
        assert!(Deleted.can_transition_to(&Deleted));
        assert!(Deleted.can_transition_to(&Trash));
        assert!(!Deleted.can_transition_to(&Public));
        assert!(!Deleted.can_transition_to(&Draft));
    }

    #[test]
    fn test_document_creation() {
        let mut fields = HashMap::new();
        fields.insert("name".to_string(), serde_json::Value::String("Test".to_string()));
        fields.insert("age".to_string(), serde_json::Value::Number(25.into()));

        let doc = Document::new("user123".to_string(), fields);
        
        assert_eq!(doc.creator_id, "user123");
        assert_eq!(doc.updater_id, "user123");
        assert_eq!(doc.state, DocumentState::Draft);
        assert_eq!(doc.fields.len(), 2);
        assert_eq!(doc.get_field("name"), Some(&serde_json::Value::String("Test".to_string())));
    }

    #[test]
    fn test_document_update() {
        let mut fields = HashMap::new();
        fields.insert("name".to_string(), serde_json::Value::String("Test".to_string()));

        let mut doc = Document::new("user123".to_string(), fields);
        
        let mut update_fields = HashMap::new();
        update_fields.insert("age".to_string(), serde_json::Value::Number(30.into()));
        
        doc.update("user456".to_string(), update_fields);
        
        assert_eq!(doc.updater_id, "user456");
        assert_eq!(doc.fields.len(), 2);
        assert_eq!(doc.get_field("age"), Some(&serde_json::Value::Number(30.into())));
    }

    #[test]
    fn test_document_state_change() {
        let fields = HashMap::new();
        let mut doc = Document::new("user123".to_string(), fields);
        
        // Valid state change
        assert!(doc.change_state(DocumentState::Public, "user123".to_string()).is_ok());
        assert_eq!(doc.state, DocumentState::Public);
        
        // Invalid state change
        assert!(doc.change_state(DocumentState::Deleted, "user123".to_string()).is_err());
        assert_eq!(doc.state, DocumentState::Public); // Should remain unchanged
    }

    #[test]
    fn test_document_state_string_conversion() {
        assert_eq!(DocumentState::Public.to_string(), "PUBLIC");
        assert_eq!(DocumentState::Draft.to_string(), "DRAFT");
        assert_eq!(DocumentState::Trash.to_string(), "TRASH");
        assert_eq!(DocumentState::Deleted.to_string(), "DELETED");

        assert_eq!("PUBLIC".parse::<DocumentState>().unwrap(), DocumentState::Public);
        assert_eq!("DRAFT".parse::<DocumentState>().unwrap(), DocumentState::Draft);
        assert_eq!("TRASH".parse::<DocumentState>().unwrap(), DocumentState::Trash);
        assert_eq!("DELETED".parse::<DocumentState>().unwrap(), DocumentState::Deleted);
    }
}