# CRUD Service Rust - Testing Infrastructure

This directory contains comprehensive testing infrastructure for the CRUD Service Rust project, including integration tests, performance tests, and Docker Compose orchestration for multiple database systems.

## Overview

The testing infrastructure supports testing across multiple database types:

- **MongoDB** (with replica set)
- **PostgreSQL** 
- **MySQL**
- **MariaDB**
- **Redis**
- **Elasticsearch**
- **SQL Server** (via ODBC)

## Quick Start

### Prerequisites

- Docker and Docker Compose
- Rust toolchain (for local development)

### Running All Tests

```bash
# Run all database tests
./scripts/run-tests.sh

# Run specific database tests
./scripts/run-tests.sh mongodb
./scripts/run-tests.sh postgresql

# Run performance tests
./scripts/run-tests.sh --performance

# Get help
./scripts/run-tests.sh --help
```

### Environment Setup

1. Copy the test environment configuration:
   ```bash
   cp .env.test .env.test.local
   # Edit .env.test.local with your specific settings if needed
   ```

2. Start databases only (for development):
   ```bash
   ./scripts/run-tests.sh --start-only
   ```

3. Run tests manually:
   ```bash
   # Set environment variables
   source .env.test
   
   # Run specific test
   cargo test test_mongodb -- --nocapture
   
   # Run all integration tests
   cargo test integration_tests -- --nocapture
   ```

## Test Structure

### Integration Tests (`tests/integration_tests.rs`)

Comprehensive CRUD operation tests for each database:

- **Health Check**: Verify database connectivity
- **Collection/Table Creation**: Schema and index management
- **Insert Operations**: Single and batch document insertion
- **Read Operations**: Get by ID and query operations
- **Update Operations**: Document modification
- **Delete Operations**: Soft delete with state management
- **Count Operations**: Document counting with filters
- **Aggregation**: Basic aggregation pipeline testing

### Performance Tests (`tests/performance_tests.rs`)

Performance benchmarking across databases:

- **Insert Performance**: Bulk document insertion timing
- **Read Performance**: Get by ID operation latency
- **Query Performance**: Complex query execution timing
- **Update Performance**: Document modification speed
- **Comparative Analysis**: Cross-database performance comparison

### Test Utilities (`tests/test_utils.rs`)

Shared utilities for test execution:

- Schema definitions for test collections
- Index configurations
- Test data generation
- Database readiness checking
- Performance measurement helpers

## Docker Infrastructure

### Test Compose File (`docker-compose.test.yml`)

Orchestrates all database services with proper configuration:

- Health checks for all services
- Initialization scripts for SQL databases
- Volume management for data persistence
- Network isolation for security
- Environment variable configuration

### Test Dockerfile (`Dockerfile.test`)

Builds test runner container with:

- All database drivers (ODBC, native)
- Rust toolchain
- System dependencies
- Test execution environment

### Database Initialization

SQL initialization scripts in `tests/sql/`:

- `init-postgres.sql`: PostgreSQL setup
- `init-mysql.sql`: MySQL setup  
- `init-mariadb.sql`: MariaDB setup
- `tests/odbc/init-sqlserver.sql`: SQL Server setup

## Test Collections

Test collection definitions in `tests/collections/`:

- `test-users.json`: User entity with comprehensive fields
- `test-products.json`: Product entity with pricing and metadata

These collections include:
- JSON Schema validation
- Index definitions (unique, compound, text)
- Various field types (string, number, boolean, array, object)
- Required field constraints

## Configuration

### Environment Variables

Key environment variables for testing:

```bash
# Database URLs
MONGODB_URL=mongodb://admin:password@localhost:27017/crud_test?authSource=admin&replicaSet=rs0
POSTGRESQL_URL=postgresql://postgres:password@localhost:5432/crud_test
MYSQL_URL=mysql://root:password@localhost:3306/crud_test
MARIADB_URL=mysql://root:password@localhost:3307/crud_test
REDIS_URL=redis://:password@localhost:6379
ELASTICSEARCH_URL=http://elastic:password@localhost:9200
SQLSERVER_URL=DRIVER={ODBC Driver 18 for SQL Server};SERVER=localhost,1433;DATABASE=crud_test;UID=sa;PWD=Password123!;TrustServerCertificate=yes

# Test Configuration
TEST_TIMEOUT_SECONDS=30
TEST_DATABASE_READY_RETRIES=10
PERF_TEST_DOCUMENT_COUNT=100
PERF_TEST_ITERATIONS=5
```

### Feature Flags

Control which databases to test:

```bash
TEST_MONGODB=true
TEST_POSTGRESQL=true
TEST_MYSQL=true
TEST_MARIADB=true
TEST_REDIS=true
TEST_ELASTICSEARCH=true
TEST_SQLSERVER=true
```

