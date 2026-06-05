#!/bin/bash

# Default port if not found in trunk.toml
PORT=8080

# Try to read port from trunk.toml if it exists
if [ -f "trunk.toml" ]; then
    CONFIG_PORT=$(grep -E '^port =' trunk.toml | cut -d'=' -f2 | xargs)
    if [ -n "$CONFIG_PORT" ]; then
        PORT=$CONFIG_PORT
    fi
fi

# Increment port until one is available
while lsof -Pi :$PORT -sTCP:LISTEN -t >/dev/null ; do
    echo "Port $PORT is in use, trying $((PORT + 1))..."
    PORT=$((PORT + 1))
done

echo "Starting Tailwind CSS watcher..."
# Output to assets/style.css. Trunk serves assets folder as root.
# Redirecting logs to tailwind.log for debugging
npx tailwindcss -i assets/tailwind.css -o assets/style.css --watch > tailwind.log 2>&1 & 
TAILWIND_PID=$!

# Ensure Tailwind is killed when the script exits
trap "kill $TAILWIND_PID" EXIT

echo "Starting Trunk on port $PORT..."
trunk serve --port $PORT
