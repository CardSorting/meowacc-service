# Monitor Services

**Goal**: Monitor service health, performance, and logs.

**Time**: 10 minutes  
**Prerequisites**: Services deployed

---

## Monitoring

### View Service Status

```python
from inference_api.monitoring import get_service_status

status = get_service_status("comfyui")
print(f"Status: {status.health}")
print(f"Uptime: {status.uptime}")
```

**Status**: [ ] Service status checked

---

### View Logs

```python
logs = get_service_logs("comfyui", limit=100)
for log in logs:
    print(f"{log.timestamp}: {log.message}")
```

**Status**: [ ] Logs viewed

---

## Checklist

- [ ] Service status monitoring enabled
- [ ] Logs accessible
- [ ] Alerts configured

---

## Related Documentation

- **[Maintain Services](./MAINTAIN_SERVICES.md)** - Maintenance guide

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

