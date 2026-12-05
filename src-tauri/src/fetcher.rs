use chrono::{DateTime, Utc};
use reqwest::header::{ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED};
use reqwest::{redirect, StatusCode};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

use crate::categories::classify_article;
use crate::db::{ArticleRecord, Database, SourceRecord};
use crate::dedup;
use crate::sanitizer::{check_public_host, sanitize_plain_text, validate_external_url, validate_feed_url};

pub const MAX_FEED_BYTES: usize = 5 * 1024 * 1024; // 5 MiB cap per feed response

pub fn build_http_client() -> Result<reqwest::Client, String> {
    let policy = redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("Çok fazla yönlendirme (maksimum 5).");
        }
        let url = attempt.url();
        if url.scheme() != "http" && url.scheme() != "https" {
            return attempt.error("Güvenli olmayan yönlendirme protokolü.");
        }
        if let Err(msg) = check_public_host(url) {
            return attempt.error(msg);
        }
        attempt.follow()
    });

    reqwest::Client::builder()
        .user_agent("DevPulse/1.0 (Personal Desktop Widget)")
        .redirect(policy)
        .timeout(Duration::from_secs(15))
        .connect_timeout(Duration::from_secs(8))
        .build()
        .map_err(|e| format!("HTTP istemcisi oluşturulamadı: {e}"))
}

