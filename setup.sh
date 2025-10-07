#!/bin/bash

# Development setup script for crud-service-rust
set -e

echo "🦀 Setting up CRUD Service Rust development environment..."

# Check if Rust is installed
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust is not installed. Please install Rust from https://rustup.rs/"
    exit 1
fi

echo "✅ Rust version: $(rustc --version)"

# Check if MongoDB is running
if ! command -v mongosh &> /dev/null && ! command -v mongo &> /dev/null; then
    echo "⚠️  MongoDB CLI not found. Please ensure MongoDB is installed and running."
    echo "   You can install MongoDB from https://www.mongodb.com/try/download/community"
fi

# Install cargo-watch for development
if ! command -v cargo-watch &> /dev/null; then
    echo "📦 Installing cargo-watch for development..."
    cargo install cargo-watch
fi

# Install cargo-edit for managing dependencies
if ! command -v cargo-add &> /dev/null; then
    echo "📦 Installing cargo-edit for dependency management..."
    cargo install cargo-edit
fi

# Create .env file if it doesn't exist
if [ ! -f .env ]; then
    echo "📝 Creating .env file from example..."
    cp .env.example .env
    echo "✏️  Please edit .env file with your configuration"
fi

# Build the project
echo "🔨 Building the project..."
cargo build

echo "✅ Development environment setup complete!"
echo ""
echo "🚀 Quick start commands:"
echo "  cargo run                    # Run the service"
echo "  cargo watch -x run          # Run with auto-reload"
echo "  cargo test                   # Run tests"
echo "  cargo clippy                 # Run linter"
echo "  cargo fmt                    # Format code"
echo ""
echo "📚 Check README.md for detailed documentation"
echo "🐳 Use docker-compose up for containerized setup"