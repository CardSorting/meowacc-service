#!/bin/bash
set -e

# Deploy AIDreamBees backend to Google Cloud Run
# Usage: ./deploy-aidreambees.sh PROJECT_ID REGION

PROJECT_ID=${1:-"your-gcp-project-id"}
REGION=${2:-"us-central1"}
SERVICE_NAME="aidreambees"

echo "🚀 Deploying AIDreamBees to Google Cloud Run"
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
    cloudbuild.googleapis.com \
    sqladmin.googleapis.com \
    secretmanager.googleapis.com

# Navigate to AIDreamBees directory
AIDREAMBEES_DIR="$HOME/Desktop/AIDreamBees/backend"
if [ ! -d "$AIDREAMBEES_DIR" ]; then
    echo "❌ AIDreamBees directory not found at: $AIDREAMBEES_DIR"
    exit 1
fi

cd "$AIDREAMBEES_DIR"

# Create Cloud Run specific Dockerfile if needed
if [ ! -f "Dockerfile.cloudrun" ]; then
    echo "📝 Creating Cloud Run Dockerfile..."
    cat > Dockerfile.cloudrun << 'EOF'
FROM python:3.11-slim

# Install system dependencies
RUN apt-get update && apt-get install -y \
    gcc \
    postgresql-client \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy requirements
COPY requirements/base.txt requirements/production.txt ./

# Install dependencies
RUN pip install --no-cache-dir -r production.txt

# Copy application
COPY . .

# Collect static files
RUN python manage.py collectstatic --noinput || true

# Environment variables
ENV PYTHONUNBUFFERED=1
ENV PORT=8080
ENV DJANGO_SETTINGS_MODULE=config.settings.production

# Expose port
EXPOSE 8080

# Run with gunicorn
CMD exec gunicorn config.wsgi:application \
    --bind 0.0.0.0:$PORT \
    --workers 2 \
    --threads 4 \
    --timeout 300 \
    --access-logfile - \
    --error-logfile -
EOF
fi

# Create .env.cloudrun if needed
if [ ! -f ".env.cloudrun" ]; then
    echo "📝 Creating .env.cloudrun..."
    cat > .env.cloudrun << 'EOF'
DEBUG=False
DJANGO_SECRET_KEY=change-me-in-production
ALLOWED_HOSTS=*
DATABASE_URL=postgresql://user:password@localhost:5432/aidreambees
REDIS_URL=redis://localhost:6379
COORDINATOR_URL=https://coordinator.gpucluster.io
EOF
    echo "⚠️  Please update .env.cloudrun with your actual values"
fi

# Build and deploy
echo "🏗️  Building and deploying to Cloud Run..."
gcloud run deploy "$SERVICE_NAME" \
    --source . \
    --dockerfile Dockerfile.cloudrun \
    --region "$REGION" \
    --platform managed \
    --allow-unauthenticated \
    --memory 2Gi \
    --cpu 2 \
    --timeout 300 \
    --max-instances 10 \
    --min-instances 0 \
    --env-vars-file .env.cloudrun

# Get service URL
SERVICE_URL=$(gcloud run services describe "$SERVICE_NAME" --region "$REGION" --format 'value(status.url)')

echo ""
echo "✅ Deployment complete!"
echo "🌐 Service URL: $SERVICE_URL"
echo ""
echo "Test it:"
echo "  curl $SERVICE_URL/api/health/"
echo ""
echo "View logs:"
echo "  gcloud run services logs read $SERVICE_NAME --region $REGION"
echo ""
echo "Monitor:"
echo "  https://console.cloud.google.com/run/detail/$REGION/$SERVICE_NAME"
echo ""
echo "⚠️  Next steps:"
echo "  1. Set up Cloud SQL for PostgreSQL"
echo "  2. Set up Redis (Memorystore)"
echo "  3. Configure environment variables in Cloud Run"
echo "  4. Run database migrations"

