# Setup Payment System

**Goal**: Configure payment and cost coordination for server containers with user accountability.

**Time**: 20-30 minutes  
**Prerequisites**: Solana wallet configured, environment setup

---

## Overview

The payment system ensures users are accountable for all costs while maintaining transparency and trustless payment processing via Solana escrow.

---

## Step-by-Step Setup

### Step 1: Configure Cost Tracking

```python
from inference_api.payments import CostTracker

tracker = CostTracker(
    enable_real_time_tracking=True,
    cost_alert_threshold=0.1,  # Alert at 10% of budget
    budget_limit=10.0  # 10 SOL budget limit
)
```

**Status**: [ ] Cost tracking configured

---

### Step 2: Setup Payment Escrow

```python
from inference_api.payments import PaymentEscrow

escrow = PaymentEscrow(
    wallet=your_wallet,
    auto_release=True,  # Auto-release on completion
    refund_on_under_budget=True
)
```

**Status**: [ ] Payment escrow configured

---

### Step 3: Configure Budget Limits

```python
# Set per-job budget limit
budget = BudgetLimit(
    max_cost=5.0,  # 5 SOL max per job
    alert_at=0.8,  # Alert at 80% of budget
    auto_cancel=True  # Cancel if budget exceeded
)
```

**Status**: [ ] Budget limits set

---

### Step 4: Enable Cost Metering

```python
from inference_api.payments import CostMeter

meter = CostMeter(
    track_compute=True,
    track_memory=True,
    track_storage=True,
    track_network=True
)
```

**Status**: [ ] Cost metering enabled

---

## Usage in Functions

### Track Costs in Function

```python
from inference_api import app
from inference_api.payments import track_cost

@app.function()
def generate_image(prompt: str):
    with track_cost(job_id="job_123", budget=1.0):
        # Your inference logic
        result = run_inference(prompt)
        return result
```

**Status**: [ ] Cost tracking in function

---

## Cost Monitoring

### View Costs

```python
from inference_api.payments import get_cost_report

report = get_cost_report(job_id="job_123")
print(f"Total cost: {report.total_cost} SOL")
print(f"Breakdown: {report.breakdown}")
```

**Status**: [ ] Cost monitoring verified

---

## Checklist

- [ ] Cost tracking configured
- [ ] Payment escrow setup
- [ ] Budget limits set
- [ ] Cost metering enabled
- [ ] Cost tracking tested in function
- [ ] Cost monitoring verified

---

## Next Steps

1. **[Manage Costs](../05-manage/MANAGE_COSTS.md)** - Detailed cost management
2. **[Monitor Services](../05-manage/MONITOR_SERVICES.md)** - Monitor payment flows

---

## Related Documentation

- **[Payment & Cost Coordination](../../integration/PAYMENT_COST_COORDINATION.md)** - Detailed architecture

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

