use crate::db::Database;
use crate::fingerprint;
use crate::models::*;
use tauri::State;
use uuid::Uuid;

// ==================== PROFILE COMMANDS ====================

#[tauri::command]
pub fn create_profile(
    db: State<'_, Database>,
    request: CreateProfileRequest,
) -> Result<Profile, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    let startup_urls_json =
        serde_json::to_string(&request.startup_urls.unwrap_or_default()).unwrap();

    conn.execute(
        "INSERT INTO profiles (id, name, group_id, notes, status, browser_type, startup_urls, user_data_dir, proxy_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'idle', 'chromium', ?5, '', ?6, ?7, ?7)",
        rusqlite::params![
            id,
            request.name,
            request.group_id,
            request.notes.unwrap_or_default(),
            startup_urls_json,
            request.proxy_id,
            now,
        ],
    )
    .map_err(|e| format!("Failed to create profile: {}", e))?;

    // Generate fingerprint for the new profile
    let fp = fingerprint::generate_random_fingerprint(&id);
    let languages_json = serde_json::to_string(&fp.languages).unwrap();
    let fonts_json = serde_json::to_string(&fp.fonts).unwrap();

    conn.execute(
        "INSERT INTO fingerprints (id, profile_id, user_agent, platform, language, languages, hardware_concurrency, device_memory, screen_width, screen_height, color_depth, pixel_ratio, timezone, timezone_offset, webgl_vendor, webgl_renderer, canvas_noise_seed, webgl_noise_seed, audio_noise_seed, client_rects_noise_seed, webrtc_mode, fonts, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?23)",
        rusqlite::params![
            Uuid::new_v4().to_string(),
            id,
            fp.user_agent,
            fp.platform,
            fp.language,
            languages_json,
            fp.hardware_concurrency,
            fp.device_memory,
            fp.screen_width,
            fp.screen_height,
            fp.color_depth,
            fp.pixel_ratio,
            fp.timezone,
            fp.timezone_offset,
            fp.webgl_vendor,
            fp.webgl_renderer,
            fp.canvas_noise_seed,
            fp.webgl_noise_seed,
            fp.audio_noise_seed,
            fp.client_rects_noise_seed,
            fp.webrtc_mode,
            fonts_json,
            now,
        ],
    )
    .map_err(|e| format!("Failed to create fingerprint: {}", e))?;

    // Handle tags
    if let Some(tags) = request.tags {
        for tag_name in tags {
            let tag_id = ensure_tag(&conn, &tag_name)?;
            conn.execute(
                "INSERT OR IGNORE INTO profile_tags (profile_id, tag_id) VALUES (?1, ?2)",
                rusqlite::params![id, tag_id],
            )
            .map_err(|e| format!("Failed to add tag: {}", e))?;
        }
    }

    get_profile_by_id(&conn, &id)
}

#[tauri::command]
pub fn list_profiles(db: State<'_, Database>) -> Result<Vec<Profile>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.name, p.group_id, p.notes, p.status, p.browser_type, p.startup_urls,
                    p.user_data_dir, p.proxy_id, p.is_locked, p.is_deleted, p.deleted_at,
                    p.created_at, p.updated_at, p.last_opened_at,
                    g.name as group_name, pr.name as proxy_name
             FROM profiles p
             LEFT JOIN groups g ON p.group_id = g.id
             LEFT JOIN proxies pr ON p.proxy_id = pr.id
             WHERE p.is_deleted = 0
             ORDER BY p.created_at DESC",
        )
        .map_err(|e| format!("Query failed: {}", e))?;

    let profiles = stmt
        .query_map([], |row| {
            let startup_urls_str: String = row.get(6)?;
            let startup_urls: Vec<String> =
                serde_json::from_str(&startup_urls_str).unwrap_or_default();

            Ok(Profile {
                id: row.get(0)?,
                name: row.get(1)?,
                group_id: row.get(2)?,
                notes: row.get(3)?,
                status: row.get(4)?,
                browser_type: row.get(5)?,
                startup_urls,
                user_data_dir: row.get(7)?,
                proxy_id: row.get(8)?,
                is_locked: row.get::<_, i32>(9)? != 0,
                is_deleted: row.get::<_, i32>(10)? != 0,
                deleted_at: row.get(11)?,
                created_at: row.get(12)?,
                updated_at: row.get(13)?,
                last_opened_at: row.get(14)?,
                tags: vec![],
                group_name: row.get(15)?,
                proxy_name: row.get(16)?,
            })
        })
        .map_err(|e| format!("Query map failed: {}", e))?;

    let mut result: Vec<Profile> = Vec::new();
    for profile in profiles {
        let mut p = profile.map_err(|e| format!("Row error: {}", e))?;
        p.tags = get_profile_tags(&conn, &p.id)?;
        result.push(p);
    }

    Ok(result)
}

