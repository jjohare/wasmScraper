// Proxy rotation and management for anti-detection
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use rand::seq::SliceRandom;
use rand::thread_rng;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proxy {
    pub protocol: ProxyProtocol,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub country: Option<String>,
    pub success_rate: f64,
    pub last_used: u64,
    pub failures: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProxyProtocol {
    Http,
    Https,
    Socks5,
}

#[wasm_bindgen]
pub struct ProxyManager {
    proxies: Arc<Mutex<Vec<Proxy>>>,
    current_index: Arc<Mutex<usize>>,
    failed_proxies: Arc<Mutex<VecDeque<Proxy>>>,
    rotation_strategy: RotationStrategy,
    health_check_interval: u64,
    max_failures: u32,
}

#[derive(Debug, Clone)]
pub enum RotationStrategy {
    RoundRobin,
    Random,
    LeastUsed,
    ByCountry(String),
    HighestSuccessRate,
}

#[wasm_bindgen]
impl ProxyManager {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        ProxyManager {
            proxies: Arc::new(Mutex::new(Vec::new())),
            current_index: Arc::new(Mutex::new(0)),
            failed_proxies: Arc::new(Mutex::new(VecDeque::new())),
            rotation_strategy: RotationStrategy::Random,
            health_check_interval: 300, // 5 minutes
            max_failures: 3,
        }
    }

    pub fn add_proxy(&mut self, host: String, port: u16, username: Option<String>, password: Option<String>) {
        let proxy = Proxy {
            protocol: ProxyProtocol::Http,
            host,
            port,
            username,
            password,
            country: None,
            success_rate: 1.0,
            last_used: 0,
            failures: 0,
        };

        let mut proxies = self.proxies.lock().unwrap();
        proxies.push(proxy);
    }

    pub fn add_residential_proxies(&mut self, proxies_json: &str) -> Result<(), JsValue> {
        let residential_proxies: Vec<Proxy> = serde_json::from_str(proxies_json)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let mut proxies = self.proxies.lock().unwrap();
        proxies.extend(residential_proxies);
        Ok(())
    }

    pub fn get_next_proxy(&self) -> Option<String> {
        let mut proxies = self.proxies.lock().unwrap();
        if proxies.is_empty() {
            return None;
        }

        let proxy = match self.rotation_strategy {
            RotationStrategy::RoundRobin => {
                let mut index = self.current_index.lock().unwrap();
                let proxy = &mut proxies[*index];
                *index = (*index + 1) % proxies.len();
                proxy
            },
            RotationStrategy::Random => {
                let mut rng = thread_rng();
                proxies.choose_mut(&mut rng)?
            },
            RotationStrategy::LeastUsed => {
                proxies.iter_mut()
                    .min_by_key(|p| p.last_used)?
            },
            RotationStrategy::HighestSuccessRate => {
                proxies.iter_mut()
                    .max_by(|a, b| a.success_rate.partial_cmp(&b.success_rate).unwrap())?
            },
            RotationStrategy::ByCountry(ref country) => {
                proxies.iter_mut()
                    .filter(|p| p.country.as_ref() == Some(country))
                    .min_by_key(|p| p.last_used)?
            },
        };

        proxy.last_used = js_sys::Date::now() as u64;

        let auth = if let (Some(user), Some(pass)) = (&proxy.username, &proxy.password) {
            format!("{}:{}@", user, pass)
        } else {
            String::new()
        };

        Some(format!("{}://{}{}:{}",
            match proxy.protocol {
                ProxyProtocol::Http => "http",
                ProxyProtocol::Https => "https",
                ProxyProtocol::Socks5 => "socks5",
            },
            auth,
            proxy.host,
            proxy.port
        ))
    }

    pub fn mark_proxy_failed(&mut self, proxy_url: &str) {
        let mut proxies = self.proxies.lock().unwrap();

        if let Some(proxy) = proxies.iter_mut().find(|p| {
            let auth = if let (Some(user), Some(pass)) = (&p.username, &p.password) {
                format!("{}:{}@", user, pass)
            } else {
                String::new()
            };
            let url = format!("{}://{}{}:{}",
                match p.protocol {
                    ProxyProtocol::Http => "http",
                    ProxyProtocol::Https => "https",
                    ProxyProtocol::Socks5 => "socks5",
                },
                auth,
                p.host,
                p.port
            );
            url == proxy_url
        }) {
            proxy.failures += 1;
            proxy.success_rate = proxy.success_rate * 0.9; // Decay success rate

            if proxy.failures >= self.max_failures {
                let failed_proxy = proxy.clone();
                let mut failed = self.failed_proxies.lock().unwrap();
                failed.push_back(failed_proxy);

                // Remove from active proxies
                proxies.retain(|p| p.host != proxy.host || p.port != proxy.port);
            }
        }
    }

    pub fn mark_proxy_success(&mut self, proxy_url: &str) {
        let mut proxies = self.proxies.lock().unwrap();

        if let Some(proxy) = proxies.iter_mut().find(|p| {
            let auth = if let (Some(user), Some(pass)) = (&p.username, &p.password) {
                format!("{}:{}@", user, pass)
            } else {
                String::new()
            };
            let url = format!("{}://{}{}:{}",
                match p.protocol {
                    ProxyProtocol::Http => "http",
                    ProxyProtocol::Https => "https",
                    ProxyProtocol::Socks5 => "socks5",
                },
                auth,
                p.host,
                p.port
            );
            url == proxy_url
        }) {
            proxy.failures = 0;
            proxy.success_rate = (proxy.success_rate * 0.9) + 0.1; // Improve success rate
        }
    }

    pub fn get_active_proxy_count(&self) -> usize {
        self.proxies.lock().unwrap().len()
    }

    pub fn get_failed_proxy_count(&self) -> usize {
        self.failed_proxies.lock().unwrap().len()
    }

    pub fn rehabilitate_failed_proxies(&mut self) {
        let mut failed = self.failed_proxies.lock().unwrap();
        let mut proxies = self.proxies.lock().unwrap();

        while let Some(mut proxy) = failed.pop_front() {
            proxy.failures = 0;
            proxy.success_rate = 0.5; // Give it another chance
            proxies.push(proxy);
        }
    }

    pub fn set_rotation_strategy(&mut self, strategy: &str) {
        self.rotation_strategy = match strategy {
            "round_robin" => RotationStrategy::RoundRobin,
            "random" => RotationStrategy::Random,
            "least_used" => RotationStrategy::LeastUsed,
            "highest_success" => RotationStrategy::HighestSuccessRate,
            _ => RotationStrategy::Random,
        };
    }
}

