# Dynamic CORS Handling for On-Demand Deployments

**Goal**: Handle CORS (Cross-Origin Resource Sharing) for dynamically deployed Cloud Run services with changing URLs.

**Problem**: When services are deployed on-demand to Cloud Run, they receive dynamic URLs (e.g., `https://workflow-editor-XXXXX.run.app`). Static CORS configuration cannot accommodate these dynamic origins.

---

## Recommended Approach: Pattern-Based CORS

For on-demand Cloud Run deployments, use **pattern-based CORS** with regex matching. This approach:
- ✅ Works immediately for all Cloud Run URLs
- ✅ No database queries or external services needed
- ✅ Fast and performant
- ✅ Simple to configure and maintain
- ✅ Secure (only allows Cloud Run domains)

---

## Quick Setup

### Step 1: Configure Django Settings

```python
# backend/config/settings/production.py
from corsheaders.defaults import default_headers

# Pattern-based CORS for Cloud Run
CORS_ALLOWED_ORIGIN_REGEXES = [
    # Allow all Cloud Run services (recommended for on-demand deployments)
    r"^https://.*\.run\.app$",
    
    # Allow custom domains mapped to Cloud Run
    r"^https://.*\.yourdomain\.com$",
    
    # Allow localhost for development
    r"^http://localhost:\d+$",
    r"^http://127\.0\.0\.1:\d+$",
]

# Additional CORS settings
CORS_ALLOW_CREDENTIALS = True
CORS_ALLOW_HEADERS = list(default_headers) + [
    'authorization',
    'content-type',
    'x-csrftoken',
]

CORS_ALLOW_METHODS = [
    'DELETE',
    'GET',
    'OPTIONS',
    'PATCH',
    'POST',
    'PUT',
]

# Preflight cache duration (24 hours)
CORS_PREFLIGHT_MAX_AGE = 86400

# CSRF trusted origins (same patterns)
CSRF_TRUSTED_ORIGINS = [
    r"^https://.*\.run\.app$",
    r"^https://.*\.yourdomain\.com$",
]
```

**Status**: [ ] Pattern-based CORS configured

---

### Step 2: Verify Configuration

Test CORS from a Cloud Run service:

```bash
# Test preflight request
curl -v \
  -H "Origin: https://workflow-editor-XXXXX.run.app" \
  -H "Access-Control-Request-Method: POST" \
  -H "Access-Control-Request-Headers: Content-Type, Authorization" \
  -X OPTIONS \
  https://aidreambees-XXXXX.run.app/api/workflows/

# Should return:
# Access-Control-Allow-Origin: https://workflow-editor-XXXXX.run.app
# Access-Control-Allow-Methods: DELETE, GET, OPTIONS, PATCH, POST, PUT
# Access-Control-Allow-Headers: Content-Type, Authorization
```

**Status**: [ ] CORS verified

---

## How It Works

### Pattern Matching

The `CORS_ALLOWED_ORIGIN_REGEXES` setting uses regex patterns to match origins:

