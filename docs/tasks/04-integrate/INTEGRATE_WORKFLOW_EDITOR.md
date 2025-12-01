# Integrate Workflow Editor (Optional)

**Goal**: Deploy the Workflow Editor to Google Cloud Run as an optional whitelabel frontend for visual workflow building.

**Time**: 30-45 minutes  
**Prerequisites**: AIDreamBees backend deployed (preferably on Cloud Run), GCP account, gcloud CLI installed

---

## Overview

The Workflow Editor is an **optional** modern React-based frontend that provides a visual node-based interface for building and editing ComfyUI workflows. This guide focuses on deploying it to **Google Cloud Run** for serverless hosting with automatic scaling.

**Why Optional?**
- Can use AIDreamBees built-in UI instead
- Only needed if you want visual workflow editing
- Can be deployed later if needed

**Why Cloud Run?**
- ✅ Automatic scaling (scale to zero when idle)
- ✅ Pay only for traffic
- ✅ Built-in SSL and CDN
- ✅ Easy integration with other Cloud Run services
- ✅ High availability and reliability

---

## Prerequisites

### Step 1: Verify GCP Setup

```bash
# Verify gcloud is installed
gcloud --version

# Set your project
gcloud config set project YOUR_PROJECT_ID

# Verify you're authenticated
gcloud auth list
```

**Status**: [ ] GCP configured

---

### Step 2: Get AIDreamBees Backend URL

If AIDreamBees is already deployed to Cloud Run:

```bash
# Get AIDreamBees service URL
AIDREAMBEES_URL=$(gcloud run services describe aidreambees \
  --region us-central1 \
  --format 'value(status.url)')

echo "AIDreamBees URL: $AIDREAMBEES_URL"
```

**Status**: [ ] AIDreamBees URL obtained

---

## Step-by-Step Cloud Run Deployment

### Step 1: Build Static Assets

```bash
cd /path/to/workflow-editor

# Set API base URL (use your AIDreamBees Cloud Run URL)
export VITE_API_BASE_URL=https://aidreambees-XXXXX.run.app

# Install dependencies (if not already done)
npm install

# Build the application
npm run build
```

**Status**: [ ] Static assets built

---

### Step 2: Create Cloud Run Dockerfile

Create `Dockerfile.cloudrun` in the workflow-editor directory:

```dockerfile
# Multi-stage build for production
FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package.json package-lock.json ./

# Install dependencies
RUN npm ci

# Copy source files
COPY . .

# Build argument for API URL
ARG VITE_API_BASE_URL
ENV VITE_API_BASE_URL=${VITE_API_BASE_URL}

# Build the application
RUN npm run build

# Stage 2: Production with Nginx
FROM nginx:alpine

# Copy built assets from builder
COPY --from=builder /app/dist /usr/share/nginx/html

# Create nginx config for Cloud Run (uses PORT env var)
RUN echo 'server { \
    listen ${PORT}; \
    server_name _; \
    root /usr/share/nginx/html; \
    index index.html; \
    \
    # SPA routing - all routes to index.html \
    location / { \
        try_files $uri $uri/ /index.html; \
    } \
    \
    # Cache static assets \
    location ~* \.(js|css|png|jpg|jpeg|gif|ico|svg|woff|woff2)$ { \
        expires 1y; \
        add_header Cache-Control "public, immutable"; \
    } \
    \
    # Health check endpoint \
    location /health { \
        access_log off; \
        return 200 "healthy\n"; \
        add_header Content-Type text/plain; \
    } \
}' > /etc/nginx/conf.d/default.conf

# Cloud Run uses PORT environment variable
ENV PORT=8080
EXPOSE 8080

# Start nginx with PORT from environment
CMD sh -c "sed -i 's/listen \${PORT}/listen '"'"'$PORT'"'"'/g' /etc/nginx/conf.d/default.conf && nginx -g 'daemon off;'"
```

**Status**: [ ] Dockerfile created

---

### Step 3: Build and Push Docker Image

```bash
cd /path/to/workflow-editor

# Build Docker image with build argument
docker build \
  --build-arg VITE_API_BASE_URL=https://aidreambees-XXXXX.run.app \
  -f Dockerfile.cloudrun \
  -t gcr.io/YOUR_PROJECT_ID/workflow-editor:latest \
  .

# Push to Google Container Registry
docker push gcr.io/YOUR_PROJECT_ID/workflow-editor:latest
```

**Status**: [ ] Image built and pushed

---

### Step 4: Deploy to Cloud Run

```bash
gcloud run deploy workflow-editor \
  --image gcr.io/YOUR_PROJECT_ID/workflow-editor:latest \
  --platform managed \
  --region us-central1 \
  --allow-unauthenticated \
  --memory 512Mi \
  --cpu 1 \
  --timeout 300 \
  --max-instances 10 \
  --min-instances 0 \
  --port 8080
```

**Status**: [ ] Workflow Editor deployed to Cloud Run

---

### Step 5: Get Service URL

