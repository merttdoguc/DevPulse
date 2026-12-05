use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR missing"));
    let src_icon = PathBuf::from("icons/icon.ico");
    let dst_icon = out_dir.join("devpulse_app.ico");
    if src_icon.exists() {
        let _ = std::fs::copy(&src_icon, &dst_icon);
    }

    let win_attrs = tauri_build::WindowsAttributes::new().window_icon_path(&dst_icon);
    let attrs = tauri_build::Attributes::new().windows_attributes(win_attrs);
    tauri_build::try_build(attrs).expect("failed to run tauri-build");
}
