//! LinkedIn Scraper - WASM Core
//!
//! A cross-platform, ethical LinkedIn scraper built with Rust and WebAssembly.
//! Implements rate limiting, anti-detection measures, and respects robots.txt.

use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

mod scraper;
mod parser;
mod selectors;
mod rate_limiter;
mod anti_detection;
mod profile;

pub use scraper::Scraper;
pub use parser::{LinkedInParser, LinkedInProfile, Experience, Education, Skill, ActivityPost, CompanyPage, ConnectionDegree, ParserError};
pub use rate_limiter::RateLimiter;
pub use anti_detection::AntiDetection;
pub use profile::Profile;

/// Initialize WASM module
#[wasm_bindgen(start)]
pub fn init() {
    // Module initialization
}

/// Main scraper configuration
#[wasm_bindgen]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScraperConfig {
    /// Maximum requests per minute
    max_requests_per_minute: u32,
    /// Minimum delay between requests (ms)
    min_delay_ms: u32,
    /// Maximum delay between requests (ms)
    max_delay_ms: u32,
    /// Enable anti-detection features
    enable_anti_detection: bool,
    /// Respect robots.txt
    respect_robots_txt: bool,
    /// User agent rotation
    rotate_user_agents: bool,
    /// Maximum retry attempts
    max_retries: u32,
    /// Timeout for requests (ms)
    timeout_ms: u32,
}

#[wasm_bindgen]
impl ScraperConfig {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Create ethical scraper configuration (recommended)
    #[wasm_bindgen]
    pub fn ethical() -> Self {
        Self {
            max_requests_per_minute: 10,
            min_delay_ms: 3000,
            max_delay_ms: 8000,
            enable_anti_detection: true,
            respect_robots_txt: true,
            rotate_user_agents: true,
            max_retries: 2,
            timeout_ms: 30000,
        }
    }

    /// Create aggressive scraper configuration (use with caution)
    #[wasm_bindgen]
    pub fn aggressive() -> Self {
        Self {
            max_requests_per_minute: 30,
            min_delay_ms: 1000,
            max_delay_ms: 3000,
            enable_anti_detection: true,
            respect_robots_txt: true,
            rotate_user_agents: true,
            max_retries: 3,
            timeout_ms: 20000,
        }
    }

    #[wasm_bindgen(getter)]
    pub fn max_requests_per_minute(&self) -> u32 {
        self.max_requests_per_minute
    }

    #[wasm_bindgen(setter)]
    pub fn set_max_requests_per_minute(&mut self, value: u32) {
        self.max_requests_per_minute = value;
    }
}

impl Default for ScraperConfig {
    fn default() -> Self {
        Self::ethical()
    }
}

/// Scraper statistics
#[wasm_bindgen]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScraperStats {
    total_requests: u32,
    successful_requests: u32,
    failed_requests: u32,
    profiles_scraped: u32,
    rate_limit_hits: u32,
    avg_response_time_ms: f64,
    start_time: f64,
    last_request_time: f64,
}

#[wasm_bindgen]
impl ScraperStats {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            total_requests: 0,
            successful_requests: 0,
            failed_requests: 0,
            profiles_scraped: 0,
            rate_limit_hits: 0,
            avg_response_time_ms: 0.0,
            start_time: js_sys::Date::now(),
            last_request_time: 0.0,
        }
    }

    #[wasm_bindgen]
    pub fn to_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(self)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }

    #[wasm_bindgen(getter)]
    pub fn total_requests(&self) -> u32 {
        self.total_requests
    }

    #[wasm_bindgen(getter)]
    pub fn successful_requests(&self) -> u32 {
        self.successful_requests
    }

    #[wasm_bindgen(getter)]
    pub fn failed_requests(&self) -> u32 {
        self.failed_requests
    }

    #[wasm_bindgen(getter)]
    pub fn profiles_scraped(&self) -> u32 {
        self.profiles_scraped
    }

    #[wasm_bindgen(getter)]
    pub fn success_rate(&self) -> f64 {
        if self.total_requests == 0 {
            0.0
        } else {
            (self.successful_requests as f64 / self.total_requests as f64) * 100.0
        }
    }
}

