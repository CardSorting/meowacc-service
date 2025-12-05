# Deployment Guide

This directory contains scripts and guides for deploying the GPU Cluster components to Google Cloud Run.

## Prerequisites

### 1. Install gcloud CLI

**macOS:**
```bash
brew install google-cloud-sdk
```

**Linux:**
```bash
curl https://sdk.cloud.google.com | bash
exec -l $SHELL
```

**Windows:**
Download from: https://cloud.google.com/sdk/docs/install

### 2. Authenticate

```bash
gcloud auth login
gcloud auth application-default login
```

### 3. Create or Select Project

```bash
# Create new project
gcloud projects create YOUR_PROJECT_ID --name="GPU Cluster"

# Or list existing projects
gcloud projects list

# Set active project
gcloud config set project YOUR_PROJECT_ID
```

### 4. Enable Billing

Visit: https://console.cloud.google.com/billing

Link your project to a billing account.

## Quick Deployment

### 1. Deploy Coordinator Service

```bash
cd /Users/bozoegg/Desktop/decentralized_compute_cluster/coordinator

# Deploy to Cloud Run
gcloud run deploy coordinator \
  --source . \
  --region us-central1 \
  --allow-unauthenticated \
  --memory 1Gi \
  --set-env-vars="DATABASE_URL=postgres://...,REDIS_URL=redis://..."
```

### 2. Deploy ComfyUI

```bash
chmod +x deploy/deploy-comfyui.sh
./deploy/deploy-comfyui.sh YOUR_PROJECT_ID us-central1
```

### 3. Deploy AIDreamBees

```bash
chmod +x deploy/deploy-aidreambees.sh
./deploy/deploy-aidreambees.sh YOUR_PROJECT_ID us-central1
```

## Detailed Setup

### Cloud SQL (PostgreSQL)

```bash
# Create instance
gcloud sql instances create gpu-cluster-db \
  --database-version=POSTGRES_15 \
  --tier=db-f1-micro \
  --region=us-central1

# Create database
gcloud sql databases create coordinator --instance=gpu-cluster-db

# Create user
gcloud sql users create coordinator \
  --instance=gpu-cluster-db \
  --password=YOUR_PASSWORD

# Get connection name
gcloud sql instances describe gpu-cluster-db --format='value(connectionName)'
```

### Cloud Memorystore (Redis)

```bash
# Create Redis instance
gcloud redis instances create gpu-cluster-redis \
  --size=1 \
  --region=us-central1 \
  --redis-version=redis_7_0

# Get Redis host
gcloud redis instances describe gpu-cluster-redis \
  --region=us-central1 \
  --format='value(host)'
```

### Secret Manager

```bash
# Enable API
gcloud services enable secretmanager.googleapis.com

# Create secrets
echo -n "your-secret-key" | gcloud secrets create django-secret-key --data-file=-
echo -n "your-postgres-password" | gcloud secrets create db-password --data-file=-

# Grant access to Cloud Run
gcloud secrets add-iam-policy-binding django-secret-key \
  --member="serviceAccount:YOUR_SERVICE_ACCOUNT@YOUR_PROJECT.iam.gserviceaccount.com" \
  --role="roles/secretmanager.secretAccessor"
```

## Environment Variables

### Coordinator Service

```bash
# Required
DATABASE_URL=postgresql://user:pass@/coordinator?host=/cloudsql/PROJECT:REGION:INSTANCE
REDIS_URL=redis://REDIS_HOST:6379
SOLANA_RPC_URL=https://api.devnet.solana.com

# Optional
PORT=8080
RUST_LOG=info
```

### ComfyUI

```bash
PORT=8080
COMFYUI_VERSION=latest
```

### AIDreamBees

```bash
DEBUG=False
DJANGO_SECRET_KEY=your-secret-key
ALLOWED_HOSTS=*
DATABASE_URL=postgresql://user:pass@/aidreambees?host=/cloudsql/PROJECT:REGION:INSTANCE
REDIS_URL=redis://REDIS_HOST:6379
COORDINATOR_URL=https://coordinator-xyz.run.app
```

## Updating Services

```bash
# Redeploy coordinator
cd coordinator
gcloud run deploy coordinator --source .

# Redeploy ComfyUI
./deploy/deploy-comfyui.sh YOUR_PROJECT_ID

# Redeploy AIDreamBees
./deploy/deploy-aidreambees.sh YOUR_PROJECT_ID
```

## Monitoring

### View Logs

```bash
# Coordinator logs
gcloud run services logs read coordinator --region us-central1 --follow

# ComfyUI logs
gcloud run services logs read comfyui --region us-central1 --follow

# AIDreamBees logs
gcloud run services logs read aidreambees --region us-central1 --follow
```

### View Metrics

Visit: https://console.cloud.google.com/run

Or use CLI:
```bash
gcloud run services describe coordinator --region us-central1
```

## Cost Optimization

### 1. Set Min Instances to 0

```bash
gcloud run services update SERVICE_NAME --min-instances=0
```

### 2. Set Max Instances

```bash
gcloud run services update SERVICE_NAME --max-instances=10
```

### 3. Adjust Resources

```bash
# Reduce memory/CPU for lower-traffic services
gcloud run services update SERVICE_NAME \
  --memory=512Mi \
  --cpu=1
```

### 4. Use Shared VPC

Connect services via VPC to avoid egress charges.

## Troubleshooting

### Service Won't Deploy

```bash
# Check build logs
gcloud builds log --region=us-central1

# Check service status
gcloud run services describe SERVICE_NAME --region us-central1
```

### Database Connection Issues

```bash
# Test Cloud SQL connection
gcloud sql connect INSTANCE_NAME --user=USER

# Check Cloud Run service account permissions
gcloud projects get-iam-policy YOUR_PROJECT_ID
```

### Out of Memory

```bash
# Increase memory
gcloud run services update SERVICE_NAME --memory=2Gi
```

### Cold Start Issues

```bash
# Set min instances to keep 1 warm
gcloud run services update SERVICE_NAME --min-instances=1
```

## Production Checklist

- [ ] Enable HTTPS (automatic on Cloud Run)
- [ ] Set up custom domain
- [ ] Configure Cloud SQL backups
- [ ] Set up monitoring and alerting
- [ ] Configure IAM roles properly
- [ ] Enable Cloud Armor (WAF)
- [ ] Set up CI/CD pipeline
- [ ] Configure secrets in Secret Manager
- [ ] Set up VPC connector for private services
- [ ] Enable Cloud Logging and Error Reporting
- [ ] Configure load balancing if needed
- [ ] Set up budget alerts

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Users & Providers                         │
│                                                              │
│  Users (Python SDK) ←→ Coordinator ←→ Providers (Docker)   │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────┐
│                  Google Cloud Platform                       │
│                                                              │
│  ┌──────────────────┐  ┌──────────────────┐                │
│  │  Coordinator     │  │  ComfyUI         │                │
│  │  (Cloud Run)     │  │  (Cloud Run)     │                │
│  └────────┬─────────┘  └──────────────────┘                │
│           │                                                  │
│  ┌────────┴─────────┐  ┌──────────────────┐                │
│  │  Cloud SQL       │  │  Memorystore     │                │
│  │  (PostgreSQL)    │  │  (Redis)         │                │
│  └──────────────────┘  └──────────────────┘                │
└─────────────────────────────────────────────────────────────┘
```

## Support

- Documentation: https://docs.gpucluster.io
- Issues: https://github.com/gpucluster/cluster/issues
- Discord: https://discord.gg/gpucluster

## License

MIT License

