use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

const MAX_ATTEMPTS: usize = 5;
const WINDOW: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Default)]
pub struct RateLimiter {
    attempts: Mutex<HashMap<String, Vec<Instant>>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_limited(&self, key: &str) -> bool {
        let mut attempts = self.lock();
        let recent = self.recent_attempts(&mut attempts, key);
        recent.len() >= MAX_ATTEMPTS
    }

    pub fn record(&self, key: &str) {
        let mut attempts = self.lock();
        let recent = self.recent_attempts(&mut attempts, key);
        recent.push(Instant::now());
    }

    /// Atomically check and record one attempt.
    pub fn check_and_record(&self, key: &str, max: usize) -> bool {
        let mut attempts = self.lock();
        let recent = self.recent_attempts(&mut attempts, key);
        if recent.len() >= max {
            return false;
        }
        recent.push(Instant::now());
        true
    }

    fn recent_attempts<'a>(
        &self,
        attempts: &'a mut HashMap<String, Vec<Instant>>,
        key: &str,
    ) -> &'a mut Vec<Instant> {
        let recent = attempts.entry(key.to_string()).or_default();
        recent.retain(|attempt| attempt.elapsed() <= WINDOW);
        recent
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Vec<Instant>>> {
        self.attempts
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_attempts_limit_the_key() {
        let limiter = RateLimiter::new();

        for _ in 0..MAX_ATTEMPTS {
            assert!(!limiter.is_limited("person@example.com"));
            limiter.record("person@example.com");
        }

        assert!(limiter.is_limited("person@example.com"));
        assert!(!limiter.is_limited("other@example.com"));
    }
}
