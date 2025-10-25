#!/bin/bash

# Build script for WASM verifier
# This script uses wasm-pack to compile the Rust code to WebAssembly

set -e

echo "Building WASM verifier..."

# Check if wasm-pack is installed
if ! command -v wasm-pack &> /dev/null; then
    echo "wasm-pack is not installed. Installing..."
    cargo install wasm-pack
fi

# Build for different targets
# You can choose one of the following build targets:

# 1. For use in Node.js
echo "Building for Node.js..."
wasm-pack build --target nodejs --out-dir pkg/nodejs

# 2. For use in web browsers
echo "Building for web..."
wasm-pack build --target web --out-dir pkg/web

# 3. For use in bundlers (webpack, rollup, etc.)
echo "Building for bundlers..."
wasm-pack build --target bundler --out-dir pkg/bundler

# 4. Release build with optimizations
echo "Building release version for web..."
wasm-pack build --release --target web --out-dir pkg/release

echo "Build complete! WASM modules available in pkg/ directory"
echo ""
echo "Usage examples:"
echo "  - Node.js: Import from pkg/nodejs"
echo "  - Web: Import from pkg/web"
echo "  - Bundlers: Import from pkg/bundler"
echo "  - Optimized: Import from pkg/release"
