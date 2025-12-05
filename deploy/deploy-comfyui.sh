#!/bin/bash
set -e

# Deploy ComfyUI to Google Cloud Run
# Usage: ./deploy-comfyui.sh PROJECT_ID REGION

PROJECT_ID=${1:-"your-gcp-project-id"}
REGION=${2:-"us-central1"}
SERVICE_NAME="comfyui"

echo "🚀 Deploying ComfyUI to Google Cloud Run"
echo "Project: $PROJECT_ID"
echo "Region: $REGION"
echo "Service: $SERVICE_NAME"
echo ""

# Check if gcloud is installed
if ! command -v gcloud &> /dev/null; then
    echo "❌ gcloud CLI not found. Install from: https://cloud.google.com/sdk/docs/install"
    exit 1
fi

# Check if logged in
if ! gcloud auth list --filter=status:ACTIVE --format="value(account)" | grep -q .; then
    echo "❌ Not logged in to gcloud. Run: gcloud auth login"
    exit 1
fi

# Set project
echo "📋 Setting project..."
gcloud config set project "$PROJECT_ID"

# Enable required APIs
echo "🔧 Enabling required APIs..."
gcloud services enable \
    run.googleapis.com \
    containerregistry.googleapis.com \
    cloudbuild.googleapis.com

# Navigate to ComfyUI directory
COMFYUI_DIR="$HOME/Desktop/ComfyUI"
if [ ! -d "$COMFYUI_DIR" ]; then
    echo "❌ ComfyUI directory not found at: $COMFYUI_DIR"
    exit 1
fi

cd "$COMFYUI_DIR"

# Create Cloud Run specific Dockerfile if needed
if [ ! -f "Dockerfile.cloudrun" ]; then
    echo "📝 Creating Cloud Run Dockerfile..."
    cat > Dockerfile.cloudrun << 'EOF'
FROM python:3.11-slim

# Install system dependencies
RUN apt-get update && apt-get install -y \
    git \
    wget \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy ComfyUI
COPY . .

# Install Python dependencies
RUN pip install --no-cache-dir -r requirements.txt

# Create necessary directories
RUN mkdir -p input output models

# Environment variables
ENV PYTHONUNBUFFERED=1
ENV PORT=8080

# Expose port
EXPOSE 8080

# Run ComfyUI server
CMD ["python", "server.py", "--listen", "0.0.0.0", "--port", "8080"]
EOF
fi

# Build and deploy
echo "🏗️  Building and deploying to Cloud Run..."
gcloud run deploy "$SERVICE_NAME" \
    --source . \
    --dockerfile Dockerfile.cloudrun \
    --region "$REGION" \
    --platform managed \
    --allow-unauthenticated \
    --memory 8Gi \
    --cpu 4 \
    --timeout 3600 \
    --max-instances 10 \
    --min-instances 0 \
    --set-env-vars="COMFYUI_VERSION=latest"

# Get service URL
SERVICE_URL=$(gcloud run services describe "$SERVICE_NAME" --region "$REGION" --format 'value(status.url)')

echo ""
echo "✅ Deployment complete!"
echo "🌐 Service URL: $SERVICE_URL"
echo ""
echo "Test it:"
echo "  curl $SERVICE_URL/health"
echo ""
echo "View logs:"
echo "  gcloud run services logs read $SERVICE_NAME --region $REGION"
echo ""
echo "Monitor:"
echo "  https://console.cloud.google.com/run/detail/$REGION/$SERVICE_NAME"

