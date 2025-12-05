#!/bin/bash
set -e

# Local testing setup script
# This script starts all services locally for testing

echo "🚀 Starting GPU Cluster Local Test Environment"
echo "=" | tr ' ' '=' | head -c 60
echo ""

# Check prerequisites
echo "Checking prerequisites..."

# Docker
if ! command -v docker &> /dev/null; then
    echo "❌ Docker not found. Install from: https://docker.com"
    exit 1
fi
echo "✅ Docker installed"

# Docker Compose
if ! command -v docker-compose &> /dev/null && ! docker compose version &> /dev/null; then
    echo "❌ Docker Compose not found"
    exit 1
fi
echo "✅ Docker Compose installed"

# Python
if ! command -v python3 &> /dev/null; then
    echo "❌ Python 3 not found"
    exit 1
fi
echo "✅ Python installed"

# Navigate to project root
PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$PROJECT_ROOT"

echo ""
echo "Starting services..."
echo ""

# Start infrastructure (Postgres, Redis)
echo "1️⃣  Starting infrastructure..."
docker-compose up -d postgres redis

# Wait for services to be ready
echo "   Waiting for Postgres..."
until docker-compose exec -T postgres pg_isready -U postgres; do
    sleep 1
done
echo "   ✅ Postgres ready"

echo "   Waiting for Redis..."
until docker-compose exec -T redis redis-cli ping | grep -q PONG; do
    sleep 1
done
echo "   ✅ Redis ready"

# Start coordinator
echo ""
echo "2️⃣  Starting coordinator..."
cd coordinator

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "   ⚠️  Rust not installed, skipping coordinator"
    echo "   Install from: https://rustup.rs"
else
    # Build coordinator
    echo "   Building..."
    cargo build --release 2>&1 | grep -E "Compiling|Finished" || true
    
    # Run coordinator in background
    echo "   Starting..."
    COORDINATOR_PID_FILE="$PROJECT_ROOT/.coordinator.pid"
    DATABASE_URL="postgres://postgres:password@localhost:5432/gpu_cluster" \
    REDIS_URL="redis://localhost:6379" \
    cargo run --release > /tmp/coordinator.log 2>&1 &
    echo $! > "$COORDINATOR_PID_FILE"
    
    # Wait for coordinator to be ready
    echo "   Waiting for coordinator..."
    for i in {1..30}; do
        if curl -s http://localhost:3000/health > /dev/null 2>&1; then
            echo "   ✅ Coordinator ready"
            break
        fi
        sleep 1
    done
fi

cd "$PROJECT_ROOT"

# Provider node is now integrated into ComfyUI
# To use provider node, run ComfyUI with:
#   ENABLE_PROVIDER_NODE=1 COORDINATOR_URL=http://localhost:3000 WALLET_ADDRESS=test_wallet python main.py
echo ""
echo "3️⃣  Provider node (now integrated into ComfyUI)"
echo "   ℹ️  Provider node functionality is now built into ComfyUI"
echo "   ℹ️  See ComfyUI/PROVIDER_NODE_README.md for setup instructions"
echo "   ℹ️  Enable with: ENABLE_PROVIDER_NODE=1 COORDINATOR_URL=... WALLET_ADDRESS=..."

# Summary
echo ""
echo "=" | tr ' ' '=' | head -c 60
echo ""
echo "✅ Local test environment ready!"
echo ""
echo "Services:"
echo "  📊 Postgres:     localhost:5432"
echo "  🔴 Redis:        localhost:6379"
echo "  🎛️  Coordinator:  http://localhost:3000"
echo "  🖥️  Provider:     Running"
echo ""
echo "Logs:"
echo "  Coordinator: tail -f /tmp/coordinator.log"
echo "  Provider:    (now integrated into ComfyUI - see ComfyUI logs)"
echo ""
echo "Run tests:"
echo "  python tests/test_end_to_end.py"
echo ""
echo "Stop services:"
echo "  ./tests/stop_local_setup.sh"
echo ""

