# Maintain Services

**Goal**: Update, scale, and maintain deployed services.

**Time**: 15-30 minutes  
**Prerequisites**: Services deployed

---

## Maintenance Tasks

### Update Service

```python
from inference_api.services import update_service

update_service(
    name="comfyui",
    image="comfyui:v2.0",
    restart=True
)
```

**Status**: [ ] Service updated

---

### Scale Service

```python
scale_service(
    name="comfyui",
    replicas=3
)
```

**Status**: [ ] Service scaled

---

## Checklist

- [ ] Update process tested
- [ ] Scaling configured
- [ ] Health checks verified

---

## Related Documentation

- **[Monitor Services](./MONITOR_SERVICES.md)** - Monitoring guide

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

