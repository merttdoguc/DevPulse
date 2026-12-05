pub mod categories;
pub mod db;
pub mod dedup;
pub mod events;
pub mod fetcher;
pub mod notifier;
pub mod ranking;
pub mod sanitizer;
pub mod scheduler;
pub mod sources;
pub mod win_state;
pub mod window_manager;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager, State, WindowEvent};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

use crate::categories::CategoryMeta;
use crate::db::{ArticleRecord, Database, EventRecord, Interest, SourceRecord, UserPreferences};
use crate::events::{EventPlatformInfo, EventView};
use crate::ranking::{RankedArticle, RankingContext};
use crate::scheduler::{SchedulerHandle, SyncStatus};

pub struct AppState {
    pub db: Arc<Database>,
    pub http: reqwest::Client,
    pub scheduler: SchedulerHandle,
    pub window_cache: Arc<Mutex<window_manager::WindowSettings>>,
    pub window_save_gen: Arc<AtomicU64>,
}

impl AppState {
    pub fn flush_window_settings(&self) {
        if let Ok(ws) = self.window_cache.lock() {
            if let Ok(mut prefs) = self.db.get_preferences() {
                prefs.window = ws.clone();
                let _ = self.db.save_preferences(&prefs);
            }
        }
    }
}

fn resolve_db_path() -> PathBuf {
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local_app).join("DevPulse").join("devpulse.db");
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        return PathBuf::from(home).join(".devpulse").join("devpulse.db");
    }
    PathBuf::from("devpulse.db")
}

#[derive(Debug, Clone, Serialize)]
pub struct BootstrapPayload {
    pub preferences: UserPreferences,
    pub interests: Vec<Interest>,
    pub hidden_categories: Vec<String>,
    pub followed_technologies: Vec<String>,
    pub custom_keywords: Vec<String>,
    pub categories: Vec<CategoryMeta>,
    pub sources: Vec<SourceRecord>,
    pub sync_status: SyncStatus,
}

#[tauri::command]
async fn get_bootstrap(state: State<'_, AppState>) -> Result<BootstrapPayload, String> {
    let preferences = state.db.get_preferences()?;
    let interests = state.db.get_interests()?;
    let hidden_categories = state.db.get_hidden_categories()?;
    let followed_technologies = state.db.get_followed_technologies()?;
    let custom_keywords = state.db.get_custom_keywords()?;
    let categories = categories::list_categories();
    let sources = state.db.list_sources()?;
    let sync_status = state.scheduler.status.lock().await.clone();

    Ok(BootstrapPayload {
        preferences,
        interests,
        hidden_categories,
        followed_technologies,
        custom_keywords,
        categories,
        sources,
        sync_status,
    })
}

#[tauri::command]
fn get_articles(state: State<'_, AppState>, mode: String) -> Result<Vec<RankedArticle>, String> {
    let prefs = state.db.get_preferences()?;
    let interests = state.db.get_interests()?;
    let hidden = state.db.get_hidden_categories()?;
    let techs = state.db.get_followed_technologies()?;
    let kws = state.db.get_custom_keywords()?;
    let sources = state.db.list_sources()?;

    let articles = state.db.list_articles(350)?;
    let ctx = RankingContext {
        prefs: &prefs,
        interests: &interests,
        hidden_categories: &hidden,
        followed_technologies: &techs,
        custom_keywords: &kws,
        sources: &sources,
    };
    let personalized = mode != "all";
    Ok(ranking::rank_articles(articles, &ctx, personalized))
}

#[tauri::command]
fn get_saved_articles(state: State<'_, AppState>) -> Result<Vec<ArticleRecord>, String> {
    state.db.list_saved_articles()
}

#[tauri::command]
fn set_article_read(state: State<'_, AppState>, id: String, is_read: bool) -> Result<(), String> {
    state.db.set_article_read(&id, is_read)
}

#[tauri::command]
fn set_article_saved(state: State<'_, AppState>, id: String, is_saved: bool) -> Result<(), String> {
    state.db.set_article_saved(&id, is_saved)
}

