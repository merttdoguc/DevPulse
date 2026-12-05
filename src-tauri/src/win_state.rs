#[cfg(windows)]
mod imp {
    use std::sync::OnceLock;
    use windows::core::w;
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND};
    use windows::Win32::System::SystemInformation::GetTickCount64;
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_QUIET_TIME,
        QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    static INSTANCE_GUARD: OnceLock<isize> = OnceLock::new();

    /// Acquire a per-user named Win32 mutex so only one DevPulse instance runs at a time.
    /// Returns `true` if this is the primary instance, `false` if another instance is already running.
    pub fn acquire_single_instance_lock() -> bool {
        let res = unsafe { CreateMutexW(None, false, w!("Local\\DevPulseDesktopWidgetMutex")) };
        match res {
            Ok(handle) => {
                let already = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
                if already {
                    return false;
                }
                let _ = INSTANCE_GUARD.set(handle.0 as isize);
                true
            }
            Err(_) => true,
        }
    }

    pub fn get_user_idle_seconds() -> u64 {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        let ok = unsafe { GetLastInputInfo(&mut info) }.as_bool();
        if !ok {
            return 0;
        }
        let tick = unsafe { GetTickCount64() };
        let last = info.dwTime as u64;
        let tick32 = tick & 0xFFFF_FFFF;
        let elapsed_ms = if tick32 >= last {
            tick32 - last
        } else {
            (0x1_0000_0000u64 - last) + tick32
        };
        elapsed_ms / 1000
    }

    pub fn is_dnd_or_fullscreen() -> bool {
        match unsafe { SHQueryUserNotificationState() } {
            Ok(state) => {
                state == QUNS_BUSY
                    || state == QUNS_RUNNING_D3D_FULL_SCREEN
                    || state == QUNS_PRESENTATION_MODE
                    || state == QUNS_QUIET_TIME
            }
            Err(_) => false,
        }
    }

    pub fn is_foreground_hwnd(hwnd_val: isize) -> bool {
        if hwnd_val == 0 {
            return false;
        }
        let fg = unsafe { GetForegroundWindow() };
        fg.0 as isize == hwnd_val
    }

    pub fn send_window_to_bottom(hwnd_val: isize) {
        if hwnd_val == 0 {
            return;
        }
        let hwnd = HWND(hwnd_val as *mut core::ffi::c_void);
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
        };
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn acquire_single_instance_lock() -> bool {
        true
    }
    pub fn get_user_idle_seconds() -> u64 {
        0
    }
    pub fn is_dnd_or_fullscreen() -> bool {
        false
    }
    pub fn is_foreground_hwnd(_hwnd_val: isize) -> bool {
        false
    }
    pub fn send_window_to_bottom(_hwnd_val: isize) {}
}

pub use imp::{
    acquire_single_instance_lock, get_user_idle_seconds, is_dnd_or_fullscreen, is_foreground_hwnd,
    send_window_to_bottom,
};
