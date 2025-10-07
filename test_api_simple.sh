#!/bin/bash

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

BASE_URL="http://localhost:3000"
USER_ID="test-user-123"

echo -e "${BLUE}🚀 CRUD Service REST API Testing${NC}"
echo "=================================================="

# Test health endpoint
echo -e "\n${BLUE}1. Health Check${NC}"
echo "-------------------"
response=$(curl -s -w "\n%{http_code}" -X GET "$BASE_URL/health")
status_code=$(echo "$response" | tail -n1)
body=$(echo "$response" | head -n -1)

if [ "$status_code" -eq 200 ]; then
    echo -e "${GREEN}✅ Health check: PASSED${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
else
    echo -e "${RED}❌ Health check: FAILED (HTTP $status_code)${NC}"
    exit 1
fi

# Test readiness endpoint
echo -e "\n${BLUE}2. Readiness Check${NC}"
echo "-------------------"
response=$(curl -s -w "\n%{http_code}" -X GET "$BASE_URL/ready")
status_code=$(echo "$response" | tail -n1)
body=$(echo "$response" | head -n -1)

if [ "$status_code" -eq 200 ]; then
    echo -e "${GREEN}✅ Readiness check: PASSED${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
else
    echo -e "${RED}❌ Readiness check: FAILED (HTTP $status_code)${NC}"
fi

# Test getting collections
echo -e "\n${BLUE}3. Get Collections${NC}"
echo "-------------------"
response=$(curl -s -w "\n%{http_code}" -X GET "$BASE_URL/collections" -H "userid: $USER_ID")
status_code=$(echo "$response" | tail -n1)
body=$(echo "$response" | head -n -1)

if [ "$status_code" -eq 200 ]; then
    echo -e "${GREEN}✅ Get collections: PASSED${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
else
    echo -e "${RED}❌ Get collections: FAILED (HTTP $status_code)${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
fi

# Test creating a user
echo -e "\n${BLUE}4. Create User${NC}"
echo "-------------------"
user_data='{"name":"John Doe","email":"john@example.com","age":30}'
response=$(curl -s -w "\n%{http_code}" -X POST "$BASE_URL/users" \
    -H "Content-Type: application/json" \
    -H "userid: $USER_ID" \
    -d "$user_data")
status_code=$(echo "$response" | tail -n1)
body=$(echo "$response" | head -n -1)

if [ "$status_code" -eq 201 ] || [ "$status_code" -eq 200 ]; then
    echo -e "${GREEN}✅ Create user: PASSED${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
    # Extract user ID for future tests
    USER_DOC_ID=$(echo "$body" | jq -r '._id // .id // empty' 2>/dev/null || echo "")
else
    echo -e "${RED}❌ Create user: FAILED (HTTP $status_code)${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
fi

# Test getting users
echo -e "\n${BLUE}5. Get Users${NC}"
echo "-------------------"
response=$(curl -s -w "\n%{http_code}" -X GET "$BASE_URL/users" -H "userid: $USER_ID")
status_code=$(echo "$response" | tail -n1)
body=$(echo "$response" | head -n -1)

if [ "$status_code" -eq 200 ]; then
    echo -e "${GREEN}✅ Get users: PASSED${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
else
    echo -e "${RED}❌ Get users: FAILED (HTTP $status_code)${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
fi

# Test creating an order (if user was created successfully)
if [ -n "$USER_DOC_ID" ]; then
    echo -e "\n${BLUE}6. Create Order${NC}"
    echo "-------------------"
    order_data="{\"user_id\":\"$USER_DOC_ID\",\"total\":99.99,\"items\":[{\"name\":\"Product 1\",\"price\":49.99},{\"name\":\"Product 2\",\"price\":50.00}]}"
    response=$(curl -s -w "\n%{http_code}" -X POST "$BASE_URL/orders" \
        -H "Content-Type: application/json" \
        -H "userid: $USER_ID" \
        -d "$order_data")
    status_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | head -n -1)

    if [ "$status_code" -eq 201 ] || [ "$status_code" -eq 200 ]; then
        echo -e "${GREEN}✅ Create order: PASSED${NC}"
        echo -e "${YELLOW}Response:${NC} $body"
    else
        echo -e "${RED}❌ Create order: FAILED (HTTP $status_code)${NC}"
        echo -e "${YELLOW}Response:${NC} $body"
    fi
fi

# Test getting orders
echo -e "\n${BLUE}7. Get Orders${NC}"
echo "-------------------"
response=$(curl -s -w "\n%{http_code}" -X GET "$BASE_URL/orders" -H "userid: $USER_ID")
status_code=$(echo "$response" | tail -n1)
body=$(echo "$response" | head -n -1)

if [ "$status_code" -eq 200 ]; then
    echo -e "${GREEN}✅ Get orders: PASSED${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
else
    echo -e "${RED}❌ Get orders: FAILED (HTTP $status_code)${NC}"
    echo -e "${YELLOW}Response:${NC} $body"
fi

echo -e "\n${BLUE}🎉 Testing completed!${NC}"
echo "=================================================="