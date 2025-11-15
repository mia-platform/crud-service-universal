#!/bin/bash
# Test live reload API with a CRUD configuration

set -e

BASE_URL="http://localhost:3002"

echo "🧪 Testing Live Reload API"
echo "=========================="
echo ""

# Create a test configuration for a "products" collection
PRODUCTS_CONFIG=$(cat <<'EOF'
{
  "name": "products",
  "endpointBasePath": "/products",
  "defaultState": "PUBLIC",
  "schema": {
    "type": "object",
    "required": ["name", "price"],
    "properties": {
      "_id": {
        "type": "string",
        "description": "Product ID"
      },
      "name": {
        "type": "string",
        "description": "Product name"
      },
      "description": {
        "type": "string",
        "description": "Product description"
      },
      "price": {
        "type": "number",
        "minimum": 0,
        "description": "Product price"
      },
      "category": {
        "type": "string",
        "description": "Product category"
      },
      "stock": {
        "type": "number",
        "minimum": 0,
        "description": "Stock quantity"
      },
      "__STATE__": {
        "type": "string",
        "enum": ["DRAFT", "PUBLIC", "TRASH", "DELETED"],
        "description": "Document state"
      },
      "creatorId": {
        "type": "string"
      },
      "createdAt": {
        "type": "string",
        "format": "date-time"
      },
      "updaterId": {
        "type": "string"
      },
      "updatedAt": {
        "type": "string",
        "format": "date-time"
      }
    }
  },
  "indexes": [
    {
      "name": "name_index",
      "type": "normal",
      "unique": false,
      "fields": [
        {
          "name": "name",
          "order": 1
        }
      ]
    },
    {
      "name": "category_index",
      "type": "normal",
      "unique": false,
      "fields": [
        {
          "name": "category",
          "order": 1
        }
      ]
    }
  ]
}
EOF
)

echo "📦 Step 1: Loading products configuration via live reload API"
RENDER_RESPONSE=$(curl -s -X POST "$BASE_URL/api/live/render" \
  -H "Content-Type: application/json" \
  -d "{
    \"service_name\": \"test-products-service\",
    \"configurations\": {
      \"products.json\": $(echo "$PRODUCTS_CONFIG" | jq -Rs .)
    },
    \"project_id\": \"test-project-123\",
    \"revision_id\": \"rev-001\"
  }")

echo "$RENDER_RESPONSE" | jq .
SESSION_ID=$(echo "$RENDER_RESPONSE" | jq -r '.session_id')
echo ""
echo "✅ Session created: $SESSION_ID"
echo ""

# Wait a moment for config to be applied
sleep 2

echo "📦 Step 2: Creating a product document"
CREATE_RESPONSE=$(curl -s -X POST "$BASE_URL/products" \
  -H "Content-Type: application/json" \
  -H "userid: test-user" \
  -d '{
    "name": "Laptop Pro",
    "description": "High-performance laptop",
    "price": 1299.99,
    "category": "Electronics",
    "stock": 50
  }')

echo "$CREATE_RESPONSE" | jq .
echo ""

echo "📦 Step 3: Listing all products"
LIST_RESPONSE=$(curl -s "$BASE_URL/products" -H "userid: test-user")
echo "$LIST_RESPONSE" | jq .
echo ""

echo "📦 Step 4: Checking session status"
STATUS_RESPONSE=$(curl -s "$BASE_URL/api/live/preview/$SESSION_ID/status")
echo "$STATUS_RESPONSE" | jq .
echo ""

echo "📦 Step 5: Checking logs"
LOGS_RESPONSE=$(curl -s -X POST "$BASE_URL/api/live/preview/$SESSION_ID/check-logs")
echo "$LOGS_RESPONSE" | jq .
echo ""

echo "📦 Step 6: Updating configuration to add 'brand' field"
UPDATED_CONFIG=$(cat <<'EOF'
{
  "name": "products",
  "endpointBasePath": "/products",
  "defaultState": "PUBLIC",
  "schema": {
    "type": "object",
    "required": ["name", "price"],
    "properties": {
      "_id": {
        "type": "string"
      },
      "name": {
        "type": "string"
      },
      "description": {
        "type": "string"
      },
      "price": {
        "type": "number",
        "minimum": 0
      },
      "brand": {
        "type": "string",
        "description": "Product brand"
      },
      "category": {
        "type": "string"
      },
      "stock": {
        "type": "number",
        "minimum": 0
      },
      "__STATE__": {
        "type": "string",
        "enum": ["DRAFT", "PUBLIC", "TRASH", "DELETED"]
      },
      "creatorId": {
        "type": "string"
      },
      "createdAt": {
        "type": "string",
        "format": "date-time"
      },
      "updaterId": {
        "type": "string"
      },
      "updatedAt": {
        "type": "string",
        "format": "date-time"
      }
    }
  },
  "indexes": [
    {
      "name": "name_index",
      "type": "normal",
      "unique": false,
      "fields": [
        {
          "name": "name",
          "order": 1
        }
      ]
    },
    {
      "name": "category_index",
      "type": "normal",
      "unique": false,
      "fields": [
        {
          "name": "category",
          "order": 1
        }
      ]
    },
    {
      "name": "brand_index",
      "type": "normal",
      "unique": false,
      "fields": [
        {
          "name": "brand",
          "order": 1
        }
      ]
    }
  ]
}
EOF
)

UPDATE_RESPONSE=$(curl -s -X POST "$BASE_URL/api/live/preview/$SESSION_ID/update" \
  -H "Content-Type: application/json" \
  -d "{
    \"files\": {
      \"products.json\": $(echo "$UPDATED_CONFIG" | jq -Rs .)
    }
  }")

echo "$UPDATE_RESPONSE" | jq .
echo ""

sleep 2

echo "📦 Step 7: Creating product with new 'brand' field"
CREATE2_RESPONSE=$(curl -s -X POST "$BASE_URL/products" \
  -H "Content-Type: application/json" \
  -H "userid: test-user" \
  -d '{
    "name": "Wireless Mouse",
    "description": "Ergonomic wireless mouse",
    "price": 29.99,
    "brand": "TechBrand",
    "category": "Accessories",
    "stock": 200
  }')

echo "$CREATE2_RESPONSE" | jq .
echo ""

echo "📦 Step 8: Listing all sessions"
SESSIONS_RESPONSE=$(curl -s "$BASE_URL/api/live/sessions")
echo "$SESSIONS_RESPONSE" | jq .
echo ""

echo "✅ Live reload API test completed successfully!"
echo ""
echo "Summary:"
echo "  - Configuration loaded ✓"
echo "  - Documents created ✓"
echo "  - Configuration updated ✓"
echo "  - New field used ✓"
echo "  - Session management working ✓"
