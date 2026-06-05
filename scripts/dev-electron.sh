#!/bin/bash

# Ensure we are in the root directory
cd "$(dirname "$0")/.."

# Build the Rust/Leptos frontend
echo "🚀 Building Leptos frontend..."
(cd frontend && bun run build:css && trunk build)

if [ $? -ne 0 ]; then
    echo "❌ Frontend build failed!"
    exit 1
fi

# Ensure CSS is in the dist folder
if [ -f frontend/style.css ]; then
    cp frontend/style.css frontend/dist/style.css
fi

# Fix paths in index.html to be relative for file:// protocol
echo "🔧 Fixing asset paths for Electron..."
sed -i 's|href="/|href="./|g' frontend/dist/index.html
sed -i 's|src="/|src="./|g' frontend/dist/index.html
sed -i "s|from '/|from './|g" frontend/dist/index.html
sed -i "s|module_or_path: '/|module_or_path: './|g" frontend/dist/index.html

# Set environment variables
export FRONTEND_DIST=$(pwd)/frontend/dist
export USE_STATIC_FRONTEND=true

echo "⚡ Launching Electron..."
bun run dev
