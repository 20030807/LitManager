use chrono::{DateTime, Datelike, Duration, Local, Utc};
use rusqlite::{params, Connection, OptionalExtension, Result as SqlResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub color: String,
    pub sort_order: i64,
    pub count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub paper_id: String,
    pub name: String,
    pub kind: String,
    pub file_path: String,
    pub storage_mode: String,
    pub file_size: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paper {
    pub id: String,
    pub title: String,
    pub authors: String,
    pub year: Option<i32>,
    pub venue: String,
    pub file_path: String,
    pub storage_mode: String,
    pub file_name: String,
    pub file_size: i64,
    pub page_count: Option<i32>,
    pub is_read: bool,
    pub read_at: Option<String>,
    pub is_starred: bool,
    pub category_id: Option<String>,
    pub tags: String,
    pub note: String,
    pub created_at: String,
    pub updated_at: String,
    pub attachments: Vec<Attachment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    pub total: i64,
    pub unread: i64,
    pub read: i64,
    pub starred: i64,
    pub with_attachments: i64,
    pub with_translation: i64,
}

fn default_bg_opacity() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub storage_mode: String,
    pub lan_enabled: bool,
    pub lan_port: u16,
    pub lan_pin_enabled: bool,
    pub lan_pin: String,
    pub theme: String,
    pub preferred_ip: String,
    #[serde(default = "default_bg_opacity")]
    pub bg_opacity: f32,
    #[serde(default)]
    pub bg_blur: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapData {
    pub papers: Vec<Paper>,
    pub categories: Vec<Category>,
    pub stats: Stats,
    pub settings: Settings,
    pub is_local: bool,
    pub lan_port: u16,
    pub data_dir: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PaperQuery {
    pub view: Option<String>,
    pub category_id: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub date_filter: Option<String>,
}

pub fn parse_tags(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in raw.split([',', '，']) {
        let t = part.trim();
        if t.is_empty() {
            continue;
        }
        if !out.iter().any(|x| x.eq_ignore_ascii_case(t)) {
            out.push(t.to_string());
        }
    }
    out
}

pub fn join_tags(tags: &[String]) -> String {
    tags.join(", ")
}

fn paper_local_date(iso: &str) -> Option<chrono::NaiveDate> {
    DateTime::parse_from_rfc3339(iso)
        .ok()
        .map(|dt| dt.with_timezone(&Local).date_naive())
}

#[derive(Debug, Clone)]
pub struct NewPaper {
    pub id: String,
    pub title: String,
    pub authors: String,
    pub year: Option<i32>,
    pub venue: String,
    pub file_path: String,
    pub storage_mode: String,
    pub file_name: String,
    pub file_size: i64,
    pub page_count: Option<i32>,
    pub category_id: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdatePaper {
    pub title: Option<String>,
    pub authors: Option<String>,
    pub year: Option<Option<i32>>,
    pub venue: Option<String>,
    pub is_read: Option<bool>,
    pub is_starred: Option<bool>,
    pub category_id: Option<Option<String>>,
    pub tags: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewAttachment {
    pub id: String,
    pub paper_id: String,
    pub name: String,
    pub kind: String,
    pub file_path: String,
    pub storage_mode: String,
    pub file_size: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateAttachment {
    pub name: Option<String>,
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateSettings {
    pub storage_mode: Option<String>,
    pub lan_enabled: Option<bool>,
    pub lan_pin_enabled: Option<bool>,
    pub lan_pin: Option<String>,
    pub theme: Option<String>,
    pub preferred_ip: Option<String>,
    pub bg_opacity: Option<f32>,
    pub bg_blur: Option<bool>,
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub fn init_db(data_dir: &Path) -> SqlResult<Connection> {
    let db_path = data_dir.join("library.db");
    let conn = Connection::open(db_path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "cache_size", -1024)?;
    conn.pragma_update(None, "mmap_size", 0)?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS categories (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            color TEXT NOT NULL DEFAULT '#0a84ff',
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS papers (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            authors TEXT NOT NULL DEFAULT '',
            year INTEGER,
            venue TEXT NOT NULL DEFAULT '',
            file_path TEXT NOT NULL,
            storage_mode TEXT NOT NULL DEFAULT 'managed',
            file_name TEXT NOT NULL,
            file_size INTEGER NOT NULL DEFAULT 0,
            page_count INTEGER,
            is_read INTEGER NOT NULL DEFAULT 0,
            read_at TEXT,
            is_starred INTEGER NOT NULL DEFAULT 0,
            category_id TEXT REFERENCES categories(id) ON DELETE SET NULL,
            tags TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS attachments (
            id TEXT PRIMARY KEY,
            paper_id TEXT NOT NULL REFERENCES papers(id) ON DELETE CASCADE,
            name TEXT NOT NULL,
            kind TEXT NOT NULL DEFAULT 'other',
            file_path TEXT NOT NULL,
            storage_mode TEXT NOT NULL DEFAULT 'managed',
            file_size INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_papers_created ON papers(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_papers_read ON papers(is_read);
        CREATE INDEX IF NOT EXISTS idx_papers_cat ON papers(category_id);
        CREATE INDEX IF NOT EXISTS idx_attachments_paper ON attachments(paper_id);
        ",
    )?;

    let defaults = [
        ("storage_mode", "managed"),
        ("lan_enabled", "1"),
        ("lan_port", "17890"),
        ("lan_pin_enabled", "0"),
        ("lan_pin", ""),
        ("theme", "apple-light"),
        ("preferred_ip", ""),
        ("bg_opacity", "1.00"),
        ("bg_blur", "0"),
    ];
    for (k, v) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
            params![k, v],
        )?;
    }

    let migrated_apple: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'migrated_apple_light_v3'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if migrated_apple.is_none() {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('theme', 'apple-light')",
            [],
        )?;
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('migrated_apple_light_v3', '1')",
            [],
        )?;
    }

    let seeded: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'seeded_defaults'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if seeded.is_none() {
        let now = now_iso();
        let cats = [
            ("精读重点", "#0a84ff", 0i64),
            ("待研读", "#5e5ce6", 1i64),
            ("参考背景", "#30d158", 2i64),
        ];
        for (name, color, order) in cats {
            conn.execute(
                "INSERT INTO categories (id, name, color, sort_order, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![Uuid::new_v4().to_string(), name, color, order, now],
            )?;
        }
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('seeded_defaults', '1')",
            [],
        )?;
    }

    Ok(conn)
}

pub fn get_settings(conn: &Connection) -> SqlResult<Settings> {
    let mut map: HashMap<String, String> = HashMap::new();
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (k, v) = row?;
        map.insert(k, v);
    }

    Ok(Settings {
        storage_mode: map
            .get("storage_mode")
            .cloned()
            .unwrap_or_else(|| "managed".to_string()),
        lan_enabled: map.get("lan_enabled").map(|v| v == "1").unwrap_or(true),
        lan_port: map
            .get("lan_port")
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(17890),
        lan_pin_enabled: map.get("lan_pin_enabled").map(|v| v == "1").unwrap_or(false),
        lan_pin: map.get("lan_pin").cloned().unwrap_or_default(),
        theme: map
            .get("theme")
            .cloned()
            .unwrap_or_else(|| "apple-light".to_string()),
        preferred_ip: map.get("preferred_ip").cloned().unwrap_or_default(),
        bg_opacity: map
            .get("bg_opacity")
            .and_then(|v| v.parse::<f32>().ok())
            .map(|v| v.clamp(0.55, 1.0))
            .unwrap_or(1.0),
        bg_blur: map.get("bg_blur").map(|v| v == "1").unwrap_or(false),
    })
}

pub fn update_settings(conn: &Connection, upd: &UpdateSettings) -> SqlResult<Settings> {
    if let Some(ref mode) = upd.storage_mode {
        let val = if mode == "linked" { "linked" } else { "managed" };
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('storage_mode', ?1)",
            params![val],
        )?;
    }
    if let Some(enabled) = upd.lan_enabled {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('lan_enabled', ?1)",
            params![if enabled { "1" } else { "0" }],
        )?;
    }
    if let Some(pin_enabled) = upd.lan_pin_enabled {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('lan_pin_enabled', ?1)",
            params![if pin_enabled { "1" } else { "0" }],
        )?;
    }
    if let Some(ref pin) = upd.lan_pin {
        let clean: String = pin.chars().filter(|c| c.is_ascii_digit()).take(8).collect();
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('lan_pin', ?1)",
            params![clean],
        )?;
    }
    if let Some(ref theme) = upd.theme {
        let allowed = [
            "apple-light",
            "ice-sky",
            "warm-mist",
            "neon-sunset",
            "aurora-night",
            "pure-focus",
        ];
        let val = if allowed.contains(&theme.as_str()) {
            theme.as_str()
        } else {
            "apple-light"
        };
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('theme', ?1)",
            params![val],
        )?;
    }
    if let Some(ref ip) = upd.preferred_ip {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('preferred_ip', ?1)",
            params![ip.trim()],
        )?;
    }
    if let Some(op) = upd.bg_opacity {
        let clamped = op.clamp(0.55, 1.0);
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('bg_opacity', ?1)",
            params![format!("{:.2}", clamped)],
        )?;
    }
    if let Some(blur) = upd.bg_blur {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('bg_blur', ?1)",
            params![if blur { "1" } else { "0" }],
        )?;
    }
    get_settings(conn)
}