- `r"^https://.*\.run\.app$"` matches any Cloud Run URL:
  - ✅ `https://workflow-editor-abc123.run.app`
  - ✅ `https://aidreambees-xyz789.run.app`
  - ✅ `https://comfyui-def456.run.app`
  - ❌ `https://evil.com` (doesn't match pattern)

### Security

This approach is secure because:
1. **Only Cloud Run domains**: Pattern restricts to `*.run.app` domains
2. **HTTPS only**: Pattern requires `https://` protocol
3. **No wildcard abuse**: Regex is anchored (`^` and `$`)

---

## Advanced: Custom Domain Support

If you map custom domains to Cloud Run services:

```python
# Allow specific custom domains
CORS_ALLOWED_ORIGIN_REGEXES = [
    r"^https://.*\.run\.app$",
    r"^https://editor\.yourdomain\.com$",  # Specific subdomain
    r"^https://.*\.yourdomain\.com$",      # All subdomains
]
```

---

## Troubleshooting

### CORS Errors in Browser

**Problem**: `Access to fetch at '...' from origin '...' has been blocked by CORS policy`

**Solutions**:

1. **Verify pattern matches origin**:
   ```python
   import re
   pattern = r"^https://.*\.run\.app$"
   origin = "https://workflow-editor-XXXXX.run.app"
   print(re.match(pattern, origin))  # Should match
   ```

2. **Check middleware order**:
   ```python
   # backend/config/settings/base.py
   MIDDLEWARE = [
       # ... other middleware ...
       'corsheaders.middleware.CorsMiddleware',  # Must be before CommonMiddleware
       'django.middleware.common.CommonMiddleware',
       # ... rest of middleware ...
   ]
   ```

3. **Enable CORS logging**:
   ```python
   # backend/config/settings/production.py
   LOGGING = {
       'loggers': {
           'corsheaders': {
               'level': 'DEBUG',
           },
       },
   }
   ```

4. **Clear cache** (if using caching):
   ```bash
   python manage.py clear_cache
   ```

### Common Issues

**Issue**: Pattern not matching
- **Solution**: Test regex pattern separately, ensure anchors (`^` and `$`) are present

**Issue**: Preflight requests failing
- **Solution**: Verify `CORS_ALLOW_METHODS` and `CORS_ALLOW_HEADERS` include required values

**Issue**: Credentials not working
- **Solution**: Ensure `CORS_ALLOW_CREDENTIALS = True` and origin is not `*`

---

## Testing

### Unit Test

```python
# backend/tests/test_cors.py
from django.test import TestCase, Client
from django.conf import settings

class CorsTestCase(TestCase):
    def test_cloud_run_origin_allowed(self):
        """Test that Cloud Run origins are allowed"""
        client = Client()
        
        response = client.options(
            '/api/workflows/',
            HTTP_ORIGIN='https://workflow-editor-abc123.run.app',
            HTTP_ACCESS_CONTROL_REQUEST_METHOD='POST',
        )
        
        self.assertEqual(response.status_code, 200)
        self.assertEqual(
            response['Access-Control-Allow-Origin'],
            'https://workflow-editor-abc123.run.app'
        )
    
    def test_invalid_origin_rejected(self):
        """Test that invalid origins are rejected"""
        client = Client()
        
        response = client.options(
            '/api/workflows/',
            HTTP_ORIGIN='https://evil.com',
        )
        
        # Should not include CORS headers for invalid origin
        self.assertNotIn('Access-Control-Allow-Origin', response)
```

### Integration Test

```bash
# Test from actual Cloud Run service
curl -v \
  -H "Origin: https://workflow-editor-XXXXX.run.app" \
  -H "Authorization: Bearer YOUR_TOKEN" \
  -H "Content-Type: application/json" \
  -X POST \
  -d '{"test": "data"}' \
  https://aidreambees-XXXXX.run.app/api/workflows/
```

---

## Deployment Checklist

- [ ] Pattern-based CORS configured in `production.py`
- [ ] `CORS_ALLOWED_ORIGIN_REGEXES` includes Cloud Run pattern
- [ ] `CSRF_TRUSTED_ORIGINS` includes same patterns
- [ ] CORS middleware registered in `MIDDLEWARE`
- [ ] CORS headers configured (`CORS_ALLOW_HEADERS`, `CORS_ALLOW_METHODS`)
- [ ] Preflight requests tested
- [ ] Actual API requests tested from frontend
- [ ] Custom domains configured (if applicable)

---

## Optional: Service Registry Validation

For additional security, you can validate origins against the Solana service registry. This is **optional** and only recommended if you need strict service ownership validation.

### Implementation

```python
# backend/config/middleware/dynamic_cors.py
from django.utils.cache import cache
from django.http import JsonResponse
import re

class DynamicCorsMiddleware:
    """
    Optional: Validate origins against Solana service registry
    Use only if you need strict service ownership validation
    """
    
    def __init__(self, get_response):
        self.get_response = get_response
        self.use_registry = False  # Set to True to enable
    
    def __call__(self, request):
        origin = request.headers.get('Origin')
        
        if origin and self.is_allowed_origin(origin):
            response = self.get_response(request)
            response['Access-Control-Allow-Origin'] = origin
            return response
        
        return self.get_response(request)
    
    def is_allowed_origin(self, origin: str) -> bool:
        # Fast path: Pattern matching (always check first)
        if not re.match(r"^https://.*\.run\.app$", origin):
            return False
        
        # Slow path: Registry validation (optional)
        if self.use_registry:
            return self._check_registry(origin)
        
        return True
    
    def _check_registry(self, origin: str) -> bool:
        """Check if origin is registered in Solana service registry"""
        # TODO: Implement Solana registry check
        # This requires Solana RPC integration
        return True
```

**Note**: Registry validation adds latency and complexity. Pattern-based CORS is sufficient for most use cases.

---

## Best Practices

1. **Use Pattern-Based CORS**: Simple, fast, and secure for Cloud Run deployments
2. **Test Regularly**: Verify CORS after each deployment
3. **Monitor CORS Failures**: Track rejected origins in logs
4. **Document Patterns**: Keep team informed of allowed patterns
5. **Keep It Simple**: Only add registry validation if security requirements demand it

---

## Related Documentation

- **[Deploy to Cloud Run](../tasks/03-deploy/DEPLOY_TO_CLOUDRUN.md)** - Cloud Run deployment guide
- **[Integrate Workflow Editor](../tasks/04-integrate/INTEGRATE_WORKFLOW_EDITOR.md)** - Frontend integration
- **[Solana-Cloud Run Integration](./SOLANA_CLOUDRUN_INTEGRATION.md)** - Service registry architecture

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Recommended Approach - Pattern-Based CORS
