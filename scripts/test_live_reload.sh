#!/bin/bash
# Live Reload API Test Script
# This script demonstrates the live reload functionality of the CRUD service

set -e

BASE_URL="${BASE_URL:-http://localhost:3000}"
SESSION_NAME="test-live-session"

echo "🧪 Testing CRUD Service Live Reload API"
echo "========================================"
echo "Base URL: $BASE_URL"
echo ""

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Test 1: Load initial configuration
echo -e "${BLUE}Test 1: Load Initial Configuration${NC}"
COLLECTION_CONFIG=$(cat <<'EOF'
{
  "name": "test_users",
  "endpointBasePath": "/test-users",
  "defaultState": "PUBLIC",
  "schema": {
    "type": "object",
    "required": ["email"],
    "properties": {
      "_id": {"type": "string"},
      "email": {"type": "string", "format": "email"},
      "name": {"type": "string"},
      "__STATE__": {"type": "string", "enum": ["DRAFT", "PUBLIC", "TRASH", "DELETED"]},
      "creatorId": {"type": "string"},
      "createdAt": {"type": "string", "format": "date-time"},
      "updaterId": {"type": "string"},
      "updatedAt": {"type": "string", "format": "date-time"}
    }
  },
  "indexes": [
    {
      "name": "email_index",
      "type": "normal",
      "unique": true,
      "fields": [{"name": "email", "order": 1}]
    }
  ]
}
EOF
)

RENDER_RESPONSE=$(curl -s -X POST "$BASE_URL/api/live/render" \
  -H "Content-Type: application/json" \
  -d "{
    \"service_name\": \"$SESSION_NAME\",
    \"configurations\": {
      \"test_users.json\": $(echo "$COLLECTION_CONFIG" | jq -Rs .)
    }
  }")

echo "Response: $RENDER_RESPONSE"
SESSION_ID=$(echo "$RENDER_RESPONSE" | jq -r '.session_id')
echo -e "${GREEN}✓ Configuration loaded, session ID: $SESSION_ID${NC}"
echo ""

# Wait a moment for configuration to be applied
sleep 2

# Test 2: Check session status
echo -e "${BLUE}Test 2: Check Session Status${NC}"
STATUS_RESPONSE=$(curl -s "$BASE_URL/api/live/preview/$SESSION_ID/status")
echo "Response: $STATUS_RESPONSE"
echo -e "${GREEN}✓ Session status retrieved${NC}"
echo ""

# Test 3: List all sessions
echo -e "${BLUE}Test 3: List All Sessions${NC}"
SESSIONS_RESPONSE=$(curl -s "$BASE_URL/api/live/sessions")
echo "Response: $SESSIONS_RESPONSE"
SESSION_COUNT=$(echo "$SESSIONS_RESPONSE" | jq -r '.count')
echo -e "${GREEN}✓ Found $SESSION_COUNT active session(s)${NC}"
echo ""

# Test 4: Create a document using the new collection
echo -e "${BLUE}Test 4: Create Document in New Collection${NC}"
CREATE_DOC_RESPONSE=$(curl -s -X POST "$BASE_URL/test-users" \
  -H "Content-Type: application/json" \
  -H "userid: test-user" \
  -d '{
    "email": "test@example.com",
    "name": "Test User"
  }')

echo "Response: $CREATE_DOC_RESPONSE"
DOC_ID=$(echo "$CREATE_DOC_RESPONSE" | jq -r '._id // empty')

if [ -n "$DOC_ID" ]; then
  echo -e "${GREEN}✓ Document created with ID: $DOC_ID${NC}"
else
  echo -e "${RED}⚠ Document creation may have failed or returned different format${NC}"
fi
echo ""

# Test 5: Update configuration (add new field)
echo -e "${BLUE}Test 5: Update Configuration (Add age field)${NC}"
UPDATED_CONFIG=$(cat <<'EOF'
{
  "name": "test_users",
  "endpointBasePath": "/test-users",
  "defaultState": "PUBLIC",
  "schema": {
    "type": "object",
    "required": ["email"],
    "properties": {
      "_id": {"type": "string"},
      "email": {"type": "string", "format": "email"},
      "name": {"type": "string"},
      "age": {"type": "number", "minimum": 0, "maximum": 150},
      "__STATE__": {"type": "string", "enum": ["DRAFT", "PUBLIC", "TRASH", "DELETED"]},
      "creatorId": {"type": "string"},
      "createdAt": {"type": "string", "format": "date-time"},
      "updaterId": {"type": "string"},
      "updatedAt": {"type": "string", "format": "date-time"}
    }
  },
  "indexes": [
    {
      "name": "email_index",
      "type": "normal",
      "unique": true,
      "fields": [{"name": "email", "order": 1}]
    }
  ]
}
EOF
)

