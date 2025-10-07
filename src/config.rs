use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// MongoDB connection string
    pub mongodb_url: String,

    /// Maximum idle time for MongoDB connections (in milliseconds)
    pub mongodb_max_idle_time_ms: u64,

    /// Path to collection definitions folder
    pub collection_definition_folder: PathBuf,

    /// Path to views definitions folder (optional)
    pub views_definition_folder: Option<PathBuf>,

    /// Header key for user ID
    pub user_id_header_key: String,

    /// Enable CRUD limit constraints
    pub crud_limit_constraint_enabled: bool,

    /// Maximum limit for CRUD operations
    pub crud_max_limit: usize,

    /// Enable strict output validation
    pub enable_strict_output_validation: bool,

    /// Maximum multipart file size in MB
    pub max_multipart_file_bytes: usize,

    /// Trusted proxy addresses
    pub trusted_proxies: String,

    /// OpenAPI specification type
    pub open_api_specification: OpenApiSpec,

    /// Allow disk use in MongoDB queries
    pub allow_disk_use_in_queries: bool,

    /// Helpers prefix for utility endpoints
    pub helpers_prefix: String,

    /// Disable index management
    pub disable_index_management: bool,

    /// Server port
    pub port: u16,

    /// Log level
    pub log_level: String,

    // Encryption configuration
    /// KMS provider
    pub kms_provider: KmsProvider,

    /// Key vault namespace (for encryption)
    pub key_vault_namespace: Option<String>,

    /// Local master key path (for local encryption)
    pub local_master_key_path: Option<PathBuf>,

    /// Crypt shared library path
    pub crypt_shared_lib_path: Option<PathBuf>,

    // GCP KMS configuration
    /// GCP KMS email
    pub kms_gcp_email: Option<String>,

    /// GCP project ID
    pub kms_gcp_project_id: Option<String>,

    /// GCP location
    pub kms_gcp_location: Option<String>,

    /// GCP key ring
    pub kms_gcp_key_ring: Option<String>,

    /// GCP key name
    pub kms_gcp_key_name: Option<String>,

    /// GCP private key path
    pub kms_gcp_private_key_path: Option<PathBuf>,

    // JWT configuration
    /// JWT secret key
    pub jwt_secret: Option<String>,

    /// JWT expiration time in seconds
    pub jwt_expiration: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OpenApiSpec {
    Swagger,
    OpenApi,
}