pub fn list_categories(conn: &Connection) -> SqlResult<Vec<Category>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.color, c.sort_order, c.created_at,
                (SELECT COUNT(*) FROM papers p WHERE p.category_id = c.id) AS cnt
         FROM categories c
         ORDER BY c.sort_order ASC, c.created_at ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Category {
            id: r.get(0)?,
            name: r.get(1)?,
            color: r.get(2)?,
            sort_order: r.get(3)?,
            created_at: r.get(4)?,
            count: r.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn create_category(conn: &Connection, name: &str, color: Option<&str>) -> SqlResult<Category> {
    let max_order: i64 = conn
        .query_row("SELECT COALESCE(MAX(sort_order), -1) FROM categories", [], |r| r.get(0))
        .unwrap_or(-1);
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let c = color.unwrap_or("#0a84ff");
    conn.execute(
        "INSERT INTO categories (id, name, color, sort_order, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, name.trim(), c, max_order + 1, now],
    )?;
    Ok(Category {
        id,
        name: name.trim().to_string(),
        color: c.to_string(),
        sort_order: max_order + 1,
        count: 0,
        created_at: now,
    })
}

pub fn update_category(
    conn: &Connection,
    id: &str,
    name: Option<&str>,
    color: Option<&str>,
) -> SqlResult<Option<Category>> {
    if let Some(n) = name {
        conn.execute(
            "UPDATE categories SET name = ?1 WHERE id = ?2",
            params![n.trim(), id],
        )?;
    }
    if let Some(c) = color {
        conn.execute(
            "UPDATE categories SET color = ?1 WHERE id = ?2",
            params![c.trim(), id],
        )?;
    }
    let cats = list_categories(conn)?;
    Ok(cats.into_iter().find(|c| c.id == id))
}

pub fn delete_category(conn: &Connection, id: &str) -> SqlResult<bool> {
    let affected = conn.execute("DELETE FROM categories WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

pub fn get_stats(conn: &Connection) -> SqlResult<Stats> {
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM papers", [], |r| r.get(0))?;
    let read: i64 = conn.query_row("SELECT COUNT(*) FROM papers WHERE is_read = 1", [], |r| r.get(0))?;
    let starred: i64 = conn.query_row("SELECT COUNT(*) FROM papers WHERE is_starred = 1", [], |r| r.get(0))?;
    let with_attachments: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT paper_id) FROM attachments",
        [],
        |r| r.get(0),
    )?;
    let with_translation: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT paper_id) FROM attachments WHERE kind = 'translation'",
        [],
        |r| r.get(0),
    )?;
    Ok(Stats {
        total,
        unread: total - read,
        read,
        starred,
        with_attachments,
        with_translation,
    })
}