#[tauri::command]
pub fn update_profile(
    db: State<'_, Database>,
    id: String,
    request: UpdateProfileRequest,
) -> Result<Profile, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().timestamp_millis();

    if let Some(name) = &request.name {
        conn.execute(
            "UPDATE profiles SET name = ?1, updated_at = ?2 WHERE id = ?3",
            rusqlite::params![name, now, id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(group_id) = &request.group_id {
        let gid: Option<&str> = if group_id.is_empty() {
            None
        } else {
            Some(group_id.as_str())
        };
        conn.execute(
            "UPDATE profiles SET group_id = ?1, updated_at = ?2 WHERE id = ?3",
            rusqlite::params![gid, now, id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(notes) = &request.notes {
        conn.execute(
            "UPDATE profiles SET notes = ?1, updated_at = ?2 WHERE id = ?3",
            rusqlite::params![notes, now, id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(proxy_id) = &request.proxy_id {
        let pid: Option<&str> = if proxy_id.is_empty() {
            None
        } else {
            Some(proxy_id.as_str())
        };
        conn.execute(
            "UPDATE profiles SET proxy_id = ?1, updated_at = ?2 WHERE id = ?3",
            rusqlite::params![pid, now, id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(tags) = &request.tags {
        conn.execute(
            "DELETE FROM profile_tags WHERE profile_id = ?1",
            rusqlite::params![id],
        )
        .map_err(|e| e.to_string())?;
        for tag_name in tags {
            let tag_id = ensure_tag(&conn, tag_name)?;
            conn.execute(
                "INSERT OR IGNORE INTO profile_tags (profile_id, tag_id) VALUES (?1, ?2)",
                rusqlite::params![id, tag_id],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    get_profile_by_id(&conn, &id)
}

#[tauri::command]
pub fn delete_profile(db: State<'_, Database>, id: String) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().timestamp_millis();
    conn.execute(
        "UPDATE profiles SET is_deleted = 1, deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
        rusqlite::params![now, id],
    )
    .map_err(|e| format!("Failed to delete: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn restore_profile(db: State<'_, Database>, id: String) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().timestamp_millis();
    conn.execute(
        "UPDATE profiles SET is_deleted = 0, deleted_at = NULL, updated_at = ?1 WHERE id = ?2",
        rusqlite::params![now, id],
    )
    .map_err(|e| format!("Failed to restore: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn clone_profile(db: State<'_, Database>, id: String) -> Result<Profile, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let source = get_profile_by_id(&conn, &id)?;
    let new_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    let startup_urls_json = serde_json::to_string(&source.startup_urls).unwrap();

    conn.execute(
        "INSERT INTO profiles (id, name, group_id, notes, status, browser_type, startup_urls, user_data_dir, proxy_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'idle', ?5, ?6, '', ?7, ?8, ?8)",
        rusqlite::params![
            new_id,
            format!("{} (Copy)", source.name),
            source.group_id,
            source.notes,
            source.browser_type,
            startup_urls_json,
            source.proxy_id,
            now,
        ],
    )
    .map_err(|e| format!("Failed to clone: {}", e))?;

    // Clone fingerprint with new noise seeds
    let fp = fingerprint::generate_random_fingerprint(&new_id);
    let languages_json = serde_json::to_string(&fp.languages).unwrap();
    let fonts_json = serde_json::to_string(&fp.fonts).unwrap();

    conn.execute(
        "INSERT INTO fingerprints (id, profile_id, user_agent, platform, language, languages, hardware_concurrency, device_memory, screen_width, screen_height, color_depth, pixel_ratio, timezone, timezone_offset, webgl_vendor, webgl_renderer, canvas_noise_seed, webgl_noise_seed, audio_noise_seed, client_rects_noise_seed, webrtc_mode, fonts, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?23)",
        rusqlite::params![
            Uuid::new_v4().to_string(), new_id,
            fp.user_agent, fp.platform, fp.language, languages_json,
            fp.hardware_concurrency, fp.device_memory, fp.screen_width, fp.screen_height,
            fp.color_depth, fp.pixel_ratio, fp.timezone, fp.timezone_offset,
            fp.webgl_vendor, fp.webgl_renderer,
            fp.canvas_noise_seed, fp.webgl_noise_seed, fp.audio_noise_seed, fp.client_rects_noise_seed,
            fp.webrtc_mode, fonts_json, now,
        ],
    ).map_err(|e| format!("Failed to clone fingerprint: {}", e))?;

    // Clone tags
    for tag in &source.tags {
        let tag_id = ensure_tag(&conn, tag)?;
        conn.execute(
            "INSERT OR IGNORE INTO profile_tags (profile_id, tag_id) VALUES (?1, ?2)",
            rusqlite::params![new_id, tag_id],
        )
        .map_err(|e| e.to_string())?;
    }

    get_profile_by_id(&conn, &new_id)
}

#[tauri::command]
pub fn get_trash_profiles(db: State<'_, Database>) -> Result<Vec<Profile>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.name, p.group_id, p.notes, p.status, p.browser_type, p.startup_urls,
                    p.user_data_dir, p.proxy_id, p.is_locked, p.is_deleted, p.deleted_at,
                    p.created_at, p.updated_at, p.last_opened_at,
                    g.name as group_name, pr.name as proxy_name
             FROM profiles p
             LEFT JOIN groups g ON p.group_id = g.id
             LEFT JOIN proxies pr ON p.proxy_id = pr.id
             WHERE p.is_deleted = 1
             ORDER BY p.deleted_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let profiles = stmt
        .query_map([], |row| {
            let startup_urls_str: String = row.get(6)?;
            Ok(Profile {
                id: row.get(0)?,
                name: row.get(1)?,
                group_id: row.get(2)?,
                notes: row.get(3)?,
                status: row.get(4)?,
                browser_type: row.get(5)?,
                startup_urls: serde_json::from_str(&startup_urls_str).unwrap_or_default(),
                user_data_dir: row.get(7)?,
                proxy_id: row.get(8)?,
                is_locked: row.get::<_, i32>(9)? != 0,
                is_deleted: true,
                deleted_at: row.get(11)?,
                created_at: row.get(12)?,
                updated_at: row.get(13)?,
                last_opened_at: row.get(14)?,
                tags: vec![],
                group_name: row.get(15)?,
                proxy_name: row.get(16)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for p in profiles {
        result.push(p.map_err(|e| e.to_string())?);
    }
    Ok(result)
}

// ==================== GROUP COMMANDS ====================

#[tauri::command]
pub fn create_group(db: State<'_, Database>, name: String, color: String) -> Result<Group, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    conn.execute(
        "INSERT INTO groups (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![id, name, color, now],
    )
    .map_err(|e| e.to_string())?;

    Ok(Group {
        id,
        name,
        color,
        sort_order: 0,
        created_at: now,
        profile_count: Some(0),
    })
}

#[tauri::command]
pub fn list_groups(db: State<'_, Database>) -> Result<Vec<Group>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT g.id, g.name, g.color, g.sort_order, g.created_at,
                    (SELECT COUNT(*) FROM profiles p WHERE p.group_id = g.id AND p.is_deleted = 0) as profile_count
             FROM groups g ORDER BY g.sort_order, g.name",
        )
        .map_err(|e| e.to_string())?;

    let groups = stmt
        .query_map([], |row| {
            Ok(Group {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                sort_order: row.get(3)?,
                created_at: row.get(4)?,
                profile_count: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    groups
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_group(db: State<'_, Database>, id: String) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM groups WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ==================== PROXY COMMANDS ====================

#[tauri::command]
pub fn create_proxy(
    db: State<'_, Database>,
    request: CreateProxyRequest,
) -> Result<Proxy, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp_millis();

    conn.execute(
        "INSERT INTO proxies (id, name, proxy_type, host, port, username, password, country, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        rusqlite::params![
            id,
            request.name.unwrap_or_default(),
            request.proxy_type,
            request.host,
            request.port,
            request.username.unwrap_or_default(),
            request.password.unwrap_or_default(),
            request.country.unwrap_or_default(),
            now,
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(Proxy {
        id,
        name: request.name.unwrap_or_default(),
        proxy_type: request.proxy_type,
        host: request.host,
        port: request.port,
        username: request.username.unwrap_or_default(),
        password: request.password.unwrap_or_default(),
        country: request.country.unwrap_or_default(),
        status: "unchecked".to_string(),
        latency_ms: None,
        last_checked_at: None,
        created_at: now,
    })
}

#[tauri::command]
pub fn list_proxies(db: State<'_, Database>) -> Result<Vec<Proxy>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, proxy_type, host, port, username, password, country, status, latency_ms, last_checked_at, created_at FROM proxies ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;

    let proxies = stmt
        .query_map([], |row| {
            Ok(Proxy {
                id: row.get(0)?,
                name: row.get(1)?,
                proxy_type: row.get(2)?,
                host: row.get(3)?,
                port: row.get(4)?,
                username: row.get(5)?,
                password: row.get(6)?,
                country: row.get(7)?,
                status: row.get(8)?,
                latency_ms: row.get(9)?,
                last_checked_at: row.get(10)?,
                created_at: row.get(11)?,
            })
        })
        .map_err(|e| e.to_string())?;

    proxies
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_proxy(db: State<'_, Database>, id: String) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM proxies WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ==================== STATS COMMAND ====================

#[tauri::command]
pub fn get_stats(db: State<'_, Database>) -> Result<AppStats, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let total_profiles: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM profiles WHERE is_deleted = 0",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let running_profiles: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM profiles WHERE status = 'running' AND is_deleted = 0",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let error_profiles: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM profiles WHERE status = 'error' AND is_deleted = 0",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let total_proxies: i32 = conn
        .query_row("SELECT COUNT(*) FROM proxies", [], |r| r.get(0))
        .unwrap_or(0);
    let alive_proxies: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM proxies WHERE status = 'alive'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let total_groups: i32 = conn
        .query_row("SELECT COUNT(*) FROM groups", [], |r| r.get(0))
        .unwrap_or(0);

    Ok(AppStats {
        total_profiles,
        running_profiles,
        error_profiles,
        total_proxies,
        alive_proxies,
        total_groups,
    })
}

// ==================== HELPER FUNCTIONS ====================

fn get_profile_by_id(
    conn: &rusqlite::Connection,
    id: &str,
) -> Result<Profile, String> {
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.name, p.group_id, p.notes, p.status, p.browser_type, p.startup_urls,
                    p.user_data_dir, p.proxy_id, p.is_locked, p.is_deleted, p.deleted_at,
                    p.created_at, p.updated_at, p.last_opened_at,
                    g.name, pr.name
             FROM profiles p
             LEFT JOIN groups g ON p.group_id = g.id
             LEFT JOIN proxies pr ON p.proxy_id = pr.id
             WHERE p.id = ?1",
        )
        .map_err(|e| e.to_string())?;

    let mut profile = stmt
        .query_row(rusqlite::params![id], |row| {
            let startup_urls_str: String = row.get(6)?;
            Ok(Profile {
                id: row.get(0)?,
                name: row.get(1)?,
                group_id: row.get(2)?,
                notes: row.get(3)?,
                status: row.get(4)?,
                browser_type: row.get(5)?,
                startup_urls: serde_json::from_str(&startup_urls_str).unwrap_or_default(),
                user_data_dir: row.get(7)?,
                proxy_id: row.get(8)?,
                is_locked: row.get::<_, i32>(9)? != 0,
                is_deleted: row.get::<_, i32>(10)? != 0,
                deleted_at: row.get(11)?,
                created_at: row.get(12)?,
                updated_at: row.get(13)?,
                last_opened_at: row.get(14)?,
                tags: vec![],
                group_name: row.get(15)?,
                proxy_name: row.get(16)?,
            })
        })
        .map_err(|e| format!("Profile not found: {}", e))?;

    profile.tags = get_profile_tags(conn, &profile.id)?;
    Ok(profile)
}

fn get_profile_tags(conn: &rusqlite::Connection, profile_id: &str) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT t.name FROM tags t
             JOIN profile_tags pt ON t.id = pt.tag_id
             WHERE pt.profile_id = ?1",
        )
        .map_err(|e| e.to_string())?;

    let tags = stmt
        .query_map(rusqlite::params![profile_id], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    tags.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

fn ensure_tag(conn: &rusqlite::Connection, name: &str) -> Result<String, String> {
    // Try to find existing tag
    let existing: Option<String> = conn
        .query_row(
            "SELECT id FROM tags WHERE name = ?1",
            rusqlite::params![name],
            |row| row.get(0),
        )
        .ok();

    if let Some(id) = existing {
        return Ok(id);
    }

    // Create new tag
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    conn.execute(
        "INSERT INTO tags (id, name, created_at) VALUES (?1, ?2, ?3)",
        rusqlite::params![id, name, now],
    )
    .map_err(|e| format!("Failed to create tag: {}", e))?;

    Ok(id)
}
