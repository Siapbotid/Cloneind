use crate::models::Fingerprint;
use rand::Rng;
use uuid::Uuid;

/// User-Agent pool — last 5 Chrome stable versions for Win10/11/macOS
const USER_AGENTS: &[&str] = &[
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/121.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/119.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/121.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36",
];

const SCREENS: &[(i32, i32)] = &[
    (1920, 1080),
    (1366, 768),
    (2560, 1440),
    (1536, 864),
    (1440, 900),
    (1280, 720),
    (1680, 1050),
    (3840, 2160),
];

const WEBGL_COMBOS: &[(&str, &str)] = &[
    ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) UHD Graphics 630, OpenGL 4.5)"),
    ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) UHD Graphics 770, OpenGL 4.5)"),
    ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) Iris(R) Xe Graphics, OpenGL 4.5)"),
    ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 SUPER, OpenGL 4.5)"),
    ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060, OpenGL 4.5)"),
    ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 4070, OpenGL 4.5)"),
    ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 580, OpenGL 4.5)"),
    ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 6700 XT, OpenGL 4.5)"),
    ("Apple", "Apple GPU"),
    ("Apple", "Apple M1"),
    ("Apple", "Apple M2"),
];

const TIMEZONES: &[(&str, i32)] = &[
    ("America/New_York", -300),
    ("America/Chicago", -360),
    ("America/Denver", -420),
    ("America/Los_Angeles", -480),
    ("Europe/London", 0),
    ("Europe/Paris", 60),
    ("Europe/Berlin", 60),
    ("Asia/Tokyo", 540),
    ("Asia/Shanghai", 480),
    ("Asia/Jakarta", 420),
    ("Asia/Singapore", 480),
    ("Australia/Sydney", 660),
];

const CPU_CORES: &[i32] = &[2, 4, 4, 4, 6, 8, 8, 12, 16];
const RAM_VALUES: &[i32] = &[4, 4, 8, 8, 8, 16, 16, 32];

const WIN10_FONTS: &[&str] = &[
    "Arial", "Arial Black", "Calibri", "Cambria", "Consolas", "Courier New",
    "Georgia", "Impact", "Lucida Console", "Microsoft Sans Serif",
    "Palatino Linotype", "Segoe UI", "Tahoma", "Times New Roman",
    "Trebuchet MS", "Verdana", "Comic Sans MS", "Garamond",
    "Book Antiqua", "Century Gothic", "Franklin Gothic Medium",
];

pub fn generate_random_fingerprint(profile_id: &str) -> Fingerprint {
    let mut rng = rand::thread_rng();

    let ua_idx = rng.gen_range(0..USER_AGENTS.len());
    let user_agent = USER_AGENTS[ua_idx].to_string();
    let is_mac = user_agent.contains("Macintosh");

    let platform = if is_mac {
        "MacIntel".to_string()
    } else {
        "Win32".to_string()
    };

    let screen_idx = rng.gen_range(0..SCREENS.len());
    let (screen_width, screen_height) = SCREENS[screen_idx];

    let webgl_idx = if is_mac {
        rng.gen_range(8..WEBGL_COMBOS.len()) // Apple GPUs
    } else {
        rng.gen_range(0..8) // Intel/NVIDIA/AMD
    };
    let (webgl_vendor, webgl_renderer) = WEBGL_COMBOS[webgl_idx];

    let tz_idx = rng.gen_range(0..TIMEZONES.len());
    let (timezone, timezone_offset) = TIMEZONES[tz_idx];

    let cores = CPU_CORES[rng.gen_range(0..CPU_CORES.len())];
    let ram = RAM_VALUES[rng.gen_range(0..RAM_VALUES.len())];

    // Select random subset of fonts (30-60)
    let num_fonts = rng.gen_range(30..=50).min(WIN10_FONTS.len());
    let mut font_indices: Vec<usize> = (0..WIN10_FONTS.len()).collect();
    for i in (1..font_indices.len()).rev() {
        let j = rng.gen_range(0..=i);
        font_indices.swap(i, j);
    }
    let fonts: Vec<String> = font_indices[..num_fonts]
        .iter()
        .map(|&i| WIN10_FONTS[i].to_string())
        .collect();

    Fingerprint {
        id: Uuid::new_v4().to_string(),
        profile_id: profile_id.to_string(),
        user_agent,
        platform,
        language: "en-US".to_string(),
        languages: vec!["en-US".to_string(), "en".to_string()],
        hardware_concurrency: cores,
        device_memory: ram,
        screen_width,
        screen_height,
        color_depth: 24,
        pixel_ratio: 1.0,
        timezone: timezone.to_string(),
        timezone_offset,
        webgl_vendor: webgl_vendor.to_string(),
        webgl_renderer: webgl_renderer.to_string(),
        canvas_noise_seed: rng.gen::<f64>(),
        webgl_noise_seed: rng.gen::<f64>(),
        audio_noise_seed: rng.gen::<f64>(),
        client_rects_noise_seed: rng.gen::<f64>(),
        webrtc_mode: "disabled".to_string(),
        fonts,
    }
}