fn load_attachments_map(conn: &Connection) -> SqlResult<HashMap<String, Vec<Attachment>>> {
    let mut stmt = conn.prepare(
        "SELECT id, paper_id, name, kind, file_path, storage_mode, file_size, created_at
         FROM attachments
         ORDER BY CASE WHEN kind = 'translation' THEN 0 ELSE 1 END, created_at ASC",
    )?;
    let mut map: HashMap<String, Vec<Attachment>> = HashMap::new();
    let rows = stmt.query_map([], |r| {
        Ok(Attachment {
            id: r.get(0)?,
            paper_id: r.get(1)?,
            name: r.get(2)?,
            kind: r.get(3)?,
            file_path: r.get(4)?,
            storage_mode: r.get(5)?,
            file_size: r.get(6)?,
            created_at: r.get(7)?,
        })
    })?;
    for row in rows {
        let att = row?;
        map.entry(att.paper_id.clone()).or_default().push(att);
    }
    Ok(map)
}

pub fn list_papers(conn: &Connection, query: &PaperQuery) -> SqlResult<Vec<Paper>> {
    let mut att_map = load_attachments_map(conn)?;
    let order_sql = match query.sort.as_deref() {
        Some("title") => "p.title COLLATE NOCASE ASC",
        Some("year_desc") => "COALESCE(p.year, 0) DESC, p.created_at DESC",
        Some("year_asc") => "CASE WHEN p.year IS NULL THEN 1 ELSE 0 END ASC, p.year ASC, p.created_at DESC",
        Some("unread_first") => "p.is_read ASC, p.created_at DESC",
        Some("updated") => "p.updated_at DESC",
        _ => "p.created_at DESC",
    };

    let sql = format!(
        "SELECT p.id, p.title, p.authors, p.year, p.venue, p.file_path, p.storage_mode,
                p.file_name, p.file_size, p.page_count, p.is_read, p.read_at, p.is_starred,
                p.category_id, p.tags, p.note, p.created_at, p.updated_at
         FROM papers p
         ORDER BY {}",
        order_sql
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |r| {
        let id: String = r.get(0)?;
        let is_read_int: i64 = r.get(10)?;
        let is_starred_int: i64 = r.get(12)?;
        Ok(Paper {
            id,
            title: r.get(1)?,
            authors: r.get(2)?,
            year: r.get(3)?,
            venue: r.get(4)?,
            file_path: r.get(5)?,
            storage_mode: r.get(6)?,
            file_name: r.get(7)?,
            file_size: r.get(8)?,
            page_count: r.get(9)?,
            is_read: is_read_int != 0,
            read_at: r.get(11)?,
            is_starred: is_starred_int != 0,
            category_id: r.get(13)?,
            tags: r.get(14)?,
            note: r.get(15)?,
            created_at: r.get(16)?,
            updated_at: r.get(17)?,
            attachments: Vec::new(),
        })
    })?;

    let view = query.view.as_deref().unwrap_or("all");
    let cat_filter = query
        .category_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let kw = query
        .q
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());
    let tag_filter = query
        .tag
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let date_filter = query
        .date_filter
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all");
    let today = Local::now().date_naive();

    let mut papers = Vec::new();
    for row in rows {
        let mut p = row?;
        p.attachments = att_map.remove(&p.id).unwrap_or_default();

        match view {
            "unread" if p.is_read => continue,
            "read" if !p.is_read => continue,
            "starred" if !p.is_starred => continue,
            "attachments" if p.attachments.is_empty() => continue,
            "translation" if !p.attachments.iter().any(|a| a.kind == "translation") => continue,
            _ => {}
        }

        if let Some(cid) = cat_filter {
            if p.category_id.as_deref() != Some(cid) {
                continue;
            }
        }

        if let Some(tf) = tag_filter {
            if !parse_tags(&p.tags).iter().any(|t| t.eq_ignore_ascii_case(tf)) {
                continue;
            }
        }

        if let Some(df) = date_filter {
            let matches_date = match df {
                "today" => paper_local_date(&p.created_at) == Some(today),
                "7d" => paper_local_date(&p.created_at)
                    .map(|d| d >= today - Duration::days(6))
                    .unwrap_or(false),
                "30d" => paper_local_date(&p.created_at)
                    .map(|d| d >= today - Duration::days(29))
                    .unwrap_or(false),
                "this_month" => paper_local_date(&p.created_at)
                    .map(|d| d.year() == today.year() && d.month() == today.month())
                    .unwrap_or(false),
                "this_year" => paper_local_date(&p.created_at)
                    .map(|d| d.year() == today.year())
                    .unwrap_or(false),
                "year:unknown" => p.year.is_none(),
                s if s.starts_with("year:") => s
                    .strip_prefix("year:")
                    .and_then(|ys| ys.parse::<i32>().ok())
                    .map(|yr| p.year == Some(yr))
                    .unwrap_or(true),
                _ => true,
            };
            if !matches_date {
                continue;
            }
        }

        if let Some(ref needle) = kw {
            let hit = p.title.to_lowercase().contains(needle)
                || p.authors.to_lowercase().contains(needle)
                || p.venue.to_lowercase().contains(needle)
                || p.tags.to_lowercase().contains(needle)
                || p.note.to_lowercase().contains(needle)
                || p.file_name.to_lowercase().contains(needle)
                || p.year
                    .map(|y| y.to_string().contains(needle))
                    .unwrap_or(false)
                || p.attachments
                    .iter()
                    .any(|a| a.name.to_lowercase().contains(needle));
            if !hit {
                continue;
            }
        }

        papers.push(p);
    }

    Ok(papers)
}

