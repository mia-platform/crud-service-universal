# Live Reload Feature for CRUD Service Universal

## Overview

The Live Reload feature enables dynamic configuration updates for the CRUD service without requiring a restart. This is particularly useful for:
- Development and testing environments
- AI-assisted configuration generation
- Rapid iteration on collection schemas
- Hot-swapping configurations

## Features

✅ **Accept CRUD configurations via API** - Upload collection JSON schemas  
✅ **Update configurations incrementally** - Modify specific files without full reload  
✅ **Serve updated configurations** - Changes are immediately available  
✅ **Session management** - Track multiple configuration versions  
✅ **Logging and status** - Monitor configuration changes and errors  

## API Endpoints

### 1. Load New Configuration

**POST** `/api/live/render`

Upload a complete set of collection configurations.

```json
{
  "service_name": "my-crud-service",
  "configurations": {
    "users.json": "{...collection schema...}",
    "products.json": "{...collection schema...}"
  },
  "project_id": "optional-project-id",
  "revision_id": "optional-revision-id"
}
```

**Response:**
```json
{
  "success": true,
  "session_id": "my-crud-service",
  "message": "Configuration loaded successfully",
  "config_url": "/api/collections"
}
```

### 2. Update Existing Configuration

**POST** `/api/live/preview/:sessionId/update`

Update specific configuration files in an existing session.

```json
{
  "files": {
    "users.json": "{...updated collection schema...}"
  }
}
```

**Response:**
```json
{
  "success": true,
  "message": "Configuration updated successfully",
  "files_updated": 1
}
```

### 3. Get Configuration Status

**GET** `/api/live/preview/:sessionId/status`

Check the status of a configuration session.

**Response:**
```json
{
  "success": true,
  "session": {
    "service_name": "my-crud-service",
    "config_url": "/api/collections",
    "created_at": "2024-11-14T10:00:00Z",
    "updated_at": "2024-11-14T10:30:00Z"
  }
}
```

### 4. List All Sessions

**GET** `/api/live/sessions`

List all active configuration sessions.

**Response:**
```json
{
  "success": true,
  "sessions": [
    {
      "service_name": "my-crud-service",
      "config_url": "/api/collections",
      "created_at": "2024-11-14T10:00:00Z",
      "updated_at": "2024-11-14T10:30:00Z"
    }
  ],
  "count": 1
}
```

### 5. Check Logs

**POST** `/api/live/preview/:sessionId/check-logs`

Retrieve logs for a configuration session.

**Response:**
```json
{
  "success": true,
  "session_id": "my-crud-service",
  "logs": [
    "Configuration loaded with 2 collections",
    "Updated 1 files"
  ],
  "has_errors": false,
  "error_count": 0
}
```

### 6. Delete Session

**DELETE** `/api/live/preview/:sessionId`

Stop and clean up a configuration session.

**Response:**
```json
{
  "success": true,
  "message": "Session stopped and cleaned up"
}
```

## Usage Examples

### Example 1: Initial Configuration Load

```bash
curl -X POST http://localhost:3000/api/live/render \
  -H "Content-Type: application/json" \
  -d '{
    "service_name": "my-crud",
    "configurations": {
      "users.json": "{\"name\":\"users\",\"endpointBasePath\":\"/users\",\"fields\":[{\"name\":\"email\",\"type\":\"string\"}]}"
    }
  }'
```

### Example 2: Incremental Update

```bash
curl -X POST http://localhost:3000/api/live/preview/my-crud/update \
  -H "Content-Type: application/json" \
  -d '{
    "files": {
      "users.json": "{\"name\":\"users\",\"endpointBasePath\":\"/users\",\"fields\":[{\"name\":\"email\",\"type\":\"string\"},{\"name\":\"name\",\"type\":\"string\"}]}"
    }
  }'
```

### Example 3: Check Status

```bash
curl http://localhost:3000/api/live/preview/my-crud/status
```

### Example 4: Using the Updated Collection

After loading/updating configuration:

```bash
# Create a document in the new collection
curl -X POST http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -H "userid: test-user" \
  -d '{"email": "user@example.com", "name": "John Doe"}'

# List documents
curl http://localhost:3000/users \
  -H "userid: test-user"
```

## Architecture

### Session Management

Each configuration session is identified by the `service_name`. Sessions are stored in-memory using a global `RwLock<HashMap>` for thread-safe access.

