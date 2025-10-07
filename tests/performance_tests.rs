use crud_service_rust::{
    config::DatabaseType,
    database::create_database_adapter,
    models::document::Document,
};
use serde_json::json;
use std::{collections::HashMap, time::Instant};
use tokio;

mod test_utils;
use test_utils::TestUtils;

/// Performance test configuration
#[derive(Debug, Clone)]
struct PerformanceConfig {
    document_count: usize,
    batch_size: usize,
    concurrent_operations: usize,
    iterations: usize,
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            document_count: std::env::var("PERF_TEST_DOCUMENT_COUNT")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .unwrap_or(100),
            batch_size: 10,
            concurrent_operations: std::env::var("PERF_TEST_CONCURRENT_CLIENTS")
                .unwrap_or_else(|_| "5".to_string())
                .parse()
                .unwrap_or(5),
            iterations: std::env::var("PERF_TEST_ITERATIONS")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
        }
    }
}

/// Performance test results
#[derive(Debug)]
struct PerformanceResults {
    operation: String,
    database: String,
    total_operations: usize,
    total_duration_ms: u128,
    operations_per_second: f64,
    avg_latency_ms: f64,
    min_latency_ms: u128,
    max_latency_ms: u128,
}

impl PerformanceResults {
    fn new(
        operation: String,
        database: String,
        total_operations: usize,
        total_duration_ms: u128,
        latencies: &[u128],
    ) -> Self {
        let operations_per_second = if total_duration_ms > 0 {
            (total_operations as f64) / (total_duration_ms as f64 / 1000.0)
        } else {
            0.0
        };
        
        let avg_latency_ms = if !latencies.is_empty() {
            latencies.iter().sum::<u128>() as f64 / latencies.len() as f64
        } else {
            0.0
        };
        
        let min_latency_ms = latencies.iter().min().copied().unwrap_or(0);
        let max_latency_ms = latencies.iter().max().copied().unwrap_or(0);
        
        Self {
            operation,
            database,
            total_operations,
            total_duration_ms,
            operations_per_second,
            avg_latency_ms,
            min_latency_ms,
            max_latency_ms,
        }
    }
    
    fn print(&self) {
        println!("  📊 {} - {}", self.database, self.operation);
        println!("    Operations: {}", self.total_operations);
        println!("    Duration: {} ms", self.total_duration_ms);
        println!("    Ops/sec: {:.2}", self.operations_per_second);
        println!("    Avg latency: {:.2} ms", self.avg_latency_ms);
        println!("    Min latency: {} ms", self.min_latency_ms);
        println!("    Max latency: {} ms", self.max_latency_ms);
    }
}

/// Run performance test for insert operations
async fn test_insert_performance(
    adapter: &Box<dyn crud_service_rust::database::DatabaseAdapter>,
    database_name: &str,
    config: &PerformanceConfig,
) -> Result<PerformanceResults, Box<dyn std::error::Error>> {
    let collection_name = "perf_test_inserts";
    
    // Setup collection
    let schema = TestUtils::user_schema();
    let indexes = TestUtils::user_indexes();
    adapter.create_collection(collection_name, &schema, &indexes).await?;
    
    let mut latencies = Vec::new();
    let total_start = Instant::now();
    
    // Generate test data
    let test_data = TestUtils::create_test_users_data(config.document_count);
    
    // Perform inserts
    for user_data in test_data {
        let doc = Document::new(collection_name.to_string(), user_data);
        
        let start = Instant::now();
        adapter.insert_one(collection_name, doc).await?;
        let duration = start.elapsed();
        
        latencies.push(duration.as_millis());
    }
    
    let total_duration = total_start.elapsed();
    
    Ok(PerformanceResults::new(
        "Insert".to_string(),
        database_name.to_string(),
        config.document_count,
        total_duration.as_millis(),
        &latencies,
    ))
}