impl Default for ScraperStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Error types for scraper operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScraperError {
    RateLimitExceeded,
    NetworkError(String),
    ParseError(String),
    AuthenticationRequired,
    ProfileNotFound,
    InvalidConfiguration(String),
    Timeout,
    RobotsTxtViolation,
}

impl std::fmt::Display for ScraperError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RateLimitExceeded => write!(f, "Rate limit exceeded"),
            Self::NetworkError(msg) => write!(f, "Network error: {}", msg),
            Self::ParseError(msg) => write!(f, "Parse error: {}", msg),
            Self::AuthenticationRequired => write!(f, "Authentication required"),
            Self::ProfileNotFound => write!(f, "Profile not found"),
            Self::InvalidConfiguration(msg) => write!(f, "Invalid configuration: {}", msg),
            Self::Timeout => write!(f, "Request timeout"),
            Self::RobotsTxtViolation => write!(f, "robots.txt violation"),
        }
    }
}

impl std::error::Error for ScraperError {}

/// Convert ScraperError to JsValue
impl From<ScraperError> for JsValue {
    fn from(err: ScraperError) -> Self {
        JsValue::from_str(&err.to_string())
    }
}

/// Memory-efficient profile storage
#[wasm_bindgen]
pub struct ProfileStore {
    profiles: HashMap<String, Profile>,
    max_size: usize,
}

#[wasm_bindgen]
impl ProfileStore {
    #[wasm_bindgen(constructor)]
    pub fn new(max_size: usize) -> Self {
        Self {
            profiles: HashMap::with_capacity(max_size.min(1000)),
            max_size,
        }
    }

    #[wasm_bindgen]
    pub fn add_profile(&mut self, profile_id: String, profile: Profile) -> Result<(), JsValue> {
        if self.profiles.len() >= self.max_size {
            return Err(JsValue::from_str("Profile store capacity reached"));
        }
        self.profiles.insert(profile_id, profile);
        Ok(())
    }

    #[wasm_bindgen]
    pub fn get_profile(&self, profile_id: &str) -> Option<Profile> {
        self.profiles.get(profile_id).cloned()
    }

    #[wasm_bindgen]
    pub fn remove_profile(&mut self, profile_id: &str) -> bool {
        self.profiles.remove(profile_id).is_some()
    }

    #[wasm_bindgen]
    pub fn size(&self) -> usize {
        self.profiles.len()
    }

    #[wasm_bindgen]
    pub fn clear(&mut self) {
        self.profiles.clear();
    }

    #[wasm_bindgen]
    pub fn export_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(&self.profiles)
            .map_err(|e| JsValue::from_str(&format!("Export error: {}", e)))
    }
}

/// Utility function to validate LinkedIn URL
#[wasm_bindgen]
pub fn validate_linkedin_url(url: &str) -> bool {
    url.starts_with("https://www.linkedin.com/in/")
        || url.starts_with("https://linkedin.com/in/")
}

/// Extract profile ID from LinkedIn URL
#[wasm_bindgen]
pub fn extract_profile_id(url: &str) -> Option<String> {
    if !validate_linkedin_url(url) {
        return None;
    }

    url.split("/in/")
        .nth(1)
        .map(|s| s.trim_end_matches('/').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_linkedin_url() {
        assert!(validate_linkedin_url("https://www.linkedin.com/in/johndoe"));
        assert!(validate_linkedin_url("https://linkedin.com/in/johndoe/"));
        assert!(!validate_linkedin_url("https://example.com/in/johndoe"));
    }

    #[test]
    fn test_extract_profile_id() {
        assert_eq!(
            extract_profile_id("https://www.linkedin.com/in/johndoe"),
            Some("johndoe".to_string())
        );
        assert_eq!(
            extract_profile_id("https://linkedin.com/in/jane-smith/"),
            Some("jane-smith".to_string())
        );
        assert_eq!(extract_profile_id("https://example.com/in/johndoe"), None);
    }

    #[test]
    fn test_scraper_config_defaults() {
        let config = ScraperConfig::ethical();
        assert_eq!(config.max_requests_per_minute, 10);
        assert!(config.respect_robots_txt);
        assert!(config.enable_anti_detection);
    }
}