#[tauri::command]
fn get_events(state: State<'_, AppState>) -> Result<Vec<EventView>, String> {
    let raw = state.db.list_events()?;
    Ok(events::to_event_views(raw))
}

#[tauri::command]
fn get_event_platform_directory() -> Vec<EventPlatformInfo> {
    events::PLATFORM_DIRECTORY.to_vec()
}

#[tauri::command]
fn set_event_saved(state: State<'_, AppState>, id: String, is_saved: bool) -> Result<(), String> {
    state.db.set_event_saved(&id, is_saved)
}

#[derive(Debug, Deserialize)]
pub struct NewUserEventInput {
    pub title: String,
    pub organizer: Option<String>,
    pub location: Option<String>,
    pub is_turkiye: bool,
    pub format: String,
    pub application_deadline: Option<i64>,
    pub start_date: Option<i64>,
    pub registration_url: String,
    pub categories: Vec<String>,
    pub student_friendly: bool,
}

#[tauri::command]
fn add_user_event(state: State<'_, AppState>, input: NewUserEventInput) -> Result<(), String> {
    let valid_url = sanitizer::validate_external_url(&input.registration_url)?;
    let title = sanitizer::sanitize_plain_text(&input.title, 180);
    if title.is_empty() {
        return Err("Etkinlik adı boş olamaz.".to_string());
    }
    let now = Utc::now().timestamp();
    let id = format!("user-ev-{}-{}", now, &dedup::url_hash(&valid_url)[..8]);
    let format = match input.format.as_str() {
        "online" | "in_person" | "hybrid" => input.format,
        _ => "unknown".to_string(),
    };
    let ev = EventRecord {
        id,
        external_id: None,
        title,
        organizer: input.organizer.map(|s| sanitizer::sanitize_plain_text(&s, 100)).filter(|s| !s.is_empty()),
        location: input.location.map(|s| sanitizer::sanitize_plain_text(&s, 100)).filter(|s| !s.is_empty()),
        country: if input.is_turkiye { Some("Türkiye".to_string()) } else { None },
        is_turkiye: input.is_turkiye,
        format,
        application_deadline: input.application_deadline,
        start_date: input.start_date,
        end_date: None,
        requirements: None,
        categories: if input.categories.is_empty() {
            vec!["hackathons".to_string()]
        } else {
            input.categories
        },
        registration_url: valid_url,
        source_id: "user".to_string(),
        source_name: "Kullanıcı Ekledi".to_string(),
        student_friendly: input.student_friendly,
        is_saved: true,
        is_user_added: true,
        fetched_at: now,
    };
    state.db.upsert_event(&ev)?;
    Ok(())
}

#[tauri::command]
fn delete_user_event(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.delete_user_event(&id)
}

#[derive(Debug, Deserialize)]
pub struct PersonalizationPayload {
    pub interests: Vec<Interest>,
    pub hidden_categories: Vec<String>,
    pub followed_technologies: Vec<String>,
    pub custom_keywords: Vec<String>,
    pub content_language: String,
    pub ui_language: String,
    pub onboarding_completed: bool,
}

#[tauri::command]
fn save_personalization(
    state: State<'_, AppState>,
    payload: PersonalizationPayload,
) -> Result<UserPreferences, String> {
    state.db.save_interests(&payload.interests)?;
    state.db.save_hidden_categories(&payload.hidden_categories)?;
    state.db.save_followed_technologies(&payload.followed_technologies)?;
    state.db.save_custom_keywords(&payload.custom_keywords)?;

    let mut prefs = state.db.get_preferences()?;
    prefs.content_language = match payload.content_language.as_str() {
        "tr" | "en" | "both" => payload.content_language,
        _ => "both".to_string(),
    };
    prefs.ui_language = match payload.ui_language.as_str() {
        "tr" | "en" => payload.ui_language,
        _ => "tr".to_string(),
    };
    prefs.onboarding_completed = payload.onboarding_completed;
    state.db.save_preferences(&prefs)?;
    Ok(prefs)
}