/// Run performance test for read operations
async fn test_read_performance(
    adapter: &Box<dyn crud_service_rust::database::DatabaseAdapter>,
    database_name: &str,
    config: &PerformanceConfig,
    doc_ids: &[String],
) -> Result<PerformanceResults, Box<dyn std::error::Error>> {
    let collection_name = "perf_test_inserts";
    let mut latencies = Vec::new();
    let total_start = Instant::now();
    
    // Perform reads
    for _ in 0..config.iterations {
        for doc_id in doc_ids.iter().take(config.document_count.min(doc_ids.len())) {
            let start = Instant::now();
            adapter.get_by_id(collection_name, doc_id).await?;
            let duration = start.elapsed();
            
            latencies.push(duration.as_millis());
        }
    }
    
    let total_duration = total_start.elapsed();
    
    Ok(PerformanceResults::new(
        "Read by ID".to_string(),
        database_name.to_string(),
        latencies.len(),
        total_duration.as_millis(),
        &latencies,
    ))
}

/// Run performance test for query operations
async fn test_query_performance(
    adapter: &Box<dyn crud_service_rust::database::DatabaseAdapter>,
    database_name: &str,
    config: &PerformanceConfig,
) -> Result<PerformanceResults, Box<dyn std::error::Error>> {
    let collection_name = "perf_test_inserts";
    let mut latencies = Vec::new();
    let total_start = Instant::now();
    
    // Perform queries
    for i in 0..config.iterations * 10 {
        let query_params = crud_service_rust::models::query::QueryParams {
            filter: Some(json!({
                "age": {"$gte": 25 + (i % 10)}
            })),
            ..Default::default()
        };
        
        let start = Instant::now();
        let results = adapter.find(collection_name, &query_params, 0, 10).await?;
        let duration = start.elapsed();
        
        latencies.push(duration.as_millis());
        
        // Ensure we got results
        if results.is_empty() {
            println!("    Warning: Query returned no results for iteration {}", i);
        }
    }
    
    let total_duration = total_start.elapsed();
    
    Ok(PerformanceResults::new(
        "Query".to_string(),
        database_name.to_string(),
        latencies.len(),
        total_duration.as_millis(),
        &latencies,
    ))
}

/// Run performance test for update operations
async fn test_update_performance(
    adapter: &Box<dyn crud_service_rust::database::DatabaseAdapter>,
    database_name: &str,
    config: &PerformanceConfig,
    doc_ids: &[String],
) -> Result<PerformanceResults, Box<dyn std::error::Error>> {
    let collection_name = "perf_test_inserts";
    let mut latencies = Vec::new();
    let total_start = Instant::now();
    
    // Perform updates
    for (i, doc_id) in doc_ids.iter().enumerate().take(config.document_count / 2) {
        let mut update_fields = HashMap::new();
        update_fields.insert("name".to_string(), json!(format!("Updated User {}", i)));
        update_fields.insert("age".to_string(), json!(30 + i));
        
        let update_doc = Document::new(collection_name.to_string(), update_fields);
        
        let start = Instant::now();
        adapter.update_by_id(collection_name, doc_id, update_doc).await?;
        let duration = start.elapsed();
        
        latencies.push(duration.as_millis());
    }
    
    let total_duration = total_start.elapsed();
    
    Ok(PerformanceResults::new(
        "Update".to_string(),
        database_name.to_string(),
        latencies.len(),
        total_duration.as_millis(),
        &latencies,
    ))
}