impl std::str::FromStr for OpenApiSpec {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "swagger" => Ok(OpenApiSpec::Swagger),
            "openapi" => Ok(OpenApiSpec::OpenApi),
            _ => Err(format!("Invalid OpenAPI specification: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KmsProvider {
    None,
    Local,
    Gcp,
}

impl std::str::FromStr for KmsProvider {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "none" => Ok(KmsProvider::None),
            "local" => Ok(KmsProvider::Local),
            "gcp" => Ok(KmsProvider::Gcp),
            _ => Err(format!("Invalid KMS provider: {}", s)),
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        // Load .env file if present
        dotenv::dotenv().ok();
        
        // Load configuration from environment variables
        let config = AppConfig {
            mongodb_url: std::env::var("MONGODB_URL")
                .map_err(|_| anyhow::anyhow!("MONGODB_URL environment variable is required"))?,
            
            mongodb_max_idle_time_ms: std::env::var("MONGODB_MAX_IDLE_TIME_MS")
                .unwrap_or_else(|_| "0".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid MONGODB_MAX_IDLE_TIME_MS"))?,
            
            collection_definition_folder: std::env::var("COLLECTION_DEFINITION_FOLDER")
                .map_err(|_| anyhow::anyhow!("COLLECTION_DEFINITION_FOLDER environment variable is required"))?
                .into(),
            
            views_definition_folder: std::env::var("VIEWS_DEFINITION_FOLDER")
                .ok()
                .map(PathBuf::from),
            
            user_id_header_key: std::env::var("USER_ID_HEADER_KEY")
                .map_err(|_| anyhow::anyhow!("USER_ID_HEADER_KEY environment variable is required"))?,
            
            crud_limit_constraint_enabled: std::env::var("CRUD_LIMIT_CONSTRAINT_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid CRUD_LIMIT_CONSTRAINT_ENABLED"))?,
            
            crud_max_limit: std::env::var("CRUD_MAX_LIMIT")
                .unwrap_or_else(|_| "200".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid CRUD_MAX_LIMIT"))?,
            
            enable_strict_output_validation: std::env::var("ENABLE_STRICT_OUTPUT_VALIDATION")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid ENABLE_STRICT_OUTPUT_VALIDATION"))?,
            
            max_multipart_file_bytes: std::env::var("MAX_MULTIPART_FILE_BYTES")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid MAX_MULTIPART_FILE_BYTES"))?,
            
            trusted_proxies: std::env::var("TRUSTED_PROXIES")
                .unwrap_or_else(|_| "10.0.0.0/8,172.16.0.0/12,192.168.0.0/16".to_string()),
            
            open_api_specification: std::env::var("OPEN_API_SPECIFICATION")
                .unwrap_or_else(|_| "swagger".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid OPEN_API_SPECIFICATION"))?,
            
            allow_disk_use_in_queries: std::env::var("ALLOW_DISK_USE_IN_QUERIES")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid ALLOW_DISK_USE_IN_QUERIES"))?,
            
            helpers_prefix: std::env::var("HELPERS_PREFIX")
                .unwrap_or_else(|_| "/-/".to_string()),
            
            disable_index_management: std::env::var("DISABLE_INDEX_MANAGEMENT")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid DISABLE_INDEX_MANAGEMENT"))?,
            
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid PORT"))?,
            
            log_level: std::env::var("LOG_LEVEL")
                .unwrap_or_else(|_| "info".to_string()),
            
            kms_provider: std::env::var("KMS_PROVIDER")
                .unwrap_or_else(|_| "none".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid KMS_PROVIDER"))?,
            
            key_vault_namespace: std::env::var("KEY_VAULT_NAMESPACE").ok(),
            local_master_key_path: std::env::var("LOCAL_MASTER_KEY_PATH").ok().map(PathBuf::from),
            crypt_shared_lib_path: std::env::var("CRYPT_SHARED_LIB_PATH").ok().map(PathBuf::from),
            
            kms_gcp_email: std::env::var("KMS_GCP_EMAIL").ok(),
            kms_gcp_project_id: std::env::var("KMS_GCP_PROJECT_ID").ok(),
            kms_gcp_location: std::env::var("KMS_GCP_LOCATION").ok(),
            kms_gcp_key_ring: std::env::var("KMS_GCP_KEY_RING").ok(),
            kms_gcp_key_name: std::env::var("KMS_GCP_KEY_NAME").ok(),
            kms_gcp_private_key_path: std::env::var("KMS_GCP_PRIVATE_KEY_PATH").ok().map(PathBuf::from),
            
            jwt_secret: std::env::var("JWT_SECRET").ok(),
            jwt_expiration: std::env::var("JWT_EXPIRATION")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()
                .map_err(|_| anyhow::anyhow!("Invalid JWT_EXPIRATION"))?,
        };
        
        // Validate configuration
        config.validate()?;
        
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        // Validate MongoDB URL
        if self.mongodb_url.is_empty() {
            return Err(anyhow::anyhow!("MONGODB_URL is required"));
        }

        // Validate collection definition folder exists
        if !self.collection_definition_folder.exists() {
            return Err(anyhow::anyhow!(
                "Collection definition folder does not exist: {:?}",
                self.collection_definition_folder
            ));
        }

        // Validate views definition folder if provided
        if let Some(ref views_folder) = self.views_definition_folder {
            if !views_folder.exists() {
                return Err(anyhow::anyhow!(
                    "Views definition folder does not exist: {:?}",
                    views_folder
                ));
            }
        }

        // Validate user ID header key
        if self.user_id_header_key.is_empty() {
            return Err(anyhow::anyhow!("USER_ID_HEADER_KEY is required"));
        }

        // Validate encryption configuration
        match self.kms_provider {
            KmsProvider::Local => {
                if self.local_master_key_path.is_none() {
                    return Err(anyhow::anyhow!(
                        "LOCAL_MASTER_KEY_PATH is required when using local KMS provider"
                    ));
                }
                if self.key_vault_namespace.is_none() {
                    return Err(anyhow::anyhow!(
                        "KEY_VAULT_NAMESPACE is required when using local KMS provider"
                    ));
                }
            }
            KmsProvider::Gcp => {
                let required_fields = [
                    ("KMS_GCP_EMAIL", &self.kms_gcp_email),
                    ("KMS_GCP_PROJECT_ID", &self.kms_gcp_project_id),
                    ("KMS_GCP_LOCATION", &self.kms_gcp_location),
                    ("KMS_GCP_KEY_RING", &self.kms_gcp_key_ring),
                    ("KMS_GCP_KEY_NAME", &self.kms_gcp_key_name),
                ];

                for (field_name, field_value) in required_fields {
                    if field_value.is_none() {
                        return Err(anyhow::anyhow!(
                            "{} is required when using GCP KMS provider",
                            field_name
                        ));
                    }
                }

                if self.kms_gcp_private_key_path.is_none() {
                    return Err(anyhow::anyhow!(
                        "KMS_GCP_PRIVATE_KEY_PATH is required when using GCP KMS provider"
                    ));
                }

                if self.key_vault_namespace.is_none() {
                    return Err(anyhow::anyhow!(
                        "KEY_VAULT_NAMESPACE is required when using GCP KMS provider"
                    ));
                }
            }
            KmsProvider::None => {
                // No additional validation needed
            }
        }

        // Validate key vault namespace format if provided
        if let Some(ref namespace) = self.key_vault_namespace {
            if !namespace.contains('.') {
                return Err(anyhow::anyhow!(
                    "KEY_VAULT_NAMESPACE must be in format 'database.collection'"
                ));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    #[test]
    fn test_config_validation() {
        let temp_dir = TempDir::new().unwrap();
        let collections_dir = temp_dir.path().join("collections");
        fs::create_dir(&collections_dir).unwrap();

        let config = AppConfig {
            mongodb_url: "mongodb://localhost:27017/test".to_string(),
            mongodb_max_idle_time_ms: 0,
            collection_definition_folder: collections_dir,
            views_definition_folder: None,
            user_id_header_key: "userid".to_string(),
            crud_limit_constraint_enabled: true,
            crud_max_limit: 200,
            enable_strict_output_validation: false,
            max_multipart_file_bytes: 100,
            trusted_proxies: "10.0.0.0/8".to_string(),
            open_api_specification: OpenApiSpec::Swagger,
            allow_disk_use_in_queries: false,
            helpers_prefix: "/-/".to_string(),
            disable_index_management: false,
            port: 3000,
            log_level: "info".to_string(),
            kms_provider: KmsProvider::None,
            key_vault_namespace: None,
            local_master_key_path: None,
            crypt_shared_lib_path: None,
            kms_gcp_email: None,
            kms_gcp_project_id: None,
            kms_gcp_location: None,
            kms_gcp_key_ring: None,
            kms_gcp_key_name: None,
            kms_gcp_private_key_path: None,
            jwt_secret: None,
            jwt_expiration: 3600,
        };

        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validation_missing_mongodb_url() {
        let temp_dir = TempDir::new().unwrap();
        let collections_dir = temp_dir.path().join("collections");
        fs::create_dir(&collections_dir).unwrap();

        let config = AppConfig {
            mongodb_url: "".to_string(),
            collection_definition_folder: collections_dir,
            user_id_header_key: "userid".to_string(),
            ..Default::default()
        };

        assert!(config.validate().is_err());
    }
}

// Implement Default for AppConfig for testing
impl Default for AppConfig {
    fn default() -> Self {
        Self {
            mongodb_url: "mongodb://localhost:27017/test".to_string(),
            mongodb_max_idle_time_ms: 0,
            collection_definition_folder: PathBuf::from("/tmp/collections"),
            views_definition_folder: None,
            user_id_header_key: "userid".to_string(),
            crud_limit_constraint_enabled: true,
            crud_max_limit: 200,
            enable_strict_output_validation: false,
            max_multipart_file_bytes: 100,
            trusted_proxies: "10.0.0.0/8,172.16.0.0/12,192.168.0.0/16".to_string(),
            open_api_specification: OpenApiSpec::Swagger,
            allow_disk_use_in_queries: false,
            helpers_prefix: "/-/".to_string(),
            disable_index_management: false,
            port: 3000,
            log_level: "info".to_string(),
            kms_provider: KmsProvider::None,
            key_vault_namespace: None,
            local_master_key_path: None,
            crypt_shared_lib_path: None,
            kms_gcp_email: None,
            kms_gcp_project_id: None,
            kms_gcp_location: None,
            kms_gcp_key_ring: None,
            kms_gcp_key_name: None,
            kms_gcp_private_key_path: None,
            jwt_secret: None,
            jwt_expiration: 3600,
        }
    }
}