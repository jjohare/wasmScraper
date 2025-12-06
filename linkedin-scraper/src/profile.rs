//! Profile data structures with WASM bindings

use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};

use crate::parser::LinkedInProfile;

/// LinkedIn profile with metadata
#[wasm_bindgen]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    id: String,
    data: LinkedInProfile,
    scraped_at: f64,
    last_updated: f64,
}

impl Profile {
    /// Internal constructor (not exposed to WASM)
    pub(crate) fn new(id: String, data: LinkedInProfile) -> Self {
        let now = js_sys::Date::now();
        Self {
            id,
            data,
            scraped_at: now,
            last_updated: now,
        }
    }
}

#[wasm_bindgen]
impl Profile {
    /// Create profile from JSON (WASM constructor)
    #[wasm_bindgen(constructor)]
    pub fn from_json_string(id: String, json: &str) -> Result<Profile, JsValue> {
        let data: LinkedInProfile = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("Parse error: {}", e)))?;
        Ok(Self::new(id, data))
    }

    #[wasm_bindgen(getter)]
    pub fn id(&self) -> String {
        self.id.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn name(&self) -> String {
        self.data.name.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn headline(&self) -> Option<String> {
        self.data.headline.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn location(&self) -> Option<String> {
        self.data.location.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn about(&self) -> Option<String> {
        self.data.about.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn profile_url(&self) -> String {
        self.data.profile_url.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn scraped_at(&self) -> f64 {
        self.scraped_at
    }

    #[wasm_bindgen(getter)]
    pub fn last_updated(&self) -> f64 {
        self.last_updated
    }

    #[wasm_bindgen]
    pub fn to_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(self)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))
    }

    #[wasm_bindgen]
    pub fn from_json(json: &str) -> Result<Profile, JsValue> {
        serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("Deserialization error: {}", e)))
    }

    /// Get experience count
    #[wasm_bindgen]
    pub fn experience_count(&self) -> usize {
        self.data.experience.len()
    }

    /// Get education count
    #[wasm_bindgen]
    pub fn education_count(&self) -> usize {
        self.data.education.len()
    }

    /// Get skills count
    #[wasm_bindgen]
    pub fn skills_count(&self) -> usize {
        self.data.skills.len()
    }

    /// Get connections count
    #[wasm_bindgen]
    pub fn mutual_connections_count(&self) -> usize {
        self.data.mutual_connections.len()
    }

    /// Update profile data from JSON
    #[wasm_bindgen]
    pub fn update_from_json(&mut self, json: &str) -> Result<(), JsValue> {
        let data: LinkedInProfile = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("Parse error: {}", e)))?;
        self.data = data;
        self.last_updated = js_sys::Date::now();
        Ok(())
    }

    /// Check if profile data is stale (older than specified hours)
    #[wasm_bindgen]
    pub fn is_stale(&self, hours: f64) -> bool {
        let now = js_sys::Date::now();
        let age_ms = now - self.last_updated;
        let hours_ms = hours * 60.0 * 60.0 * 1000.0;
        age_ms > hours_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_creation() {
        use crate::parser::ConnectionDegree;
        let data = LinkedInProfile {
            name: "John Doe".to_string(),
            headline: Some("Software Engineer".to_string()),
            location: Some("San Francisco, CA".to_string()),
            about: None,
            current_company: Some("TechCorp".to_string()),
            current_position: Some("Software Engineer".to_string()),
            connection_degree: ConnectionDegree::Second,
            mutual_connections: vec![],
            experience: vec![],
            education: vec![],
            skills: vec![],
            profile_url: "https://linkedin.com/in/johndoe".to_string(),
        };

        let profile = Profile::new("johndoe".to_string(), data);
        assert_eq!(profile.name(), "John Doe");
        assert_eq!(profile.headline(), Some("Software Engineer".to_string()));
        assert_eq!(profile.mutual_connections_count(), 0);
    }

    #[test]
    fn test_profile_serialization() {
        use crate::parser::ConnectionDegree;
        let data = LinkedInProfile {
            name: "Jane Smith".to_string(),
            headline: Some("Product Manager".to_string()),
            location: None,
            about: None,
            current_company: Some("StartupCo".to_string()),
            current_position: Some("Product Manager".to_string()),
            connection_degree: ConnectionDegree::First,
            mutual_connections: vec![],
            experience: vec![],
            education: vec![],
            skills: vec![],
            profile_url: "https://linkedin.com/in/janesmith".to_string(),
        };

        let profile = Profile::new("janesmith".to_string(), data);
        let json = profile.to_json().unwrap();
        assert!(json.contains("Jane Smith"));
    }
}