/// Run comprehensive performance test for a database
async fn run_database_performance_test(
    database_name: &str,
    database_type: DatabaseType,
    url: &str,
    database_db: Option<&str>,
) -> Result<Vec<PerformanceResults>, Box<dyn std::error::Error>> {
    println!("🚀 Running performance tests for {}", database_name);
    
    let config = PerformanceConfig::default();
    let options = HashMap::new();
    let adapter = create_database_adapter(&database_type, url, database_db, &options).await?;
    
    // Wait for database to be ready
    TestUtils::wait_for_database_ready(&adapter, 5).await?;
    
    let mut results = Vec::new();
    let mut doc_ids: Vec<String> = Vec::new();
    
    // 1. Insert Performance Test
    println!("  📝 Testing insert performance ({} documents)...", config.document_count);
    match test_insert_performance(&adapter, database_name, &config).await {
        Ok(result) => {
            result.print();
            results.push(result);
            
            // Collect document IDs for subsequent tests
            let query_params = crud_service_rust::models::query::QueryParams::default();
            if let Ok(docs) = adapter.find("perf_test_inserts", &query_params, 0, config.document_count as u64).await {
                doc_ids = docs.into_iter()
                    .filter_map(|d| d.id.map(|id| id.to_string()))
                    .collect();
            }
        }
        Err(e) => println!("  ❌ Insert performance test failed: {}", e),
    }
    
    // 2. Read Performance Test
    if !doc_ids.is_empty() {
        println!("  📖 Testing read performance ({} operations)...", doc_ids.len() * config.iterations);
        match test_read_performance(&adapter, database_name, &config, &doc_ids).await {
            Ok(result) => {
                result.print();
                results.push(result);
            }
            Err(e) => println!("  ❌ Read performance test failed: {}", e),
        }
    }
    
    // 3. Query Performance Test
    println!("  🔍 Testing query performance ({} operations)...", config.iterations * 10);
    match test_query_performance(&adapter, database_name, &config).await {
        Ok(result) => {
            result.print();
            results.push(result);
        }
        Err(e) => println!("  ❌ Query performance test failed: {}", e),
    }
    
    // 4. Update Performance Test
    if !doc_ids.is_empty() {
        println!("  ✏️  Testing update performance ({} operations)...", doc_ids.len() / 2);
        match test_update_performance(&adapter, database_name, &config, &doc_ids).await {
            Ok(result) => {
                result.print();
                results.push(result);
            }
            Err(e) => println!("  ❌ Update performance test failed: {}", e),
        }
    }
    
    println!("✅ {} performance tests completed", database_name);
    Ok(results)
}

/// Main performance test function
#[tokio::test]
async fn performance_test_all_databases() {
    let urls = TestUtils::get_test_database_urls();
    let mut all_results = Vec::new();
    
    println!("🏁 Starting performance tests for all databases");
    println!("Configuration: {} docs, {} iterations", 
             PerformanceConfig::default().document_count,
             PerformanceConfig::default().iterations);
    
    // Test MongoDB
    if let Some(url) = urls.get("mongodb") {
        match run_database_performance_test("MongoDB", DatabaseType::MongoDB, url, Some("crud_perf_test")).await {
            Ok(results) => all_results.extend(results),
            Err(e) => println!("❌ MongoDB performance test failed: {}", e),
        }
    }
    
    // Test PostgreSQL
    #[cfg(feature = "sql")]
    if let Some(url) = urls.get("postgresql") {
        match run_database_performance_test("PostgreSQL", DatabaseType::PostgreSQL, url, Some("crud_perf_test")).await {
            Ok(results) => all_results.extend(results),
            Err(e) => println!("❌ PostgreSQL performance test failed: {}", e),
        }
    }
    
    // Test MySQL
    #[cfg(feature = "sql")]
    if let Some(url) = urls.get("mysql") {
        match run_database_performance_test("MySQL", DatabaseType::MySQL, url, Some("crud_perf_test")).await {
            Ok(results) => all_results.extend(results),
            Err(e) => println!("❌ MySQL performance test failed: {}", e),
        }
    }
    
    // Test Redis
    #[cfg(feature = "redis")]
    if let Some(url) = urls.get("redis") {
        match run_database_performance_test("Redis", DatabaseType::Redis, url, None).await {
            Ok(results) => all_results.extend(results),
            Err(e) => println!("❌ Redis performance test failed: {}", e),
        }
    }
    
    // Generate performance summary
    println!("\n📈 Performance Test Summary");
    println!("===========================");
    
    // Group results by operation
    let mut operation_groups: HashMap<String, Vec<&PerformanceResults>> = HashMap::new();
    for result in &all_results {
        operation_groups.entry(result.operation.clone()).or_default().push(result);
    }
    
    for (operation, results) in operation_groups {
        println!("\n{} Performance Comparison:", operation);
        let mut sorted_results = results;
        sorted_results.sort_by(|a, b| b.operations_per_second.partial_cmp(&a.operations_per_second).unwrap());
        
        for (i, result) in sorted_results.iter().enumerate() {
            let rank = match i {
                0 => "🥇",
                1 => "🥈", 
                2 => "🥉",
                _ => "  ",
            };
            println!("  {} {}: {:.2} ops/sec ({:.2} ms avg latency)", 
                     rank, result.database, result.operations_per_second, result.avg_latency_ms);
        }
    }
    
    println!("\n🏆 Performance testing completed with {} total operations", 
             all_results.iter().map(|r| r.total_operations).sum::<usize>());
}