// TLS Fingerprint Randomization
#[derive(Debug, Clone)]
pub struct TlsFingerprint {
    pub ja3_hash: String,
    pub ciphers: Vec<String>,
    pub extensions: Vec<u16>,
    pub curves: Vec<String>,
    pub points: Vec<u8>,
}

impl TlsFingerprint {
    pub fn chrome() -> Self {
        TlsFingerprint {
            ja3_hash: String::from("771,4865-4866-4867-49195-49199-49196-49200-52393-52392"),
            ciphers: vec![
                "TLS_AES_128_GCM_SHA256".to_string(),
                "TLS_AES_256_GCM_SHA384".to_string(),
                "TLS_CHACHA20_POLY1305_SHA256".to_string(),
            ],
            extensions: vec![0, 23, 65281, 10, 11, 35, 16, 5, 13, 18, 51, 45, 43, 27, 21],
            curves: vec!["x25519".to_string(), "secp256r1".to_string(), "secp384r1".to_string()],
            points: vec![0],
        }
    }

    pub fn firefox() -> Self {
        TlsFingerprint {
            ja3_hash: String::from("771,4865-4867-4866-49195-49199-52393-52392-49196-49200"),
            ciphers: vec![
                "TLS_AES_128_GCM_SHA256".to_string(),
                "TLS_CHACHA20_POLY1305_SHA256".to_string(),
                "TLS_AES_256_GCM_SHA384".to_string(),
            ],
            extensions: vec![0, 23, 65281, 10, 11, 16, 5, 13, 18, 51, 45, 43, 27, 21, 35],
            curves: vec!["x25519".to_string(), "secp256r1".to_string(), "secp384r1".to_string()],
            points: vec![0, 1, 2],
        }
    }

    pub fn safari() -> Self {
        TlsFingerprint {
            ja3_hash: String::from("771,4865-4866-4867-49196-49195-52393"),
            ciphers: vec![
                "TLS_AES_128_GCM_SHA256".to_string(),
                "TLS_AES_256_GCM_SHA384".to_string(),
                "TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384".to_string(),
            ],
            extensions: vec![65281, 0, 23, 13, 5, 18, 16, 11, 10, 35, 51, 43, 45],
            curves: vec!["x25519".to_string(), "secp256r1".to_string(), "secp384r1".to_string(), "secp521r1".to_string()],
            points: vec![0],
        }
    }

    pub fn random() -> Self {
        let fingerprints = vec![Self::chrome(), Self::firefox(), Self::safari()];
        let mut rng = thread_rng();
        fingerprints.choose(&mut rng).unwrap().clone()
    }
}