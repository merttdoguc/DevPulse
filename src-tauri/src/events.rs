use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::categories::classify_article;
use crate::db::{Database, EventRecord};
use crate::dedup;
use crate::fetcher::{read_bounded_bytes, MAX_FEED_BYTES};
use crate::sanitizer::{sanitize_plain_text, validate_external_url, validate_feed_url};

#[derive(Debug, Clone, Serialize)]
pub struct EventPlatformInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub region: &'static str,
    pub portal_url: &'static str,
    pub integration_status: &'static str, // "api_active" | "manual_portal"
    pub note_tr: &'static str,
    pub note_en: &'static str,
}

pub const PLATFORM_DIRECTORY: &[EventPlatformInfo] = &[
    EventPlatformInfo {
        id: "eventradar-tr",
        name: "EventRadar Türkiye (Coderspace, TechCareer, Komünite, Tech Istanbul)",
        region: "turkiye",
        portal_url: "https://eventradar.dev/",
        integration_status: "api_active",
        note_tr: "Türkiye'deki aktif hackathon, bootcamp ve teknoloji yarışmaları resmi JSON API üzerinden otomatik çekilir.",
        note_en: "Automatically syncs active Türkiye hackathons & tech events (Coderspace, TechCareer, Komünite, Tech Istanbul) via JSON API.",
    },
    EventPlatformInfo {
        id: "devpost",
        name: "Devpost",
        region: "international",
        portal_url: "https://devpost.com/hackathons",
        integration_status: "api_active",
        note_tr: "Resmi herkese açık JSON API üzerinden aktif ve yaklaşan uluslararası hackathonlar otomatik çekilir.",
        note_en: "Automatically synced via Devpost's public JSON API.",
    },
    EventPlatformInfo {
        id: "gdg",
        name: "GDG & GDG on Campus Türkiye / Global (Bevy)",
        region: "both",
        portal_url: "https://gdg.community.dev/",
        integration_status: "api_active",
        note_tr: "GDG ve üniversite GDG on Campus topluluklarının resmi Bevy API'si üzerinden yaklaşan etkinlikler çekilir.",
        note_en: "Automatically synced via GDG Community's official Bevy API (including Turkish university chapters).",
    },
    EventPlatformInfo {
        id: "tr-hackathon-rss",
        name: "Türkiye Üniversite & Şehir Hackathon Duyuruları (RSS)",
        region: "turkiye",
        portal_url: "https://news.google.com/",
        integration_status: "api_active",
        note_tr: "Üniversite ve yerel şehir hackathon/ideathon/datathon başvuru duyurularını RSS üzerinden takip eder.",
        note_en: "Tracks Turkish university and city hackathon/ideathon announcements via RSS.",
    },
    EventPlatformInfo {
        id: "devto-challenges",
        name: "DEV Community Challenges",
        region: "international",
        portal_url: "https://dev.to/challenges",
        integration_status: "api_active",
        note_tr: "Resmi DEV API üzerinden aktif çevrimiçi yazılım yarışmaları alınır.",
        note_en: "Synced via official DEV API for active online challenges.",
    },
    EventPlatformInfo {
        id: "teknofest",
        name: "TEKNOFEST",
        region: "turkiye",
        portal_url: "https://www.teknofest.org/tr/",
        integration_status: "manual_portal",
        note_tr: "Resmi RSS/JSON API sunmadığı için doğrudan resmi portal bağlantısı sunulur.",
        note_en: "No official RSS/JSON API is provided; direct official portal link is provided.",
    },
    EventPlatformInfo {
        id: "btk-akademi",
        name: "BTK Akademi",
        region: "turkiye",
        portal_url: "https://www.btkakademi.gov.tr/",
        integration_status: "manual_portal",
        note_tr: "Kamuya açık etkinlik RSS/API uç noktası bulunmadığından doğrudan resmi portal üzerinden kontrol edilir.",
        note_en: "No public event RSS/API endpoint; check directly via official portal.",
    },
    EventPlatformInfo {
        id: "youthall",
        name: "Youthall",
        region: "turkiye",
        portal_url: "https://www.youthall.com/tr/events/",
        integration_status: "manual_portal",
        note_tr: "Kamuya açık resmi etkinlik API/RSS akışı sunmadığı için doğrudan portal bağlantısı sunulur.",
        note_en: "No public event API/RSS endpoint; direct portal link is provided.",
    },
    EventPlatformInfo {
        id: "mlh",
        name: "Major League Hacking (MLH)",
        region: "international",
        portal_url: "https://mlh.io/seasons/2026/events",
        integration_status: "manual_portal",
        note_tr: "Yalnızca HTML sezon takvimi sunduğu ve resmi RSS/API sağlamadığı için portal bağlantısı sunulur.",
        note_en: "Provides HTML schedule only without an official RSS/API feed.",
    },
    EventPlatformInfo {
        id: "hackerearth",
        name: "HackerEarth Challenges",
        region: "international",
        portal_url: "https://www.hackerearth.com/challenges/hackathon/",
        integration_status: "manual_portal",
        note_tr: "Kamuya açık resmi hackathon API/RSS akışı sunmadığı için portal bağlantısı sunulur.",
        note_en: "No public hackathon API/RSS feed is exposed.",
    },
    EventPlatformInfo {
        id: "hackathon-com",
        name: "Hackathon.com",
        region: "international",
        portal_url: "https://www.hackathon.com/",
        integration_status: "manual_portal",
        note_tr: "Kamuya açık resmi RSS/API sağlamadığı için portal bağlantısı sunulur.",
        note_en: "No public RSS/API feed is available.",
    },
];

