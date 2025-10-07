#!/bin/bash

# CRUD Service Rust - Integration Test Runner
# This script sets up the test environment and runs comprehensive database tests

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
COMPOSE_FILE="docker-compose.test.yml"
ENV_FILE=".env.test"
TEST_TIMEOUT=300  # 5 minutes
CLEANUP_ON_EXIT=true

# Function to print colored output
print_status() {
    echo -e "${BLUE}[$(date +'%Y-%m-%d %H:%M:%S')] $1${NC}"
}

print_success() {
    echo -e "${GREEN}[$(date +'%Y-%m-%d %H:%M:%S')] ✅ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}[$(date +'%Y-%m-%d %H:%M:%S')] ⚠️  $1${NC}"
}

print_error() {
    echo -e "${RED}[$(date +'%Y-%m-%d %H:%M:%S')] ❌ $1${NC}"
}

# Function to cleanup on exit
cleanup() {
    if [ "$CLEANUP_ON_EXIT" = true ]; then
        print_status "Cleaning up test environment..."
        docker-compose -f $COMPOSE_FILE down -v --remove-orphans > /dev/null 2>&1 || true
        print_success "Cleanup completed"
    fi
}

# Function to check if Docker is running
check_docker() {
    if ! docker info > /dev/null 2>&1; then
        print_error "Docker is not running. Please start Docker and try again."
        exit 1
    fi
    print_success "Docker is running"
}

# Function to check if required files exist
check_files() {
    local required_files=("$COMPOSE_FILE" "Dockerfile.test")
    
    for file in "${required_files[@]}"; do
        if [ ! -f "$file" ]; then
            print_error "Required file not found: $file"
            exit 1
        fi
    done
    
    if [ ! -f "$ENV_FILE" ]; then
        print_warning "Environment file $ENV_FILE not found, using defaults"
        cp .env.test.example .env.test 2>/dev/null || true
    fi
    
    print_success "All required files found"
}

# Function to build test image
build_test_image() {
    print_status "Building test image..."
    if docker build -f Dockerfile.test -t crud-service-rust-test . > /dev/null 2>&1; then
        print_success "Test image built successfully"
    else
        print_error "Failed to build test image"
        exit 1
    fi
}

# Function to start database services
start_databases() {
    print_status "Starting database services..."
    
    # Start databases in background
    docker-compose -f $COMPOSE_FILE up -d \
        mongodb \
        postgres \
        mysql \
        mariadb \
        redis \
        elasticsearch \
        sqlserver
    
    print_success "Database services started"
}

# Function to wait for databases to be ready
wait_for_databases() {
    print_status "Waiting for databases to be ready..."
    
    local max_attempts=30
    local attempt=1
    
    while [ $attempt -le $max_attempts ]; do
        local ready_count=0
        local total_count=7
        
        # Check MongoDB
        if docker-compose -f $COMPOSE_FILE exec -T mongodb mongosh --eval "db.adminCommand('ping')" > /dev/null 2>&1; then
            ((ready_count++))
        fi
        
        # Check PostgreSQL
        if docker-compose -f $COMPOSE_FILE exec -T postgres pg_isready -U postgres > /dev/null 2>&1; then
            ((ready_count++))
        fi
        
        # Check MySQL
        if docker-compose -f $COMPOSE_FILE exec -T mysql mysqladmin ping -uroot -ppassword > /dev/null 2>&1; then
            ((ready_count++))
        fi
        
        # Check MariaDB
        if docker-compose -f $COMPOSE_FILE exec -T mariadb mysqladmin ping -uroot -ppassword > /dev/null 2>&1; then
            ((ready_count++))
        fi
        
        # Check Redis
        if docker-compose -f $COMPOSE_FILE exec -T redis redis-cli --no-auth-warning -a password ping > /dev/null 2>&1; then
            ((ready_count++))
        fi
        
        # Check Elasticsearch
        if docker-compose -f $COMPOSE_FILE exec -T elasticsearch curl -s -u elastic:password http://localhost:9200/_cluster/health > /dev/null 2>&1; then
            ((ready_count++))
        fi
        
        # Check SQL Server
        if docker-compose -f $COMPOSE_FILE exec -T sqlserver /opt/mssql-tools/bin/sqlcmd -S localhost -U sa -P "Password123!" -Q "SELECT 1" > /dev/null 2>&1; then
            ((ready_count++))
        fi
        
        if [ $ready_count -eq $total_count ]; then
            print_success "All databases are ready ($ready_count/$total_count)"
            return 0
        fi
        
        print_status "Databases ready: $ready_count/$total_count (attempt $attempt/$max_attempts)"
        sleep 5
        ((attempt++))
    done
    
    print_error "Timeout waiting for databases to be ready"
    return 1
}

