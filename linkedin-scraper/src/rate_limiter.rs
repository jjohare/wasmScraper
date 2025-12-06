//! Rate limiting implementation for ethical scraping

use std::collections::VecDeque;
use rand::Rng;

/// Rate limiter with token bucket algorithm
pub struct RateLimiter {
    max_requests_per_minute: u32,
    min_delay_ms: u32,
    max_delay_ms: u32,
    request_timestamps: VecDeque<f64>,
    last_request_time: f64,
}

impl RateLimiter {
    pub fn new(max_requests_per_minute: u32, min_delay_ms: u32, max_delay_ms: u32) -> Self {
        Self {
            max_requests_per_minute,
            min_delay_ms,
            max_delay_ms,
            request_timestamps: VecDeque::with_capacity(max_requests_per_minute as usize),
            last_request_time: 0.0,
        }
    }

    /// Check if a request can be made
    pub fn can_make_request(&self) -> bool {
        let now = js_sys::Date::now();

        // Check minimum delay since last request
        if now - self.last_request_time < self.min_delay_ms as f64 {
            return false;
        }

        // Check rate limit window (1 minute)
        let one_minute_ago = now - 60_000.0;
        let recent_requests = self.request_timestamps
            .iter()
            .filter(|&&ts| ts > one_minute_ago)
            .count();

        recent_requests < self.max_requests_per_minute as usize
    }

    /// Get randomized delay between requests (anti-detection)
    pub fn get_delay(&self) -> u32 {
        let mut rng = rand::thread_rng();
        rng.gen_range(self.min_delay_ms..=self.max_delay_ms)
    }

    /// Record a successful request
    pub fn record_request(&mut self) {
        let now = js_sys::Date::now();
        self.request_timestamps.push_back(now);
        self.last_request_time = now;

        // Clean up old timestamps (older than 1 minute)
        let one_minute_ago = now - 60_000.0;
        while let Some(&oldest) = self.request_timestamps.front() {
            if oldest <= one_minute_ago {
                self.request_timestamps.pop_front();
            } else {
                break;
            }
        }
    }

    /// Get time until next request is allowed (ms)
    pub fn time_until_next_request(&self) -> u32 {
        let now = js_sys::Date::now();
        let time_since_last = now - self.last_request_time;

        if time_since_last < self.min_delay_ms as f64 {
            (self.min_delay_ms as f64 - time_since_last) as u32
        } else {
            0
        }
    }

    /// Get current request rate (requests per minute)
    pub fn current_rate(&self) -> u32 {
        let now = js_sys::Date::now();
        let one_minute_ago = now - 60_000.0;

        self.request_timestamps
            .iter()
            .filter(|&&ts| ts > one_minute_ago)
            .count() as u32
    }

    /// Reset rate limiter
    pub fn reset(&mut self) {
        self.request_timestamps.clear();
        self.last_request_time = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiter_creation() {
        let limiter = RateLimiter::new(10, 2000, 5000);
        assert!(limiter.can_make_request());
        assert_eq!(limiter.current_rate(), 0);
    }

    #[test]
    fn test_delay_range() {
        let limiter = RateLimiter::new(10, 2000, 5000);
        for _ in 0..10 {
            let delay = limiter.get_delay();
            assert!(delay >= 2000 && delay <= 5000);
        }
    }
}