pub fn get_paper(conn: &Connection, id: &str) -> SqlResult<Option<Paper>> {
    let p_opt = conn
        .query_row(
            "SELECT id, title, authors, year, venue, file_path, storage_mode,
                    file_name, file_size, page_count, is_read, read_at, is_starred,
                    category_id, tags, note, created_at, updated_at
             FROM papers WHERE id = ?1",
            params![id],
            |r| {
                let is_read_int: i64 = r.get(10)?;
                let is_starred_int: i64 = r.get(12)?;
                Ok(Paper {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    authors: r.get(2)?,
                    year: r.get(3)?,
                    venue: r.get(4)?,
                    file_path: r.get(5)?,
                    storage_mode: r.get(6)?,
                    file_name: r.get(7)?,
                    file_size: r.get(8)?,
                    page_count: r.get(9)?,
                    is_read: is_read_int != 0,
                    read_at: r.get(11)?,
                    is_starred: is_starred_int != 0,
                    category_id: r.get(13)?,
                    tags: r.get(14)?,
                    note: r.get(15)?,
                    created_at: r.get(16)?,
                    updated_at: r.get(17)?,
                    attachments: Vec::new(),
                })
            },
        )
        .optional()?;

    let Some(mut p) = p_opt else {
        return Ok(None);
    };

    let mut stmt = conn.prepare(
        "SELECT id, paper_id, name, kind, file_path, storage_mode, file_size, created_at
         FROM attachments
         WHERE paper_id = ?1
         ORDER BY CASE WHEN kind = 'translation' THEN 0 ELSE 1 END, created_at ASC",
    )?;
    let atts = stmt
        .query_map(params![id], |r| {
            Ok(Attachment {
                id: r.get(0)?,
                paper_id: r.get(1)?,
                name: r.get(2)?,
                kind: r.get(3)?,
                file_path: r.get(4)?,
                storage_mode: r.get(5)?,
                file_size: r.get(6)?,
                created_at: r.get(7)?,
            })
        })?
        .collect::<SqlResult<Vec<_>>>()?;
    p.attachments = atts;
    Ok(Some(p))
}

