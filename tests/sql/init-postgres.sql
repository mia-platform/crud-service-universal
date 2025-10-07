-- PostgreSQL initialization script
CREATE DATABASE IF NOT EXISTS crud_test;

-- Connect to the test database
\c crud_test;

-- Create test user
CREATE USER IF NOT EXISTS testuser WITH PASSWORD 'password';
GRANT ALL PRIVILEGES ON DATABASE crud_test TO testuser;

-- Enable necessary extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Create a test table for CRUD operations
CREATE TABLE IF NOT EXISTS test_collection (
    _id VARCHAR(255) PRIMARY KEY,
    "creatorId" VARCHAR(255) NOT NULL,
    "createdAt" TIMESTAMP WITH TIME ZONE NOT NULL,
    "updaterId" VARCHAR(255) NOT NULL,
    "updatedAt" TIMESTAMP WITH TIME ZONE NOT NULL,
    "__STATE__" VARCHAR(50) NOT NULL DEFAULT 'DRAFT',
    data JSONB NOT NULL DEFAULT '{}'::jsonb
);

-- Create indexes
CREATE INDEX IF NOT EXISTS idx_test_collection_state ON test_collection ("__STATE__");
CREATE INDEX IF NOT EXISTS idx_test_collection_creator ON test_collection ("creatorId");
CREATE INDEX IF NOT EXISTS idx_test_collection_created ON test_collection ("createdAt");

-- Grant permissions
GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO testuser;
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO testuser;