#!/bin/bash

# CRUD Service REST API Test Script
# Tests all major CRUD operations on the users and orders collections

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

BASE_URL="http://localhost:3000"
HEADERS="HEADERS="-H Content-Type:application/json -H userid:test-user-123""

echo -e "${BLUE}🚀 CRUD Service REST API Testing${NC}"
echo "=================================================="

# Function to print test results
print_result() {
    local test_name="$1"
    local status_code="$2"
    local expected="$3"
    
    if [ "$status_code" -eq "$expected" ]; then
        echo -e "${GREEN}✅ $test_name: PASSED (HTTP $status_code)${NC}"
    else
        echo -e "${RED}❌ $test_name: FAILED (HTTP $status_code, expected $expected)${NC}"
    fi
}

# Function to test endpoint and return status code
test_endpoint() {
    local method="$1"
    local url="$2"
    local data="$3"
    local expected_status="$4"
    local test_name="$5"
    
    if [ -n "$data" ]; then
        response=$(curl -s -w "\n%{http_code}" -X "$method" "$url" $HEADERS -d "$data")
    else
        response=$(curl -s -w "\n%{http_code}" -X "$method" "$url" $HEADERS)
    fi
    
    status_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | head -n -1)
    
    print_result "$test_name" "$status_code" "$expected_status"
    
    if [ "$status_code" -eq "$expected_status" ] && [ -n "$body" ] && [ "$body" != "null" ]; then
        echo -e "${YELLOW}Response:${NC} $(echo "$body" | jq -c . 2>/dev/null || echo "$body")"
    fi
    
    echo "$body"
}

echo -e "\n${BLUE}1. Health Check${NC}"
echo "-------------------"
test_endpoint "GET" "$BASE_URL/health" "" "200" "Health Check"

echo -e "\n${BLUE}2. API Documentation${NC}"
echo "------------------------"
test_endpoint "GET" "$BASE_URL/documentation" "" "200" "API Documentation"

echo -e "\n${BLUE}3. Users Collection Tests${NC}"
echo "-----------------------------"

# Test 1: List users (should be empty initially)
echo -e "\n${YELLOW}3.1 List users (initial)${NC}"
users_response=$(test_endpoint "GET" "$BASE_URL/users" "" "200" "List Users (Empty)")

# Test 2: Create a new user
echo -e "\n${YELLOW}3.2 Create user${NC}"
user_data='{
  "name": "John Doe",
  "email": "john.doe@example.com",
  "age": 30,
  "status": "active",
  "profile": {
    "bio": "Software developer passionate about Rust",
    "avatar": "https://example.com/avatar.jpg",
    "preferences": {
      "newsletter": true,
      "notifications": false
    }
  },
  "tags": ["developer", "rust", "backend"]
}'

create_user_response=$(test_endpoint "POST" "$BASE_URL/users" "$user_data" "201" "Create User")

# Extract user ID from creation response
USER_ID=$(echo "$create_user_response" | jq -r '._id // .id // empty' 2>/dev/null || echo "")

if [ -n "$USER_ID" ] && [ "$USER_ID" != "null" ]; then
    echo -e "${GREEN}Created user with ID: $USER_ID${NC}"
    
    # Test 3: Get user by ID
    echo -e "\n${YELLOW}3.3 Get user by ID${NC}"
    test_endpoint "GET" "$BASE_URL/users/$USER_ID" "" "200" "Get User by ID"
    
    # Test 4: Update user
    echo -e "\n${YELLOW}3.4 Update user${NC}"
    update_data='{
      "age": 31,
      "status": "inactive",
      "profile": {
        "bio": "Senior software developer passionate about Rust and distributed systems"
      }
    }'
    test_endpoint "PATCH" "$BASE_URL/users/$USER_ID" "$update_data" "200" "Update User"
    
    # Test 5: List users (should show our created user)
    echo -e "\n${YELLOW}3.5 List users (with data)${NC}"
    test_endpoint "GET" "$BASE_URL/users" "" "200" "List Users (With Data)"
    
    # Test 6: Search users with filters
    echo -e "\n${YELLOW}3.6 Search users with filters${NC}"
    test_endpoint "GET" "$BASE_URL/users?filter={\"status\":\"inactive\"}" "" "200" "Search Users by Status"
    
    # Test 7: Count users
    echo -e "\n${YELLOW}3.7 Count users${NC}"
    test_endpoint "GET" "$BASE_URL/users/count" "" "200" "Count Users"
    
else
    echo -e "${RED}❌ Could not extract user ID from creation response${NC}"
fi

echo -e "\n${BLUE}4. Orders Collection Tests${NC}"
echo "-----------------------------"