pub fn insert_paper(conn: &Connection, np: &NewPaper) -> SqlResult<Paper> {
    let now = now_iso();
    conn.execute(
        "INSERT INTO papers (
            id, title, authors, year, venue, file_path, storage_mode,
            file_name, file_size, page_count, is_read, read_at, is_starred,
            category_id, tags, note, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 0, NULL, 0, ?11, '', '', ?12, ?12)",
        params![
            np.id,
            np.title,
            np.authors,
            np.year,
            np.venue,
            np.file_path,
            np.storage_mode,
            np.file_name,
            np.file_size,
            np.page_count,
            np.category_id,
            now
        ],
    )?;
    Ok(Paper {
        id: np.id.clone(),
        title: np.title.clone(),
        authors: np.authors.clone(),
        year: np.year,
        venue: np.venue.clone(),
        file_path: np.file_path.clone(),
        storage_mode: np.storage_mode.clone(),
        file_name: np.file_name.clone(),
        file_size: np.file_size,
        page_count: np.page_count,
        is_read: false,
        read_at: None,
        is_starred: false,
        category_id: np.category_id.clone(),
        tags: String::new(),
        note: String::new(),
        created_at: now.clone(),
        updated_at: now,
        attachments: Vec::new(),
    })
}

pub fn update_paper(conn: &Connection, id: &str, upd: &UpdatePaper) -> SqlResult<Option<Paper>> {
    let Some(current) = get_paper(conn, id)? else {
        return Ok(None);
    };

    let title = upd.title.clone().unwrap_or(current.title);
    let authors = upd.authors.clone().unwrap_or(current.authors);
    let year = match upd.year {
        Some(y) => y,
        None => current.year,
    };
    let venue = upd.venue.clone().unwrap_or(current.venue);
    let is_read = upd.is_read.unwrap_or(current.is_read);
    let read_at = match upd.is_read {
        Some(true) => Some(current.read_at.unwrap_or_else(now_iso)),
        Some(false) => None,
        None => current.read_at,
    };
    let is_starred = upd.is_starred.unwrap_or(current.is_starred);
    let category_id = match upd.category_id {
        Some(ref c) => c.clone(),
        None => current.category_id,
    };
    let tags = upd.tags.clone().unwrap_or(current.tags);
    let note = upd.note.clone().unwrap_or(current.note);
    let now = now_iso();

    conn.execute(
        "UPDATE papers SET
            title = ?1, authors = ?2, year = ?3, venue = ?4,
            is_read = ?5, read_at = ?6, is_starred = ?7,
            category_id = ?8, tags = ?9, note = ?10, updated_at = ?11
         WHERE id = ?12",
        params![
            title,
            authors,
            year,
            venue,
            if is_read { 1 } else { 0 },
            read_at,
            if is_starred { 1 } else { 0 },
            category_id,
            tags,
            note,
            now,
            id
        ],
    )?;

    get_paper(conn, id)
}

