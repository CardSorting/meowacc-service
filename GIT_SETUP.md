# Git Setup Instructions

## Quick Setup

Run the setup script:

```bash
./setup-git.sh
```

## Manual Setup

If the script doesn't work, run these commands manually:

```bash
# 1. Initialize git (if not already done)
git init

# 2. Add remote repository
git remote add origin git@github.com:CardSorting/meowacc-service.git
# Or if remote already exists:
git remote set-url origin git@github.com:CardSorting/meowacc-service.git

# 3. Stage all files
git add -A

# 4. Create commit
git commit -m "Initial commit: Modal-on-chain architecture

- Complete Modal mirror architecture (100% feature parity)
- Zero-setup model integration from HuggingFace and CivitAI
- World-class architecture with 20+ design patterns
- v1.2 roadmap and feature planning
- Comprehensive documentation structure
- Legacy docs migrated to docs/legacy/"

# 5. Set main branch
git branch -M main

# 6. Push to GitHub
git push -u origin main
```

## Troubleshooting

### SSH Key Not Set Up

If you get authentication errors, you need to set up SSH keys:

```bash
# Generate SSH key (if you don't have one)
ssh-keygen -t ed25519 -C "your_email@example.com"

# Add SSH key to ssh-agent
eval "$(ssh-agent -s)"
ssh-add ~/.ssh/id_ed25519

# Copy public key to clipboard
cat ~/.ssh/id_ed25519.pub | pbcopy

# Then add it to GitHub:
# 1. Go to https://github.com/settings/keys
# 2. Click "New SSH key"
# 3. Paste your public key
```

### Use HTTPS Instead

If SSH doesn't work, use HTTPS:

```bash
git remote set-url origin https://github.com/CardSorting/meowacc-service.git
git push -u origin main
```

You'll be prompted for username and password (use a GitHub Personal Access Token as password).

### Check Git Status

```bash
git status
git remote -v
git log --oneline -1
```

