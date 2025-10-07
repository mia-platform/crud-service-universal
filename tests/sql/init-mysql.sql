-- MySQL initialization script
CREATE DATABASE IF NOT EXISTS crud_test;
USE crud_test;

-- Create test user (already created by environment variables)
-- GRANT ALL PRIVILEGES ON crud_test.* TO 'testuser'@'%';

-- Create a test table for CRUD operations
CREATE TABLE IF NOT EXISTS test_collection (
    _id VARCHAR(255) PRIMARY KEY,
    creatorId VARCHAR(255) NOT NULL,
    createdAt DATETIME(3) NOT NULL,
    updaterId VARCHAR(255) NOT NULL,
    updatedAt DATETIME(3) NOT NULL,
    __STATE__ VARCHAR(50) NOT NULL DEFAULT 'DRAFT',
    data JSON NOT NULL
);

-- Create indexes
CREATE INDEX IF NOT EXISTS idx_test_collection_state ON test_collection (__STATE__);
CREATE INDEX IF NOT EXISTS idx_test_collection_creator ON test_collection (creatorId);
CREATE INDEX IF NOT EXISTS idx_test_collection_created ON test_collection (createdAt);

-- Flush privileges
FLUSH PRIVILEGES;