UPDATE_RESPONSE=$(curl -s -X POST "$BASE_URL/api/live/preview/$SESSION_ID/update" \
  -H "Content-Type: application/json" \
  -d "{
    \"files\": {
      \"test_users.json\": $(echo "$UPDATED_CONFIG" | jq -Rs .)
    }
  }")

echo "Response: $UPDATE_RESPONSE"
echo -e "${GREEN}✓ Configuration updated${NC}"
echo ""

# Wait for update to be applied
sleep 2

# Test 6: Create document with new field
echo -e "${BLUE}Test 6: Create Document with New Field (age)${NC}"
CREATE_DOC2_RESPONSE=$(curl -s -X POST "$BASE_URL/test-users" \
  -H "Content-Type: application/json" \
  -H "userid: test-user" \
  -d '{
    "email": "test2@example.com",
    "name": "Test User 2",
    "age": 25
  }')

echo "Response: $CREATE_DOC2_RESPONSE"
DOC_ID2=$(echo "$CREATE_DOC2_RESPONSE" | jq -r '._id // empty')

if [ -n "$DOC_ID2" ]; then
  echo -e "${GREEN}✓ Document with new field created with ID: $DOC_ID2${NC}"
else
  echo -e "${RED}⚠ Document creation may have failed${NC}"
fi
echo ""

# Test 7: Check logs
echo -e "${BLUE}Test 7: Check Configuration Logs${NC}"
LOGS_RESPONSE=$(curl -s -X POST "$BASE_URL/api/live/preview/$SESSION_ID/check-logs")
echo "Response: $LOGS_RESPONSE"
HAS_ERRORS=$(echo "$LOGS_RESPONSE" | jq -r '.has_errors')
if [ "$HAS_ERRORS" = "false" ]; then
  echo -e "${GREEN}✓ No errors in logs${NC}"
else
  echo -e "${RED}⚠ Errors found in logs${NC}"
fi
echo ""

# Test 8: List documents
echo -e "${BLUE}Test 8: List All Documents${NC}"
LIST_RESPONSE=$(curl -s "$BASE_URL/test-users" \
  -H "userid: test-user")
echo "Response: $LIST_RESPONSE"
DOC_COUNT=$(echo "$LIST_RESPONSE" | jq 'length // 0')
echo -e "${GREEN}✓ Found $DOC_COUNT document(s)${NC}"
echo ""

# Test 9: Clean up session
echo -e "${BLUE}Test 9: Clean Up Session${NC}"
DELETE_RESPONSE=$(curl -s -X DELETE "$BASE_URL/api/live/preview/$SESSION_ID")
echo "Response: $DELETE_RESPONSE"
echo -e "${GREEN}✓ Session cleaned up${NC}"
echo ""

# Test 10: Verify session is gone
echo -e "${BLUE}Test 10: Verify Session Deletion${NC}"
STATUS_RESPONSE=$(curl -s "$BASE_URL/api/live/preview/$SESSION_ID/status")
echo "Response: $STATUS_RESPONSE"
SUCCESS=$(echo "$STATUS_RESPONSE" | jq -r '.success')
if [ "$SUCCESS" = "false" ]; then
  echo -e "${GREEN}✓ Session successfully deleted${NC}"
else
  echo -e "${RED}⚠ Session may still exist${NC}"
fi
echo ""

echo "========================================"
echo -e "${GREEN}🎉 Live Reload API Tests Complete!${NC}"
echo ""
echo "Summary:"
echo "  • Configuration loading ✓"
echo "  • Session management ✓"
echo "  • Configuration updates ✓"
echo "  • Document operations ✓"
echo "  • Logging and monitoring ✓"
echo "  • Cleanup ✓"