#[derive(Debug, Clone, Serialize)]
pub struct EventView {
    #[serde(flatten)]
    pub event: EventRecord,
    pub status: String, // "upcoming" | "ongoing" | "completed"
    pub accepting_applications: bool,
}

#[derive(Debug, Deserialize)]
struct EventRadarResp {
    events: Vec<EventRadarItem>,
}

#[derive(Debug, Deserialize)]
struct EventRadarItem {
    id: u64,
    title: String,
    description: Option<String>,
    date: Option<String>,
    application_deadline: Option<String>,
    location: Option<String>,
    city: Option<String>,
    attendance: Option<String>,
    url: String,
    source: Option<String>,
    is_active: Option<bool>,
    tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct DevpostResp {
    hackathons: Vec<DevpostHackathon>,
}

#[derive(Debug, Deserialize)]
struct DevpostHackathon {
    id: u64,
    title: String,
    displayed_location: Option<DevpostLocation>,
    url: String,
    submission_period_dates: Option<String>,
    themes: Option<Vec<DevpostTheme>>,
    organization_name: Option<String>,
    eligibility_requirement_invite_only_description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DevpostLocation {
    location: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DevpostTheme {
    name: String,
}

#[derive(Debug, Deserialize)]
struct GdgSearchResp {
    results: Vec<GdgSearchItem>,
}

#[derive(Debug, Deserialize)]
struct GdgSearchItem {
    id: u64,
    title: String,
    chapter_title: Option<String>,
    chapter_location: Option<String>,
    chapter_country_code: Option<String>,
    url: String,
    start_date_iso: Option<String>,
    end_date_iso: Option<String>,
    audience_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GdgListResp {
    results: Vec<GdgListItem>,
}

#[derive(Debug, Deserialize)]
struct GdgListItem {
    id: u64,
    title: String,
    url: String,
    start_date: Option<String>,
    end_date: Option<String>,
    chapter: Option<GdgChapter>,
}

#[derive(Debug, Deserialize)]
struct GdgChapter {
    title: Option<String>,
    chapter_location: Option<String>,
    country: Option<String>,
    country_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DevToChallengeItem {
    id: u64,
    title: String,
    description: Option<String>,
    url: String,
    published_at: Option<String>,
    tag_list: Option<Vec<String>>,
}

pub fn compute_event_status(
    now: i64,
    deadline: Option<i64>,
    start: Option<i64>,
    end: Option<i64>,
) -> (String, bool) {
    let status = if let Some(e) = end {
        if now > e {
            "completed"
        } else if start.map(|s| now >= s).unwrap_or(false) {
            "ongoing"
        } else {
            "upcoming"
        }
    } else if let Some(s) = start {
        if now > s + 3 * 86400 {
            "completed"
        } else if now >= s {
            "ongoing"
        } else {
            "upcoming"
        }
    } else if let Some(d) = deadline {
        if now > d {
            "completed"
        } else {
            "upcoming"
        }
    } else {
        "upcoming"
    };

    let accepting = if status == "completed" {
        false
    } else if let Some(d) = deadline {
        d > now
    } else {
        status == "upcoming"
    };

    (status.to_string(), accepting)
}

pub fn to_event_views(events: Vec<EventRecord>) -> Vec<EventView> {
    let now = Utc::now().timestamp();
    let mut views: Vec<EventView> = events
        .into_iter()
        .map(|event| {
            let (status, accepting_applications) = compute_event_status(
                now,
                event.application_deadline,
                event.start_date,
                event.end_date,
            );
            EventView {
                event,
                status,
                accepting_applications,
            }
        })
        .collect();

    views.sort_by(|a, b| {
        let rank = |v: &EventView| -> u8 {
            if v.accepting_applications && v.event.application_deadline.is_some() {
                0
            } else if v.accepting_applications {
                1
            } else if v.status == "ongoing" {
                2
            } else {
                3
            }
        };
        let ra = rank(a);
        let rb = rank(b);
        ra.cmp(&rb).then_with(|| {
            let da = a
                .event
                .application_deadline
                .or(a.event.start_date)
                .unwrap_or(i64::MAX);
            let db = b
                .event
                .application_deadline
                .or(b.event.start_date)
                .unwrap_or(i64::MAX);
            da.cmp(&db)
        })
    });

    views
}

pub async fn sync_events(db: &Arc<Database>, client: &reqwest::Client) -> Result<usize, String> {
    let now = Utc::now().timestamp();
    let mut new_count = 0usize;

    let (r_er, r_devpost, r_gdg_tr, r_gdg_global, r_devto, r_gnews_tr) = tokio::join!(
        fetch_eventradar_tr(client, now),
        fetch_devpost(client, now),
        fetch_gdg_turkiye(client, now),
        fetch_gdg_global(client, now),
        fetch_devto_challenges(client, now),
        fetch_tr_hackathon_rss(client, now)
    );

    for list in [r_er, r_devpost, r_gdg_tr, r_gdg_global, r_devto, r_gnews_tr]
        .into_iter()
        .flatten()
    {
        for ev in list {
            if let Ok(true) = db.upsert_event(&ev) {
                new_count += 1;
            }
        }
    }

    // Also sync any custom event RSS feeds added by the user
    if let Ok(sources) = db.list_sources() {
        for src in sources {
            if src.enabled && src.kind == "event" && src.preference != "excluded" {
                let Ok(safe_feed_url) = validate_feed_url(&src.url) else {
                    continue;
                };
                if let Ok(resp) = client.get(&safe_feed_url).send().await {
                    if resp.status().is_success() {
                        if let Ok(bytes) = read_bounded_bytes(resp, MAX_FEED_BYTES).await {
                            if let Ok(feed) = feed_rs::parser::parse(&bytes[..]) {
                                for entry in feed.entries.into_iter().take(15) {
                                    let raw_link = entry
                                        .links
                                        .first()
                                        .map(|l| l.href.clone())
                                        .unwrap_or_default();
                                    let Ok(valid_url) = validate_external_url(&raw_link) else {
                                        continue;
                                    };
                                    let title = entry
                                        .title
                                        .map(|t| sanitize_plain_text(&t.content, 180))
                                        .unwrap_or_default();
                                    if title.is_empty() {
                                        continue;
                                    }
                                    let start_date = entry
                                        .published
                                        .or(entry.updated)
                                        .map(|dt| dt.timestamp());
                                    let cats = classify_article(
                                        &title,
                                        "",
                                        &[],
                                        &["hackathons".to_string(), "events".to_string()],
                                    );
                                    let hash = dedup::url_hash(&valid_url);
                                    let ev = EventRecord {
                                        id: format!("rss-ev-{}", &hash[..14]),
                                        external_id: Some(format!("rss-ev-{}", &hash[..14])),
                                        title,
                                        organizer: Some(src.name.clone()),
                                        location: None,
                                        country: if src.language == "tr" {
                                            Some("Türkiye".to_string())
                                        } else {
                                            None
                                        },
                                        is_turkiye: src.language == "tr",
                                        format: "unknown".to_string(),
                                        application_deadline: None,
                                        start_date,
                                        end_date: None,
                                        requirements: None,
                                        categories: cats,
                                        registration_url: valid_url,
                                        source_id: src.id.clone(),
                                        source_name: src.name.clone(),
                                        student_friendly: true,
                                        is_saved: false,
                                        is_user_added: false,
                                        fetched_at: now,
                                    };
                                    if let Ok(true) = db.upsert_event(&ev) {
                                        new_count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(new_count)
}

async fn fetch_eventradar_tr(client: &reqwest::Client, now: i64) -> Result<Vec<EventRecord>, String> {
    let url = "https://eventradar.dev/api/events";
    let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("EventRadar HTTP {}", resp.status().as_u16()));
    }
    let bytes = read_bounded_bytes(resp, MAX_FEED_BYTES).await?;
    let data: EventRadarResp = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for item in data.events {
        if item.is_active == Some(false) {
            continue;
        }
        let Ok(valid_url) = validate_external_url(&item.url) else {
            continue;
        };
        let title = sanitize_plain_text(&item.title, 180);
        if title.is_empty() {
            continue;
        }
        let start_date = item.date.as_deref().and_then(parse_iso_or_naive);
        let deadline = item
            .application_deadline
            .as_deref()
            .and_then(parse_iso_or_naive);

        // Skip events whose known deadline & date are both in the past (> 2 days ago)
        if let Some(d) = deadline.or(start_date) {
            if d < now - 2 * 86400 {
                continue;
            }
        }

        let loc_raw = item
            .location
            .as_deref()
            .or(item.city.as_deref())
            .unwrap_or("");
        let loc_clean = sanitize_plain_text(loc_raw, 100);
        let att = item.attendance.as_deref().unwrap_or("").to_lowercase();
        let loc_l = loc_clean.to_lowercase();
        let format = if att.contains("hybrid") || (loc_l.contains("online") && loc_l.contains("istanbul")) {
            "hybrid"
        } else if att == "online" || loc_l.contains("online") {
            "online"
        } else if att == "in_person" || att == "offline" || !loc_clean.is_empty() {
            "in_person"
        } else {
            "unknown"
        };

        let tags = item.tags.unwrap_or_default();
        let desc = item
            .description
            .as_deref()
            .map(|d| sanitize_plain_text(d, 200))
            .unwrap_or_default();
        let mut categories = classify_article(
            &title,
            &desc,
            &tags,
            &["hackathons".to_string(), "events".to_string()],
        );
        let tl = format!("{} {}", title.to_lowercase(), tags.join(" ").to_lowercase());
        if (tl.contains("hackathon") || tl.contains("datathon") || tl.contains("ideathon"))
            && !categories.contains(&"hackathons".to_string())
        {
            categories.insert(0, "hackathons".to_string());
        } else if (tl.contains("yarışma") || tl.contains("challenge") || tl.contains("ctf"))
            && !categories.contains(&"competitions".to_string())
        {
            categories.insert(0, "competitions".to_string());
        }

        let src_label = item
            .source
            .as_deref()
            .map(|s| sanitize_plain_text(s, 60))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "EventRadar Türkiye".to_string());

        out.push(EventRecord {
            id: format!("eventradar-{}", item.id),
            external_id: Some(format!("eventradar-{}", item.id)),
            title,
            organizer: Some(src_label.clone()),
            location: if loc_clean.is_empty() {
                None
            } else {
                Some(loc_clean)
            },
            country: Some("Türkiye".to_string()),
            is_turkiye: true,
            format: format.to_string(),
            application_deadline: deadline,
            start_date,
            end_date: None,
            requirements: if desc.is_empty() { None } else { Some(desc) },
            categories,
            registration_url: valid_url,
            source_id: "eventradar-tr".to_string(),
            source_name: src_label,
            student_friendly: true,
            is_saved: false,
            is_user_added: false,
            fetched_at: now,
        });
    }
    Ok(out)
}

async fn fetch_devpost(client: &reqwest::Client, now: i64) -> Result<Vec<EventRecord>, String> {
    let urls = [
        "https://devpost.com/api/hackathons?status[]=open&status[]=upcoming&order_by=deadline&page=1",
        "https://devpost.com/api/hackathons?status[]=open&status[]=upcoming&order_by=deadline&page=2",
    ];
    let mut out = Vec::new();

    for url in urls {
        let Ok(resp) = client.get(url).send().await else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(bytes) = read_bounded_bytes(resp, MAX_FEED_BYTES).await else {
            continue;
        };
        let Ok(data) = serde_json::from_slice::<DevpostResp>(&bytes) else {
            continue;
        };

        for h in data.hackathons {
            let Ok(valid_url) = validate_external_url(&h.url) else {
                continue;
            };
            let title = sanitize_plain_text(&h.title, 180);
            if title.is_empty() {
                continue;
            }
            let loc_raw = h
                .displayed_location
                .and_then(|l| l.location)
                .unwrap_or_default();
            let loc_clean = sanitize_plain_text(&loc_raw, 100);
            let loc_lower = loc_clean.to_lowercase();
            let format = if loc_lower.contains("hybrid") {
                "hybrid"
            } else if loc_lower.contains("online") {
                "online"
            } else if loc_clean.is_empty() {
                "unknown"
            } else {
                "in_person"
            };
            let is_turkiye = loc_lower.contains("turkey")
                || loc_lower.contains("türkiye")
                || loc_lower.contains("istanbul")
                || loc_lower.contains("ankara");
            let (start_date, end_date) = h
                .submission_period_dates
                .as_deref()
                .map(parse_devpost_dates)
                .unwrap_or((None, None));
            let themes: Vec<String> = h
                .themes
                .unwrap_or_default()
                .into_iter()
                .map(|t| t.name)
                .collect();
            let mut categories = classify_article(
                &title,
                &themes.join(" "),
                &themes,
                &["hackathons".to_string()],
            );
            if !categories.contains(&"hackathons".to_string()) {
                categories.insert(0, "hackathons".to_string());
            }

            let requirements = h
                .eligibility_requirement_invite_only_description
                .map(|r| sanitize_plain_text(&r, 180))
                .filter(|s| !s.is_empty());

            out.push(EventRecord {
                id: format!("devpost-{}", h.id),
                external_id: Some(format!("devpost-{}", h.id)),
                title,
                organizer: h.organization_name.map(|o| sanitize_plain_text(&o, 100)),
                location: if loc_clean.is_empty() {
                    None
                } else {
                    Some(loc_clean)
                },
                country: if is_turkiye {
                    Some("Türkiye".to_string())
                } else {
                    None
                },
                is_turkiye,
                format: format.to_string(),
                application_deadline: end_date,
                start_date,
                end_date,
                requirements,
                categories,
                registration_url: valid_url,
                source_id: "devpost".to_string(),
                source_name: "Devpost".to_string(),
                student_friendly: true,
                is_saved: false,
                is_user_added: false,
                fetched_at: now,
            });
        }
    }
    Ok(out)
}

async fn fetch_gdg_turkiye(client: &reqwest::Client, now: i64) -> Result<Vec<EventRecord>, String> {
    // Country-wide queries across all 81 provinces of Türkiye (`country_code=TR`) using dynamic
    // current/next year and event keywords — no hardcoded city list.
    let year = Utc::now().year();
    let urls = [
        format!("https://gdg.community.dev/api/search/event/?country_code=TR&q={year}&page_size=100"),
        format!(
            "https://gdg.community.dev/api/search/event/?country_code=TR&q={}&page_size=100",
            year + 1
        ),
        "https://gdg.community.dev/api/search/event/?country_code=TR&q=Hackathon&page_size=50".to_string(),
        "https://gdg.community.dev/api/search/event/?country_code=TR&q=Yapay&page_size=50".to_string(),
        "https://gdg.community.dev/api/search/event/?country_code=TR&q=AI&page_size=50".to_string(),
    ];
    let mut out = Vec::new();
    for url in &urls {
        let Ok(resp) = client.get(url).send().await else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(bytes) = read_bounded_bytes(resp, MAX_FEED_BYTES).await else {
            continue;
        };
        let Ok(data) = serde_json::from_slice::<GdgSearchResp>(&bytes) else {
            continue;
        };
        for item in data.results {
            if item.chapter_country_code.as_deref() != Some("TR") {
                continue;
            }
            let start_date = item
                .start_date_iso
                .as_deref()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|d| d.timestamp());
            let end_date = item
                .end_date_iso
                .as_deref()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|d| d.timestamp());

            // Only keep upcoming or ongoing events (skip 2020-2025 historical archive)
            let check_ts = end_date.or(start_date).unwrap_or(0);
            if check_ts < now - 86400 {
                continue;
            }

            let Ok(valid_url) = validate_external_url(&item.url) else {
                continue;
            };
            let title = sanitize_plain_text(&item.title, 180);
            let format = match item.audience_type.as_deref() {
                Some("Virtual") => "online",
                Some("Hybrid") => "hybrid",
                Some("In-person") | Some("In-Person") => "in_person",
                _ => "unknown",
            };
            let mut categories = classify_article(&title, "", &[], &["events".to_string()]);
            if !categories.contains(&"events".to_string()) {
                categories.insert(0, "events".to_string());
            }

            out.push(EventRecord {
                id: format!("gdg-{}", item.id),
                external_id: Some(format!("gdg-{}", item.id)),
                title,
                organizer: item.chapter_title.map(|s| sanitize_plain_text(&s, 100)),
                location: item.chapter_location.map(|s| sanitize_plain_text(&s, 100)),
                country: Some("Türkiye".to_string()),
                is_turkiye: true,
                format: format.to_string(),
                application_deadline: start_date,
                start_date,
                end_date,
                requirements: None,
                categories,
                registration_url: valid_url,
                source_id: "gdg".to_string(),
                source_name: "GDG Türkiye".to_string(),
                student_friendly: true,
                is_saved: false,
                is_user_added: false,
                fetched_at: now,
            });
        }
    }
    Ok(out)
}

async fn fetch_gdg_global(client: &reqwest::Client, now: i64) -> Result<Vec<EventRecord>, String> {
    // Descending order (`-start_date`) returns upcoming events instead of 2018 archive!
    let url = "https://gdg.community.dev/api/event/?status=Live&page_size=25&order_by=-start_date";
    let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("GDG Global HTTP {}", resp.status().as_u16()));
    }
    let bytes = read_bounded_bytes(resp, MAX_FEED_BYTES).await?;
    let data: GdgListResp = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for item in data.results {
        let start_date = item
            .start_date
            .as_deref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.timestamp());
        let end_date = item
            .end_date
            .as_deref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.timestamp());
        if end_date.or(start_date).unwrap_or(0) < now - 86400 {
            continue;
        }

        let Ok(valid_url) = validate_external_url(&item.url) else {
            continue;
        };
        let title = sanitize_plain_text(&item.title, 180);
        let ch = item.chapter.as_ref();
        let is_tr = ch.and_then(|c| c.country.as_deref()) == Some("TR");
        let mut categories = classify_article(&title, "", &[], &["events".to_string()]);
        if !categories.contains(&"events".to_string()) {
            categories.insert(0, "events".to_string());
        }

        out.push(EventRecord {
            id: format!("gdg-{}", item.id),
            external_id: Some(format!("gdg-{}", item.id)),
            title,
            organizer: ch
                .and_then(|c| c.title.as_deref())
                .map(|s| sanitize_plain_text(s, 100)),
            location: ch
                .and_then(|c| c.chapter_location.as_deref())
                .map(|s| sanitize_plain_text(s, 100)),
            country: ch
                .and_then(|c| c.country_name.as_deref())
                .map(|s| sanitize_plain_text(s, 60)),
            is_turkiye: is_tr,
            format: "unknown".to_string(),
            application_deadline: start_date,
            start_date,
            end_date,
            requirements: None,
            categories,
            registration_url: valid_url,
            source_id: "gdg".to_string(),
            source_name: "GDG Community".to_string(),
            student_friendly: true,
            is_saved: false,
            is_user_added: false,
            fetched_at: now,
        });
    }
    Ok(out)
}

async fn fetch_tr_hackathon_rss(
    client: &reqwest::Client,
    now: i64,
) -> Result<Vec<EventRecord>, String> {
    let url = "https://news.google.com/rss/search?q=(hackathon+OR+ideathon+OR+datathon+OR+%22teknoloji+yar%C4%B1%C5%9Fmas%C4%B1%22)+(ba%C5%9Fvuru+OR+d%C3%BCzenlenecek+OR+ba%C5%9Fl%C4%B1yor+OR+%C3%BCniversite)+when:30d&hl=tr&gl=TR&ceid=TR:tr";
    let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("TR Hackathon RSS HTTP {}", resp.status().as_u16()));
    }
    let bytes = read_bounded_bytes(resp, MAX_FEED_BYTES).await?;
    let feed = feed_rs::parser::parse(&bytes[..]).map_err(|e| e.to_string())?;
    let mut out = Vec::new();

    for entry in feed.entries.into_iter().take(20) {
        let raw_title = entry.title.map(|t| t.content).unwrap_or_default();
        let title = sanitize_plain_text(&raw_title, 180);
        if title.is_empty() {
            continue;
        }
        let tl = title.to_lowercase();
        // Exclude completed recaps / unrelated crypto hack news
        if tl.contains("ödüller sahiplerini")
            || tl.contains("birinci oldu")
            || tl.contains("kazananları belli")
            || tl.contains("gerçekleştirildi")
            || tl.contains("tamamlandı")
            || tl.contains("sona erdi")
            || tl.contains("hack olayı")
            || tl.contains("hacklendi")
        {
            continue;
        }
        if !(tl.contains("hackathon")
            || tl.contains("ideathon")
            || tl.contains("datathon")
            || tl.contains("space apps"))
        {
            continue;
        }
        let raw_link = entry
            .links
            .first()
            .map(|l| l.href.clone())
            .unwrap_or_default();
        let Ok(valid_url) = validate_external_url(&raw_link) else {
            continue;
        };
        let hash = dedup::url_hash(&valid_url);
        let mut categories = classify_article(
            &title,
            "",
            &[],
            &["hackathons".to_string(), "competitions".to_string()],
        );
        if !categories.contains(&"hackathons".to_string()) {
            categories.insert(0, "hackathons".to_string());
        }

        out.push(EventRecord {
            id: format!("tr-rss-{}", &hash[..14]),
            external_id: Some(format!("tr-rss-{}", &hash[..14])),
            title,
            organizer: None,
            location: Some("Türkiye".to_string()),
            country: Some("Türkiye".to_string()),
            is_turkiye: true,
            format: "unknown".to_string(),
            application_deadline: None,
            start_date: None,
            end_date: None,
            requirements: None,
            categories,
            registration_url: valid_url,
            source_id: "tr-hackathon-rss".to_string(),
            source_name: "Türkiye Hackathon Duyuruları".to_string(),
            student_friendly: true,
            is_saved: false,
            is_user_added: false,
            fetched_at: now,
        });
    }
    Ok(out)
}

async fn fetch_devto_challenges(
    client: &reqwest::Client,
    now: i64,
) -> Result<Vec<EventRecord>, String> {
    let url = "https://dev.to/api/articles?tag=devchallenge&per_page=10";
    let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("DEV Challenges HTTP {}", resp.status().as_u16()));
    }
    let bytes = read_bounded_bytes(resp, MAX_FEED_BYTES).await?;
    let items: Vec<DevToChallengeItem> =
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for item in items {
        let t_low = item.title.to_lowercase();
        if !(t_low.contains("challenge") || t_low.contains("hackathon")) {
            continue;
        }
        if t_low.contains("congrats") || t_low.contains("winner") {
            continue;
        }
        let Ok(valid_url) = validate_external_url(&item.url) else {
            continue;
        };
        let title = sanitize_plain_text(&item.title, 180);
        let tags = item.tag_list.unwrap_or_default();
        let start_date = item
            .published_at
            .as_deref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.timestamp());
        let mut categories = classify_article(
            &title,
            item.description.as_deref().unwrap_or(""),
            &tags,
            &["competitions".to_string(), "hackathons".to_string()],
        );
        if !categories.contains(&"competitions".to_string()) {
            categories.insert(0, "competitions".to_string());
        }