# Test 1: Create an order
echo -e "\n${YELLOW}4.1 Create order${NC}"
order_data='{
  "orderNumber": "ORD-2024-001",
  "customerId": "'${USER_ID:-"64f7b3b4e1b4c8d9a0123456"}'",
  "items": [
    {
      "productId": "64f7b3b4e1b4c8d9a0123457",
      "name": "Rust Programming Book",
      "quantity": 2,
      "price": 49.99
    },
    {
      "productId": "64f7b3b4e1b4c8d9a0123458",
      "name": "Mechanical Keyboard",
      "quantity": 1,
      "price": 129.99
    }
  ],
  "totalAmount": 229.97,
  "status": "pending",
  "shippingAddress": {
    "street": "123 Developer Street",
    "city": "Code City",
    "state": "Programming",
    "zipCode": "12345",
    "country": "Rustland"
  },
  "orderDate": "2024-10-07T09:00:00Z"
}'

create_order_response=$(test_endpoint "POST" "$BASE_URL/orders" "$order_data" "201" "Create Order")

# Extract order ID
ORDER_ID=$(echo "$create_order_response" | jq -r '._id // .id // empty' 2>/dev/null || echo "")

if [ -n "$ORDER_ID" ] && [ "$ORDER_ID" != "null" ]; then
    echo -e "${GREEN}Created order with ID: $ORDER_ID${NC}"
    
    # Test 2: Get order by ID
    echo -e "\n${YELLOW}4.2 Get order by ID${NC}"
    test_endpoint "GET" "$BASE_URL/orders/$ORDER_ID" "" "200" "Get Order by ID"
    
    # Test 3: Update order status
    echo -e "\n${YELLOW}4.3 Update order status${NC}"
    status_update='{
      "status": "processing"
    }'
    test_endpoint "PATCH" "$BASE_URL/orders/$ORDER_ID" "$status_update" "200" "Update Order Status"
    
    # Test 4: List orders
    echo -e "\n${YELLOW}4.4 List orders${NC}"
    test_endpoint "GET" "$BASE_URL/orders" "" "200" "List Orders"
    
    # Test 5: Search orders by status
    echo -e "\n${YELLOW}4.5 Search orders by status${NC}"
    test_endpoint "GET" "$BASE_URL/orders?filter={\"status\":\"processing\"}" "" "200" "Search Orders by Status"
    
else
    echo -e "${RED}❌ Could not extract order ID from creation response${NC}"
fi

echo -e "\n${BLUE}5. Advanced Features Tests${NC}"
echo "-----------------------------"

# Test pagination
echo -e "\n${YELLOW}5.1 Pagination${NC}"
test_endpoint "GET" "$BASE_URL/users?limit=1&skip=0" "" "200" "Pagination - Limit & Skip"

# Test sorting
echo -e "\n${YELLOW}5.2 Sorting${NC}"
test_endpoint "GET" "$BASE_URL/users?sort={\"createdAt\":-1}" "" "200" "Sorting by Creation Date"

# Test projection (field selection)
echo -e "\n${YELLOW}5.3 Field Projection${NC}"
test_endpoint "GET" "$BASE_URL/users?projection={\"name\":1,\"email\":1}" "" "200" "Field Projection"

# Test schema validation (invalid data)
echo -e "\n${YELLOW}5.4 Schema Validation (Invalid Data)${NC}"
invalid_user='{
  "name": "",
  "email": "invalid-email",
  "age": -5
}'
test_endpoint "POST" "$BASE_URL/users" "$invalid_user" "400" "Schema Validation - Invalid User"

echo -e "\n${BLUE}6. State Management Tests${NC}"
echo "----------------------------"

if [ -n "$USER_ID" ] && [ "$USER_ID" != "null" ]; then
    # Test state changes
    echo -e "\n${YELLOW}6.1 Change document state to PUBLIC${NC}"
    test_endpoint "POST" "$BASE_URL/users/$USER_ID/state" '{"state": "PUBLIC"}' "200" "Change State to PUBLIC"
    
    echo -e "\n${YELLOW}6.2 Change document state to TRASH${NC}"
    test_endpoint "POST" "$BASE_URL/users/$USER_ID/state" '{"state": "TRASH"}' "200" "Change State to TRASH"
    
    echo -e "\n${YELLOW}6.3 Filter by state${NC}"
    test_endpoint "GET" "$BASE_URL/users?state=TRASH" "" "200" "Filter by State"
fi

echo -e "\n${BLUE}7. Cleanup Tests${NC}"
echo "-------------------"

# Test delete operations
if [ -n "$USER_ID" ] && [ "$USER_ID" != "null" ]; then
    echo -e "\n${YELLOW}7.1 Delete user${NC}"
    test_endpoint "DELETE" "$BASE_URL/users/$USER_ID" "" "200" "Delete User"
fi

if [ -n "$ORDER_ID" ] && [ "$ORDER_ID" != "null" ]; then
    echo -e "\n${YELLOW}7.2 Delete order${NC}"
    test_endpoint "DELETE" "$BASE_URL/orders/$ORDER_ID" "" "200" "Delete Order"
fi

echo -e "\n${BLUE}8. Views Testing${NC}"
echo "------------------"

# Test views (if any are defined)
echo -e "\n${YELLOW}8.1 List available views${NC}"
test_endpoint "GET" "$BASE_URL/views/user_orders" "" "200" "View - User Orders"

echo -e "\n${GREEN}🎉 CRUD API Testing Complete!${NC}"
echo "=================================================="