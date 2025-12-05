#!/bin/bash

# Stop local test environment

echo "🛑 Stopping GPU Cluster Local Test Environment"
echo ""

PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$PROJECT_ROOT"

# Stop coordinator
if [ -f ".coordinator.pid" ]; then
    PID=$(cat .coordinator.pid)
    if ps -p $PID > /dev/null 2>&1; then
        echo "Stopping coordinator (PID: $PID)..."
        kill $PID
        rm .coordinator.pid
    fi
fi

# Stop provider
if [ -f ".provider.pid" ]; then
    PID=$(cat .provider.pid)
    if ps -p $PID > /dev/null 2>&1; then
        echo "Stopping provider (PID: $PID)..."
        kill $PID
        rm .provider.pid
    fi
fi

# Stop Docker services
echo "Stopping Docker services..."
docker-compose down

echo ""
echo "✅ All services stopped"

