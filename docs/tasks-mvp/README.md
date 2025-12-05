# MVP Tasks - Minimal Viable Path

**Goal**: Get the system working with the absolute minimum steps. Skip everything else until this works.

**Time**: 15-30 minutes total

---

## 🎯 Three Paths to Success

This MVP directory contains the minimal tasks organized by **who you are** and **what you want to do**:

### 👤 For Users (Want to generate images)
**Path**: [`01-users/`](./01-users/)
- Install SDK
- Generate your first image
- **Done.** Time: 5 minutes

### 🖥️ For Providers (Want to earn by running GPU)
**Path**: [`02-providers/`](./02-providers/)
- Install Docker
- Run provider node
- **Done.** Time: 10 minutes

### 🚀 For Developers (Want to deploy services)
**Path**: [`03-developers/`](./03-developers/)
- Deploy one service to Cloud Run
- Get the URL
- **Done.** Time: 15 minutes

---

## ✅ Success Criteria

**User**: Can generate an image using the SDK  
**Provider**: Provider container is running and accepting jobs  
**Developer**: One service is deployed and responding to requests

**Everything else is optional and can be added later.**

---

## 📋 Task Structure

Each path contains:
- **Quick Start** - 1-3 commands that work
- **Core Steps** - 3-5 essential steps only
- **Verify It Works** - one simple test
- **Troubleshooting** - common issues and fixes

---

## 🔄 What's Next?

Once the minimal path works, you can:
- Add more models (see full [tasks/](../tasks/) directory)
- Deploy more services
- Set up monitoring
- Configure advanced features

**Rule**: Don't add anything until the minimal path is working perfectly.

---

## 📚 Related Documentation

### Getting Started
- **[Quick Reference](./QUICK_REFERENCE.md)** - One-command solutions
- **[Full Task Directory](../tasks/)** - Comprehensive task documentation

### Architecture
- **[System Architecture](./SYSTEM_ARCHITECTURE.md)** - 🎯 **START HERE** - Complete system overview
- **[Coordination Layer](./COORDINATION_LAYER.md)** - Task, queue, and job coordination architecture
- **[Layered Payment Approach](../integration/LAYERED_PAYMENT_APPROACH.md)** - Payment system architecture
- **[Coordination-Payment Integration](../integration/COORDINATION_PAYMENT_INTEGRATION.md)** - How coordination and payments work together

### Guides
- **[Project Flow](../PROJECT_FLOW.md)** - How everything works together
- **[Provider Guide](../PROVIDER_GUIDE.md)** - Detailed provider documentation

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Start here first