/// Stream response body with a strict upper byte bound to prevent OOM from oversized/malicious feeds.
pub async fn read_bounded_bytes(mut resp: reqwest::Response, max_bytes: usize) -> Result<Vec<u8>, String> {
    if let Some(len) = resp.content_length() {
        if len as usize > max_bytes {
            return Err(format!("Yanıt boyutu sınırı aşıyor (>{} MB).", max_bytes / (1024 * 1024)));
        }
    }
    let mut buf = Vec::with_capacity(
        resp.content_length()
            .map(|l| (l as usize).min(max_bytes).min(256 * 1024))
            .unwrap_or(16 * 1024),
    );
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Yanıt okunamadı: {e}"))?
    {
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(format!("Yanıt boyutu sınırı aşıyor (>{} MB).", max_bytes / (1024 * 1024)));
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(buf)
}

#[derive(Debug, Default)]
pub struct FetchSummary {
    pub new_article_ids: Vec<String>,
    pub sources_checked: usize,
    pub sources_succeeded: usize,
    pub sources_failed: usize,
    pub all_failed: bool,
}

#[derive(Debug, Deserialize)]
struct HnItem {
    id: u64,
    title: Option<String>,
    url: Option<String>,
    time: Option<i64>,
    #[serde(rename = "type")]
    item_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DevToArticle {
    id: u64,
    title: String,
    description: Option<String>,
    url: String,
    published_at: Option<String>,
    tag_list: Option<Vec<String>>,
}

pub async fn sync_news_sources(
    db: &Arc<Database>,
    client: &reqwest::Client,
    force: bool,
) -> Result<FetchSummary, String> {
    let sources = db.list_sources()?;
    let now = Utc::now().timestamp();
    let sem = Arc::new(Semaphore::new(4));
    let mut handles = Vec::new();

    for src in sources {
        if !src.enabled || src.kind != "news" || src.preference == "excluded" {
            continue;
        }
        if !force {
            if let Some(next_retry) = src.next_retry_at {
                if next_retry > now {
                    continue;
                }
            }
        }
        let permit_sem = Arc::clone(&sem);
        let c = client.clone();
        let db_ref = Arc::clone(db);
        handles.push(tokio::spawn(async move {
            let _permit = permit_sem.acquire().await.ok();
            fetch_single_source(&db_ref, &c, &src).await
        }));
    }

    let mut summary = FetchSummary::default();
    for h in handles {
        summary.sources_checked += 1;
        match h.await {
            Ok(Ok(ids)) => {
                summary.sources_succeeded += 1;
                summary.new_article_ids.extend(ids);
            }
            Ok(Err(_)) | Err(_) => {
                summary.sources_failed += 1;
            }
        }
    }
    summary.all_failed = summary.sources_checked > 0 && summary.sources_succeeded == 0;
    Ok(summary)
}

async fn fetch_single_source(
    db: &Database,
    client: &reqwest::Client,
    src: &SourceRecord,
) -> Result<Vec<String>, String> {
    let now = Utc::now().timestamp();
    let valid_url = match validate_feed_url(&src.url) {
        Ok(u) => u,
        Err(msg) => {
            let _ = db.update_source_fetch_error(&src.id, &msg, now);
            return Err(msg);
        }
    };

    let mut req = client.get(&valid_url);
    if let Some(etag) = &src.etag {
        req = req.header(IF_NONE_MATCH, etag);
    }
    if let Some(lm) = &src.last_modified {
        req = req.header(IF_MODIFIED_SINCE, lm);
    }

    let resp = match req.send().await {
        Ok(r) => r,
        Err(e) => {
            let msg = format!("Bağlantı hatası: {e}");
            let _ = db.update_source_fetch_error(&src.id, &msg, now);
            return Err(msg);
        }
    };

    if resp.status() == StatusCode::NOT_MODIFIED {
        let _ = db.update_source_fetch_success(
            &src.id,
            src.etag.as_deref(),
            src.last_modified.as_deref(),
            now,
        );
        return Ok(Vec::new());
    }

    if !resp.status().is_success() {
        let msg = format!("HTTP {}", resp.status().as_u16());
        let _ = db.update_source_fetch_error(&src.id, &msg, now);
        return Err(msg);
    }

    let new_etag = resp
        .headers()
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(String::from);
    let new_lm = resp
        .headers()
        .get(LAST_MODIFIED)
        .and_then(|v| v.to_str().ok())
        .map(String::from);

    let bytes = match read_bounded_bytes(resp, MAX_FEED_BYTES).await {
        Ok(b) => b,
        Err(msg) => {
            let _ = db.update_source_fetch_error(&src.id, &msg, now);
            return Err(msg);
        }
    };

    let parsed_articles = match src.source_type.as_str() {
        "hn_api" => parse_hn_api(client, &bytes, src, now).await?,
        "devto_api" => parse_devto_api(&bytes, src, now)?,
        _ => parse_rss_bytes(&bytes, src, now)?,
    };

    let mut inserted_ids = Vec::new();
    for art in parsed_articles {
        if let Ok(Some(new_id)) = db.upsert_article_with_dedup(&art) {
            inserted_ids.push(new_id);
        }
    }

    let _ = db.update_source_fetch_success(&src.id, new_etag.as_deref(), new_lm.as_deref(), now);

    Ok(inserted_ids)
}

fn parse_rss_bytes(bytes: &[u8], src: &SourceRecord, now: i64) -> Result<Vec<ArticleRecord>, String> {
    let feed =
        feed_rs::parser::parse(bytes).map_err(|e| format!("RSS/Atom ayrıştırma hatası: {e}"))?;
    let mut out = Vec::new();
    for entry in feed.entries.into_iter().take(30) {
        let raw_link = entry
            .links
            .first()
            .map(|l| l.href.clone())
            .unwrap_or_default();
        let Ok(valid_url) = validate_external_url(&raw_link) else {
            continue;
        };
        let title_raw = entry
            .title
            .map(|t| t.content)
            .unwrap_or_else(|| "Başlıksız".to_string());
        let title = sanitize_plain_text(&title_raw, 220);
        if title.is_empty() {
            continue;
        }
        let summary_raw = entry
            .summary
            .map(|s| s.content)
            .or_else(|| entry.content.and_then(|c| c.body))
            .unwrap_or_default();
        let summary_clean = sanitize_plain_text(&summary_raw, 240);
        let summary = if summary_clean.is_empty() {
            None
        } else {
            Some(summary_clean)
        };

        let tags: Vec<String> = entry
            .categories
            .into_iter()
            .map(|c| sanitize_plain_text(&c.term, 40))
            .filter(|t| !t.is_empty())
            .take(6)
            .collect();

        let published_at = entry
            .published
            .or(entry.updated)
            .map(|dt| dt.timestamp())
            .unwrap_or(now)
            .min(now + 3600);

        let canonical_url = dedup::canonicalize_url(&valid_url);
        let canonical_url_hash = dedup::url_hash(&canonical_url);
        let normalized_title = dedup::normalize_title(&title);
        let categories = classify_article(
            &title,
            summary.as_deref().unwrap_or(""),
            &tags,
            &src.default_categories,
        );

        out.push(ArticleRecord {
            id: canonical_url_hash[..16].to_string(),
            canonical_url,
            canonical_url_hash,
            title,
            normalized_title,
            summary,
            source_id: src.id.clone(),
            source_name: src.name.clone(),
            language: src.language.clone(),
            categories,
            tags,
            published_at,
            fetched_at: now,
            is_read: false,
            is_saved: false,
            duplicate_sources: Vec::new(),
        });
    }
    Ok(out)
}

async fn parse_hn_api(
    client: &reqwest::Client,
    bytes: &[u8],
    src: &SourceRecord,
    now: i64,
) -> Result<Vec<ArticleRecord>, String> {
    let ids: Vec<u64> =
        serde_json::from_slice(bytes).map_err(|e| format!("HN JSON hatası: {e}"))?;
    let sem = Arc::new(Semaphore::new(6));
    let mut handles = Vec::new();
    for id in ids.into_iter().take(18) {
        let c = client.clone();
        let s = Arc::clone(&sem);
        handles.push(tokio::spawn(async move {
            let _p = s.acquire().await.ok()?;
            let url = format!("https://hacker-news.firebaseio.com/v0/item/{id}.json");
            let r = c.get(url).send().await.ok()?;
            r.json::<HnItem>().await.ok()
        }));
    }

    let mut out = Vec::new();
    for h in handles {
        let Ok(Some(item)) = h.await else { continue };
        if item.item_type.as_deref() == Some("job") {
            continue;
        }
        let Some(raw_title) = item.title else { continue };
        let title = sanitize_plain_text(&raw_title, 220);
        if title.is_empty() {
            continue;
        }
        let raw_url = item
            .url
            .unwrap_or_else(|| format!("https://news.ycombinator.com/item?id={}", item.id));
        let Ok(valid_url) = validate_external_url(&raw_url) else {
            continue;
        };
        let canonical_url = dedup::canonicalize_url(&valid_url);
        let canonical_url_hash = dedup::url_hash(&canonical_url);
        let normalized_title = dedup::normalize_title(&title);
        let published_at = item.time.unwrap_or(now).min(now + 3600);
        let categories = classify_article(&title, "", &[], &src.default_categories);

        out.push(ArticleRecord {
            id: canonical_url_hash[..16].to_string(),
            canonical_url,
            canonical_url_hash,
            title,
            normalized_title,
            summary: None,
            source_id: src.id.clone(),
            source_name: src.name.clone(),
            language: src.language.clone(),
            categories,
            tags: Vec::new(),
            published_at,
            fetched_at: now,
            is_read: false,
            is_saved: false,
            duplicate_sources: Vec::new(),
        });
    }
    Ok(out)
}

fn parse_devto_api(
    bytes: &[u8],
    src: &SourceRecord,
    now: i64,
) -> Result<Vec<ArticleRecord>, String> {
    let items: Vec<DevToArticle> =
        serde_json::from_slice(bytes).map_err(|e| format!("DEV.to JSON hatası: {e}"))?;
    let mut out = Vec::new();
    for item in items.into_iter().take(25) {
        let Ok(valid_url) = validate_external_url(&item.url) else {
            continue;
        };
        let title = sanitize_plain_text(&item.title, 220);
        if title.is_empty() {
            continue;
        }
        let summary_clean = sanitize_plain_text(item.description.as_deref().unwrap_or(""), 240);
        let summary = if summary_clean.is_empty() {
            None
        } else {
            Some(summary_clean)
        };
        let tags: Vec<String> = item
            .tag_list
            .unwrap_or_default()
            .into_iter()
            .map(|t| sanitize_plain_text(&t, 40))
            .filter(|t| !t.is_empty())
            .take(6)
            .collect();
        let published_at = item
            .published_at
            .as_deref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.timestamp())
            .unwrap_or(now)
            .min(now + 3600);

        let canonical_url = dedup::canonicalize_url(&valid_url);
        let canonical_url_hash = dedup::url_hash(&canonical_url);
        let normalized_title = dedup::normalize_title(&title);
        let categories = classify_article(
            &title,
            summary.as_deref().unwrap_or(""),
            &tags,
            &src.default_categories,
        );

        out.push(ArticleRecord {
            id: format!("devto-{}", item.id),
            canonical_url,
            canonical_url_hash,
            title,
            normalized_title,
            summary,
            source_id: src.id.clone(),
            source_name: src.name.clone(),
            language: src.language.clone(),
            categories,
            tags,
            published_at,
            fetched_at: now,
            is_read: false,
            is_saved: false,
            duplicate_sources: Vec::new(),
        });
    }
    Ok(out)
}

pub async fn validate_and_create_custom_source(
    client: &reqwest::Client,
    name: &str,
    raw_url: &str,
    language: &str,
    kind: &str,
) -> Result<SourceRecord, String> {
    let valid_url = validate_feed_url(raw_url)?;
    let resp = client
        .get(&valid_url)
        .send()
        .await
        .map_err(|e| format!("Kaynak adresine ulaşılamadı: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Kaynak HTTP {} döndürdü.", resp.status().as_u16()));
    }
    let bytes = read_bounded_bytes(resp, MAX_FEED_BYTES).await?;
    let feed = feed_rs::parser::parse(&bytes[..])
        .map_err(|_| "Bu adres geçerli bir RSS veya Atom akışı değil.".to_string())?;

    let clean_name = if name.trim().is_empty() {
        feed.title
            .map(|t| sanitize_plain_text(&t.content, 60))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Özel RSS Kaynağı".to_string())
    } else {
        sanitize_plain_text(name, 60)
    };

    let lang = if language == "tr" { "tr" } else { "en" };
    let k = if kind == "event" { "event" } else { "news" };
    let hash = dedup::url_hash(&valid_url);

    Ok(SourceRecord {
        id: format!("custom-{}", &hash[..12]),
        name: clean_name,
        url: valid_url,
        source_type: "rss".to_string(),
        kind: k.to_string(),
        language: lang.to_string(),
        default_categories: if k == "event" {
            vec!["hackathons".to_string(), "events".to_string()]
        } else {
            vec!["software-engineering".to_string()]
        },
        enabled: true,
        preference: "followed".to_string(),
        is_custom: true,
        etag: None,
        last_modified: None,
        last_fetched_at: None,
        last_success_at: None,
        last_error: None,
        consecutive_failures: 0,
        next_retry_at: None,
    })
}
