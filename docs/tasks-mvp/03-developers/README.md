# Developers Path - Deploy Services

**Goal**: Deploy one service to Google Cloud Run in 15 minutes.

**Time**: 15-30 minutes  
**Prerequisites**: GCP account, gcloud CLI installed

---

## Quick Start

```bash
# 1. Login and set project
gcloud auth login
gcloud config set project YOUR_PROJECT_ID

# 2. Deploy (pick ONE service: ComfyUI OR AIDreamBees)
cd /path/to/service
gcloud run deploy my-service \
  --source . \
  --region us-central1 \
  --allow-unauthenticated

# 3. Get URL and test
URL=$(gcloud run services describe my-service --format 'value(status.url)')
curl $URL/health
```

**If that worked, you're done!** Test the URL in your browser.

---

## Core Steps (If Quick Start Didn't Work)

### Step 1: Setup GCP

```bash
# Install gcloud (if needed)
# macOS: brew install google-cloud-sdk
# Linux: curl https://sdk.cloud.google.com | bash

# Login
gcloud auth login

# Set project
gcloud config set project YOUR_PROJECT_ID

# Enable Cloud Run
gcloud services enable run.googleapis.com
```

**Verify**: `gcloud config get-value project` shows your project

---

### Step 2: Choose and Deploy ONE Service

**Pick ONE service first** (not both initially):

**Option A: ComfyUI**
```bash
cd /path/to/ComfyUI
gcloud run deploy comfyui \
  --source . \
  --region us-central1 \
  --allow-unauthenticated \
  --memory 8Gi \
  --timeout 3600
```

**Option B: AIDreamBees**
```bash
cd /path/to/AIDreamBees/backend
gcloud run deploy aidreambees \
  --source . \
  --region us-central1 \
  --allow-unauthenticated \
  --memory 2Gi
```

**Verify**: Deployment completes without errors

---

### Step 3: Test Service

```bash
# Get service URL
SERVICE_NAME="comfyui"  # or "aidreambees"
URL=$(gcloud run services describe $SERVICE_NAME --format 'value(status.url)')

# Test it
curl $URL/health
# OR for AIDreamBees
curl $URL/api/health/
```

**Verify**: You get a response (200 OK or similar)

---

## ✅ Success Checklist

- [ ] gcloud CLI installed and logged in
- [ ] Project set correctly
- [ ] Cloud Run API enabled
- [ ] One service deployed successfully
- [ ] Service URL works when tested

**If all checked, you're done!** Everything else is optional.

---

## 🚨 If Something Fails

### "gcloud: command not found"
- Install: `brew install google-cloud-sdk` (macOS)
- Or: `curl https://sdk.cloud.google.com | bash` (Linux)
- Restart terminal

### "Permission denied" or "Not authenticated"
- Run: `gcloud auth login`
- Follow the browser prompt
- Run: `gcloud auth application-default login`

### "Project not found"
- Check project ID: `gcloud projects list`
- Set it: `gcloud config set project YOUR_PROJECT_ID`
- Make sure you have access to the project

### "API not enabled"
- Enable Cloud Run: `gcloud services enable run.googleapis.com`
- Wait a few minutes and try again

### "Deployment failed"
- Check logs: `gcloud run services logs read SERVICE_NAME`
- Make sure you're in the right directory (where your code is)
- Check for errors in build logs
- Try with `--source .` (Cloud Run will build for you)

### "Service not responding"
- Wait 1-2 minutes after deployment (cold start)
- Check URL is correct
- Check service is running: `gcloud run services list`
- Check logs: `gcloud run services logs read SERVICE_NAME --follow`

### "Build failed"
- Make sure Dockerfile exists (if using custom build)
- Check requirements.txt or package.json exists
- Try simpler Dockerfile first (just a "Hello World" service)

---

## 🎓 Advanced (Optional - Only If You Need It)

Everything below is optional. Only do this if you need it.

### Deploy Multiple Services
After one service works, deploy the second one the same way.

### Custom Dockerfile
If `--source .` doesn't work, create a Dockerfile and use:
```bash
docker build -t gcr.io/YOUR_PROJECT_ID/service:latest .
docker push gcr.io/YOUR_PROJECT_ID/service:latest
gcloud run deploy service --image gcr.io/YOUR_PROJECT_ID/service:latest
```

### Environment Variables
```bash
gcloud run services update SERVICE_NAME \
  --set-env-vars KEY1=value1,KEY2=value2
```

### Custom Domain
- See full guide: [DEPLOY_TO_CLOUDRUN.md](../../tasks/03-deploy/DEPLOY_TO_CLOUDRUN.md)

### Monitoring and Logging
```bash
# View logs
gcloud run services logs read SERVICE_NAME --follow

# View in console
# https://console.cloud.google.com/run
```

---

## Next Steps

After one service works:
1. Deploy the second service (if needed)
2. **[Setup Solana Integration](../../tasks/04-integrate/SETUP_SOLANA_CLOUDRUN.md)** (if needed)
3. **[Monitor Services](../../tasks/05-manage/MONITOR_SERVICES.md)** (if in production)

---

## Related Documentation

- **[Full Cloud Run Guide](../../tasks/03-deploy/DEPLOY_TO_CLOUDRUN.md)** - Comprehensive guide with all options
- **[Deploy Containerized Services](../../tasks/03-deploy/DEPLOY_CONTAINERIZED_SERVICES.md)** - Alternative deployment method
- **[Solana-Cloud Run Integration](../../integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - Integration details

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Minimal path for developers

