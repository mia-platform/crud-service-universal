-- PostgreSQL initialization script for CRUD Service
-- This script sets up the database for the CRUD service

-- Enable UUID extension for generating unique IDs
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Enable JSONB extensions for better JSON support
CREATE EXTENSION IF NOT EXISTS "btree_gin";

-- Create a function to generate timestamp with timezone
CREATE OR REPLACE FUNCTION current_timestamp_utc()
RETURNS TIMESTAMP WITH TIME ZONE AS $$
BEGIN
    RETURN NOW() AT TIME ZONE 'UTC';
END;
$$ LANGUAGE plpgsql;

-- Create users table (equivalent to MongoDB collection)
CREATE TABLE IF NOT EXISTS users (
    _id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(100) NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    age INTEGER CHECK (age >= 0 AND age <= 150),
    status VARCHAR(20) DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'suspended')),
    profile JSONB,
    tags TEXT[],
    "creatorId" VARCHAR(255) NOT NULL DEFAULT 'system',
    "createdAt" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT current_timestamp_utc(),
    "updaterId" VARCHAR(255) NOT NULL DEFAULT 'system',
    "updatedAt" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT current_timestamp_utc(),
    "__STATE__" VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK ("__STATE__" IN ('PUBLIC', 'DRAFT', 'TRASH', 'DELETED'))
);

-- Create orders table (equivalent to MongoDB collection)
CREATE TABLE IF NOT EXISTS orders (
    _id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    "orderNumber" VARCHAR(255) UNIQUE NOT NULL,
    "customerId" UUID NOT NULL,
    "orderDate" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT current_timestamp_utc(),
    items JSONB NOT NULL,
    "totalAmount" DECIMAL(10,2) NOT NULL CHECK ("totalAmount" >= 0),
    status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'processing', 'shipped', 'delivered', 'cancelled')),
    "shippingAddress" JSONB,
    "creatorId" VARCHAR(255) NOT NULL DEFAULT 'system',
    "createdAt" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT current_timestamp_utc(),
    "updaterId" VARCHAR(255) NOT NULL DEFAULT 'system',
    "updatedAt" TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT current_timestamp_utc(),
    "__STATE__" VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK ("__STATE__" IN ('PUBLIC', 'DRAFT', 'TRASH', 'DELETED'))
);

-- Create indexes for users table
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
CREATE INDEX IF NOT EXISTS idx_users_status ON users(status);
CREATE INDEX IF NOT EXISTS idx_users_created_at ON users("createdAt" DESC);
CREATE INDEX IF NOT EXISTS idx_users_state ON users("__STATE__");

-- Create text search index for users
CREATE INDEX IF NOT EXISTS idx_users_name_gin ON users USING gin(to_tsvector('english', name));
CREATE INDEX IF NOT EXISTS idx_users_profile_bio_gin ON users USING gin(to_tsvector('english', profile->>'bio'));

-- Create indexes for orders table
CREATE INDEX IF NOT EXISTS idx_orders_order_number ON orders("orderNumber");
CREATE INDEX IF NOT EXISTS idx_orders_customer_id ON orders("customerId");
CREATE INDEX IF NOT EXISTS idx_orders_customer_date ON orders("customerId", "orderDate" DESC);
CREATE INDEX IF NOT EXISTS idx_orders_status ON orders(status);
CREATE INDEX IF NOT EXISTS idx_orders_state ON orders("__STATE__");

-- Create a trigger to update updatedAt automatically
CREATE OR REPLACE FUNCTION update_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW."updatedAt" = current_timestamp_utc();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Apply the trigger to both tables
CREATE TRIGGER trigger_users_updated_at
    BEFORE UPDATE ON users
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at();

CREATE TRIGGER trigger_orders_updated_at
    BEFORE UPDATE ON orders
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at();

-- Insert some sample data
INSERT INTO users (_id, name, email, age, status, profile, tags, "__STATE__")
VALUES 
    (uuid_generate_v4(), 'John Doe', 'john.doe@example.com', 30, 'active', 
     '{"bio": "Software developer", "avatar": "https://example.com/avatar1.jpg", "preferences": {"notifications": true, "newsletter": false}}'::jsonb,
     ARRAY['developer', 'tech'], 'PUBLIC'),
    (uuid_generate_v4(), 'Jane Smith', 'jane.smith@example.com', 25, 'active',
     '{"bio": "Product manager", "avatar": "https://example.com/avatar2.jpg", "preferences": {"notifications": false, "newsletter": true}}'::jsonb,
     ARRAY['manager', 'business'], 'PUBLIC')
ON CONFLICT (email) DO NOTHING;

-- Print success message
DO $$
BEGIN
    RAISE NOTICE 'PostgreSQL database initialized successfully for CRUD Service';
    RAISE NOTICE 'Tables created: users, orders';
    RAISE NOTICE 'Extensions enabled: uuid-ossp, btree_gin';
    RAISE NOTICE 'Sample data inserted';
END $$;