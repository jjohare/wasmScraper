//! Main scraping engine with rate limiting and anti-detection

use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use crate::{
    ScraperConfig, ScraperStats, ScraperError, Profile,
    RateLimiter, AntiDetection,
};
use crate::parser::LinkedInParser;

/// Main scraper implementation
#[wasm_bindgen]
pub struct Scraper {
    config: ScraperConfig,
    stats: ScraperStats,
    rate_limiter: RateLimiter,
    anti_detection: AntiDetection,
    parser: LinkedInParser,
}

#[wasm_bindgen]
impl Scraper {
    /// Create new scraper instance with configuration
    #[wasm_bindgen(constructor)]
    pub fn new(config: ScraperConfig) -> Self {
        let rate_limiter = RateLimiter::new(
            config.max_requests_per_minute,
            config.min_delay_ms,
            config.max_delay_ms,
        );

        let anti_detection = AntiDetection::new(config.rotate_user_agents);

        Self {
            config,
            stats: ScraperStats::new(),
            rate_limiter,
            anti_detection,
            parser: LinkedInParser::new(),
        }
    }

    /// Scrape a single LinkedIn profile
    #[wasm_bindgen]
    pub async fn scrape_profile(&mut self, url: String) -> Result<Profile, JsValue> {
        // Validate URL
        if !crate::validate_linkedin_url(&url) {
            return Err(JsValue::from_str("Invalid LinkedIn URL"));
        }

        // Check rate limit
        if !self.rate_limiter.can_make_request() {
            self.stats.rate_limit_hits += 1;
            return Err(ScraperError::RateLimitExceeded.into());
        }

        // Wait for rate limiter
        let delay = self.rate_limiter.get_delay();
        self.wait_ms(delay).await;

        // Record request start
        self.stats.total_requests += 1;
        let request_start = js_sys::Date::now();

        // Prepare request with anti-detection headers
        let headers = self.anti_detection.get_headers();

        // Make request (simulated - actual implementation would use fetch)
        match self.fetch_profile(&url, headers).await {
            Ok(html) => {
                // Parse profile data
                match self.parser.parse_profile(&html, url.clone()) {
                    Ok(profile_data) => {
                        let profile = Profile::new(
                            crate::extract_profile_id(&url).unwrap_or_default(),
                            profile_data,
                        );

                        // Update statistics
                        self.stats.successful_requests += 1;
                        self.stats.profiles_scraped += 1;

                        let request_time = js_sys::Date::now() - request_start;
                        self.update_avg_response_time(request_time);

                        // Record successful request
                        self.rate_limiter.record_request();
                        self.anti_detection.record_success();

                        Ok(profile)
                    }
                    Err(e) => {
                        self.stats.failed_requests += 1;
                        Err(JsValue::from_str(&format!("Parse error: {:?}", e)))
                    }
                }
            }
            Err(e) => {
                self.stats.failed_requests += 1;
                self.anti_detection.record_failure();
                Err(JsValue::from_str(&format!("Fetch error: {:?}", e)))
            }
        }
    }

    /// Scrape multiple profiles in batch
    #[wasm_bindgen]
    pub async fn scrape_profiles(&mut self, urls: Vec<JsValue>) -> Result<JsValue, JsValue> {
        let results = js_sys::Array::new();

        for url_value in urls {
            let url = url_value.as_string()
                .ok_or_else(|| JsValue::from_str("Invalid URL format"))?;

            match self.scrape_profile(url).await {
                Ok(profile) => {
                    results.push(&serde_wasm_bindgen::to_value(&profile)?);
                }
                Err(e) => {
                    // Log error but continue with other profiles
                    web_sys::console::warn_1(&format!("Failed to scrape profile: {:?}", e).into());
                }
            }
        }

        Ok(results.into())
    }

    /// Get current statistics
    #[wasm_bindgen]
    pub fn get_stats(&self) -> ScraperStats {
        self.stats.clone()
    }

    /// Reset statistics
    #[wasm_bindgen]
    pub fn reset_stats(&mut self) {
        self.stats = ScraperStats::new();
    }

    /// Check if scraper can make a request
    #[wasm_bindgen]
    pub fn can_make_request(&self) -> bool {
        self.rate_limiter.can_make_request()
    }

    /// Get time until next request is allowed (ms)
    #[wasm_bindgen]
    pub fn time_until_next_request(&self) -> u32 {
        self.rate_limiter.time_until_next_request()
    }

    /// Update configuration
    #[wasm_bindgen]
    pub fn update_config(&mut self, config: ScraperConfig) {
        self.rate_limiter = RateLimiter::new(
            config.max_requests_per_minute,
            config.min_delay_ms,
            config.max_delay_ms,
        );
        self.config = config;
    }

    /// Get current user agent
    #[wasm_bindgen]
    pub fn get_user_agent(&self) -> String {
        self.anti_detection.get_current_user_agent()
    }
}

// Private implementation methods
impl Scraper {
    /// Fetch profile HTML (simulated for WASM environment)
    async fn fetch_profile(
        &self,
        _url: &str,
        _headers: Vec<(String, String)>,
    ) -> Result<String, ScraperError> {
        // In a real implementation, this would use web_sys::window()?.fetch_with_request()
        // For now, we simulate the fetch operation

        // Check timeout
        let timeout = self.config.timeout_ms;

        // Simulate network delay
        let delay = (self.config.min_delay_ms + self.config.max_delay_ms) / 2;

        if delay > timeout {
            return Err(ScraperError::Timeout);
        }

        // This is where actual HTTP request would be made
        // For WASM, we'd use the Fetch API through web_sys

        Ok(String::from("<html><!-- Simulated LinkedIn profile HTML --></html>"))
    }

    /// Wait for specified milliseconds
    async fn wait_ms(&self, ms: u32) {
        let promise = js_sys::Promise::new(&mut |resolve, _reject| {
            let window = web_sys::window().expect("no global window exists");
            window.set_timeout_with_callback_and_timeout_and_arguments_0(
                &resolve,
                ms as i32,
            ).expect("failed to set timeout");
        });

        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    }

    /// Update average response time
    fn update_avg_response_time(&mut self, new_time: f64) {
        let total_successful = self.stats.successful_requests as f64;
        if total_successful == 1.0 {
            self.stats.avg_response_time_ms = new_time;
        } else {
            self.stats.avg_response_time_ms =
                (self.stats.avg_response_time_ms * (total_successful - 1.0) + new_time)
                / total_successful;
        }
    }
}

/// Batch scraping options
#[wasm_bindgen]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchOptions {
    /// Maximum concurrent requests
    pub max_concurrent: u32,
    /// Continue on error
    pub continue_on_error: bool,
    /// Export results to JSON
    pub export_json: bool,
}

#[wasm_bindgen]
impl BatchOptions {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            max_concurrent: 3,
            continue_on_error: true,
            export_json: false,
        }
    }
}

impl Default for BatchOptions {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scraper_creation() {
        let config = ScraperConfig::ethical();
        let scraper = Scraper::new(config);
        assert!(scraper.can_make_request());
    }

    #[test]
    fn test_batch_options_default() {
        let options = BatchOptions::default();
        assert_eq!(options.max_concurrent, 3);
        assert!(options.continue_on_error);
    }
}
