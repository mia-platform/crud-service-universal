# Quick Start: Live Reload Feature

## Prerequisites

- Rust 1.70+ installed
- MongoDB running (or another supported database)
- Collection definitions folder configured

## 1. Start the Service

```bash
cd crud-service-universal

# Set required environment variables
export MONGODB_URL="mongodb://localhost:27017/test_db"
export COLLECTION_DEFINITION_FOLDER="./examples/collections"
export USER_ID_HEADER_KEY="userid"

# Run the service
cargo run
```

The service will start on `http://localhost:3000` by default.

## 2. Load a Configuration

Create a file `test-config.json`:

```json
{
  "service_name": "my-service",
  "configurations": {
    "products.json": "{\"name\":\"products\",\"endpointBasePath\":\"/products\",\"defaultState\":\"PUBLIC\",\"schema\":{\"type\":\"object\",\"required\":[\"name\"],\"properties\":{\"_id\":{\"type\":\"string\"},\"name\":{\"type\":\"string\"},\"price\":{\"type\":\"number\"},\"__STATE__\":{\"type\":\"string\",\"enum\":[\"DRAFT\",\"PUBLIC\",\"TRASH\",\"DELETED\"]},\"creatorId\":{\"type\":\"string\"},\"createdAt\":{\"type\":\"string\",\"format\":\"date-time\"},\"updaterId\":{\"type\":\"string\"},\"updatedAt\":{\"type\":\"string\",\"format\":\"date-time\"}}},\"indexes\":[{\"name\":\"name_index\",\"type\":\"normal\",\"unique\":false,\"fields\":[{\"name\":\"name\",\"order\":1}]}]}"
  }
}
```

Load it:

```bash
curl -X POST http://localhost:3000/api/live/render \
  -H "Content-Type: application/json" \
  -d @test-config.json
```

Response:
```json
{
  "success": true,
  "session_id": "my-service",
  "message": "Configuration loaded successfully",
  "config_url": "/api/collections"
}
```

## 3. Use the New Collection

Create a product:

```bash
curl -X POST http://localhost:3000/products \
  -H "Content-Type: application/json" \
  -H "userid: admin" \
  -d '{
    "name": "Laptop",
    "price": 999.99
  }'
```

List products:

```bash
curl http://localhost:3000/products \
  -H "userid: admin"
```

## 4. Update the Configuration

Add a new field (description):

```bash
curl -X POST http://localhost:3000/api/live/preview/my-service/update \
  -H "Content-Type: application/json" \
  -d '{
    "files": {
      "products.json": "{\"name\":\"products\",\"endpointBasePath\":\"/products\",\"defaultState\":\"PUBLIC\",\"schema\":{\"type\":\"object\",\"required\":[\"name\"],\"properties\":{\"_id\":{\"type\":\"string\"},\"name\":{\"type\":\"string\"},\"description\":{\"type\":\"string\"},\"price\":{\"type\":\"number\"},\"__STATE__\":{\"type\":\"string\",\"enum\":[\"DRAFT\",\"PUBLIC\",\"TRASH\",\"DELETED\"]},\"creatorId\":{\"type\":\"string\"},\"createdAt\":{\"type\":\"string\",\"format\":\"date-time\"},\"updaterId\":{\"type\":\"string\"},\"updatedAt\":{\"type\":\"string\",\"format\":\"date-time\"}}},\"indexes\":[{\"name\":\"name_index\",\"type\":\"normal\",\"unique\":false,\"fields\":[{\"name\":\"name\",\"order\":1}]}]}"
    }
  }'
```

Create a product with the new field:

```bash
curl -X POST http://localhost:3000/products \
  -H "Content-Type: application/json" \
  -H "userid: admin" \
  -d '{
    "name": "Mouse",
    "description": "Wireless gaming mouse",
    "price": 49.99
  }'
```

## 5. Check Status

```bash
curl http://localhost:3000/api/live/preview/my-service/status
```

List all sessions:

```bash
curl http://localhost:3000/api/live/sessions
```

Check logs:

```bash
curl -X POST http://localhost:3000/api/live/preview/my-service/check-logs
```

## 6. Clean Up

```bash
curl -X DELETE http://localhost:3000/api/live/preview/my-service
```

## Using the Test Script

Run all tests automatically:

```bash
./scripts/test_live_reload.sh
```

This will:
- ✅ Load initial configuration
- ✅ Create documents
- ✅ Update configuration
- ✅ Verify changes work
- ✅ Check logs
- ✅ Clean up

## Troubleshooting

### Service won't start

Check environment variables:
```bash
echo $MONGODB_URL
echo $COLLECTION_DEFINITION_FOLDER
echo $USER_ID_HEADER_KEY
```

### Configuration not loading

Check JSON validity:
```bash
echo '{"your":"json"}' | jq .
```

View logs:
```bash
cargo run 2>&1 | grep -E "(ERROR|WARN|INFO)"
```

### Permission errors

```bash
chmod -R 755 previews/
mkdir -p examples/collections
```

## Next Steps

- Read [LIVE_RELOAD.md](LIVE_RELOAD.md) for complete documentation
- Check [LIVE_RELOAD_IMPLEMENTATION.md](LIVE_RELOAD_IMPLEMENTATION.md) for technical details
- Review [examples/collections/](examples/collections/) for sample configurations
- See [scripts/test_live_reload.sh](scripts/test_live_reload.sh) for more examples

## Support

For issues or questions:
1. Check the troubleshooting section in LIVE_RELOAD.md
2. Run the test script to verify setup
3. Review compilation logs: `cargo check`
4. Inspect session files in `previews/` directory
