use std::{fs, path::Path};
use walkdir::WalkDir;

use crate::{
    errors::{AppError, AppResult},
    models::{collection::CollectionDefinition, view::ViewDefinition},
};

/// Load collection definitions from the specified directory
pub fn load_collections<P: AsRef<Path>>(collections_dir: P) -> AppResult<Vec<CollectionDefinition>> {
    let collections_dir = collections_dir.as_ref();
    
    if !collections_dir.exists() {
        return Err(AppError::Config(anyhow::anyhow!(
            "Collections directory does not exist: {:?}",
            collections_dir
        )));
    }

    if !collections_dir.is_dir() {
        return Err(AppError::Config(anyhow::anyhow!(
            "Collections path is not a directory: {:?}",
            collections_dir
        )));
    }

    let mut collections = Vec::new();

    // Walk through the directory and find all .js, .json files
    for entry in WalkDir::new(collections_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        
        // Check if the file has a valid extension
        if let Some(extension) = path.extension().and_then(|s| s.to_str()) {
            if matches!(extension, "js" | "json") {
                match load_collection_file(path) {
                    Ok(collection) => {
                        // Validate the collection before adding it
                        if let Err(e) = collection.validate() {
                            tracing::warn!(
                                "Invalid collection definition in {:?}: {}",
                                path, e
                            );
                            continue;
                        }
                        
                        tracing::info!(
                            "Loaded collection '{}' from {:?}",
                            collection.name, path
                        );
                        collections.push(collection);
                    }
                    Err(e) => {
                        tracing::warn!(
                            "Failed to load collection from {:?}: {}",
                            path, e
                        );
                    }
                }
            }
        }
    }

    tracing::info!(
        "Loaded {} collection definitions from {:?}",
        collections.len(),
        collections_dir
    );

    Ok(collections)
}

/// Load view definitions from the specified directory
pub fn load_views<P: AsRef<Path>>(views_dir: P) -> AppResult<Vec<ViewDefinition>> {
    let views_dir = views_dir.as_ref();
    
    if !views_dir.exists() {
        return Err(AppError::Config(anyhow::anyhow!(
            "Views directory does not exist: {:?}",
            views_dir
        )));
    }

    if !views_dir.is_dir() {
        return Err(AppError::Config(anyhow::anyhow!(
            "Views path is not a directory: {:?}",
            views_dir
        )));
    }

    let mut views = Vec::new();

    // Walk through the directory and find all .js, .json files
    for entry in WalkDir::new(views_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        
        // Check if the file has a valid extension
        if let Some(extension) = path.extension().and_then(|s| s.to_str()) {
            if matches!(extension, "js" | "json") {
                match load_view_file(path) {
                    Ok(view) => {
                        // Validate the view before adding it
                        if let Err(e) = view.validate() {
                            tracing::warn!(
                                "Invalid view definition in {:?}: {}",
                                path, e
                            );
                            continue;
                        }
                        
                        tracing::info!(
                            "Loaded view '{}' from {:?}",
                            view.name, path
                        );
                        views.push(view);
                    }
                    Err(e) => {
                        tracing::warn!(
                            "Failed to load view from {:?}: {}",
                            path, e
                        );
                    }
                }
            }
        }
    }

    tracing::info!(
        "Loaded {} view definitions from {:?}",
        views.len(),
        views_dir
    );

    Ok(views)
}

/// Load a single collection definition file
fn load_collection_file<P: AsRef<Path>>(file_path: P) -> AppResult<CollectionDefinition> {
    let file_path = file_path.as_ref();
    let content = fs::read_to_string(file_path)
        .map_err(|e| AppError::Config(anyhow::anyhow!(
            "Failed to read collection file {:?}: {}",
            file_path, e
        )))?;

    let collection = if file_path.extension().and_then(|s| s.to_str()) == Some("js") {
        // For .js files, we need to extract the JSON from the module.exports
        parse_javascript_module(&content)?
    } else {
        // For .json files, parse directly
        serde_json::from_str(&content)
            .map_err(|e| AppError::Config(anyhow::anyhow!(
                "Failed to parse collection JSON in {:?}: {}",
                file_path, e
            )))?
    };

    Ok(collection)
}

/// Load a single view definition file
fn load_view_file<P: AsRef<Path>>(file_path: P) -> AppResult<ViewDefinition> {
    let file_path = file_path.as_ref();
    let content = fs::read_to_string(file_path)
        .map_err(|e| AppError::Config(anyhow::anyhow!(
            "Failed to read view file {:?}: {}",
            file_path, e
        )))?;

    let view = if file_path.extension().and_then(|s| s.to_str()) == Some("js") {
        // For .js files, we need to extract the JSON from the module.exports
        parse_javascript_module(&content)?
    } else {
        // For .json files, parse directly
        serde_json::from_str(&content)
            .map_err(|e| AppError::Config(anyhow::anyhow!(
                "Failed to parse view JSON in {:?}: {}",
                file_path, e
            )))?
    };

    Ok(view)
}