```rust
pub struct ConfigSession {
    pub session_id: String,
    pub service_name: String,
    pub config_dir: PathBuf,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub recent_logs: Vec<String>,
}
```

### File Storage

Configuration files are written to `previews/{service_name}/` directory. Each session maintains its own directory structure mirroring the uploaded files.

### Configuration Reloading

When configurations are uploaded or updated:

1. Files are written to the session directory
2. Collections are loaded using the existing `schema::loader::load_collections()` 
3. AppState is updated with new collections via `RwLock`
4. All existing CRUD endpoints immediately use the new configuration

### Thread Safety

The implementation uses Tokio's `RwLock` for safe concurrent access:

- **AppState collections**: `Arc<RwLock<Vec<CollectionDefinition>>>`
- **Global sessions**: `Arc<RwLock<HashMap<String, ConfigSession>>>`

Multiple requests can read configurations simultaneously, while updates acquire write locks.

## Integration with react-container-live Pattern

This implementation mirrors the patterns from `react-container-live` and `node-container-live`:

| Feature | react-container-live | crud-service-universal |
|---------|---------------------|------------------------|
| **Session ID** | Service name | Service name |
| **File Storage** | `previews/{service}` | `previews/{service}` |
| **Reuse Sessions** | ✅ Reuse existing | ✅ Reuse existing |
| **Hot Reload** | ✅ Vite HMR | ✅ RwLock swap |
| **Logs** | ✅ Process stdout/stderr | ✅ In-memory log buffer |
| **Status Endpoint** | ✅ Session info | ✅ Session info |
| **Update Endpoint** | ✅ File patches | ✅ File patches |

## Performance Considerations

### Memory Usage

- Configuration files are kept in memory after loading
- Log buffers are limited to 100 entries per session
- Old sessions should be cleaned up to free resources

### Locking Strategy

- Read operations (queries) use read locks (no blocking)
- Write operations (config updates) briefly acquire write locks
- Most operations complete in microseconds

### Scalability

- Suitable for development/testing environments
- For production, consider:
  - External configuration management
  - Configuration versioning
  - Rollback mechanisms
  - Audit logging

## Security Considerations

⚠️ **Important**: Live reload endpoints should be protected in production environments.

Recommended security measures:

1. **Authentication**: Require authentication for live reload endpoints
2. **Authorization**: Restrict access to admin users only
3. **Network Isolation**: Deploy behind firewall or VPN
4. **Validation**: Validate all uploaded configurations
5. **Rate Limiting**: Prevent abuse of configuration changes

Example middleware protection:

```rust
// Add authentication middleware only to live reload routes
let live_routes = Router::new()
    .route("/api/live/render", post(handlers::live::render_config))
    .route("/api/live/preview/:session_id/update", post(handlers::live::update_config))
    .layer(middleware::admin_auth::AdminAuthLayer::new());
```

## Troubleshooting

### Configuration Not Loading

**Problem**: Configuration uploaded but collections not available

**Solution**: 
1. Check logs with `/api/live/preview/:sessionId/check-logs`
2. Verify JSON schema is valid
3. Ensure all required fields are present

### Session Not Found

**Problem**: `404` error when updating configuration

**Solution**:
1. List all sessions: `GET /api/live/sessions`
2. Verify session ID matches service name
3. Session may have been deleted - create new one with `/api/live/render`

### File Write Errors

**Problem**: Permission errors when writing configuration files

**Solution**:
1. Check file system permissions on `previews/` directory
2. Ensure service has write access
3. Check disk space availability

## Future Enhancements

Potential improvements for the live reload feature:

- [ ] Configuration versioning and rollback
- [ ] Diff viewing between configuration versions
- [ ] Automatic backup before updates
- [ ] Configuration validation before applying
- [ ] WebSocket notifications for configuration changes
- [ ] Integration with Git for configuration tracking
- [ ] Support for view definitions
- [ ] Configuration import/export
- [ ] Multi-database support in live reload

## Contributing

When contributing to the live reload feature:

1. Maintain consistency with react-container-live patterns
2. Add tests for new endpoints
3. Update this documentation
4. Follow Rust best practices for async/await
5. Ensure thread safety with proper locking

## License

Copyright © 2024-present Mia s.r.l. All rights reserved.
