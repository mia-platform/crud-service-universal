use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::collections::HashMap;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Database configuration
    pub database: DatabaseConfig,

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
pub struct DatabaseConfig {
    /// Database type
    pub database_type: DatabaseType,
    
    /// Connection URL/String
    pub url: String,
    
    /// Database name (for databases that support multiple databases)
    pub database_name: Option<String>,
    
    /// Maximum idle time for connections (in milliseconds)
    pub max_idle_time_ms: u64,
    
    /// Connection pool size
    pub pool_size: Option<u32>,
    
    /// Connection timeout in seconds
    pub connection_timeout_secs: u64,
    
    /// Additional connection options as key-value pairs
    pub options: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseType {
    /// MongoDB document database
    MongoDB,
    /// PostgreSQL relational database
    PostgreSQL,
    /// MySQL relational database
    MySQL,
    /// MariaDB database
    MariaDB,
    /// Oracle Database
    Oracle,
    /// Amazon DocumentDB (MongoDB-compatible)
    DocumentDB,
    /// Amazon DynamoDB
    DynamoDB,
    /// SQLite file-based database
    SQLite,
    /// Redis key-value store
    Redis,
    /// Elasticsearch search engine
    Elasticsearch,
    /// Amazon RDS (can be PostgreSQL, MySQL, etc.)
    RDS,
    /// Azure Cosmos DB
    CosmosDB,
    /// Google BigTable
    BigTable,
    /// Microsoft SQL Server (via ODBC)
    SQLServer,
    /// IBM DB2 (via ODBC)
    DB2,
    /// SAP HANA (via ODBC)
    SapHana,
    /// Teradata (via ODBC)
    Teradata,
    /// Snowflake (via ODBC)
    Snowflake,
    /// Generic ODBC connection
    Odbc,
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

impl std::str::FromStr for DatabaseType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "mongodb" => Ok(DatabaseType::MongoDB),
            "postgresql" | "postgres" => Ok(DatabaseType::PostgreSQL),
            "mysql" => Ok(DatabaseType::MySQL),
            "mariadb" => Ok(DatabaseType::MariaDB),
            "oracle" => Ok(DatabaseType::Oracle),
            "documentdb" => Ok(DatabaseType::DocumentDB),
            "dynamodb" => Ok(DatabaseType::DynamoDB),
            "sqlite" => Ok(DatabaseType::SQLite),
            "redis" => Ok(DatabaseType::Redis),
            "elasticsearch" | "es" => Ok(DatabaseType::Elasticsearch),
            "rds" => Ok(DatabaseType::RDS),
            "cosmosdb" | "cosmos" => Ok(DatabaseType::CosmosDB),
            "bigtable" => Ok(DatabaseType::BigTable),
            "sqlserver" | "mssql" => Ok(DatabaseType::SQLServer),
            "db2" => Ok(DatabaseType::DB2),
            "saphana" | "hana" => Ok(DatabaseType::SapHana),
            "teradata" => Ok(DatabaseType::Teradata),
            "snowflake" => Ok(DatabaseType::Snowflake),
            "odbc" => Ok(DatabaseType::Odbc),
            _ => Err(format!("Invalid database type: {}", s)),
        }
    }
}

impl DatabaseType {
    /// Returns true if this database type is document-based
    pub fn is_document_database(&self) -> bool {
        matches!(
            self,
            DatabaseType::MongoDB | DatabaseType::DocumentDB | DatabaseType::CosmosDB
        )
    }

    /// Returns true if this database type is SQL-based
    pub fn is_sql_database(&self) -> bool {
        matches!(
            self,
            DatabaseType::PostgreSQL
                | DatabaseType::MySQL
                | DatabaseType::MariaDB
                | DatabaseType::Oracle
                | DatabaseType::SQLite
                | DatabaseType::RDS
                | DatabaseType::SQLServer
                | DatabaseType::DB2
                | DatabaseType::SapHana
                | DatabaseType::Teradata
                | DatabaseType::Snowflake
        )
    }

    /// Returns true if this database type is key-value based
    pub fn is_key_value_database(&self) -> bool {
        matches!(self, DatabaseType::Redis | DatabaseType::DynamoDB)
    }

    /// Returns true if this database type is search-based
    pub fn is_search_database(&self) -> bool {
        matches!(self, DatabaseType::Elasticsearch)
    }

    /// Returns true if this database type is wide-column based
    pub fn is_wide_column_database(&self) -> bool {
        matches!(self, DatabaseType::BigTable)
    }