        out.push(EventRecord {
            id: format!("devchallenge-{}", item.id),
            external_id: Some(format!("devchallenge-{}", item.id)),
            title,
            organizer: Some("DEV Community".to_string()),
            location: Some("Online".to_string()),
            country: None,
            is_turkiye: false,
            format: "online".to_string(),
            application_deadline: None,
            start_date,
            end_date: None,
            requirements: None,
            categories,
            registration_url: valid_url,
            source_id: "devto-challenges".to_string(),
            source_name: "DEV Challenges".to_string(),
            student_friendly: true,
            is_saved: false,
            is_user_added: false,
            fetched_at: now,
        });
    }
    Ok(out)
}

fn parse_iso_or_naive(s: &str) -> Option<i64> {
    let trimmed = s.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(dt.timestamp());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S") {
        // EventRadar timestamps are Türkiye local time (UTC+3)
        return Some(Utc.from_utc_datetime(&ndt).timestamp() - 3 * 3600);
    }
    if let Ok(d) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        return d
            .and_hms_opt(23, 59, 59)
            .map(|dt| Utc.from_utc_datetime(&dt).timestamp());
    }
    None
}

fn parse_devpost_dates(raw: &str) -> (Option<i64>, Option<i64>) {
    let parts: Vec<&str> = raw.split(" - ").map(|s| s.trim()).collect();
    if parts.len() != 2 {
        return (None, None);
    }
    let left = parts[0];
    let right = parts[1];

    let end_dt = parse_month_day_year(right).or_else(|| {
        let left_month = left.split_whitespace().next()?;
        parse_month_day_year(&format!("{left_month} {right}"))
    });

    let start_dt = parse_month_day_year(left).or_else(|| {
        let year = right.split(',').nth(1)?.trim();
        parse_month_day_year(&format!("{left}, {year}"))
    });

    (
        start_dt
            .and_then(|d| d.and_hms_opt(0, 0, 0))
            .map(|dt| Utc.from_utc_datetime(&dt).timestamp()),
        end_dt
            .and_then(|d| d.and_hms_opt(23, 59, 59))
            .map(|dt| Utc.from_utc_datetime(&dt).timestamp()),
    )
}