```bash
# Get the deployed service URL
WORKFLOW_EDITOR_URL=$(gcloud run services describe workflow-editor \
  --region us-central1 \
  --format 'value(status.url)')

echo "Workflow Editor URL: $WORKFLOW_EDITOR_URL"
```

**Status**: [ ] Service URL obtained

---

### Step 6: Configure Backend CORS

For on-demand Cloud Run deployments, use **dynamic CORS handling** instead of static configuration.

**Quick Setup (Pattern-Based)**:

```python
# backend/config/settings/production.py
# Allow all Cloud Run URLs matching pattern
CORS_ALLOWED_ORIGIN_REGEXES = [
    r"^https://.*\.run\.app$",  # All Cloud Run services
    r"^https://.*\.yourdomain\.com$",  # Custom domains
]

CSRF_TRUSTED_ORIGINS = [
    r"^https://.*\.run\.app$",
    r"^https://.*\.yourdomain\.com$",
]
```

**For Production (Recommended)**: See **[Dynamic CORS Handling](../../integration/DYNAMIC_CORS_HANDLING.md)** for:
- Pattern-based CORS (fast, simple)
- Service registry integration (most secure)
- Dynamic CORS middleware
- Security best practices

**Status**: [ ] CORS configured

---

### Step 7: Verify Deployment

#### Test Health Endpoint

```bash
# Test health check
curl https://workflow-editor-XXXXX.run.app/health
# Should return: healthy
```

**Status**: [ ] Health check verified

#### Test Frontend Access

```bash
# Open in browser
open https://workflow-editor-XXXXX.run.app
```

**Status**: [ ] Frontend accessible

#### Test API Connectivity

```bash
# Test API call from frontend domain
curl -H "Origin: https://workflow-editor-XXXXX.run.app" \
     https://aidreambees-XXXXX.run.app/api/workflows/node-types/
```

**Status**: [ ] API connectivity verified

#### Test Authentication

1. Open the Workflow Editor URL in browser
2. Try logging in
3. Verify JWT tokens work

**Status**: [ ] Authentication verified

#### Test Workflow Execution

1. Create a simple workflow in the editor
2. Execute it
3. Verify results appear

**Status**: [ ] Workflow execution verified

---

## Using Cloud Build (Automated Deployment)

### Create cloudbuild.yaml

Create `cloudbuild.yaml` in workflow-editor directory:

```yaml
steps:
  # Build Docker image
  - name: 'gcr.io/cloud-builders/docker'
    args:
      - 'build'
      - '--build-arg'
      - 'VITE_API_BASE_URL=${_AIDREAMBEES_URL}'
      - '-f'
      - 'Dockerfile.cloudrun'
      - '-t'
      - 'gcr.io/$PROJECT_ID/workflow-editor:$SHORT_SHA'
      - '.'
  
  # Push to Container Registry
  - name: 'gcr.io/cloud-builders/docker'
    args: ['push', 'gcr.io/$PROJECT_ID/workflow-editor:$SHORT_SHA']
  
  # Deploy to Cloud Run
  - name: 'gcr.io/google.com/cloudsdktool/cloud-sdk'
    entrypoint: gcloud
    args:
      - 'run'
      - 'deploy'
      - 'workflow-editor'
      - '--image=gcr.io/$PROJECT_ID/workflow-editor:$SHORT_SHA'
      - '--region=us-central1'
      - '--platform=managed'
      - '--allow-unauthenticated'
      - '--memory=512Mi'
      - '--cpu=1'
      - '--max-instances=10'
      - '--min-instances=0'

images:
  - 'gcr.io/$PROJECT_ID/workflow-editor:$SHORT_SHA'

substitutions:
  _AIDREAMBEES_URL: 'https://aidreambees-XXXXX.run.app'
```

**Status**: [ ] Cloud Build configuration created

---

### Trigger Cloud Build

```bash
# Submit build with substitution
gcloud builds submit \
  --config cloudbuild.yaml \
  --substitutions=_AIDREAMBEES_URL=https://aidreambees-XXXXX.run.app

# Or set up automatic builds on Git push
gcloud builds triggers create github \
  --repo-name=YOUR_REPO \
  --branch-pattern="^main$" \
  --build-config=cloudbuild.yaml \
  --substitutions=_AIDREAMBEES_URL=https://aidreambees-XXXXX.run.app
```

**Status**: [ ] Cloud Build configured

---

## Custom Domain (Optional)

### Map Custom Domain to Cloud Run

```bash
# Map custom domain
gcloud run domain-mappings create \
  --service workflow-editor \
  --domain editor.yourdomain.com \
  --region us-central1

# Follow DNS configuration instructions
# Add CNAME record: editor -> ghs.googlehosted.com
```

**Status**: [ ] Custom domain configured

---

## Cost Optimization

### Configure Auto-Scaling

```bash
# Scale to zero when idle (saves costs)
gcloud run services update workflow-editor \
  --region us-central1 \
  --min-instances 0 \
  --max-instances 10

# Adjust based on traffic
gcloud run services update workflow-editor \
  --region us-central1 \
  --max-instances 5  # Lower if low traffic
```

