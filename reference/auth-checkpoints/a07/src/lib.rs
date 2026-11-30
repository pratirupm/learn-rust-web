use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct RateLimiter {
    attempts: Mutex<HashMap<String, Vec<Instant>>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            attempts: Mutex::new(HashMap::new()),
        }
    }

    pub fn is_limited(&self, key: &str) -> bool {
        let mut map = self.attempts.lock().unwrap();
        let recent = map.entry(key.to_string()).or_default();
        recent.retain(|at| *at > Instant::now() - Duration::from_secs(900));
        recent.len() >= 5
    }

    pub fn record(&self, key: &str) {
        let mut map = self.attempts.lock().unwrap();
        map.entry(key.to_string())
            .or_default()
            .push(Instant::now());
    }
}

pub const CSP: &str = "default-src 'self'; frame-ancestors 'none'";

pub fn headers() -> [(&'static str, &'static str); 3] {
    [
        ("content-security-policy", CSP),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
    ]
}
