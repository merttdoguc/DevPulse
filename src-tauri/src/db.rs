use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;

use crate::dedup;
use crate::sources::DEFAULT_SOURCES;
use crate::window_manager::WindowSettings;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Interest {
    pub category_id: String,
    pub priority: String, // "high" | "medium" | "low"
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceRecord {
    pub id: String,
    pub name: String,
    pub url: String,
    pub source_type: String,
    pub kind: String,
    pub language: String,
    pub default_categories: Vec<String>,
    pub enabled: bool,
    pub preference: String, // "followed" | "neutral" | "excluded"
    pub is_custom: bool,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub last_fetched_at: Option<i64>,
    pub last_success_at: Option<i64>,
    pub last_error: Option<String>,
    pub consecutive_failures: i64,
    pub next_retry_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleRecord {
    pub id: String,
    pub canonical_url: String,
    pub canonical_url_hash: String,
    pub title: String,
    pub normalized_title: String,
    pub summary: Option<String>,
    pub source_id: String,
    pub source_name: String,
    pub language: String,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub published_at: i64,
    pub fetched_at: i64,
    pub is_read: bool,
    pub is_saved: bool,
    pub duplicate_sources: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRecord {
    pub id: String,
    pub external_id: Option<String>,
    pub title: String,
    pub organizer: Option<String>,
    pub location: Option<String>,
    pub country: Option<String>,
    pub is_turkiye: bool,
    pub format: String, // "online" | "in_person" | "hybrid" | "unknown"
    pub application_deadline: Option<i64>,
    pub start_date: Option<i64>,
    pub end_date: Option<i64>,
    pub requirements: Option<String>,
    pub categories: Vec<String>,
    pub registration_url: String,
    pub source_id: String,
    pub source_name: String,
    pub student_friendly: bool,
    pub is_saved: bool,
    pub is_user_added: bool,
    pub fetched_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub enabled: bool,
    pub news_enabled: bool,
    pub hackathons_enabled: bool,
    pub deadline_reminders: bool,
    pub last_burst_at: i64,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            news_enabled: true,
            hackathons_enabled: true,
            deadline_reminders: true,
            last_burst_at: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    pub onboarding_completed: bool,
    pub theme: String,            // "dark" | "light"
    pub ui_language: String,      // "tr" | "en"
    pub content_language: String, // "tr" | "en" | "both"
    pub active_feed_mode: String, // "personalized" | "all"
    pub refresh_interval_min: u64,
    pub autostart: bool,
    pub initial_sync_done: bool,
    pub notifications: NotificationSettings,
    pub window: WindowSettings,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            onboarding_completed: false,
            theme: "dark".to_string(),
            ui_language: "tr".to_string(),
            content_language: "both".to_string(),
            active_feed_mode: "personalized".to_string(),
            refresh_interval_min: 15,
            autostart: false,
            initial_sync_done: false,
            notifications: NotificationSettings::default(),
            window: WindowSettings::default(),
        }
    }
}

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Veritabanı klasörü oluşturulamadı: {e}"))?;
        }
        let conn =
            Connection::open(path).map_err(|e| format!("SQLite açılamadı: {e}"))?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init()?;
        Ok(db)
    }

    fn init(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;
            PRAGMA busy_timeout = 5000;
            PRAGMA temp_store = MEMORY;
            PRAGMA mmap_size = 0;

            CREATE TABLE IF NOT EXISTS preferences (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS interests (
                category_id TEXT PRIMARY KEY,
                priority TEXT NOT NULL CHECK(priority IN ('high','medium','low')),
                enabled INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS hidden_categories (
                category_id TEXT PRIMARY KEY
            );

            CREATE TABLE IF NOT EXISTS followed_technologies (
                name TEXT PRIMARY KEY
            );

            CREATE TABLE IF NOT EXISTS custom_keywords (
                keyword TEXT PRIMARY KEY
            );

            CREATE TABLE IF NOT EXISTS sources (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                url TEXT NOT NULL UNIQUE,
                source_type TEXT NOT NULL,
                kind TEXT NOT NULL,
                language TEXT NOT NULL,
                default_categories TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                preference TEXT NOT NULL DEFAULT 'neutral' CHECK(preference IN ('followed','neutral','excluded')),
                is_custom INTEGER NOT NULL DEFAULT 0,
                etag TEXT,
                last_modified TEXT,
                last_fetched_at INTEGER,
                last_success_at INTEGER,
                last_error TEXT,
                consecutive_failures INTEGER NOT NULL DEFAULT 0,
                next_retry_at INTEGER
            );

            CREATE TABLE IF NOT EXISTS articles (
                id TEXT PRIMARY KEY,
                canonical_url TEXT NOT NULL,
                canonical_url_hash TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                normalized_title TEXT NOT NULL,
                summary TEXT,
                source_id TEXT NOT NULL,
                source_name TEXT NOT NULL,
                language TEXT NOT NULL,
                categories TEXT NOT NULL,
                tags TEXT NOT NULL,
                published_at INTEGER NOT NULL,
                fetched_at INTEGER NOT NULL,
                is_read INTEGER NOT NULL DEFAULT 0,
                is_saved INTEGER NOT NULL DEFAULT 0,
                duplicate_sources TEXT NOT NULL DEFAULT '[]'
            );

            CREATE INDEX IF NOT EXISTS idx_articles_published ON articles(published_at DESC);
            CREATE INDEX IF NOT EXISTS idx_articles_saved ON articles(is_saved);

            CREATE TABLE IF NOT EXISTS events (
                id TEXT PRIMARY KEY,
                external_id TEXT UNIQUE,
                title TEXT NOT NULL,
                organizer TEXT,
                location TEXT,
                country TEXT,
                is_turkiye INTEGER NOT NULL DEFAULT 0,
                format TEXT NOT NULL,
                application_deadline INTEGER,
                start_date INTEGER,
                end_date INTEGER,
                requirements TEXT,
                categories TEXT NOT NULL,
                registration_url TEXT NOT NULL,
                source_id TEXT NOT NULL,
                source_name TEXT NOT NULL,
                student_friendly INTEGER NOT NULL DEFAULT 0,
                is_saved INTEGER NOT NULL DEFAULT 0,
                is_user_added INTEGER NOT NULL DEFAULT 0,
                fetched_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_events_deadline ON events(application_deadline);

            CREATE TABLE IF NOT EXISTS notification_history (
                id TEXT PRIMARY KEY,
                item_type TEXT NOT NULL,
                item_id TEXT NOT NULL,
                notified_at INTEGER NOT NULL,
                UNIQUE(item_type, item_id)
            );
            ",
        )
        .map_err(|e| format!("Şema oluşturulamadı: {e}"))?;

        for seed in DEFAULT_SOURCES {
            let cats_json = serde_json::to_string(seed.default_categories).unwrap_or_else(|_| "[]".to_string());
            conn.execute(
                "INSERT OR IGNORE INTO sources (id, name, url, source_type, kind, language, default_categories, enabled, preference, is_custom)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, 'neutral', 0)",
                params![
                    seed.id,
                    seed.name,
                    seed.url,
                    seed.source_type,
                    seed.kind,
                    seed.language,
                    cats_json
                ],
            )
            .map_err(|e| format!("Varsayılan kaynak eklenemedi: {e}"))?;
        }
        Ok(())
    }

    pub fn get_pref_raw(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT value FROM preferences WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    pub fn set_pref_raw(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO preferences (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_preferences(&self) -> Result<UserPreferences, String> {
        match self.get_pref_raw("user_preferences")? {
            Some(json) => serde_json::from_str(&json).map_err(|e| e.to_string()),
            None => Ok(UserPreferences::default()),
        }
    }

    pub fn save_preferences(&self, prefs: &UserPreferences) -> Result<(), String> {
        let json = serde_json::to_string(prefs).map_err(|e| e.to_string())?;
        self.set_pref_raw("user_preferences", &json)
    }

    pub fn get_interests(&self) -> Result<Vec<Interest>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT category_id, priority, enabled FROM interests ORDER BY category_id")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Interest {
                    category_id: row.get(0)?,
                    priority: row.get(1)?,
                    enabled: row.get::<_, i64>(2)? != 0,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn save_interests(&self, items: &[Interest]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM interests", [])
            .map_err(|e| e.to_string())?;
        for item in items {
            let priority = match item.priority.as_str() {
                "high" | "medium" | "low" => item.priority.as_str(),
                _ => "medium",
            };
            tx.execute(
                "INSERT INTO interests (category_id, priority, enabled) VALUES (?1, ?2, ?3)",
                params![item.category_id, priority, if item.enabled { 1 } else { 0 }],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    pub fn get_hidden_categories(&self) -> Result<Vec<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT category_id FROM hidden_categories ORDER BY category_id")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn save_hidden_categories(&self, cats: &[String]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM hidden_categories", [])
            .map_err(|e| e.to_string())?;
        for c in cats {
            tx.execute(
                "INSERT OR IGNORE INTO hidden_categories (category_id) VALUES (?1)",
                params![c],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    pub fn get_followed_technologies(&self) -> Result<Vec<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT name FROM followed_technologies ORDER BY name")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn save_followed_technologies(&self, techs: &[String]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM followed_technologies", [])
            .map_err(|e| e.to_string())?;
        for t in techs {
            let trimmed = t.trim();
            if !trimmed.is_empty() {
                tx.execute(
                    "INSERT OR IGNORE INTO followed_technologies (name) VALUES (?1)",
                    params![trimmed],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())
    }

    pub fn get_custom_keywords(&self) -> Result<Vec<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT keyword FROM custom_keywords ORDER BY keyword")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn save_custom_keywords(&self, kws: &[String]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM custom_keywords", [])
            .map_err(|e| e.to_string())?;
        for k in kws {
            let trimmed = k.trim();
            if !trimmed.is_empty() {
                tx.execute(
                    "INSERT OR IGNORE INTO custom_keywords (keyword) VALUES (?1)",
                    params![trimmed],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())
    }

    pub fn list_sources(&self) -> Result<Vec<SourceRecord>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, url, source_type, kind, language, default_categories, enabled, preference, is_custom,
                        etag, last_modified, last_fetched_at, last_success_at, last_error, consecutive_failures, next_retry_at
                 FROM sources ORDER BY is_custom ASC, language ASC, name ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                let cats_str: String = row.get(6)?;
                let cats: Vec<String> = serde_json::from_str(&cats_str).unwrap_or_default();
                Ok(SourceRecord {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    url: row.get(2)?,
                    source_type: row.get(3)?,
                    kind: row.get(4)?,
                    language: row.get(5)?,
                    default_categories: cats,
                    enabled: row.get::<_, i64>(7)? != 0,
                    preference: row.get(8)?,
                    is_custom: row.get::<_, i64>(9)? != 0,
                    etag: row.get(10)?,
                    last_modified: row.get(11)?,
                    last_fetched_at: row.get(12)?,
                    last_success_at: row.get(13)?,
                    last_error: row.get(14)?,
                    consecutive_failures: row.get(15)?,
                    next_retry_at: row.get(16)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn add_custom_source(&self, src: &SourceRecord) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let cats_json = serde_json::to_string(&src.default_categories).unwrap_or_else(|_| "[]".to_string());
        conn.execute(
            "INSERT INTO sources (id, name, url, source_type, kind, language, default_categories, enabled, preference, is_custom)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, 'followed', 1)",
            params![
                src.id,
                src.name,
                src.url,
                src.source_type,
                src.kind,
                src.language,
                cats_json
            ],
        )
        .map_err(|e| format!("Özel kaynak eklenemedi (aynı URL zaten kayıtlı olabilir): {e}"))?;
        Ok(())
    }

    pub fn delete_custom_source(&self, source_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "DELETE FROM sources WHERE id = ?1 AND is_custom = 1",
            params![source_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_source_pref(&self, source_id: &str, enabled: bool, preference: &str) -> Result<(), String> {
        let pref = match preference {
            "followed" | "neutral" | "excluded" => preference,
            _ => "neutral",
        };
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE sources SET enabled = ?2, preference = ?3 WHERE id = ?1",
            params![source_id, if enabled { 1 } else { 0 }, pref],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_source_fetch_success(
        &self,
        source_id: &str,
        etag: Option<&str>,
        last_modified: Option<&str>,
        now: i64,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE sources
             SET etag = COALESCE(?2, etag),
                 last_modified = COALESCE(?3, last_modified),
                 last_fetched_at = ?4,
                 last_success_at = ?4,
                 last_error = NULL,
                 consecutive_failures = 0,
                 next_retry_at = NULL
             WHERE id = ?1",
            params![source_id, etag, last_modified, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_source_fetch_error(&self, source_id: &str, err: &str, now: i64) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let failures: i64 = conn
            .query_row(
                "SELECT consecutive_failures FROM sources WHERE id = ?1",
                params![source_id],
                |row| row.get(0),
            )
            .unwrap_or(0)
            + 1;
        let backoff_mins = (5i64 * (1i64 << (failures - 1).min(5))).min(120);
        let next_retry = now + backoff_mins * 60;
        conn.execute(
            "UPDATE sources
             SET last_fetched_at = ?2,
                 last_error = ?3,
                 consecutive_failures = ?4,
                 next_retry_at = ?5
             WHERE id = ?1",
            params![source_id, now, err, failures, next_retry],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Insert article or merge duplicate source if exact canonical URL or >= 0.78 title similarity within 72h.
    /// Returns Ok(Some(article_id)) if newly inserted, Ok(None) if deduplicated.
    pub fn upsert_article_with_dedup(&self, article: &ArticleRecord) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        // 1. Exact canonical URL hash match
        let existing_by_url: Option<(String, String, String)> = conn
            .query_row(
                "SELECT id, source_name, duplicate_sources FROM articles WHERE canonical_url_hash = ?1",
                params![article.canonical_url_hash],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some((existing_id, existing_src, dup_json)) = existing_by_url {
            if existing_src != article.source_name {
                let mut dups: Vec<String> = serde_json::from_str(&dup_json).unwrap_or_default();
                if !dups.contains(&article.source_name) {
                    dups.push(article.source_name.clone());
                    let updated = serde_json::to_string(&dups).unwrap_or_else(|_| "[]".to_string());
                    conn.execute(
                        "UPDATE articles SET duplicate_sources = ?2 WHERE id = ?1",
                        params![existing_id, updated],
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            return Ok(None);
        }

        // 2. Cross-source title similarity within ±72h
        let min_ts = article.published_at - 72 * 3600;
        let max_ts = article.published_at + 72 * 3600;
        let mut stmt = conn
            .prepare(
                "SELECT id, normalized_title, source_name, duplicate_sources
                 FROM articles
                 WHERE published_at BETWEEN ?1 AND ?2
                 LIMIT 400",
            )
            .map_err(|e| e.to_string())?;

        let candidates = stmt
            .query_map(params![min_ts, max_ts], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for cand in candidates.flatten() {
            let (cand_id, cand_norm, cand_src, cand_dups) = cand;
            if dedup::title_similarity(&article.normalized_title, &cand_norm) >= 0.78 {
                if cand_src != article.source_name {
                    let mut dups: Vec<String> = serde_json::from_str(&cand_dups).unwrap_or_default();
                    if !dups.contains(&article.source_name) {
                        dups.push(article.source_name.clone());
                        let updated = serde_json::to_string(&dups).unwrap_or_else(|_| "[]".to_string());
                        conn.execute(
                            "UPDATE articles SET duplicate_sources = ?2 WHERE id = ?1",
                            params![cand_id, updated],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
                return Ok(None);
            }
        }

        // 3. Insert fresh article
        let cats_json = serde_json::to_string(&article.categories).unwrap_or_else(|_| "[]".to_string());
        let tags_json = serde_json::to_string(&article.tags).unwrap_or_else(|_| "[]".to_string());
        let dups_json = serde_json::to_string(&article.duplicate_sources).unwrap_or_else(|_| "[]".to_string());

        conn.execute(
            "INSERT INTO articles (
                id, canonical_url, canonical_url_hash, title, normalized_title, summary,
                source_id, source_name, language, categories, tags, published_at, fetched_at,
                is_read, is_saved, duplicate_sources
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 0, 0, ?14)",
            params![
                article.id,
                article.canonical_url,
                article.canonical_url_hash,
                article.title,
                article.normalized_title,
                article.summary,
                article.source_id,
                article.source_name,
                article.language,
                cats_json,
                tags_json,
                article.published_at,
                article.fetched_at,
                dups_json
            ],
        )
        .map_err(|e| e.to_string())?;

        Ok(Some(article.id.clone()))
    }

    pub fn list_articles(&self, limit: usize) -> Result<Vec<ArticleRecord>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, canonical_url, canonical_url_hash, title, normalized_title, summary,
                        source_id, source_name, language, categories, tags, published_at, fetched_at,
                        is_read, is_saved, duplicate_sources
                 FROM articles
                 ORDER BY published_at DESC
                 LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![limit as i64], |row| {
                let cats_s: String = row.get(9)?;
                let tags_s: String = row.get(10)?;
                let dups_s: String = row.get(15)?;
                Ok(ArticleRecord {
                    id: row.get(0)?,
                    canonical_url: row.get(1)?,
                    canonical_url_hash: row.get(2)?,
                    title: row.get(3)?,
                    normalized_title: row.get(4)?,
                    summary: row.get(5)?,
                    source_id: row.get(6)?,
                    source_name: row.get(7)?,
                    language: row.get(8)?,
                    categories: serde_json::from_str(&cats_s).unwrap_or_default(),
                    tags: serde_json::from_str(&tags_s).unwrap_or_default(),
                    published_at: row.get(11)?,
                    fetched_at: row.get(12)?,
                    is_read: row.get::<_, i64>(13)? != 0,
                    is_saved: row.get::<_, i64>(14)? != 0,
                    duplicate_sources: serde_json::from_str(&dups_s).unwrap_or_default(),
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn list_saved_articles(&self) -> Result<Vec<ArticleRecord>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, canonical_url, canonical_url_hash, title, normalized_title, summary,
                        source_id, source_name, language, categories, tags, published_at, fetched_at,
                        is_read, is_saved, duplicate_sources
                 FROM articles
                 WHERE is_saved = 1
                 ORDER BY published_at DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                let cats_s: String = row.get(9)?;
                let tags_s: String = row.get(10)?;
                let dups_s: String = row.get(15)?;
                Ok(ArticleRecord {
                    id: row.get(0)?,
                    canonical_url: row.get(1)?,
                    canonical_url_hash: row.get(2)?,
                    title: row.get(3)?,
                    normalized_title: row.get(4)?,
                    summary: row.get(5)?,
                    source_id: row.get(6)?,
                    source_name: row.get(7)?,
                    language: row.get(8)?,
                    categories: serde_json::from_str(&cats_s).unwrap_or_default(),
                    tags: serde_json::from_str(&tags_s).unwrap_or_default(),
                    published_at: row.get(11)?,
                    fetched_at: row.get(12)?,
                    is_read: row.get::<_, i64>(13)? != 0,
                    is_saved: row.get::<_, i64>(14)? != 0,
                    duplicate_sources: serde_json::from_str(&dups_s).unwrap_or_default(),
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn set_article_read(&self, id: &str, is_read: bool) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE articles SET is_read = ?2 WHERE id = ?1",
            params![id, if is_read { 1 } else { 0 }],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_article_saved(&self, id: &str, is_saved: bool) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE articles SET is_saved = ?2 WHERE id = ?1",
            params![id, if is_saved { 1 } else { 0 }],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn upsert_event(&self, ev: &EventRecord) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let existing: Option<String> = if let Some(ext) = &ev.external_id {
            conn.query_row(
                "SELECT id FROM events WHERE external_id = ?1",
                params![ext],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
        } else {
            None
        };

        let cats_json = serde_json::to_string(&ev.categories).unwrap_or_else(|_| "[]".to_string());
        if let Some(existing_id) = existing {
            conn.execute(
                "UPDATE events SET
                    title = ?2, organizer = ?3, location = ?4, country = ?5, is_turkiye = ?6,
                    format = ?7, application_deadline = ?8, start_date = ?9, end_date = ?10,
                    requirements = ?11, categories = ?12, registration_url = ?13,
                    student_friendly = ?14, fetched_at = ?15
                 WHERE id = ?1",
                params![
                    existing_id,
                    ev.title,
                    ev.organizer,
                    ev.location,
                    ev.country,
                    if ev.is_turkiye { 1 } else { 0 },
                    ev.format,
                    ev.application_deadline,
                    ev.start_date,
                    ev.end_date,
                    ev.requirements,
                    cats_json,
                    ev.registration_url,
                    if ev.student_friendly { 1 } else { 0 },
                    ev.fetched_at,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(false)
        } else {
            conn.execute(
                "INSERT INTO events (
                    id, external_id, title, organizer, location, country, is_turkiye,
                    format, application_deadline, start_date, end_date, requirements,
                    categories, registration_url, source_id, source_name, student_friendly,
                    is_saved, is_user_added, fetched_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
                params![
                    ev.id,
                    ev.external_id,
                    ev.title,
                    ev.organizer,
                    ev.location,
                    ev.country,
                    if ev.is_turkiye { 1 } else { 0 },
                    ev.format,
                    ev.application_deadline,
                    ev.start_date,
                    ev.end_date,
                    ev.requirements,
                    cats_json,
                    ev.registration_url,
                    ev.source_id,
                    ev.source_name,
                    if ev.student_friendly { 1 } else { 0 },
                    if ev.is_saved { 1 } else { 0 },
                    if ev.is_user_added { 1 } else { 0 },
                    ev.fetched_at,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(true)
        }
    }

    pub fn list_events(&self) -> Result<Vec<EventRecord>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, external_id, title, organizer, location, country, is_turkiye,
                        format, application_deadline, start_date, end_date, requirements,
                        categories, registration_url, source_id, source_name, student_friendly,
                        is_saved, is_user_added, fetched_at
                 FROM events",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                let cats_s: String = row.get(12)?;
                Ok(EventRecord {
                    id: row.get(0)?,
                    external_id: row.get(1)?,
                    title: row.get(2)?,
                    organizer: row.get(3)?,
                    location: row.get(4)?,
                    country: row.get(5)?,
                    is_turkiye: row.get::<_, i64>(6)? != 0,
                    format: row.get(7)?,
                    application_deadline: row.get(8)?,
                    start_date: row.get(9)?,
                    end_date: row.get(10)?,
                    requirements: row.get(11)?,
                    categories: serde_json::from_str(&cats_s).unwrap_or_default(),
                    registration_url: row.get(13)?,
                    source_id: row.get(14)?,
                    source_name: row.get(15)?,
                    student_friendly: row.get::<_, i64>(16)? != 0,
                    is_saved: row.get::<_, i64>(17)? != 0,
                    is_user_added: row.get::<_, i64>(18)? != 0,
                    fetched_at: row.get(19)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn set_event_saved(&self, id: &str, is_saved: bool) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE events SET is_saved = ?2 WHERE id = ?1",
            params![id, if is_saved { 1 } else { 0 }],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_user_event(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "DELETE FROM events WHERE id = ?1 AND is_user_added = 1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn has_notified(&self, item_type: &str, item_id: &str) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(1) FROM notification_history WHERE item_type = ?1 AND item_id = ?2",
                params![item_type, item_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        Ok(count > 0)
    }

    pub fn record_notification(&self, item_type: &str, item_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Utc::now().timestamp();
        let id = format!("{item_type}:{item_id}");
        conn.execute(
            "INSERT OR IGNORE INTO notification_history (id, item_type, item_id, notified_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, item_type, item_id, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn cleanup_expired_data(&self, retention_days: i64) -> Result<usize, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let cutoff = Utc::now().timestamp() - retention_days * 86400;
        let notif_cutoff = Utc::now().timestamp() - 90 * 86400;
        let d1 = conn
            .execute(
                "DELETE FROM articles WHERE is_saved = 0 AND fetched_at < ?1",
                params![cutoff],
            )
            .map_err(|e| e.to_string())?;
        let d2 = conn
            .execute(
                "DELETE FROM events WHERE is_saved = 0 AND is_user_added = 0 AND COALESCE(end_date, start_date, fetched_at) < ?1",
                params![cutoff],
            )
            .map_err(|e| e.to_string())?;
        let _ = conn.execute(
            "DELETE FROM notification_history WHERE notified_at < ?1",
            params![notif_cutoff],
        );
        Ok(d1 + d2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_saved_articles_on_cleanup() {
        let db = Database::open_in_memory().unwrap();
        let old_ts = Utc::now().timestamp() - 40 * 86400;
        let a1 = ArticleRecord {
            id: "a1".into(),
            canonical_url: "https://example.com/1".into(),
            canonical_url_hash: dedup::url_hash("https://example.com/1"),
            title: "Old Unsaved".into(),
            normalized_title: "old unsaved".into(),
            summary: None,
            source_id: "github-blog".into(),
            source_name: "GitHub Blog".into(),
            language: "en".into(),
            categories: vec!["ai".into()],
            tags: vec![],
            published_at: old_ts,
            fetched_at: old_ts,
            is_read: false,
            is_saved: false,
            duplicate_sources: vec![],
        };
        let a2 = ArticleRecord {
            id: "a2".into(),
            canonical_url: "https://example.com/2".into(),
            canonical_url_hash: dedup::url_hash("https://example.com/2"),
            title: "Old Saved".into(),
            normalized_title: "old saved".into(),
            summary: None,
            source_id: "github-blog".into(),
            source_name: "GitHub Blog".into(),
            language: "en".into(),
            categories: vec!["ai".into()],
            tags: vec![],
            published_at: old_ts,
            fetched_at: old_ts,
            is_read: false,
            is_saved: false,
            duplicate_sources: vec![],
        };
        db.upsert_article_with_dedup(&a1).unwrap();
        db.upsert_article_with_dedup(&a2).unwrap();
        db.set_article_saved("a2", true).unwrap();

        let deleted = db.cleanup_expired_data(30).unwrap();
        assert_eq!(deleted, 1);

        let remaining = db.list_articles(50).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, "a2");
    }

    #[test]
    fn deduplicates_identical_and_similar_articles() {
        let db = Database::open_in_memory().unwrap();
        let now = Utc::now().timestamp();
        let a1 = ArticleRecord {
            id: "a1".into(),
            canonical_url: "https://example.com/rust-1-90".into(),
            canonical_url_hash: dedup::url_hash("https://example.com/rust-1-90"),
            title: "Rust 1.90 Released with Faster Async".into(),
            normalized_title: dedup::normalize_title("Rust 1.90 Released with Faster Async"),
            summary: None,
            source_id: "rust-blog".into(),
            source_name: "Rust Blog".into(),
            language: "en".into(),
            categories: vec!["programming-languages".into()],
            tags: vec![],
            published_at: now,
            fetched_at: now,
            is_read: false,
            is_saved: false,
            duplicate_sources: vec![],
        };
        let a2 = ArticleRecord {
            id: "a2".into(),
            canonical_url: "https://news.ycombinator.com/item?id=999".into(),
            canonical_url_hash: dedup::url_hash("https://news.ycombinator.com/item?id=999"),
            title: "Rust 1.90 released with faster async!".into(),
            normalized_title: dedup::normalize_title("Rust 1.90 released with faster async!"),
            summary: None,
            source_id: "hacker-news".into(),
            source_name: "Hacker News".into(),
            language: "en".into(),
            categories: vec!["programming-languages".into()],
            tags: vec![],
            published_at: now,
            fetched_at: now,
            is_read: false,
            is_saved: false,
            duplicate_sources: vec![],
        };
        assert!(db.upsert_article_with_dedup(&a1).unwrap().is_some());
        assert!(db.upsert_article_with_dedup(&a2).unwrap().is_none());

        let all = db.list_articles(10).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].duplicate_sources, vec!["Hacker News".to_string()]);
    }
}
