-- Create custom types
CREATE TYPE queue_type AS ENUM ('priority', 'standard', 'batch');
CREATE TYPE job_status AS ENUM ('queued', 'assigned', 'running', 'completed', 'failed', 'cancelled', 'timeout');
CREATE TYPE provider_status AS ENUM ('online', 'offline', 'busy', 'suspended');

-- Create jobs table
CREATE TABLE jobs (
    id UUID PRIMARY KEY,
    user_id TEXT NOT NULL,
    queue_type queue_type NOT NULL,
    model TEXT NOT NULL,
    parameters JSONB NOT NULL,
    escrow_tx TEXT NOT NULL,
    escrow_amount BIGINT NOT NULL DEFAULT 0,
    status job_status NOT NULL DEFAULT 'queued',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    assigned_at TIMESTAMPTZ,
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    provider_id UUID,
    retry_count INTEGER NOT NULL DEFAULT 0,
    max_retries INTEGER NOT NULL DEFAULT 3,
    result JSONB,
    error TEXT
);

-- Create providers table
CREATE TABLE providers (
    id UUID PRIMARY KEY,
    wallet_address TEXT NOT NULL UNIQUE,
    gpu_type TEXT NOT NULL,
    gpu_memory_gb INTEGER NOT NULL,
    supported_models TEXT[] NOT NULL,
    max_concurrent_jobs INTEGER NOT NULL,
    current_jobs INTEGER NOT NULL DEFAULT 0,
    base_rate BIGINT NOT NULL,
    reputation_score INTEGER NOT NULL DEFAULT 100,
    total_jobs BIGINT NOT NULL DEFAULT 0,
    successful_jobs BIGINT NOT NULL DEFAULT 0,
    failed_jobs BIGINT NOT NULL DEFAULT 0,
    slash_count INTEGER NOT NULL DEFAULT 0,
    status provider_status NOT NULL DEFAULT 'online',
    last_heartbeat TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    registered_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create indexes
CREATE INDEX idx_jobs_status ON jobs(status);
CREATE INDEX idx_jobs_queue_type ON jobs(queue_type);
CREATE INDEX idx_jobs_provider_id ON jobs(provider_id);
CREATE INDEX idx_jobs_created_at ON jobs(created_at);

CREATE INDEX idx_providers_status ON providers(status);
CREATE INDEX idx_providers_wallet ON providers(wallet_address);
CREATE INDEX idx_providers_last_heartbeat ON providers(last_heartbeat);

