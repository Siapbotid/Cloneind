use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Database {
    pub conn: Mutex<Connection>,
}

impl Database {
    pub fn new(app_data_dir: &PathBuf) -> Result<Self, String> {
        let db_dir = app_data_dir.join("data");
        fs::create_dir_all(&db_dir).map_err(|e| format!("Failed to create data dir: {}", e))?;

        let db_path = db_dir.join("cloneind.db");
        let conn =
            Connection::open(&db_path).map_err(|e| format!("Failed to open database: {}", e))?;

        // Enable WAL mode for better performance
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
            .map_err(|e| format!("Failed to set pragmas: {}", e))?;

        let db = Database {
            conn: Mutex::new(conn),
        };
        db.run_migrations()?;
        Ok(db)
    }

    fn run_migrations(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| format!("Lock error: {}", e))?;

        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                group_id TEXT,
                notes TEXT DEFAULT '',
                status TEXT DEFAULT 'idle' CHECK(status IN ('idle', 'running', 'error')),
                browser_type TEXT DEFAULT 'chromium',
                startup_urls TEXT DEFAULT '[]',
                user_data_dir TEXT DEFAULT '',
                proxy_id TEXT,
                is_locked INTEGER DEFAULT 0,
                is_deleted INTEGER DEFAULT 0,
                deleted_at INTEGER,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                last_opened_at INTEGER,
                FOREIGN KEY (group_id) REFERENCES groups(id) ON DELETE SET NULL,
                FOREIGN KEY (proxy_id) REFERENCES proxies(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS fingerprints (
                id TEXT PRIMARY KEY,
                profile_id TEXT NOT NULL UNIQUE,
                user_agent TEXT NOT NULL,
                platform TEXT DEFAULT 'Win32',
                language TEXT DEFAULT 'en-US',
                languages TEXT DEFAULT '[\"en-US\",\"en\"]',
                hardware_concurrency INTEGER DEFAULT 4,
                device_memory INTEGER DEFAULT 8,
                screen_width INTEGER DEFAULT 1920,
                screen_height INTEGER DEFAULT 1080,
                color_depth INTEGER DEFAULT 24,
                pixel_ratio REAL DEFAULT 1.0,
                timezone TEXT DEFAULT 'America/New_York',
                timezone_offset INTEGER DEFAULT -300,
                webgl_vendor TEXT DEFAULT 'Google Inc. (Intel)',
                webgl_renderer TEXT DEFAULT 'ANGLE (Intel, Intel(R) UHD Graphics 630, OpenGL 4.5)',
                canvas_noise_seed REAL DEFAULT 0.0,
                webgl_noise_seed REAL DEFAULT 0.0,
                audio_noise_seed REAL DEFAULT 0.0,
                client_rects_noise_seed REAL DEFAULT 0.0,
                webrtc_mode TEXT DEFAULT 'disabled',
                fonts TEXT DEFAULT '[]',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS groups (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                color TEXT DEFAULT '#6366F1',
                sort_order INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tags (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                color TEXT DEFAULT '#6366F1',
                created_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS profile_tags (
                profile_id TEXT NOT NULL,
                tag_id TEXT NOT NULL,
                PRIMARY KEY (profile_id, tag_id),
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE,
                FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS proxies (
                id TEXT PRIMARY KEY,
                name TEXT DEFAULT '',
                proxy_type TEXT NOT NULL CHECK(proxy_type IN ('http', 'https', 'socks4', 'socks5')),
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                username TEXT DEFAULT '',
                password TEXT DEFAULT '',
                country TEXT DEFAULT '',
                status TEXT DEFAULT 'unchecked' CHECK(status IN ('unchecked', 'alive', 'dead', 'slow')),
                latency_ms INTEGER,
                last_checked_at INTEGER,
                created_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            -- Default settings
            INSERT OR IGNORE INTO settings (key, value) VALUES ('language', 'en');
            INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'dark');
            INSERT OR IGNORE INTO settings (key, value) VALUES ('sidebar_expanded', 'true');
            INSERT OR IGNORE INTO settings (key, value) VALUES ('default_view_mode', 'grid');
            INSERT OR IGNORE INTO settings (key, value) VALUES ('auto_launch', 'false');
            INSERT OR IGNORE INTO settings (key, value) VALUES ('minimize_to_tray', 'true');

            -- Indexes
            CREATE INDEX IF NOT EXISTS idx_profiles_group ON profiles(group_id);
            CREATE INDEX IF NOT EXISTS idx_profiles_status ON profiles(status);
            CREATE INDEX IF NOT EXISTS idx_profiles_deleted ON profiles(is_deleted);
            CREATE INDEX IF NOT EXISTS idx_fingerprints_profile ON fingerprints(profile_id);
            CREATE INDEX IF NOT EXISTS idx_proxies_status ON proxies(status);
            ",
        )
        .map_err(|e| format!("Migration failed: {}", e))?;

        Ok(())
    }
}