#[tauri::command]
fn save_preferences(
    app: AppHandle,
    state: State<'_, AppState>,
    prefs: UserPreferences,
) -> Result<UserPreferences, String> {
    let autostart_mgr = app.autolaunch();
    if prefs.autostart {
        let _ = autostart_mgr.enable();
    } else {
        let _ = autostart_mgr.disable();
    }

    if let Some(win) = app.get_webview_window("main") {
        window_manager::apply_window_mode(&win, &prefs.window.window_mode);
    }
    if let Ok(mut cache) = state.window_cache.lock() {
        *cache = prefs.window.clone();
    }
    state.db.save_preferences(&prefs)?;
    Ok(prefs)
}

#[tauri::command]
fn set_active_feed_mode(
    state: State<'_, AppState>,
    mode: String,
) -> Result<UserPreferences, String> {
    let mut prefs = state.db.get_preferences()?;
    prefs.active_feed_mode = if mode == "all" {
        "all".to_string()
    } else {
        "personalized".to_string()
    };
    state.db.save_preferences(&prefs)?;
    Ok(prefs)
}

#[tauri::command]
fn set_display_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    display_mode: String,
) -> Result<UserPreferences, String> {
    let mut prefs = state.db.get_preferences()?;
    prefs.window.display_mode = if display_mode == "expanded" {
        "expanded".to_string()
    } else {
        "compact".to_string()
    };
    if let Some(win) = app.get_webview_window("main") {
        window_manager::apply_display_size(&win, &prefs.window);
    }
    if let Ok(mut cache) = state.window_cache.lock() {
        *cache = prefs.window.clone();
    }
    state.db.save_preferences(&prefs)?;
    Ok(prefs)
}

#[tauri::command]
fn set_window_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    window_mode: String,
) -> Result<UserPreferences, String> {
    let mut prefs = state.db.get_preferences()?;
    prefs.window.window_mode = match window_mode.as_str() {
        "always_on_top" | "desktop_only" => window_mode,
        _ => "normal".to_string(),
    };
    if let Some(win) = app.get_webview_window("main") {
        window_manager::apply_window_mode(&win, &prefs.window.window_mode);
    }
    if let Ok(mut cache) = state.window_cache.lock() {
        *cache = prefs.window.clone();
    }
    state.db.save_preferences(&prefs)?;
    Ok(prefs)
}

#[tauri::command]
fn update_source_preference(
    state: State<'_, AppState>,
    source_id: String,
    enabled: bool,
    preference: String,
) -> Result<Vec<SourceRecord>, String> {
    state.db.update_source_pref(&source_id, enabled, &preference)?;
    state.db.list_sources()
}

#[tauri::command]
async fn add_custom_source(
    state: State<'_, AppState>,
    name: String,
    url: String,
    language: String,
    kind: String,
) -> Result<Vec<SourceRecord>, String> {
    let src = fetcher::validate_and_create_custom_source(
        &state.http,
        &name,
        &url,
        &language,
        &kind,
    )
    .await?;
    state.db.add_custom_source(&src)?;
    state.scheduler.manual_trigger.notify_one();
    state.db.list_sources()
}

#[tauri::command]
fn delete_custom_source(
    state: State<'_, AppState>,
    source_id: String,
) -> Result<Vec<SourceRecord>, String> {
    state.db.delete_custom_source(&source_id)?;
    state.db.list_sources()
}

#[tauri::command]
fn trigger_refresh(state: State<'_, AppState>) {
    state.scheduler.manual_trigger.notify_one();
}

#[tauri::command]
fn open_external_url(app: AppHandle, url: String) -> Result<(), String> {
    let safe = sanitizer::validate_external_url(&url)?;
    app.opener()
        .open_url(safe, None::<&str>)
        .map_err(|e| format!("Tarayıcı açılamadı: {e}"))
}