    /// Returns true if this database type requires ODBC connection
    pub fn uses_odbc(&self) -> bool {
        matches!(
            self,
            DatabaseType::SQLServer
                | DatabaseType::DB2
                | DatabaseType::SapHana
                | DatabaseType::Teradata
                | DatabaseType::Snowflake
                | DatabaseType::Odbc
        )
    }

    /// Get the default port for this database type
    pub fn default_port(&self) -> u16 {
        match self {
            DatabaseType::MongoDB | DatabaseType::DocumentDB => 27017,
            DatabaseType::PostgreSQL => 5432,
            DatabaseType::MySQL | DatabaseType::MariaDB => 3306,
            DatabaseType::Oracle => 1521,
            DatabaseType::Redis => 6379,
            DatabaseType::Elasticsearch => 9200,
            DatabaseType::SQLite => 0, // File-based
            DatabaseType::DynamoDB | DatabaseType::RDS | DatabaseType::CosmosDB | DatabaseType::BigTable => 443, // HTTPS
            DatabaseType::SQLServer => 1433,
            DatabaseType::DB2 => 50000,
            DatabaseType::SapHana => 30015,
            DatabaseType::Teradata => 1025,
            DatabaseType::Snowflake => 443, // HTTPS
            DatabaseType::Odbc => 0, // Depends on underlying database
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

impl DatabaseConfig {
    pub fn load() -> Result<Self> {
        // Determine database type
        let database_type = std::env::var("DATABASE_TYPE")
            .or_else(|_| {
                // Fallback to checking for specific URL patterns for backwards compatibility
                if std::env::var("MONGODB_URL").is_ok() {
                    Ok("mongodb".to_string())
                } else if std::env::var("DATABASE_URL").is_ok() {
                    let url = std::env::var("DATABASE_URL").unwrap();
                    if url.starts_with("postgres://") || url.starts_with("postgresql://") {
                        Ok("postgresql".to_string())
                    } else if url.starts_with("mysql://") {
                        Ok("mysql".to_string())
                    } else if url.starts_with("sqlite://") || url.contains(".db") || url.contains(".sqlite") {
                        Ok("sqlite".to_string())
                    } else {
                        Err(std::env::VarError::NotPresent)
                    }
                } else {
                    Err(std::env::VarError::NotPresent)
                }
            })
            .map_err(|_| anyhow::anyhow!("DATABASE_TYPE or specific database URL environment variable is required"))?
            .parse()
            .map_err(|e| anyhow::anyhow!("Invalid database type: {}", e))?;

        // Get connection URL based on database type
        let url = match database_type {
            DatabaseType::MongoDB | DatabaseType::DocumentDB => {
                std::env::var("MONGODB_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("MONGODB_URL or DATABASE_URL environment variable is required for MongoDB"))?
            }
            DatabaseType::PostgreSQL => {
                std::env::var("POSTGRES_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("POSTGRES_URL or DATABASE_URL environment variable is required for PostgreSQL"))?
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                std::env::var("MYSQL_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("MYSQL_URL or DATABASE_URL environment variable is required for MySQL/MariaDB"))?
            }
            DatabaseType::Oracle => {
                std::env::var("ORACLE_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("ORACLE_URL or DATABASE_URL environment variable is required for Oracle"))?
            }
            DatabaseType::SQLite => {
                std::env::var("SQLITE_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("SQLITE_URL or DATABASE_URL environment variable is required for SQLite"))?
            }
            DatabaseType::Redis => {
                std::env::var("REDIS_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("REDIS_URL or DATABASE_URL environment variable is required for Redis"))?
            }
            DatabaseType::Elasticsearch => {
                std::env::var("ELASTICSEARCH_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("ELASTICSEARCH_URL or DATABASE_URL environment variable is required for Elasticsearch"))?
            }
            DatabaseType::DynamoDB => {
                std::env::var("DYNAMODB_REGION")
                    .map_err(|_| anyhow::anyhow!("DYNAMODB_REGION environment variable is required for DynamoDB"))?
            }
            DatabaseType::CosmosDB => {
                std::env::var("COSMOSDB_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("COSMOSDB_URL or DATABASE_URL environment variable is required for CosmosDB"))?
            }
            DatabaseType::BigTable => {
                std::env::var("BIGTABLE_PROJECT_ID")
                    .map_err(|_| anyhow::anyhow!("BIGTABLE_PROJECT_ID environment variable is required for BigTable"))?
            }
            DatabaseType::RDS => {
                std::env::var("RDS_URL")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("RDS_URL or DATABASE_URL environment variable is required for RDS"))?
            }
            DatabaseType::SQLServer => {
                std::env::var("SQLSERVER_URL")
                    .or_else(|_| std::env::var("ODBC_CONNECTION_STRING"))
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("SQLSERVER_URL, ODBC_CONNECTION_STRING, or DATABASE_URL environment variable is required for SQL Server"))?
            }
            DatabaseType::DB2 => {
                std::env::var("DB2_URL")
                    .or_else(|_| std::env::var("ODBC_CONNECTION_STRING"))
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("DB2_URL, ODBC_CONNECTION_STRING, or DATABASE_URL environment variable is required for DB2"))?
            }
            DatabaseType::SapHana => {
                std::env::var("SAPHANA_URL")
                    .or_else(|_| std::env::var("ODBC_CONNECTION_STRING"))
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("SAPHANA_URL, ODBC_CONNECTION_STRING, or DATABASE_URL environment variable is required for SAP HANA"))?
            }
            DatabaseType::Teradata => {
                std::env::var("TERADATA_URL")
                    .or_else(|_| std::env::var("ODBC_CONNECTION_STRING"))
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("TERADATA_URL, ODBC_CONNECTION_STRING, or DATABASE_URL environment variable is required for Teradata"))?
            }
            DatabaseType::Snowflake => {
                std::env::var("SNOWFLAKE_URL")
                    .or_else(|_| std::env::var("ODBC_CONNECTION_STRING"))
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("SNOWFLAKE_URL, ODBC_CONNECTION_STRING, or DATABASE_URL environment variable is required for Snowflake"))?
            }
            DatabaseType::Odbc => {
                std::env::var("ODBC_CONNECTION_STRING")
                    .or_else(|_| std::env::var("DATABASE_URL"))
                    .map_err(|_| anyhow::anyhow!("ODBC_CONNECTION_STRING or DATABASE_URL environment variable is required for ODBC"))?
            }
        };

        let database_name = std::env::var("DATABASE_NAME").ok();
        
        let max_idle_time_ms = std::env::var("DATABASE_MAX_IDLE_TIME_MS")
            .or_else(|_| std::env::var("MONGODB_MAX_IDLE_TIME_MS")) // Backwards compatibility
            .unwrap_or_else(|_| "0".to_string())
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid DATABASE_MAX_IDLE_TIME_MS"))?;

        let pool_size = std::env::var("DATABASE_POOL_SIZE")
            .ok()
            .map(|s| s.parse())
            .transpose()
            .map_err(|_| anyhow::anyhow!("Invalid DATABASE_POOL_SIZE"))?;

        let connection_timeout_secs = std::env::var("DATABASE_CONNECTION_TIMEOUT_SECS")
            .unwrap_or_else(|_| "30".to_string())
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid DATABASE_CONNECTION_TIMEOUT_SECS"))?;

        // Parse additional options from environment variables with prefix DATABASE_OPTION_
        let mut options = std::collections::HashMap::new();
        for (key, value) in std::env::vars() {
            if let Some(option_key) = key.strip_prefix("DATABASE_OPTION_") {
                options.insert(option_key.to_lowercase(), value);
            }
        }

        Ok(DatabaseConfig {
            database_type,
            url,
            database_name,
            max_idle_time_ms,
            pool_size,
            connection_timeout_secs,
            options,
        })
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        // Load .env file if present
        dotenv::dotenv().ok();
        
        // Load database configuration
        let database_config = DatabaseConfig::load()?;
        
        // Load configuration from environment variables
        let config = AppConfig {
            database: database_config,
            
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
        // Validate database URL
        if self.database.url.is_empty() {
            return Err(anyhow::anyhow!("Database URL is required"));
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
            database: DatabaseConfig {
                database_type: DatabaseType::MongoDB,
                url: "mongodb://localhost:27017/test".to_string(),
                database_name: Some("test".to_string()),
                max_idle_time_ms: 0,
                pool_size: None,
                connection_timeout_secs: 30,
                options: HashMap::new(),
            },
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
    fn test_config_validation_missing_database_url() {
        let temp_dir = TempDir::new().unwrap();
        let collections_dir = temp_dir.path().join("collections");
        fs::create_dir(&collections_dir).unwrap();

        let config = AppConfig {
            database: DatabaseConfig {
                database_type: DatabaseType::MongoDB,
                url: "".to_string(),
                database_name: None,
                max_idle_time_ms: 0,
                pool_size: None,
                connection_timeout_secs: 30,
                options: HashMap::new(),
            },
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

        assert!(config.validate().is_err());
    }
}

