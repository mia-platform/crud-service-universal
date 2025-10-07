-- SQL Server initialization script
USE master;

-- Create test database
IF NOT EXISTS (SELECT * FROM sys.databases WHERE name = 'crud_test')
BEGIN
    CREATE DATABASE crud_test;
END
GO

USE crud_test;

-- Create a test table for CRUD operations
IF NOT EXISTS (SELECT * FROM sys.tables WHERE name = 'test_collection')
BEGIN
    CREATE TABLE test_collection (
        _id NVARCHAR(255) PRIMARY KEY,
        creatorId NVARCHAR(255) NOT NULL,
        createdAt DATETIME2 NOT NULL,
        updaterId NVARCHAR(255) NOT NULL,
        updatedAt DATETIME2 NOT NULL,
        __STATE__ NVARCHAR(50) NOT NULL DEFAULT 'DRAFT',
        data NVARCHAR(MAX) NOT NULL
    );
END
GO

-- Create indexes
IF NOT EXISTS (SELECT * FROM sys.indexes WHERE name = 'idx_test_collection_state')
BEGIN
    CREATE INDEX idx_test_collection_state ON test_collection (__STATE__);
END
GO

IF NOT EXISTS (SELECT * FROM sys.indexes WHERE name = 'idx_test_collection_creator')
BEGIN
    CREATE INDEX idx_test_collection_creator ON test_collection (creatorId);
END
GO

IF NOT EXISTS (SELECT * FROM sys.indexes WHERE name = 'idx_test_collection_created')
BEGIN
    CREATE INDEX idx_test_collection_created ON test_collection (createdAt);
END
GO