# Function to run specific test suite
run_test_suite() {
    local test_name="$1"
    local test_filter="$2"
    
    print_status "Running $test_name tests..."
    
    local test_cmd="cargo test"
    if [ -n "$test_filter" ]; then
        test_cmd="$test_cmd $test_filter"
    fi
    test_cmd="$test_cmd -- --test-threads=1 --nocapture"
    
    if docker-compose -f $COMPOSE_FILE run --rm \
        -e RUST_LOG=info \
        --env-file "$ENV_FILE" \
        test-runner \
        bash -c "$test_cmd"; then
        print_success "$test_name tests passed"
        return 0
    else
        print_error "$test_name tests failed"
        return 1
    fi
}

# Function to run performance tests
run_performance_tests() {
    print_status "Running performance tests..."
    
    if docker-compose -f $COMPOSE_FILE run --rm \
        -e RUST_LOG=warn \
        --env-file "$ENV_FILE" \
        test-runner \
        bash -c "cargo test performance --release -- --test-threads=1 --nocapture"; then
        print_success "Performance tests completed"
        return 0
    else
        print_warning "Performance tests failed or not implemented yet"
        return 1
    fi
}

# Function to generate test report
generate_report() {
    print_status "Generating test report..."
    
    local report_file="test-report-$(date +%Y%m%d-%H%M%S).txt"
    
    cat > "$report_file" << EOF
CRUD Service Rust - Test Report
Generated: $(date)
================================

Test Environment:
- Docker Compose File: $COMPOSE_FILE
- Environment File: $ENV_FILE
- Test Image: crud-service-rust-test

Database Services Tested:
- MongoDB (with replica set)
- PostgreSQL
- MySQL
- MariaDB
- Redis
- Elasticsearch
- SQL Server (via ODBC)

Test Results:
EOF

    # Add service status to report
    docker-compose -f $COMPOSE_FILE ps >> "$report_file" 2>/dev/null || echo "Could not get service status" >> "$report_file"
    
    print_success "Test report generated: $report_file"
}

# Function to show usage
show_usage() {
    cat << EOF
Usage: $0 [OPTIONS] [TEST_SUITE]

CRUD Service Rust Integration Test Runner

Options:
  -h, --help              Show this help message
  -c, --cleanup           Cleanup test environment and exit
  -b, --build-only        Build test image only
  -s, --start-only        Start databases only
  -w, --wait-only         Wait for databases and exit
  -n, --no-cleanup        Don't cleanup on exit
  -q, --quiet             Reduce output verbosity
  -p, --performance       Run performance tests
  -r, --report            Generate test report

Test Suites:
  all                     Run all tests (default)
  mongodb                 Run MongoDB tests only
  postgresql              Run PostgreSQL tests only
  mysql                   Run MySQL tests only
  mariadb                 Run MariaDB tests only
  redis                   Run Redis tests only
  elasticsearch           Run Elasticsearch tests only
  sqlserver               Run SQL Server tests only
  integration             Run integration tests only

Examples:
  $0                      # Run all tests
  $0 mongodb              # Run MongoDB tests only
  $0 --performance        # Run performance tests
  $0 --cleanup            # Cleanup test environment
  $0 --build-only         # Build test image only

Environment Variables:
  TEST_TIMEOUT            Test timeout in seconds (default: 300)
  CLEANUP_ON_EXIT         Cleanup on exit (default: true)
  LOG_LEVEL              Log level for tests (default: info)

EOF
}

