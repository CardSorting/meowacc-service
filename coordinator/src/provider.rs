// Provider management module
// This module handles provider registration, matching, and reputation

use crate::models::*;

pub struct ProviderMatcher;

impl ProviderMatcher {
    pub fn score_provider(provider: &Provider, job: &Job) -> f64 {
        let mut score = 0.0;

        // Performance weight (40%)
        // TODO: Track average execution time per model
        score += 40.0;

        // Success rate (30%)
        let success_rate = if provider.total_jobs > 0 {
            provider.successful_jobs as f64 / provider.total_jobs as f64
        } else {
            1.0
        };
        score += success_rate * 30.0;

        // Availability (20%)
        let capacity_ratio = 1.0 - (provider.current_jobs as f64 / provider.max_concurrent_jobs as f64);
        score += capacity_ratio * 20.0;

        // Reputation (10%)
        score += (provider.reputation_score as f64 / 100.0) * 10.0;

        // Bonus: Has model cached
        if provider.supported_models.contains(&job.model) {
            score += 5.0;
        }

        score
    }

    pub fn is_eligible(provider: &Provider, job: &Job) -> bool {
        // Check status
        if provider.status != ProviderStatus::Online {
            return false;
        }

        // Check capacity
        if provider.current_jobs >= provider.max_concurrent_jobs {
            return false;
        }

        // Check model support
        if !provider.supported_models.contains(&job.model) {
            return false;
        }

        // Check minimum reputation
        if provider.reputation_score < 70 {
            return false;
        }

        true
    }
}

