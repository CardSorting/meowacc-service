#!/bin/bash

# Git setup script for Modal-on-Chain project
# Run this script to commit and push to GitHub

set -e  # Exit on error

echo "🚀 Setting up git repository..."

# Navigate to project directory
cd "$(dirname "$0")"

# Initialize git if not already initialized
if [ ! -d .git ]; then
    echo "📦 Initializing git repository..."
    git init
else
    echo "✅ Git repository already initialized"
fi

# Add remote (remove if exists, then add)
echo "🔗 Setting up remote repository..."
git remote remove origin 2>/dev/null || true
git remote add origin git@github.com:CardSorting/meowacc-service.git
echo "✅ Remote set to: git@github.com:CardSorting/meowacc-service.git"

# Stage all files
echo "📝 Staging files..."
git add -A

# Show what will be committed
echo ""
echo "📋 Files to be committed:"
git status --short

# Commit
echo ""
echo "💾 Creating commit..."
git commit -m "Initial commit: Modal-on-chain architecture

- Complete Modal mirror architecture (100% feature parity)
- Zero-setup model integration from HuggingFace and CivitAI
- World-class architecture with 20+ design patterns
- v1.2 roadmap and feature planning
- Comprehensive documentation structure
- Legacy docs migrated to docs/legacy/"

# Set main branch
echo "🌿 Setting main branch..."
git branch -M main

# Show commit
echo ""
echo "✅ Commit created:"
git log --oneline -1

# Push to remote
echo ""
echo "🚀 Pushing to GitHub..."
echo "⚠️  Note: You may need to authenticate with GitHub (SSH key or personal access token)"
git push -u origin main

echo ""
echo "✅ Successfully pushed to GitHub!"
echo "🔗 Repository: https://github.com/CardSorting/meowacc-service"