fn parse_month_day_year(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%b %d, %Y")
        .or_else(|_| NaiveDate::parse_from_str(s.trim(), "%B %d, %Y"))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_devpost_date_ranges() {
        let (s1, e1) = parse_devpost_dates("Dec 02 - 05, 2026");
        assert!(s1.is_some() && e1.is_some());
        assert!(e1.unwrap() > s1.unwrap());

        let (s2, e2) = parse_devpost_dates("Nov 10, 2026 - Jan 15, 2027");
        assert!(s2.is_some() && e2.is_some());
        assert!(e2.unwrap() > s2.unwrap());
    }

    #[test]
    fn parses_eventradar_naive_and_rfc3339_dates() {
        assert!(parse_iso_or_naive("2026-12-20T00:00:00").is_some());
        assert!(parse_iso_or_naive("2026-12-12T09:00:00+03:00").is_some());
        assert!(parse_iso_or_naive("2026-12-20").is_some());
    }

    #[test]
    fn classifies_event_status_accurately() {
        let now = 1_700_000_000i64;
        let (st, acc) =
            compute_event_status(now, Some(now + 3600), Some(now + 7200), Some(now + 86400));
        assert_eq!(st, "upcoming");
        assert!(acc);

        let (st2, acc2) =
            compute_event_status(now, Some(now - 3600), Some(now - 7200), Some(now - 100));
        assert_eq!(st2, "completed");
        assert!(!acc2);
    }
}
