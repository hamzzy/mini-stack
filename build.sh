#!/bin/bash

# Mini OrbStack Build Script

set -e

echo "🦀 Building Mini OrbStack..."

# Build Rust components
echo "Building Rust workspace..."
cargo build --release

echo "✅ Rust build complete!"

# Build Swift VM helper (optional)
if command -v swift &> /dev/null; then
    echo "Building Swift VM helper..."
    cd vm-helper
    swift build -c release
    cd ..
    echo "✅ Swift VM helper build complete!"
else
    echo "⚠️  Swift not found, skipping VM helper build"
fi

echo ""
echo "🎉 Build complete!"
echo ""
echo "To run the daemon:"
echo "  cargo run --bin orbstackd"
echo ""
echo "To use the CLI:"
echo "  cargo run --bin orbstack -- --help"
echo ""
echo "To test the API:"
echo "  curl http://127.0.0.1:8080/info"