# Main function
main() {
    local test_suite="all"
    local build_only=false
    local start_only=false
    local wait_only=false
    local performance_tests=false
    local generate_report_only=false
    local cleanup_only=false
    
    # Parse command line arguments
    while [[ $# -gt 0 ]]; do
        case $1 in
            -h|--help)
                show_usage
                exit 0
                ;;
            -c|--cleanup)
                cleanup_only=true
                shift
                ;;
            -b|--build-only)
                build_only=true
                shift
                ;;
            -s|--start-only)
                start_only=true
                shift
                ;;
            -w|--wait-only)
                wait_only=true
                shift
                ;;
            -n|--no-cleanup)
                CLEANUP_ON_EXIT=false
                shift
                ;;
            -q|--quiet)
                exec > /dev/null 2>&1
                shift
                ;;
            -p|--performance)
                performance_tests=true
                shift
                ;;
            -r|--report)
                generate_report_only=true
                shift
                ;;
            all|mongodb|postgresql|mysql|mariadb|redis|elasticsearch|sqlserver|integration)
                test_suite="$1"
                shift
                ;;
            *)
                print_error "Unknown option: $1"
                show_usage
                exit 1
                ;;
        esac
    done
    
    # Set trap for cleanup
    trap cleanup EXIT
    
    print_status "Starting CRUD Service Rust Integration Tests"
    print_status "Test suite: $test_suite"
    
    # Handle cleanup only
    if [ "$cleanup_only" = true ]; then
        cleanup
        exit 0
    fi
    
    # Handle report generation only
    if [ "$generate_report_only" = true ]; then
        generate_report
        exit 0
    fi
    
    # Check prerequisites
    check_docker
    check_files
    
    # Build test image
    if [ "$build_only" = true ]; then
        build_test_image
        exit 0
    fi
    
    build_test_image
    
    # Start databases
    start_databases
    
    if [ "$start_only" = true ]; then
        print_success "Database services started. Use 'docker-compose -f $COMPOSE_FILE ps' to check status."
        CLEANUP_ON_EXIT=false
        exit 0
    fi
    
    # Wait for databases
    if ! wait_for_databases; then
        print_error "Failed to start all databases"
        exit 1
    fi
    
    if [ "$wait_only" = true ]; then
        print_success "All databases are ready"
        exit 0
    fi
    
    # Run tests based on suite selection
    local test_results=()
    
    case "$test_suite" in
        "all")
            run_test_suite "MongoDB" "test_mongodb" && test_results+=("MongoDB: PASS") || test_results+=("MongoDB: FAIL")
            run_test_suite "PostgreSQL" "test_postgresql" && test_results+=("PostgreSQL: PASS") || test_results+=("PostgreSQL: FAIL")
            run_test_suite "MySQL" "test_mysql" && test_results+=("MySQL: PASS") || test_results+=("MySQL: FAIL")
            run_test_suite "MariaDB" "test_mariadb" && test_results+=("MariaDB: PASS") || test_results+=("MariaDB: FAIL")
            run_test_suite "Redis" "test_redis" && test_results+=("Redis: PASS") || test_results+=("Redis: FAIL")
            run_test_suite "Elasticsearch" "test_elasticsearch" && test_results+=("Elasticsearch: PASS") || test_results+=("Elasticsearch: FAIL")
            run_test_suite "SQL Server" "test_sqlserver" && test_results+=("SQL Server: PASS") || test_results+=("SQL Server: FAIL")
            run_test_suite "Integration" "test_all_databases" && test_results+=("Integration: PASS") || test_results+=("Integration: FAIL")
            ;;
        "integration")
            run_test_suite "Integration" "test_all_databases" && test_results+=("Integration: PASS") || test_results+=("Integration: FAIL")
            ;;
        *)
            run_test_suite "${test_suite^}" "test_$test_suite" && test_results+=("${test_suite^}: PASS") || test_results+=("${test_suite^}: FAIL")
            ;;
    esac
    
    # Run performance tests if requested
    if [ "$performance_tests" = true ]; then
        run_performance_tests && test_results+=("Performance: PASS") || test_results+=("Performance: FAIL")
    fi
    
    # Generate report
    generate_report
    
    # Print test summary
    print_status "Test Summary:"
    local total_tests=${#test_results[@]}
    local passed_tests=0
    
    for result in "${test_results[@]}"; do
        if [[ $result == *"PASS"* ]]; then
            print_success "$result"
            ((passed_tests++))
        else
            print_error "$result"
        fi
    done
    
    print_status "Total: $passed_tests/$total_tests tests passed"
    
    if [ $passed_tests -eq $total_tests ]; then
        print_success "All tests passed! 🎉"
        exit 0
    else
        print_error "Some tests failed"
        exit 1
    fi
}

# Run main function
main "$@"