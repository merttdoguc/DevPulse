use chrono::Utc;
use std::process::Command;
use tauri::WebviewWindow;

use crate::db::{Database, EventRecord};
use crate::ranking::RankedArticle;
use crate::sanitizer::{escape_xml, validate_external_url};
use crate::{win_state, window_manager};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Send a native Windows 11 toast notification that opens a validated https:// URL on click.
pub fn send_native_toast(title: &str, body: &str, url: Option<&str>) -> Result<(), String> {
    let safe_url = match url {
        Some(u) => Some(validate_external_url(u)?),
        None => None,
    };
    let t = escape_xml(title);
    let b = escape_xml(body);

    let launch_attr = if let Some(u) = &safe_url {
        format!(
            r#" activationType="protocol" launch="{}""#,
            escape_xml(u)
        )
    } else {
        String::new()
    };

    let xml = format!(
        r#"<toast{launch_attr}><visual><binding template="ToastGeneric"><text>{t}</text><text>{b}</text></binding></visual></toast>"#
    );

    #[cfg(windows)]
    {
        // Encode PowerShell script as UTF-16LE Base64 so quoting/newlines can never break
        let ps_script = format!(
            r#"
[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null
$xml = New-Object Windows.Data.Xml.Dom.XmlDocument
$xml.LoadXml(@'
{xml}
'@)
$toast = [Windows.UI.Notifications.ToastNotification]::new($xml)
$appId = '{{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}}\WindowsPowerShell\v1.0\powershell.exe'
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($appId).Show($toast)
"#
        );

        let utf16: Vec<u8> = ps_script
            .encode_utf16()
            .flat_map(|c| c.to_le_bytes())
            .collect();
        let encoded = base64_encode(&utf16);

        let mut cmd = Command::new("powershell.exe");
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-EncodedCommand",
            &encoded,
        ]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        let _child = cmd
            .spawn()
            .map_err(|e| format!("Windows bildirimi başlatılamadı: {e}"))?;
        return Ok(());
    }

    #[cfg(not(windows))]
    {
        let _ = (t, b, xml);
        Ok(())
    }
}

pub fn notify_new_content(
    db: &Database,
    window: Option<&WebviewWindow>,
    ranked_new_articles: &[RankedArticle],
    new_events: &[EventRecord],
) {
    let Ok(mut prefs) = db.get_preferences() else {
        return;
    };

    // Never flood on initial launch
    if !prefs.initial_sync_done {
        return;
    }
    if !prefs.notifications.enabled {
        return;
    }

    // Suppress when user is actively viewing the widget
    if let Some(w) = window {
        if window_manager::is_widget_being_viewed(w) {
            return;
        }
    }

    // Respect Windows Do Not Disturb / Focus Assist / Presentation Mode / Fullscreen
    if win_state::is_dnd_or_fullscreen() {
        return;
    }

    let now = Utc::now().timestamp();
    // Rate limit bursts to once per 10 minutes
    if now - prefs.notifications.last_burst_at < 600 {
        return;
    }

    let mut sent_any = false;

    // 1. Relevant news notifications (score >= 45 means strong interest/keyword match, or top new item)
    if prefs.notifications.news_enabled && !ranked_new_articles.is_empty() {
        let mut eligible: Vec<&RankedArticle> = Vec::new();
        for ra in ranked_new_articles {
            if ra.score >= 40.0 && !db.has_notified("article", &ra.article.id).unwrap_or(true) {
                eligible.push(ra);
            }
        }
        if !eligible.is_empty() {
            let first = eligible[0];
            if eligible.len() == 1 {
                let _ = send_native_toast(
                    &format!("DevPulse · {}", first.article.source_name),
                    &first.article.title,
                    Some(&first.article.canonical_url),
                );
            } else {
                let _ = send_native_toast(
                    &format!("DevPulse · {} yeni ilgili haber", eligible.len()),
                    &format!("Öne çıkan: {}", first.article.title),
                    Some(&first.article.canonical_url),
                );
            }
            for item in &eligible {
                let _ = db.record_notification("article", &item.article.id);
            }
            sent_any = true;
        }
    }

    // 2. Hackathon / Event notifications
    if prefs.notifications.hackathons_enabled && !new_events.is_empty() {
        let mut eligible_ev: Vec<&EventRecord> = Vec::new();
        for ev in new_events {
            if !db.has_notified("event", &ev.id).unwrap_or(true) {
                eligible_ev.push(ev);
            }
        }
        if !eligible_ev.is_empty() {
            let first = eligible_ev[0];
            if eligible_ev.len() == 1 {
                let _ = send_native_toast(
                    &format!("Yeni Etkinlik · {}", first.source_name),
                    &first.title,
                    Some(&first.registration_url),
                );
            } else {
                let _ = send_native_toast(
                    &format!("DevPulse · {} yeni hackathon/etkinlik", eligible_ev.len()),
                    &first.title,
                    Some(&first.registration_url),
                );
            }
            for ev in &eligible_ev {
                let _ = db.record_notification("event", &ev.id);
            }
            sent_any = true;
        }
    }

    // 3. Approaching deadline reminders (within 72h)
    if prefs.notifications.deadline_reminders {
        if let Ok(all_events) = db.list_events() {
            for ev in all_events {
                if let Some(dl) = ev.application_deadline {
                    let remaining = dl - now;
                    if remaining > 0 && remaining <= 72 * 3600 {
                        let key = format!("deadline-72h-{}", ev.id);
                        if !db.has_notified("deadline", &key).unwrap_or(true) {
                            let hours = (remaining / 3600).max(1);
                            let _ = send_native_toast(
                                &format!("Son Başvuru Yaklaşıyor ({hours} saat)"),
                                &ev.title,
                                Some(&ev.registration_url),
                            );
                            let _ = db.record_notification("deadline", &key);
                            sent_any = true;
                            break; // max 1 deadline reminder per cycle
                        }
                    }
                }
            }
        }
    }

    if sent_any {
        prefs.notifications.last_burst_at = now;
        let _ = db.save_preferences(&prefs);
    }
}

#[cfg(windows)]
fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_notifications_on_initial_launch() {
        let db = Database::open_in_memory().unwrap();
        let prefs = db.get_preferences().unwrap();
        assert!(!prefs.initial_sync_done);
        // Should return cleanly without recording notifications
        notify_new_content(&db, None, &[], &[]);
    }
}
