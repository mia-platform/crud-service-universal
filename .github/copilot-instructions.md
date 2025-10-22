# CRUD Service Rust - AI Coding Assistant Instructions

## Project Overview

This is a high-performance Rust rewrite of Mia Platform's Node.js CRUD service, providing HTTP interfaces for MongoDB collections defined via JSON Schema. Built with Axum framework for maximum throughput.

## Core Architecture

### Application Structure
- **`src/main.rs`**: Entry point with Axum router setup and OpenAPI documentation
- **`src/config.rs`**: Environment-based configuration with clap CLI parsing
- **`src/services/mod.rs`**: `AppState` holds shared resources (database, collections, views, config)
- **`src/handlers/`**: HTTP endpoint handlers organized by feature (collections, views, health, joins)
- **`src/middleware/`**: Custom middleware for auth, ACL, and request tracking
- **`src/models/`**: Core data structures (Document, Collection, View definitions)

### Document State Management
All documents have a `__STATE__` field with strict transitions:
- `DRAFT` → `PUBLIC`, `TRASH` (default state)
- `PUBLIC` → `DRAFT`, `TRASH`
- `TRASH` → `PUBLIC`, `DRAFT`, `DELETED`
- `DELETED` → `TRASH` only

See `src/models/document.rs` for implementation details.

### Configuration-Driven Collections
Collections are defined in JSON files (`examples/collections/`) with:
- JSON Schema validation
- Index definitions (normal, text, unique)
- Endpoint base paths
- Default states

Views use MongoDB aggregation pipelines (`examples/views/`) for complex queries.

## Key Patterns

### Middleware Stack (Applied in Order)
```rust
// In src/main.rs create_router()
.layer(middleware::auth::AuthLayer::new())          // Extract user context
.layer(middleware::acl::AclLayer::new())            // Row/column filtering
.layer(middleware::request_id::RequestIdLayer::new()) // Request tracking
```

### Database Connection Pattern
- Single `Database` struct wraps MongoDB client
- Automatic index management on startup (unless `DISABLE_INDEX_MANAGEMENT=true`)
- Health checks via `/-/healthz` endpoint

### Handler Structure
All handlers follow this pattern:
```rust
pub async fn handler_name(
    State(app_state): State<AppState>,
    Path(collection): Path<String>,
    Query(params): Query<QueryParams>,
    // ... other extractors
) -> Result<Json<Response>, AppError>
```

### Error Handling
Use `AppError` enum in `src/errors.rs` - automatically converts to proper HTTP responses.

## Development Workflows

### Local Development Setup
```bash
# Required environment variables (see .env.example)
export MONGODB_URL="mongodb://localhost:27017/crud_service_rust"
export COLLECTION_DEFINITION_FOLDER="./examples/collections"
export USER_ID_HEADER_KEY="userid"

# Development server
cargo run

# Release build for performance testing
cargo build --release && ./target/release/crud-service-rust
```

### Testing
- Unit tests: `cargo test`
- Integration tests: `cargo test --test integration` (needs MongoDB)
- Performance testing: `./scripts/benchmark.sh`

### Adding New Collections
1. Create JSON definition in `examples/collections/`
2. Include required metadata fields: `creatorId`, `createdAt`, `updaterId`, `updatedAt`, `__STATE__`
3. Restart service for index creation

### Adding New Endpoints
1. Add handler in appropriate `src/handlers/` module
2. Register route in `src/main.rs` `create_router()`
3. Add OpenAPI documentation with `#[utoipa::path]`
4. Update `ApiDoc` struct if needed

## Critical Integration Points

### Authentication Flow
- `middleware/auth.rs` extracts user ID from headers (`USER_ID_HEADER_KEY`)
- Supports JWT tokens in Authorization header
- User context stored in request extensions

### ACL (Access Control Lists)
- Header-based row filtering: `acl_rows: {"userId": "123"}`
- Column restrictions: `acl_read_columns: ["name", "email"]`
- Applied automatically via middleware

### MongoDB Integration
- BSON document conversion in `models/document.rs`
- Automatic index management
- Connection pooling via MongoDB driver

## Project-Specific Conventions

### File Organization
- Handlers grouped by domain (collections, views, health)
- Models mirror API structure
- Services contain business logic
- Middleware for cross-cutting concerns

### Environment Configuration
All config via environment variables - see `src/config.rs` for full list. Critical ones:
- Database: `MONGODB_URL`
- Collections: `COLLECTION_DEFINITION_FOLDER`
- Auth: `USER_ID_HEADER_KEY`
- Performance: `CRUD_MAX_LIMIT`, `ALLOW_DISK_USE_IN_QUERIES`

### API Response Patterns
- Consistent JSON responses via `models/api.rs`
- Metadata includes request timing and counts
- Error responses follow RFC 7807 problem details

### Performance Optimizations
- Release profile with LTO enabled in `Cargo.toml`
- Streaming responses for large datasets
- Compression middleware
- Connection pooling

## Debugging & Monitoring

### Logging
- Structured JSON logging via tracing
- Configure with `LOG_LEVEL` environment variable
- Request IDs for tracing across middleware

### Health Checks
- `/health`: Basic service health
- `/ready`: Database connectivity
- `/-/metrics`: Prometheus metrics

### Performance Monitoring
Use `scripts/benchmark.sh` for load testing and resource monitoring.