/// Parse a JavaScript module.exports and extract the JSON object
fn parse_javascript_module<T>(content: &str) -> AppResult<T>
where
    T: serde::de::DeserializeOwned,
{
    // This is a simplified JavaScript parser that handles basic module.exports patterns
    // For a production system, you might want to use a proper JavaScript engine like V8
    
    // Look for common patterns:
    // - module.exports = { ... }
    // - module.exports = require(...) (not supported in this simple implementation)
    
    let trimmed = content.trim();
    
    // Find the start of the object definition
    if let Some(start_pos) = find_object_start(trimmed) {
        // Extract everything from the object start to the end
        let object_part = &trimmed[start_pos..];
        
        // Find the matching closing brace
        if let Some(end_pos) = find_matching_brace(object_part) {
            let json_str = &object_part[..=end_pos];
            
            // Try to parse as JSON
            serde_json::from_str(json_str)
                .map_err(|e| AppError::Config(anyhow::anyhow!(
                    "Failed to parse JavaScript module as JSON: {}",
                    e
                )))
        } else {
            Err(AppError::Config(anyhow::anyhow!(
                "Could not find matching closing brace in JavaScript module"
            )))
        }
    } else {
        Err(AppError::Config(anyhow::anyhow!(
            "Could not find object definition in JavaScript module"
        )))
    }
}

/// Find the start position of an object definition in JavaScript
fn find_object_start(content: &str) -> Option<usize> {
    // Look for patterns like "module.exports = {" or "= {"
    let patterns = [
        "module.exports = {",
        "module.exports={",
        "exports = {",
        "exports={",
    ];
    
    for pattern in &patterns {
        if let Some(pos) = content.find(pattern) {
            // Find the opening brace
            if let Some(brace_pos) = content[pos..].find('{') {
                return Some(pos + brace_pos);
            }
        }
    }
    
    // Fallback: just look for the first opening brace
    content.find('{')
}

/// Find the matching closing brace for an opening brace
fn find_matching_brace(content: &str) -> Option<usize> {
    let mut brace_count = 0;
    let mut in_string = false;
    let mut escape_next = false;
    let chars: Vec<char> = content.chars().collect();
    
    for (i, &ch) in chars.iter().enumerate() {
        if escape_next {
            escape_next = false;
            continue;
        }
        
        match ch {
            '\\' if in_string => escape_next = true,
            '"' | '\'' => in_string = !in_string,
            '{' if !in_string => brace_count += 1,
            '}' if !in_string => {
                brace_count -= 1;
                if brace_count == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    #[test]
    fn test_load_collections_from_json() {
        let temp_dir = TempDir::new().unwrap();
        let collections_dir = temp_dir.path().join("collections");
        fs::create_dir(&collections_dir).unwrap();

        // Create a test collection file
        let collection_content = r#"{
            "name": "test_collection",
            "endpointBasePath": "/test",
            "defaultState": "DRAFT",
            "schema": {
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string"
                    }
                },
                "required": ["name"],
                "additionalProperties": false
            },
            "indexes": []
        }"#;

        let collection_file = collections_dir.join("test.json");
        fs::write(&collection_file, collection_content).unwrap();

        let collections = load_collections(&collections_dir).unwrap();
        assert_eq!(collections.len(), 1);
        assert_eq!(collections[0].name, "test_collection");
        assert_eq!(collections[0].endpoint_base_path, "/test");
    }

    #[test]
    fn test_load_collections_from_js() {
        let temp_dir = TempDir::new().unwrap();
        let collections_dir = temp_dir.path().join("collections");
        fs::create_dir(&collections_dir).unwrap();

        // Create a test JavaScript collection file
        let collection_content = r#"
        module.exports = {
            "name": "test_collection",
            "endpointBasePath": "/test",
            "defaultState": "DRAFT",
            "schema": {
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string"
                    }
                },
                "required": ["name"],
                "additionalProperties": false
            },
            "indexes": []
        };
        "#;

        let collection_file = collections_dir.join("test.js");
        fs::write(&collection_file, collection_content).unwrap();

        let collections = load_collections(&collections_dir).unwrap();
        assert_eq!(collections.len(), 1);
        assert_eq!(collections[0].name, "test_collection");
    }

    #[test]
    fn test_parse_javascript_module() {
        let js_content = r#"
        module.exports = {
            "name": "test",
            "value": 42,
            "nested": {
                "key": "value"
            }
        };
        "#;

        let result: serde_json::Value = parse_javascript_module(js_content).unwrap();
        assert_eq!(result["name"], "test");
        assert_eq!(result["value"], 42);
        assert_eq!(result["nested"]["key"], "value");
    }

    #[test]
    fn test_find_object_start() {
        assert_eq!(find_object_start("module.exports = { test: 1 }"), Some(17));
        assert_eq!(find_object_start("module.exports={ test: 1 }"), Some(15));
        assert_eq!(find_object_start("{ test: 1 }"), Some(0));
        assert_eq!(find_object_start("no object here"), None);
    }

    #[test]
    fn test_find_matching_brace() {
        assert_eq!(find_matching_brace("{ test: 1 }"), Some(10));
        assert_eq!(find_matching_brace("{ nested: { inner: 1 } }"), Some(23));
        assert_eq!(find_matching_brace("{ \"string with } brace\": 1 }"), Some(27));
        assert_eq!(find_matching_brace("{ unmatched"), None);
    }

    #[test]
    fn test_load_views() {
        let temp_dir = TempDir::new().unwrap();
        let views_dir = temp_dir.path().join("views");
        fs::create_dir(&views_dir).unwrap();

        // Create a test view file
        let view_content = r#"{
            "name": "test_view",
            "source": "test_collection",
            "type": "view",
            "pipeline": [
                {
                    "$match": {
                        "status": "active"
                    }
                }
            ]
        }"#;

        let view_file = views_dir.join("test_view.json");
        fs::write(&view_file, view_content).unwrap();

        let views = load_views(&views_dir).unwrap();
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].name, "test_view");
        assert_eq!(views[0].source, "test_collection");
        assert_eq!(views[0].pipeline.len(), 1);
    }
}