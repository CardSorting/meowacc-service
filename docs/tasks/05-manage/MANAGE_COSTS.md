# Manage Costs

**Goal**: Track, monitor, and manage costs for inference jobs and services.

**Time**: 15 minutes  
**Prerequisites**: Payment system setup

---

## Cost Tracking

### View Job Costs

```python
from inference_api.payments import get_job_cost

cost = get_job_cost(job_id="job_123")
print(f"Cost: {cost.total} SOL")
print(f"Breakdown: {cost.breakdown}")
```

**Status**: [ ] Job costs viewed

---

### Set Budget Alerts

```python
from inference_api.payments import set_budget_alert

set_budget_alert(
    budget_limit=10.0,
    alert_at_percent=80,
    email="user@example.com"
)
```

**Status**: [ ] Budget alerts configured

---

## Cost Reports

### Generate Cost Report

```python
from inference_api.payments import generate_cost_report

report = generate_cost_report(
    start_date="2025-01-01",
    end_date="2025-01-28"
)

print(f"Total spent: {report.total} SOL")
print(f"Jobs executed: {report.job_count}")
print(f"Average cost per job: {report.average_cost}")
```

**Status**: [ ] Cost report generated

---

## Checklist

- [ ] Cost tracking enabled
- [ ] Budget alerts configured
- [ ] Cost reports generated
- [ ] Cost monitoring verified

---

## Related Documentation

- **[Payment & Cost Coordination](../../integration/PAYMENT_COST_COORDINATION.md)** - Detailed architecture

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

