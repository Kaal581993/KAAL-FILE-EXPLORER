#!/bin/bash
set -euo pipefail

# Build Rust library
echo "Building Rust library..."
cargo build --release --lib

# Create build directory
mkdir -p build
cd build

# Configure with CMake (disable Rust language, we'll link manually)
cmake .. -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_STANDARD=20

# Build
cmake --build . --parallel $(nproc)

echo "Build complete!"