#[tauri::command]
fn send_test_notification() -> Result<(), String> {
    notifier::send_native_toast(
        "DevPulse · Test Bildirimi",
        "Masaüstü bildirimleri aktif. Tıkladığınızda ilgili bağlantı tarayıcıda açılır.",
        Some("https://github.com/"),
    )
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn exit_app(app: AppHandle, state: State<'_, AppState>) {
    state.flush_window_settings();
    let _ = state.scheduler.shutdown_tx.send(true);
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !win_state::acquire_single_instance_lock() {
        return;
    }

    let db_path = resolve_db_path();
    let db = Arc::new(Database::open(&db_path).expect("Veritabanı başlatılamadı"));
    let http = fetcher::build_http_client().expect("HTTP istemcisi başlatılamadı");

    let db_for_setup = Arc::clone(&db);
    let http_for_setup = http.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(move |app| {
            let handle = app.handle().clone();
            window_manager::setup_tray(&handle)?;

            let prefs = db_for_setup.get_preferences().unwrap_or_default();
            if let Some(win) = app.get_webview_window("main") {
                window_manager::restore_window_state(&win, &prefs.window);
            }

            let scheduler = scheduler::start_scheduler(
                handle,
                Arc::clone(&db_for_setup),
                http_for_setup,
            );

            app.manage(AppState {
                db: db_for_setup,
                http,
                scheduler,
                window_cache: Arc::new(Mutex::new(prefs.window)),
                window_save_gen: Arc::new(AtomicU64::new(0)),
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.app_handle();
            if let Some(st) = app.try_state::<AppState>() {
                let current_mode = st
                    .window_cache
                    .lock()
                    .map(|c| c.window_mode.clone())
                    .unwrap_or_else(|_| "normal".to_string());
                if let Some(webwin) = app.get_webview_window(window.label()) {
                    window_manager::handle_window_event(&webwin, event, &current_mode);
                }

                let mut dirty = false;
                match event {
                    WindowEvent::Moved(pos) => {
                        if let Ok(mut cache) = st.window_cache.lock() {
                            cache.x = Some(pos.x);
                            cache.y = Some(pos.y);
                            dirty = true;
                        }
                    }
                    WindowEvent::Resized(size) => {
                        if size.width >= 340 && size.height >= 460 {
                            if let Some(webwin) = app.get_webview_window(window.label()) {
                                let scale = webwin.scale_factor().unwrap_or(1.0);
                                let lw = (size.width as f64 / scale).round() as u32;
                                let lh = (size.height as f64 / scale).round() as u32;
                                if let Ok(mut cache) = st.window_cache.lock() {
                                    if cache.display_mode == "expanded" {
                                        cache.expanded_width = lw;
                                        cache.expanded_height = lh;
                                    } else {
                                        cache.compact_width = lw;
                                        cache.compact_height = lh;
                                    }
                                    dirty = true;
                                }
                            }
                        }
                    }
                    WindowEvent::CloseRequested { .. } => {
                        st.flush_window_settings();
                    }
                    _ => {}
                }

                if dirty {
                    // Debounce SQLite write (500ms) so dragging/resizing never hammers disk
                    let gen = st.window_save_gen.fetch_add(1, Ordering::SeqCst) + 1;
                    let gen_ref = Arc::clone(&st.window_save_gen);
                    let cache_ref = Arc::clone(&st.window_cache);
                    let db_ref = Arc::clone(&st.db);
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(500)).await;
                        if gen_ref.load(Ordering::SeqCst) == gen {
                            if let Ok(ws) = cache_ref.lock().map(|c| c.clone()) {
                                if let Ok(mut prefs) = db_ref.get_preferences() {
                                    prefs.window = ws;
                                    let _ = db_ref.save_preferences(&prefs);
                                }
                            }
                        }
                    });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap,
            get_articles,
            get_saved_articles,
            set_article_read,
            set_article_saved,
            get_events,
            get_event_platform_directory,
            set_event_saved,
            add_user_event,
            delete_user_event,
            save_personalization,
            save_preferences,
            set_active_feed_mode,
            set_display_mode,
            set_window_mode,
            update_source_preference,
            add_custom_source,
            delete_custom_source,
            trigger_refresh,
            open_external_url,
            send_test_notification,
            hide_to_tray,
            exit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