pub fn delete_paper(conn: &Connection, id: &str) -> SqlResult<Option<Paper>> {
    let existing = get_paper(conn, id)?;
    if existing.is_some() {
        conn.execute("DELETE FROM papers WHERE id = ?1", params![id])?;
    }
    Ok(existing)
}

pub fn insert_attachment(conn: &Connection, na: &NewAttachment) -> SqlResult<Attachment> {
    let now = now_iso();
    conn.execute(
        "INSERT INTO attachments (id, paper_id, name, kind, file_path, storage_mode, file_size, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            na.id,
            na.paper_id,
            na.name,
            na.kind,
            na.file_path,
            na.storage_mode,
            na.file_size,
            now
        ],
    )?;
    conn.execute(
        "UPDATE papers SET updated_at = ?1 WHERE id = ?2",
        params![now, na.paper_id],
    )?;
    Ok(Attachment {
        id: na.id.clone(),
        paper_id: na.paper_id.clone(),
        name: na.name.clone(),
        kind: na.kind.clone(),
        file_path: na.file_path.clone(),
        storage_mode: na.storage_mode.clone(),
        file_size: na.file_size,
        created_at: now,
    })
}

pub fn get_attachment(conn: &Connection, id: &str) -> SqlResult<Option<Attachment>> {
    conn.query_row(
        "SELECT id, paper_id, name, kind, file_path, storage_mode, file_size, created_at
         FROM attachments WHERE id = ?1",
        params![id],
        |r| {
            Ok(Attachment {
                id: r.get(0)?,
                paper_id: r.get(1)?,
                name: r.get(2)?,
                kind: r.get(3)?,
                file_path: r.get(4)?,
                storage_mode: r.get(5)?,
                file_size: r.get(6)?,
                created_at: r.get(7)?,
            })
        },
    )
    .optional()
}

pub fn update_attachment(
    conn: &Connection,
    id: &str,
    upd: &UpdateAttachment,
) -> SqlResult<Option<Attachment>> {
    let Some(current) = get_attachment(conn, id)? else {
        return Ok(None);
    };
    let name = upd.name.clone().unwrap_or(current.name);
    let kind = upd.kind.clone().unwrap_or(current.kind);
    let allowed = ["translation", "slides", "notes", "code", "other"];
    let safe_kind = if allowed.contains(&kind.as_str()) {
        kind
    } else {
        "other".to_string()
    };
    conn.execute(
        "UPDATE attachments SET name = ?1, kind = ?2 WHERE id = ?3",
        params![name.trim(), safe_kind, id],
    )?;
    conn.execute(
        "UPDATE papers SET updated_at = ?1 WHERE id = ?2",
        params![now_iso(), current.paper_id],
    )?;
    get_attachment(conn, id)
}

pub fn delete_attachment(conn: &Connection, id: &str) -> SqlResult<Option<Attachment>> {
    let existing = get_attachment(conn, id)?;
    if let Some(ref att) = existing {
        conn.execute("DELETE FROM attachments WHERE id = ?1", params![id])?;
        conn.execute(
            "UPDATE papers SET updated_at = ?1 WHERE id = ?2",
            params![now_iso(), att.paper_id],
        )?;
    }
    Ok(existing)
}

pub fn list_all_tags(conn: &Connection) -> SqlResult<Vec<(String, i64)>> {
    let mut stmt = conn.prepare("SELECT tags FROM papers WHERE tags != ''")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let mut counts: HashMap<String, (String, i64)> = HashMap::new();
    for row in rows {
        let raw = row?;
        for tag in parse_tags(&raw) {
            let key = tag.to_lowercase();
            let entry = counts.entry(key).or_insert((tag, 0));
            entry.1 += 1;
        }
    }
    let mut out: Vec<(String, i64)> = counts.into_values().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    Ok(out)
}

pub fn list_all_years(conn: &Connection) -> SqlResult<Vec<i32>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT year FROM papers WHERE year IS NOT NULL ORDER BY year DESC",
    )?;
    let rows = stmt.query_map([], |r| r.get::<_, i32>(0))?;
    rows.collect()
}
