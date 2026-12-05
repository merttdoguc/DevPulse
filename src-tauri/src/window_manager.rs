use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, WebviewWindow, WindowEvent,
};

use crate::win_state;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSettings {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub compact_width: u32,
    pub compact_height: u32,
    pub expanded_width: u32,
    pub expanded_height: u32,
    pub display_mode: String, // "compact" | "expanded"
    pub window_mode: String,  // "normal" | "always_on_top" | "desktop_only"
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            compact_width: 420,
            compact_height: 660,
            expanded_width: 840,
            expanded_height: 720,
            display_mode: "compact".to_string(),
            window_mode: "normal".to_string(),
        }
    }
}

pub fn get_hwnd_isize(window: &WebviewWindow) -> isize {
    #[cfg(windows)]
    {
        if let Ok(hwnd) = window.hwnd() {
            return hwnd.0 as isize;
        }
    }
    let _ = window;
    0
}

pub fn is_widget_being_viewed(window: &WebviewWindow) -> bool {
    let visible = window.is_visible().unwrap_or(false);
    if !visible {
        return false;
    }
    let minimized = window.is_minimized().unwrap_or(false);
    if minimized {
        return false;
    }
    if window.is_focused().unwrap_or(false) {
        return true;
    }
    let hwnd = get_hwnd_isize(window);
    win_state::is_foreground_hwnd(hwnd)
}

pub fn apply_window_mode(window: &WebviewWindow, mode: &str) {
    match mode {
        "always_on_top" => {
            let _ = window.set_always_on_top(true);
        }
        "desktop_only" => {
            let _ = window.set_always_on_top(false);
            let hwnd = get_hwnd_isize(window);
            win_state::send_window_to_bottom(hwnd);
        }
        _ => {
            let _ = window.set_always_on_top(false);
        }
    }
}

pub fn apply_display_size(window: &WebviewWindow, settings: &WindowSettings) {
    let (w, h) = if settings.display_mode == "expanded" {
        (settings.expanded_width.max(640), settings.expanded_height.max(540))
    } else {
        (settings.compact_width.max(340), settings.compact_height.max(460))
    };
    let _ = window.set_size(Size::Logical(LogicalSize::new(w as f64, h as f64)));
}

pub fn restore_window_state(window: &WebviewWindow, settings: &WindowSettings) {
    apply_display_size(window, settings);

    let monitors = window.available_monitors().unwrap_or_default();
    let mut positioned = false;

    if let (Some(x), Some(y)) = (settings.x, settings.y) {
        let valid = monitors.iter().any(|m| {
            let pos = m.position();
            let size = m.size();
            let mx2 = pos.x + size.width as i32;
            let my2 = pos.y + size.height as i32;
            x >= pos.x - 100 && x < mx2 - 40 && y >= pos.y - 20 && y < my2 - 40
        });
        if valid {
            let _ = window.set_position(PhysicalPosition::new(x, y));
            positioned = true;
        }
    }

    if !positioned {
        if let Ok(Some(primary)) = window.primary_monitor() {
            let pos = primary.position();
            let size = primary.size();
            let scale = primary.scale_factor();
            let win_w = ((if settings.display_mode == "expanded" {
                settings.expanded_width
            } else {
                settings.compact_width
            }) as f64
                * scale) as i32;
            let target_x = pos.x + (size.width as i32 - win_w - 24).max(16);
            let target_y = pos.y + 24;
            let _ = window.set_position(PhysicalPosition::new(target_x, target_y));
        }
    }

    apply_window_mode(window, &settings.window_mode);
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "tray_show", "DevPulse'u Göster / Gizle", true, None::<&str>)?;
    let refresh_item = MenuItem::with_id(app, "tray_refresh", "Şimdi Yenile", true, None::<&str>)?;
    let mode_item = MenuItem::with_id(app, "tray_toggle_mode", "Kompakt / Geniş Mod", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "tray_quit", "Tamamen Çıkış", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_item, &refresh_item, &mode_item, &quit_item])?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("DevPulse — Teknoloji Haber & Fırsat Widget'ı")
        .show_menu_on_left_click(false);

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    builder
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray_show" => toggle_window_visibility(app),
            "tray_refresh" => {
                let _ = app.emit("tray-refresh-requested", ());
            }
            "tray_toggle_mode" => {
                let _ = app.emit("tray-toggle-mode-requested", ());
            }
            "tray_quit" => {
                if let Some(st) = app.try_state::<crate::AppState>() {
                    st.flush_window_settings();
                    let _ = st.scheduler.shutdown_tx.send(true);
                }
                let _ = app.emit("app-exiting", ());
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                show_and_focus_window(app);
            }
        })
        .build(app)?;

    Ok(())
}

pub fn show_and_focus_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

pub fn toggle_window_visibility(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false) {
            let _ = win.hide();
        } else {
            show_and_focus_window(app);
        }
    }
}

pub fn handle_window_event(window: &WebviewWindow, event: &WindowEvent, current_mode: &str) {
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let _ = window.hide();
        }
        WindowEvent::Focused(false) => {
            if current_mode == "desktop_only" {
                let hwnd = get_hwnd_isize(window);
                win_state::send_window_to_bottom(hwnd);
            }
        }
        _ => {}
    }
}