## Test Execution Options

### Test Runner Script Features

The `scripts/run-tests.sh` script provides:

- **Automated Setup**: Database startup and readiness checking
- **Selective Testing**: Run specific database or test suites
- **Performance Testing**: Benchmarking and comparative analysis
- **Cleanup Management**: Automatic environment cleanup
- **Report Generation**: Test result summaries
- **Error Handling**: Graceful failure handling and reporting

### Common Use Cases

```bash
# Development workflow
./scripts/run-tests.sh --build-only    # Build test image
./scripts/run-tests.sh --start-only    # Start databases
./scripts/run-tests.sh mongodb         # Test MongoDB only
./scripts/run-tests.sh --cleanup       # Clean up environment

# CI/CD workflow
./scripts/run-tests.sh all             # Run all tests
./scripts/run-tests.sh --performance   # Performance benchmarks
./scripts/run-tests.sh --report        # Generate test report

# Debugging workflow
./scripts/run-tests.sh --wait-only     # Check database readiness
./scripts/run-tests.sh --no-cleanup    # Keep environment for inspection
```

## Performance Benchmarking

### Performance Test Configuration

Configurable performance test parameters:

```bash
PERF_TEST_DOCUMENT_COUNT=100    # Number of documents to test
PERF_TEST_ITERATIONS=5          # Number of test iterations
PERF_TEST_CONCURRENT_CLIENTS=10 # Concurrent operation count
```

### Metrics Collected

For each database and operation:

- **Throughput**: Operations per second
- **Latency**: Average, minimum, maximum response times
- **Total Duration**: End-to-end operation timing
- **Operation Count**: Total operations performed

### Performance Comparison

The performance tests generate comparative reports:

- Cross-database operation speed comparison
- Latency distribution analysis
- Throughput ranking by database type
- Performance recommendations

## Database-Specific Notes

### MongoDB

- Uses replica set for transaction support
- Supports full document operations
- Native aggregation pipeline support
- Automatic index management

### SQL Databases (PostgreSQL, MySQL, MariaDB)

- Document storage in JSONB/JSON columns
- SQL-based query translation
- Index support on JSON fields
- Transaction support for ACID compliance

### Redis

- Key-value document storage
- Hash-based field access
- Limited query capabilities
- High-performance caching scenarios

### Elasticsearch

- Full-text search capabilities
- Document indexing and mapping
- REST API integration
- Complex query DSL support

### SQL Server (ODBC)

- ODBC driver integration
- Windows and Linux support
- Enterprise database features
- Currently placeholder implementation

## Troubleshooting

### Common Issues

1. **Database Connection Failures**
   ```bash
   # Check database status
   docker-compose -f docker-compose.test.yml ps
   
   # Check logs
   docker-compose -f docker-compose.test.yml logs <service-name>
   ```

2. **Test Timeouts**
   ```bash
   # Increase timeout
   export TEST_TIMEOUT_SECONDS=60
   ./scripts/run-tests.sh
   ```

3. **Memory Issues**
   ```bash
   # Reduce test load
   export PERF_TEST_DOCUMENT_COUNT=10
   ./scripts/run-tests.sh --performance
   ```

4. **ODBC Driver Issues**
   ```bash
   # Check driver installation
   docker-compose -f docker-compose.test.yml run --rm test-runner odbcinst -q -d
   ```

### Debug Mode

Run tests with detailed logging:

```bash
# Enable debug logging
export RUST_LOG=debug
export LOG_LEVEL=debug
./scripts/run-tests.sh mongodb
```

### Manual Testing

For detailed debugging, start databases and run tests manually:

```bash
# Start databases
./scripts/run-tests.sh --start-only

# Run specific test with detailed output
cargo test test_mongodb -- --nocapture

# Keep environment running
./scripts/run-tests.sh --no-cleanup
```

## Contributing

When adding new database support:

1. **Implement DatabaseAdapter**: Add new adapter in `src/database/`
2. **Add Test Configuration**: Update test utilities with new database
3. **Create Initialization Scripts**: Add SQL/setup scripts if needed
4. **Update Docker Compose**: Add new service to `docker-compose.test.yml`
5. **Add Test Cases**: Include new database in integration tests
6. **Update Documentation**: Add database-specific notes

### Test Guidelines

- **Comprehensive Coverage**: Test all CRUD operations
- **Error Handling**: Test failure scenarios and edge cases
- **Performance**: Include performance benchmarks for new databases
- **Documentation**: Update README with database-specific configuration
- **CI Integration**: Ensure tests work in automated environments

## Support

For issues with the testing infrastructure:

1. Check the troubleshooting section above
2. Review Docker Compose logs for database startup issues
3. Verify environment variable configuration
4. Test individual database connections manually
5. Report issues with detailed error messages and environment details