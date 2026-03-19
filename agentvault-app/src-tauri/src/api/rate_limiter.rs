use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Simple in-memory rate limiter per agent
#[derive(Clone)]
pub struct RateLimiter {
    limits: Arc<Mutex<HashMap<String, AgentLimits>>>,
    requests_per_minute: usize,
    requests_per_hour: usize,
}

#[derive(Debug, Clone)]
struct AgentLimits {
    minute_requests: Vec<Instant>,
    hour_requests: Vec<Instant>,
    last_cleanup: Instant,
}

impl RateLimiter {
    pub fn new(requests_per_minute: usize, requests_per_hour: usize) -> Self {
        Self {
            limits: Arc::new(Mutex::new(HashMap::new())),
            requests_per_minute,
            requests_per_hour,
        }
    }

    /// Check if agent is within rate limits
    pub fn check_limit(&self, agent_id: &str) -> Result<(), RateLimitError> {
        let mut limits = self.limits.lock().unwrap();
        let now = Instant::now();

        let agent_limits = limits.entry(agent_id.to_string()).or_insert(AgentLimits {
            minute_requests: Vec::new(),
            hour_requests: Vec::new(),
            last_cleanup: now,
        });

        // Cleanup old entries periodically
        if now.duration_since(agent_limits.last_cleanup) > Duration::from_secs(60) {
            self.cleanup_old_entries(agent_limits, now);
            agent_limits.last_cleanup = now;
        }

        // Remove requests older than 1 minute
        agent_limits
            .minute_requests
            .retain(|t| now.duration_since(*t) < Duration::from_secs(60));

        // Remove requests older than 1 hour
        agent_limits
            .hour_requests
            .retain(|t| now.duration_since(*t) < Duration::from_secs(3600));

        // Check limits
        if agent_limits.minute_requests.len() >= self.requests_per_minute {
            return Err(RateLimitError::PerMinuteExceeded {
                agent_id: agent_id.to_string(),
                limit: self.requests_per_minute,
                retry_after: 60,
            });
        }

        if agent_limits.hour_requests.len() >= self.requests_per_hour {
            return Err(RateLimitError::PerHourExceeded {
                agent_id: agent_id.to_string(),
                limit: self.requests_per_hour,
                retry_after: 3600,
            });
        }

        // Record this request
        agent_limits.minute_requests.push(now);
        agent_limits.hour_requests.push(now);

        Ok(())
    }

    /// Get current usage for an agent
    pub fn get_usage(&self, agent_id: &str) -> AgentUsage {
        let limits = self.limits.lock().unwrap();
        let now = Instant::now();

        if let Some(agent_limits) = limits.get(agent_id) {
            let minute_count = agent_limits
                .minute_requests
                .iter()
                .filter(|t| now.duration_since(**t) < Duration::from_secs(60))
                .count();

            let hour_count = agent_limits
                .hour_requests
                .iter()
                .filter(|t| now.duration_since(**t) < Duration::from_secs(3600))
                .count();

            AgentUsage {
                requests_this_minute: minute_count,
                requests_this_hour: hour_count,
                minute_limit: self.requests_per_minute,
                hour_limit: self.requests_per_hour,
            }
        } else {
            AgentUsage {
                requests_this_minute: 0,
                requests_this_hour: 0,
                minute_limit: self.requests_per_minute,
                hour_limit: self.requests_per_hour,
            }
        }
    }

    fn cleanup_old_entries(&self, agent_limits: &mut AgentLimits, now: Instant) {
        agent_limits
            .minute_requests
            .retain(|t| now.duration_since(*t) < Duration::from_secs(60));
        agent_limits
            .hour_requests
            .retain(|t| now.duration_since(*t) < Duration::from_secs(3600));
    }

    /// Reset limits for an agent (admin function)
    pub fn reset_agent(&self, agent_id: &str) {
        let mut limits = self.limits.lock().unwrap();
        limits.remove(agent_id);
    }

    /// Get all agents currently tracked
    pub fn get_tracked_agents(&self) -> Vec<String> {
        let limits = self.limits.lock().unwrap();
        limits.keys().cloned().collect()
    }
}

#[derive(Debug, Clone)]
pub struct AgentUsage {
    pub requests_this_minute: usize,
    pub requests_this_hour: usize,
    pub minute_limit: usize,
    pub hour_limit: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum RateLimitError {
    #[error("Rate limit exceeded for agent {agent_id}: {limit} requests per minute. Retry after {retry_after}s")]
    PerMinuteExceeded {
        agent_id: String,
        limit: usize,
        retry_after: u64,
    },

    #[error("Rate limit exceeded for agent {agent_id}: {limit} requests per hour. Retry after {retry_after}s")]
    PerHourExceeded {
        agent_id: String,
        limit: usize,
        retry_after: u64,
    },
}

impl RateLimitError {
    pub fn retry_after(&self) -> u64 {
        match self {
            Self::PerMinuteExceeded { retry_after, .. } => *retry_after,
            Self::PerHourExceeded { retry_after, .. } => *retry_after,
        }
    }

    pub fn to_response(&self) -> serde_json::Value {
        serde_json::json!({
            "error": "rate_limit_exceeded",
            "message": self.to_string(),
            "retry_after": self.retry_after()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiting() {
        let limiter = RateLimiter::new(2, 5);

        // Should allow first request
        assert!(limiter.check_limit("test-agent").is_ok());

        // Should allow second request
        assert!(limiter.check_limit("test-agent").is_ok());

        // Should block third request (exceeds per-minute limit)
        assert!(limiter.check_limit("test-agent").is_err());

        // Different agent should be allowed
        assert!(limiter.check_limit("other-agent").is_ok());
    }

    #[test]
    fn test_usage_tracking() {
        let limiter = RateLimiter::new(100, 1000);

        limiter.check_limit("test-agent").ok();
        limiter.check_limit("test-agent").ok();

        let usage = limiter.get_usage("test-agent");
        assert_eq!(usage.requests_this_minute, 2);
        assert_eq!(usage.requests_this_hour, 2);
    }
}
