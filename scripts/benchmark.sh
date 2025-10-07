#!/bin/bash

# Performance benchmark script for crud-service-rust
set -e

echo "🚀 Running performance benchmarks for CRUD Service Rust..."

# Check if required tools are installed
command -v curl >/dev/null 2>&1 || { echo "curl is required but not installed. Aborting." >&2; exit 1; }
command -v jq >/dev/null 2>&1 || { echo "jq is recommended for JSON parsing but not installed." >&2; }

# Configuration
BASE_URL=${CRUD_SERVICE_URL:-"http://localhost:3000"}
COLLECTION=${TEST_COLLECTION:-"users"}
CONCURRENT_USERS=${CONCURRENT_USERS:-10}
TOTAL_REQUESTS=${TOTAL_REQUESTS:-1000}

echo "Configuration:"
echo "  Base URL: $BASE_URL"
echo "  Collection: $COLLECTION"
echo "  Concurrent Users: $CONCURRENT_USERS"
echo "  Total Requests: $TOTAL_REQUESTS"
echo ""

# Check if service is running
echo "🔍 Checking if service is running..."
if ! curl -sf "$BASE_URL/-/healthz" > /dev/null; then
    echo "❌ Service is not running at $BASE_URL"
    echo "   Please start the service first with: cargo run"
    exit 1
fi
echo "✅ Service is running"

# Create test data
echo "📝 Creating test data..."
TEST_DOCUMENT='{
  "firstName": "Test",
  "lastName": "User",
  "email": "test@example.com",
  "age": 25,
  "active": true,
  "tags": ["test", "benchmark"],
  "preferences": {
    "theme": "dark",
    "notifications": true
  }
}'

# Function to measure response time
measure_time() {
    local method=$1
    local url=$2
    local data=$3
    local name=$4
    
    echo "Testing $name..."
    
    if [ -n "$data" ]; then
        time_output=$(curl -o /dev/null -s -w "%{time_total}" -X "$method" \
            -H "Content-Type: application/json" \
            -d "$data" \
            "$url" 2>/dev/null)
    else
        time_output=$(curl -o /dev/null -s -w "%{time_total}" -X "$method" "$url" 2>/dev/null)
    fi
    
    echo "  Average response time: ${time_output}s"
    return 0
}

# Single request benchmarks
echo ""
echo "🏃 Single Request Benchmarks:"
echo "================================"

# POST (Create)
measure_time "POST" "$BASE_URL/$COLLECTION" "$TEST_DOCUMENT" "Create Document"

# GET List
measure_time "GET" "$BASE_URL/$COLLECTION" "" "List Documents"

# GET by ID (we'll use a known ID pattern)
measure_time "GET" "$BASE_URL/$COLLECTION?_q={\"firstName\":\"Test\"}" "" "Query Documents"

# Count
measure_time "GET" "$BASE_URL/$COLLECTION/count" "" "Count Documents"

# Load testing with basic tools
echo ""
echo "📊 Load Testing:"
echo "=================="

# Simple concurrent test function
run_concurrent_test() {
    local endpoint=$1
    local method=$2
    local data=$3
    local name=$4
    
    echo "Running $name with $CONCURRENT_USERS concurrent users..."
    
    temp_file=$(mktemp)
    start_time=$(date +%s.%N)
    
    for i in $(seq 1 $CONCURRENT_USERS); do
        {
            for j in $(seq 1 $((TOTAL_REQUESTS / CONCURRENT_USERS))); do
                if [ -n "$data" ]; then
                    curl -s -o /dev/null -X "$method" \
                        -H "Content-Type: application/json" \
                        -d "$data" \
                        "$endpoint" 2>/dev/null
                else
                    curl -s -o /dev/null -X "$method" "$endpoint" 2>/dev/null
                fi
            done
        } &
    done
    
    wait
    end_time=$(date +%s.%N)
    
    duration=$(echo "$end_time - $start_time" | bc -l 2>/dev/null || echo "N/A")
    if [ "$duration" != "N/A" ]; then
        rps=$(echo "scale=2; $TOTAL_REQUESTS / $duration" | bc -l 2>/dev/null || echo "N/A")
        echo "  Duration: ${duration}s"
        echo "  Requests per second: $rps"
    else
        echo "  Duration calculation unavailable (bc not installed)"
    fi
    
    rm -f "$temp_file"
}

# Run load tests
run_concurrent_test "$BASE_URL/$COLLECTION" "GET" "" "GET Requests"

# Memory and resource usage (if available)
echo ""
echo "📈 Resource Usage:"
echo "==================="

if command -v ps >/dev/null 2>&1; then
    # Find the Rust process
    rust_pid=$(pgrep -f "crud-service-rust" 2>/dev/null || pgrep -f "target.*debug.*crud" 2>/dev/null || echo "")
    
    if [ -n "$rust_pid" ]; then
        echo "Process ID: $rust_pid"
        if command -v top >/dev/null 2>&1; then
            # Get memory usage
            memory_info=$(ps -p "$rust_pid" -o pid,rss,vsz,pcpu,pmem --no-headers 2>/dev/null || echo "N/A")
            echo "Memory info (RSS/VSZ/CPU%/MEM%): $memory_info"
        fi
    else
        echo "Rust process not found"
    fi
else
    echo "Process monitoring tools not available"
fi

# Database performance (if MongoDB is accessible)
echo ""
echo "🗄️  Database Performance:"
echo "=========================="

# Try to get MongoDB stats
if command -v mongosh >/dev/null 2>&1; then
    echo "Attempting to get MongoDB stats..."
    mongosh --quiet --eval "
        try {
            const stats = db.stats();
            print('Database size: ' + (stats.dataSize / 1024 / 1024).toFixed(2) + ' MB');
            print('Index size: ' + (stats.indexSize / 1024 / 1024).toFixed(2) + ' MB');
            print('Collections: ' + stats.collections);
        } catch(e) {
            print('MongoDB stats unavailable: ' + e.message);
        }
    " 2>/dev/null || echo "MongoDB connection failed"
elif command -v mongo >/dev/null 2>&1; then
    echo "Using legacy mongo client..."
    mongo --quiet --eval "
        try {
            const stats = db.stats();
            print('Database size: ' + (stats.dataSize / 1024 / 1024).toFixed(2) + ' MB');
            print('Index size: ' + (stats.indexSize / 1024 / 1024).toFixed(2) + ' MB');
        } catch(e) {
            print('MongoDB stats unavailable');
        }
    " 2>/dev/null || echo "MongoDB connection failed"
else
    echo "MongoDB client not available"
fi

echo ""
echo "✅ Benchmark completed!"
echo ""
echo "💡 Tips for better performance:"
echo "  - Use release build: cargo build --release && ./target/release/crud-service-rust"
echo "  - Enable MongoDB indexes for your queries"
echo "  - Adjust connection pool settings"
echo "  - Monitor system resources during load"
echo "  - Consider using dedicated load testing tools like wrk or k6"