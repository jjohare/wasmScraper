// Cookie and session management for persistent scraping
use std::collections::HashMap;
use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use web_sys::{Storage};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: String,
    pub expires: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub cookies: Vec<Cookie>,
    pub headers: HashMap<String, String>,
    pub user_agent: String,
    pub csrf_token: Option<String>,
    pub js_session_id: Option<String>,
    pub created_at: u64,
    pub last_used: u64,
    pub request_count: u32,
}

#[wasm_bindgen]
pub struct SessionManager {
    sessions: HashMap<String, Session>,
    current_session: Option<String>,
    storage: Option<Storage>,
    persistence_key: String,
}

#[wasm_bindgen]
impl SessionManager {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let storage = web_sys::window()
            .and_then(|w| w.local_storage().ok())
            .flatten();

        let mut manager = SessionManager {
            sessions: HashMap::new(),
            current_session: None,
            storage,
            persistence_key: "linkedin_scraper_sessions".to_string(),
        };

        // Load persisted sessions
        manager.load_sessions();
        manager
    }

    pub fn create_session(&mut self, session_id: String) -> String {
        let session = Session {
            id: session_id.clone(),
            cookies: Vec::new(),
            headers: Self::default_headers(),
            user_agent: Self::random_user_agent(),
            csrf_token: None,
            js_session_id: None,
            created_at: js_sys::Date::now() as u64,
            last_used: js_sys::Date::now() as u64,
            request_count: 0,
        };

        self.sessions.insert(session_id.clone(), session);
        self.current_session = Some(session_id.clone());
        self.persist_sessions();

        session_id
    }

    pub fn add_cookie(&mut self, cookie_string: &str) -> Result<(), JsValue> {
        let session_id = self.current_session.clone()
            .ok_or_else(|| JsValue::from_str("No active session"))?;

        let session = self.sessions.get_mut(&session_id)
            .ok_or_else(|| JsValue::from_str("Session not found"))?;

        // Parse cookie string (simplified for example)
        let parts: Vec<&str> = cookie_string.split(';').collect();
        if parts.is_empty() {
            return Err(JsValue::from_str("Invalid cookie format"));
        }

        let name_value: Vec<&str> = parts[0].split('=').collect();
        if name_value.len() != 2 {
            return Err(JsValue::from_str("Invalid cookie name=value format"));
        }

        let mut cookie = Cookie {
            name: name_value[0].trim().to_string(),
            value: name_value[1].trim().to_string(),
            domain: ".linkedin.com".to_string(),
            path: "/".to_string(),
            secure: true,
            http_only: false,
            same_site: "None".to_string(),
            expires: None,
        };

        // Parse cookie attributes
        for part in &parts[1..] {
            let attr_parts: Vec<&str> = part.split('=').collect();
            let attr_name = attr_parts[0].trim().to_lowercase();

            match attr_name.as_str() {
                "domain" => cookie.domain = attr_parts.get(1).unwrap_or(&"").trim().to_string(),
                "path" => cookie.path = attr_parts.get(1).unwrap_or(&"/").trim().to_string(),
                "secure" => cookie.secure = true,
                "httponly" => cookie.http_only = true,
                "samesite" => cookie.same_site = attr_parts.get(1).unwrap_or(&"None").trim().to_string(),
                "expires" | "max-age" => {
                    // Parse expiration (simplified)
                    cookie.expires = Some(js_sys::Date::now() as u64 + 86400000); // +1 day
                },
                _ => {}
            }
        }

        // LinkedIn-specific cookies
        if cookie.name == "li_at" || cookie.name == "JSESSIONID" {
            session.js_session_id = Some(cookie.value.clone());
        }

        session.cookies.push(cookie);
        self.persist_sessions();
        Ok(())
    }

    pub fn get_cookie_header(&self) -> Option<String> {
        let session_id = self.current_session.as_ref()?;
        let session = self.sessions.get(session_id)?;

        let cookies: Vec<String> = session.cookies
            .iter()
            .filter(|c| c.expires.map_or(true, |exp| exp > js_sys::Date::now() as u64))
            .map(|c| format!("{}={}", c.name, c.value))
            .collect();

        if cookies.is_empty() {
            None
        } else {
            Some(cookies.join("; "))
        }
    }

    pub fn get_headers(&self) -> JsValue {
        let session_id = match &self.current_session {
            Some(id) => id,
            None => return JsValue::NULL,
        };

        let session = match self.sessions.get(session_id) {
            Some(s) => s,
            None => return JsValue::NULL,
        };

        let obj = js_sys::Object::new();

        for (key, value) in &session.headers {
            js_sys::Reflect::set(&obj, &JsValue::from_str(key), &JsValue::from_str(value)).ok();
        }

        // Add cookie header
        if let Some(cookie_header) = self.get_cookie_header() {
            js_sys::Reflect::set(&obj, &JsValue::from_str("Cookie"), &JsValue::from_str(&cookie_header)).ok();
        }

        // Add user agent
        js_sys::Reflect::set(&obj, &JsValue::from_str("User-Agent"), &JsValue::from_str(&session.user_agent)).ok();

        obj.into()
    }

    pub fn rotate_user_agent(&mut self) {
        if let Some(session_id) = &self.current_session {
            if let Some(session) = self.sessions.get_mut(session_id) {
                session.user_agent = Self::random_user_agent();
                self.persist_sessions();
            }
        }
    }

    pub fn increment_request_count(&mut self) {
        if let Some(session_id) = &self.current_session {
            if let Some(session) = self.sessions.get_mut(session_id) {
                session.request_count += 1;
                session.last_used = js_sys::Date::now() as u64;
                self.persist_sessions();
            }
        }
    }

    pub fn set_csrf_token(&mut self, token: String) {
        if let Some(session_id) = &self.current_session {
            if let Some(session) = self.sessions.get_mut(session_id) {
                session.csrf_token = Some(token);
                session.headers.insert("Csrf-Token".to_string(), session.csrf_token.clone().unwrap());
                self.persist_sessions();
            }
        }
    }

    pub fn switch_session(&mut self, session_id: String) -> bool {
        if self.sessions.contains_key(&session_id) {
            self.current_session = Some(session_id);
            true
        } else {
            false
        }
    }

    pub fn clear_expired_sessions(&mut self) {
        let now = js_sys::Date::now() as u64;
        let one_week = 7 * 24 * 60 * 60 * 1000; // milliseconds

        self.sessions.retain(|_, session| {
            now - session.last_used < one_week
        });

        self.persist_sessions();
    }

    fn persist_sessions(&self) {
        if let Some(storage) = &self.storage {
            if let Ok(json) = serde_json::to_string(&self.sessions) {
                storage.set_item(&self.persistence_key, &json).ok();
            }
        }
    }

    fn load_sessions(&mut self) {
        if let Some(storage) = &self.storage {
            if let Ok(Some(json)) = storage.get_item(&self.persistence_key) {
                if let Ok(sessions) = serde_json::from_str(&json) {
                    self.sessions = sessions;
                }
            }
        }
    }

    fn default_headers() -> HashMap<String, String> {
        let mut headers = HashMap::new();

        // LinkedIn-specific headers
        headers.insert("Accept".to_string(), "text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,*/*;q=0.8".to_string());
        headers.insert("Accept-Language".to_string(), "en-US,en;q=0.9".to_string());
        headers.insert("Accept-Encoding".to_string(), "gzip, deflate, br".to_string());
        headers.insert("DNT".to_string(), "1".to_string());
        headers.insert("Connection".to_string(), "keep-alive".to_string());
        headers.insert("Upgrade-Insecure-Requests".to_string(), "1".to_string());

        // Security headers that LinkedIn expects
        headers.insert("Sec-Fetch-Dest".to_string(), "document".to_string());
        headers.insert("Sec-Fetch-Mode".to_string(), "navigate".to_string());
        headers.insert("Sec-Fetch-Site".to_string(), "none".to_string());
        headers.insert("Sec-Fetch-User".to_string(), "?1".to_string());

        // LinkedIn-specific headers
        headers.insert("X-Li-Lang".to_string(), "en_US".to_string());
        headers.insert("X-LI-Track".to_string(), "{\"clientVersion\":\"1.13.*\",\"mpVersion\":\"1.13.*\",\"osName\":\"web\"}".to_string());

        headers
    }

    fn random_user_agent() -> String {
        let agents = vec![
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:109.0) Gecko/20100101 Firefox/121.0",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.1 Safari/605.1.15",
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        ];

        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        agents.choose(&mut rng).unwrap().to_string()
    }

    pub fn get_session_info(&self) -> JsValue {
        let session_id = match &self.current_session {
            Some(id) => id,
            None => return JsValue::NULL,
        };

        let session = match self.sessions.get(session_id) {
            Some(s) => s,
            None => return JsValue::NULL,
        };

        let obj = js_sys::Object::new();
        js_sys::Reflect::set(&obj, &JsValue::from_str("id"), &JsValue::from_str(&session.id)).ok();
        js_sys::Reflect::set(&obj, &JsValue::from_str("request_count"), &JsValue::from_f64(session.request_count as f64)).ok();
        js_sys::Reflect::set(&obj, &JsValue::from_str("cookie_count"), &JsValue::from_f64(session.cookies.len() as f64)).ok();
        js_sys::Reflect::set(&obj, &JsValue::from_str("has_auth"), &JsValue::from_bool(session.js_session_id.is_some())).ok();

        obj.into()
    }
}