**Status**: [ ] Auto-scaling configured

---

### Monitor Costs

```bash
# View service metrics
gcloud run services describe workflow-editor \
  --region us-central1 \
  --format yaml

# Check costs in Cloud Console
# https://console.cloud.google.com/billing
```

**Status**: [ ] Cost monitoring set up

---

## Integration Checklist

- [ ] GCP project configured
- [ ] AIDreamBees backend URL obtained
- [ ] Static assets built with correct API URL
- [ ] Dockerfile created for Cloud Run
- [ ] Docker image built and pushed
- [ ] Service deployed to Cloud Run
- [ ] Service URL obtained
- [ ] Backend CORS configured
- [ ] Health check verified
- [ ] Frontend accessible
- [ ] API connectivity verified
- [ ] Authentication tested
- [ ] Workflow execution tested
- [ ] Cloud Build configured (optional)
- [ ] Custom domain configured (optional)
- [ ] Auto-scaling configured

---

## Troubleshooting

### Build Failures
**Problem**: Docker build fails  
**Solution**: 
- Check `VITE_API_BASE_URL` is set correctly
- Verify all dependencies in `package.json`
- Check build logs: `gcloud builds log BUILD_ID`

### Deployment Failures
**Problem**: Service deployment fails  
**Solution**:
- Check service logs: `gcloud run services logs read workflow-editor --region us-central1`
- Verify image exists: `gcloud container images list`
- Check resource limits (memory/CPU)

### CORS Errors
**Problem**: Browser blocks API requests  
**Solution**: 
- Use pattern-based CORS for dynamic Cloud Run URLs (see [Dynamic CORS Handling](../../integration/DYNAMIC_CORS_HANDLING.md))
- Verify `CORS_ALLOWED_ORIGIN_REGEXES` includes Cloud Run pattern
- Check `CSRF_TRUSTED_ORIGINS` includes Cloud Run pattern
- Verify AIDreamBees backend is accessible
- Review CORS middleware logs for validation failures

### Authentication Not Working
**Problem**: Login fails or tokens not working  
**Solution**:
- Verify `VITE_API_BASE_URL` matches AIDreamBees URL
- Check backend authentication endpoints are accessible
- Verify JWT token handling in frontend

### Workflow Execution Fails
**Problem**: Workflows don't execute  
**Solution**:
- Check backend API endpoints are accessible
- Verify ComfyUI is running and accessible
- Check workflow format is valid
- Review Cloud Run logs for errors

### High Costs
**Problem**: Cloud Run costs are high  
**Solution**:
- Set `--min-instances 0` to scale to zero
- Reduce `--max-instances` if not needed
- Monitor traffic patterns
- Use Cloud Run pricing calculator

---

## Monitoring and Logging

### View Logs

```bash
# View recent logs
gcloud run services logs read workflow-editor --region us-central1

# Follow logs in real-time
gcloud run services logs tail workflow-editor --region us-central1

# Filter logs
gcloud run services logs read workflow-editor \
  --region us-central1 \
  --filter "severity>=ERROR"
```

**Status**: [ ] Logs accessible

---

### View Metrics

```bash
# View service metrics
gcloud run services describe workflow-editor \
  --region us-central1 \
  --format yaml

# View in Cloud Console
# https://console.cloud.google.com/run
```

**Status**: [ ] Metrics accessible

---

## When to Skip This Integration

You can skip the Workflow Editor if:
- ✅ You only need programmatic API access
- ✅ Users will use ComfyUI directly
- ✅ You prefer AIDreamBees built-in UI
- ✅ You want minimal deployment footprint

The platform works perfectly without the Workflow Editor - it's purely optional for enhanced UX.

---

## Next Steps

After integration:
1. **[Deploy to Cloud Run](../03-deploy/DEPLOY_TO_CLOUDRUN.md)** - Deploy all services to Cloud Run
2. **[Setup Solana-Cloud Run Integration](./SETUP_SOLANA_CLOUDRUN.md)** - Configure Solana integration
3. **[Monitor Services](../05-manage/MONITOR_SERVICES.md)** - Monitor frontend health
4. **[Manage Costs](../05-manage/MANAGE_COSTS.md)** - Track Cloud Run costs

---

## Related Documentation

- **[Deploy to Cloud Run](../03-deploy/DEPLOY_TO_CLOUDRUN.md)** - Complete Cloud Run deployment guide
- **[Dynamic CORS Handling](../../integration/DYNAMIC_CORS_HANDLING.md)** - Handle CORS for on-demand deployments
- **[Containerized Services Integration](../../integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Detailed integration guide
- **[Solana-Cloud Run Integration](../../integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - Cloud Run integration architecture
- **[Workflow Editor README](/Users/bozoegg/Desktop/workflow-editor/README.md)** - Frontend documentation

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2 (Optional - Cloud Run Deployment)
