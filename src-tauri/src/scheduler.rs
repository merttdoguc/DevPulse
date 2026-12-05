use chrono::Utc;
use serde::Serialize;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{watch, Mutex, Notify};

use crate::db::Database;
use crate::events;
use crate::fetcher;
use crate::notifier;
use crate::ranking::{self, RankingContext};
use crate::win_state;

#[derive(Debug, Clone, Serialize, Default)]
pub struct SyncStatus {
    pub is_syncing: bool,
    pub offline: bool,
    pub last_success_at: Option<i64>,
    pub last_error: Option<String>,
    pub sources_checked: usize,
    pub sources_failed: usize,
}

pub struct SchedulerHandle {
    pub manual_trigger: Arc<Notify>,
    pub shutdown_tx: watch::Sender<bool>,
    pub status: Arc<Mutex<SyncStatus>>,
    pub sync_lock: Arc<Mutex<()>>,
}

pub fn start_scheduler(
    app: AppHandle,
    db: Arc<Database>,
    client: reqwest::Client,
) -> SchedulerHandle {
    let manual_trigger = Arc::new(Notify::new());
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
    let status = Arc::new(Mutex::new(SyncStatus::default()));
    let sync_lock = Arc::new(Mutex::new(()));

    let trigger_clone = Arc::clone(&manual_trigger);
    let status_clone = Arc::clone(&status);
    let lock_clone = Arc::clone(&sync_lock);

    tauri::async_runtime::spawn(async move {
        let mut last_sync_wall: i64;
        let mut last_tick_instant = Instant::now();
        let mut last_tick_sys = SystemTime::now();

        // Initial sync 2 seconds after startup so window paints immediately
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(2)) => {}
            _ = trigger_clone.notified() => {}
            _ = shutdown_rx.changed() => { return; }
        }

        run_sync_cycle(&app, &db, &client, &status_clone, &lock_clone, false).await;
        last_sync_wall = Utc::now().timestamp();

        let mut interval = tokio::time::interval(Duration::from_secs(60));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        break;
                    }
                }
                _ = trigger_clone.notified() => {
                    run_sync_cycle(&app, &db, &client, &status_clone, &lock_clone, true).await;
                    last_sync_wall = Utc::now().timestamp();
                    last_tick_instant = Instant::now();
                    last_tick_sys = SystemTime::now();
                }
                _ = interval.tick() => {
                    let now_wall = Utc::now().timestamp();
                    let inst_elapsed = last_tick_instant.elapsed().as_secs() as i64;
                    let sys_elapsed = last_tick_sys
                        .elapsed()
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(inst_elapsed);

                    last_tick_instant = Instant::now();
                    last_tick_sys = SystemTime::now();

                    let prefs = db.get_preferences().unwrap_or_default();
                    let base_mins = prefs.refresh_interval_min.max(5) as i64;
                    let idle_secs = win_state::get_user_idle_seconds();
                    let effective_mins = if idle_secs >= 300 {
                        base_mins.max(30)
                    } else {
                        base_mins
                    };

                    // Sleep/resume detection: wall-clock jumped ahead of monotonic clock by > 120s
                    let resumed_from_sleep = (sys_elapsed - inst_elapsed) > 120;
                    let cache_outdated = (now_wall - last_sync_wall) >= (effective_mins * 60);

                    if cache_outdated || (resumed_from_sleep && (now_wall - last_sync_wall) >= (base_mins * 60)) {
                        run_sync_cycle(&app, &db, &client, &status_clone, &lock_clone, false).await;
                        last_sync_wall = Utc::now().timestamp();
                    }
                }
            }
        }
    });

    SchedulerHandle {
        manual_trigger,
        shutdown_tx,
        status,
        sync_lock,
    }
}

pub async fn run_sync_cycle(
    app: &AppHandle,
    db: &Arc<Database>,
    client: &reqwest::Client,
    status_arc: &Arc<Mutex<SyncStatus>>,
    sync_lock: &Arc<Mutex<()>>,
    force: bool,
) {
    let Ok(_guard) = sync_lock.try_lock() else {
        return;
    };

    {
        let mut st = status_arc.lock().await;
        st.is_syncing = true;
        let _ = app.emit("sync-status", st.clone());
    }

    let news_res = fetcher::sync_news_sources(db, client, force).await;
    let events_before_ids: std::collections::HashSet<String> = db
        .list_events()
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.id)
        .collect();
    let events_res = events::sync_events(db, client).await;

    // Periodic cache cleanup preserving bookmarked items
    let _ = db.cleanup_expired_data(30);

    let now = Utc::now().timestamp();
    let mut new_article_ids = Vec::new();
    let offline: bool;
    let mut sources_checked = 0usize;
    let mut sources_failed = 0usize;
    let mut last_error: Option<String> = None;

    match news_res {
        Ok(sum) => {
            new_article_ids = sum.new_article_ids;
            offline = sum.all_failed;
            sources_checked = sum.sources_checked;
            sources_failed = sum.sources_failed;
            if offline {
                last_error = Some("İnternet bağlantısı veya kaynaklara erişim yok.".to_string());
            }
        }
        Err(e) => {
            offline = true;
            last_error = Some(e);
        }
    }

    let new_events_count = events_res.unwrap_or(0);

    // Check notifications
    let prefs = db.get_preferences().unwrap_or_default();
    if !prefs.initial_sync_done {
        let mut updated = prefs;
        updated.initial_sync_done = true;
        let _ = db.save_preferences(&updated);
    } else if !new_article_ids.is_empty() || new_events_count > 0 {
        let all_articles = db.list_articles(300).unwrap_or_default();
        let new_set: std::collections::HashSet<&str> =
            new_article_ids.iter().map(|s| s.as_str()).collect();
        let fresh_only: Vec<_> = all_articles
            .into_iter()
            .filter(|a| new_set.contains(a.id.as_str()))
            .collect();

        let interests = db.get_interests().unwrap_or_default();
        let hidden = db.get_hidden_categories().unwrap_or_default();
        let techs = db.get_followed_technologies().unwrap_or_default();
        let kws = db.get_custom_keywords().unwrap_or_default();
        let sources = db.list_sources().unwrap_or_default();
        let ctx = RankingContext {
            prefs: &prefs,
            interests: &interests,
            hidden_categories: &hidden,
            followed_technologies: &techs,
            custom_keywords: &kws,
            sources: &sources,
        };
        let ranked_fresh = ranking::rank_articles(fresh_only, &ctx, true);

        let new_events: Vec<_> = db
            .list_events()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| !events_before_ids.contains(&e.id))
            .collect();

        let win = app.get_webview_window("main");
        notifier::notify_new_content(db, win.as_ref(), &ranked_fresh, &new_events);
    }

    {
        let mut st = status_arc.lock().await;
        st.is_syncing = false;
        st.offline = offline;
        st.sources_checked = sources_checked;
        st.sources_failed = sources_failed;
        st.last_error = last_error;
        if !offline {
            st.last_success_at = Some(now);
        }
        let _ = app.emit("sync-status", st.clone());
    }

    if !new_article_ids.is_empty() || force {
        let _ = app.emit("articles-updated", ());
    }
    if new_events_count > 0 || force {
        let _ = app.emit("events-updated", ());
    }
}
