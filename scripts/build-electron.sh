#!/bin/bash

# Ensure we are in the root directory
cd "$(dirname "$0")/.."

echo "🚀 Starting Production Build..."

# 1. Build the Rust/Leptos frontend in release mode
echo "📦 Building Leptos frontend (Release)..."
(cd frontend && bun run build:css && trunk build --release)

if [ $? -ne 0 ]; then
    echo "❌ Frontend build failed!"
    exit 1
fi

# Ensure CSS is in the dist folder
if [ -f frontend/style.css ]; then
    cp frontend/style.css frontend/dist/style.css
fi

# 3. Fix paths in index.html for production (relative paths)
echo "🔧 Fixing asset paths for Production..."
sed -i 's|href="/|href="./|g' frontend/dist/index.html
sed -i 's|src="/|src="./|g' frontend/dist/index.html
sed -i "s|from '/|from './|g" frontend/dist/index.html
sed -i "s|module_or_path: '/|module_or_path: './|g" frontend/dist/index.html

# 4. Run the standard build process (tsc, vite build, electron-builder)
echo "🏗️ Packaging Electron App..."
bun run build

echo "✅ Build Complete!"
