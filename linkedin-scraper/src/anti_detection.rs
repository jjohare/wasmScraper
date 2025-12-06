//! Anti-detection measures and user agent rotation

use rand::Rng;
use std::collections::HashMap;

/// Anti-detection system with user agent rotation and behavioral patterns
pub struct AntiDetection {
    rotate_user_agents: bool,
    user_agents: Vec<String>,
    current_ua_index: usize,
    request_count: u32,
    success_count: u32,
    failure_count: u32,
}

impl AntiDetection {
    pub fn new(rotate_user_agents: bool) -> Self {
        Self {
            rotate_user_agents,
            user_agents: Self::default_user_agents(),
            current_ua_index: 0,
            request_count: 0,
            success_count: 0,
            failure_count: 0,
        }
    }

    /// Get request headers with anti-detection measures
    pub fn get_headers(&mut self) -> Vec<(String, String)> {
        let mut headers = Vec::new();

        // User agent
        headers.push(("User-Agent".to_string(), self.get_user_agent()));

        // Accept headers (mimic browser)
        headers.push((
            "Accept".to_string(),
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,*/*;q=0.8".to_string(),
        ));
        headers.push((
            "Accept-Language".to_string(),
            "en-US,en;q=0.9".to_string(),
        ));
        headers.push((
            "Accept-Encoding".to_string(),
            "gzip, deflate, br".to_string(),
        ));

        // Security headers
        headers.push((
            "Sec-Fetch-Dest".to_string(),
            "document".to_string(),
        ));
        headers.push((
            "Sec-Fetch-Mode".to_string(),
            "navigate".to_string(),
        ));
        headers.push((
            "Sec-Fetch-Site".to_string(),
            "none".to_string(),
        ));
        headers.push((
            "Sec-Fetch-User".to_string(),
            "?1".to_string(),
        ));

        // DNT header
        headers.push((
            "DNT".to_string(),
            "1".to_string(),
        ));

        // Connection
        headers.push((
            "Connection".to_string(),
            "keep-alive".to_string(),
        ));

        // Upgrade insecure requests
        headers.push((
            "Upgrade-Insecure-Requests".to_string(),
            "1".to_string(),
        ));

        headers
    }

    /// Get current user agent (with rotation if enabled)
    fn get_user_agent(&mut self) -> String {
        if !self.rotate_user_agents {
            return self.user_agents[0].clone();
        }

        // Rotate user agent every 5-10 requests
        let mut rng = rand::thread_rng();
        let rotation_interval = rng.gen_range(5..=10);

        if self.request_count % rotation_interval == 0 {
            self.current_ua_index = rng.gen_range(0..self.user_agents.len());
        }

        self.request_count += 1;
        self.user_agents[self.current_ua_index].clone()
    }

    /// Get current user agent without side effects
    pub fn get_current_user_agent(&self) -> String {
        self.user_agents[self.current_ua_index].clone()
    }

    /// Record successful request
    pub fn record_success(&mut self) {
        self.success_count += 1;
    }

    /// Record failed request
    pub fn record_failure(&mut self) {
        self.failure_count += 1;
    }

    /// Get success rate
    pub fn success_rate(&self) -> f64 {
        if self.request_count == 0 {
            0.0
        } else {
            (self.success_count as f64 / self.request_count as f64) * 100.0
        }
    }

    /// Default user agent list (realistic browser agents)
    fn default_user_agents() -> Vec<String> {
        vec![
            // Chrome on Windows
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string(),
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/119.0.0.0 Safari/537.36".to_string(),

            // Chrome on macOS
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string(),
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/119.0.0.0 Safari/537.36".to_string(),

            // Firefox on Windows
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:121.0) Gecko/20100101 Firefox/121.0".to_string(),
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:120.0) Gecko/20100101 Firefox/120.0".to_string(),

            // Firefox on macOS
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:121.0) Gecko/20100101 Firefox/121.0".to_string(),

            // Safari on macOS
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.1 Safari/605.1.15".to_string(),

            // Edge on Windows
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 Edg/120.0.0.0".to_string(),

            // Chrome on Linux
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string(),
        ]
    }

    /// Add custom user agent
    pub fn add_user_agent(&mut self, user_agent: String) {
        if !self.user_agents.contains(&user_agent) {
            self.user_agents.push(user_agent);
        }
    }

    /// Get statistics
    pub fn get_stats(&self) -> HashMap<String, u32> {
        let mut stats = HashMap::new();
        stats.insert("total_requests".to_string(), self.request_count);
        stats.insert("successful_requests".to_string(), self.success_count);
        stats.insert("failed_requests".to_string(), self.failure_count);
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anti_detection_creation() {
        let ad = AntiDetection::new(true);
        assert!(ad.user_agents.len() > 0);
        assert_eq!(ad.success_rate(), 0.0);
    }

    #[test]
    fn test_user_agent_rotation() {
        let mut ad = AntiDetection::new(true);
        let ua1 = ad.get_user_agent();
        assert!(!ua1.is_empty());
    }

    #[test]
    fn test_success_rate() {
        let mut ad = AntiDetection::new(true);
        ad.request_count = 10;
        ad.success_count = 8;
        assert_eq!(ad.success_rate(), 80.0);
    }

    #[test]
    fn test_headers() {
        let mut ad = AntiDetection::new(true);
        let headers = ad.get_headers();
        assert!(headers.len() > 0);

        // Check for essential headers
        assert!(headers.iter().any(|(k, _)| k == "User-Agent"));
        assert!(headers.iter().any(|(k, _)| k == "Accept"));
    }
}
