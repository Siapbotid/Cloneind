use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub group_id: Option<String>,
    pub notes: String,
    pub status: String,
    pub browser_type: String,
    pub startup_urls: Vec<String>,
    pub user_data_dir: String,
    pub proxy_id: Option<String>,
    pub is_locked: bool,
    pub is_deleted: bool,
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_opened_at: Option<i64>,
    // Joined data
    pub tags: Vec<String>,
    pub group_name: Option<String>,
    pub proxy_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateProfileRequest {
    pub name: String,
    pub group_id: Option<String>,
    pub notes: Option<String>,
    pub startup_urls: Option<Vec<String>>,
    pub proxy_id: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateProfileRequest {
    pub name: Option<String>,
    pub group_id: Option<String>,
    pub notes: Option<String>,
    pub startup_urls: Option<Vec<String>>,
    pub proxy_id: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Fingerprint {
    pub id: String,
    pub profile_id: String,
    pub user_agent: String,
    pub platform: String,
    pub language: String,
    pub languages: Vec<String>,
    pub hardware_concurrency: i32,
    pub device_memory: i32,
    pub screen_width: i32,
    pub screen_height: i32,
    pub color_depth: i32,
    pub pixel_ratio: f64,
    pub timezone: String,
    pub timezone_offset: i32,
    pub webgl_vendor: String,
    pub webgl_renderer: String,
    pub canvas_noise_seed: f64,
    pub webgl_noise_seed: f64,
    pub audio_noise_seed: f64,
    pub client_rects_noise_seed: f64,
    pub webrtc_mode: String,
    pub fonts: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub color: String,
    pub sort_order: i32,
    pub created_at: i64,
    pub profile_count: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Proxy {
    pub id: String,
    pub name: String,
    pub proxy_type: String,
    pub host: String,
    pub port: i32,
    pub username: String,
    pub password: String,
    pub country: String,
    pub status: String,
    pub latency_ms: Option<i32>,
    pub last_checked_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateProxyRequest {
    pub name: Option<String>,
    pub proxy_type: String,
    pub host: String,
    pub port: i32,
    pub username: Option<String>,
    pub password: Option<String>,
    pub country: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppStats {
    pub total_profiles: i32,
    pub running_profiles: i32,
    pub error_profiles: i32,
    pub total_proxies: i32,
    pub alive_proxies: i32,
    pub total_groups: i32,
}
