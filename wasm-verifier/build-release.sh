#!/bin/bash

# Optimized release build script
# This creates a production-ready WASM build with maximum optimization

set -e

echo "Building optimized WASM verifier for production..."

# Check if wasm-pack is installed
if ! command -v wasm-pack &> /dev/null; then
    echo "Error: wasm-pack is not installed."
    echo "Install it with: cargo install wasm-pack"
    exit 1
fi

# Build with release profile
wasm-pack build \
    --release \
    --target web \
    --out-dir pkg

echo ""
echo "Release build complete!"
echo "Output directory: pkg/"
echo ""
echo "To use in a web page:"
echo "  import init, { verify_proof } from './pkg/wasm_verifier.js';"
echo "  await init();"
echo "  const result = verify_proof();"
