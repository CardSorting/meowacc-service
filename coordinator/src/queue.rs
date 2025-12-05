// Queue management module
// This module handles job queue operations using Redis

use crate::models::*;
use anyhow::Result;
use redis::AsyncCommands;

pub struct JobQueue {
    redis: redis::aio::MultiplexedConnection,
}

impl JobQueue {
    pub fn new(redis: redis::aio::MultiplexedConnection) -> Self {
        Self { redis }
    }

    pub async fn push(&mut self, queue_type: QueueType, job_id: uuid::Uuid) -> Result<()> {
        let queue_key = Self::queue_key(queue_type);
        self.redis.rpush(&queue_key, job_id.to_string()).await?;
        Ok(())
    }

    pub async fn pop(&mut self, queue_type: QueueType) -> Result<Option<uuid::Uuid>> {
        let queue_key = Self::queue_key(queue_type);
        let job_id: Option<String> = self.redis.lpop(&queue_key, None).await?;
        
        if let Some(id_str) = job_id {
            Ok(Some(uuid::Uuid::parse_str(&id_str)?))
        } else {
            Ok(None)
        }
    }

    pub async fn length(&mut self, queue_type: QueueType) -> Result<u64> {
        let queue_key = Self::queue_key(queue_type);
        let len: u64 = self.redis.llen(&queue_key).await?;
        Ok(len)
    }

    fn queue_key(queue_type: QueueType) -> String {
        match queue_type {
            QueueType::Priority => "queue:priority".to_string(),
            QueueType::Standard => "queue:standard".to_string(),
            QueueType::Batch => "queue:batch".to_string(),
        }
    }
}

