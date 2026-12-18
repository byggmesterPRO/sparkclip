use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::core::{BOOL, PCWSTR, w};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SW_SHOWNORMAL, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn read_system_dark_mode() -> bool {
    let subkey = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let value = w!("AppsUseLightTheme");
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey, Some(0), KEY_READ, &mut hkey).is_ok() {
            let mut data: u32 = 0;
            let mut size = std::mem::size_of::<u32>() as u32;
            let mut reg_type = REG_DWORD;
            let ok = RegQueryValueExW(
                hkey,
                value,
                None,
                Some(&mut reg_type),
                Some(&mut data as *mut u32 as *mut u8),
                Some(&mut size),
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            if ok {
                return data == 0;
            }
        }
    }
    true
}

/// Reads Windows DWM AccentColor (ABGR DWORD) and returns contrast-adjusted RGB for the current theme.
pub fn read_system_accent(dark: bool) -> Option<(u8, u8, u8)> {
    let subkey = w!("Software\\Microsoft\\Windows\\DWM");
    let value = w!("AccentColor");
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey, Some(0), KEY_READ, &mut hkey).is_ok() {
            let mut abgr: u32 = 0;
            let mut size = std::mem::size_of::<u32>() as u32;
            let mut reg_type = REG_DWORD;
            let ok = RegQueryValueExW(
                hkey,
                value,
                None,
                Some(&mut reg_type),
                Some(&mut abgr as *mut u32 as *mut u8),
                Some(&mut size),
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            if ok {
                let r = (abgr & 0xFF) as f32;
                let g = ((abgr >> 8) & 0xFF) as f32;
                let b = ((abgr >> 16) & 0xFF) as f32;
                return Some(ensure_contrast((r, g, b), dark));
            }
        }
    }
    None
}

/// Keeps Windows accent readable on dark (#20232b) or light (#f6f8fc) surfaces.
fn ensure_contrast((r, g, b): (f32, f32, f32), dark: bool) -> (u8, u8, u8) {
    let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if dark {
        // Lift dark accents so they pop on #20232b (>= 4.5:1)
        if lum < 155.0 {
            let mix = ((175.0 - lum) / 175.0).clamp(0.25, 0.65);
            return (
                (r + (255.0 - r) * mix).round() as u8,
                (g + (255.0 - g) * mix).round() as u8,
                (b + (255.0 - b) * mix).round() as u8,
            );
        }
    } else {
        // Darken bright accents so they stay readable on #f6f8fc
        if lum > 130.0 {
            let factor = (105.0 / lum.max(1.0)).clamp(0.35, 0.78);
            return (
                (r * factor).round() as u8,
                (g * factor).round() as u8,
                (b * factor).round() as u8,
            );
        }
    }
    (r.round() as u8, g.round() as u8, b.round() as u8)
}

pub fn read_reduce_motion() -> bool {
    unsafe {
        let mut enabled = BOOL(1);
        if SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&mut enabled as *mut BOOL as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
        {
            return !enabled.as_bool();
        }
    }
    false
}

pub fn is_autostart_enabled() -> bool {
    let subkey = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = w!("SparkClip");
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey, Some(0), KEY_READ, &mut hkey).is_ok() {
            let mut size: u32 = 0;
            let mut reg_type = REG_SZ;
            let ok = RegQueryValueExW(
                hkey,
                name,
                None,
                Some(&mut reg_type),
                None,
                Some(&mut size),
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            return ok && size > 2;
        }
    }
    false
}

pub fn set_autostart(enabled: bool) -> bool {
    let subkey = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = w!("SparkClip");
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey, Some(0), KEY_WRITE, &mut hkey).is_err() {
            return false;
        }
        let ok = if enabled {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\" --minimized", exe.display());
                let wide = to_wide(&cmd);
                let bytes = std::slice::from_raw_parts(
                    wide.as_ptr() as *const u8,
                    wide.len() * std::mem::size_of::<u16>(),
                );
                RegSetValueExW(hkey, name, Some(0), REG_SZ, Some(bytes)).is_ok()
            } else {
                false
            }
        } else {
            let _ = RegDeleteValueW(hkey, name);
            true
        };
        let _ = RegCloseKey(hkey);
        ok
    }
}

pub fn is_windows_clipboard_history_disabled() -> bool {
    let subkey = w!("Software\\Microsoft\\Clipboard");
    let value = w!("EnableClipboardHistory");
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey, Some(0), KEY_READ, &mut hkey).is_ok() {
            let mut data: u32 = 1;
            let mut size = std::mem::size_of::<u32>() as u32;
            let mut reg_type = REG_DWORD;
            let ok = RegQueryValueExW(
                hkey,
                value,
                None,
                Some(&mut reg_type),
                Some(&mut data as *mut u32 as *mut u8),
                Some(&mut size),
            )
            .is_ok();
            let _ = RegCloseKey(hkey);
            if ok {
                return data == 0;
            }
        }
    }
    false
}

pub fn set_windows_clipboard_history_disabled(disable: bool) -> bool {
    let subkey = w!("Software\\Microsoft\\Clipboard");
    let value = w!("EnableClipboardHistory");
    unsafe {
        let mut hkey = HKEY::default();
        let created = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey,
            Some(0),
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        );
        if created.is_err() {
            return false;
        }
        let val: u32 = if disable { 0 } else { 1 };
        let bytes = std::slice::from_raw_parts(
            &val as *const u32 as *const u8,
            std::mem::size_of::<u32>(),
        );
        let ok = RegSetValueExW(hkey, value, Some(0), REG_DWORD, Some(bytes)).is_ok();
        let _ = RegCloseKey(hkey);
        ok
    }
}

pub fn open_shell_path(path: &str) {
    let wide_path = to_wide(path);
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide_path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn open_in_explorer(dir: &str, first_file: Option<&str>) {
    if let Some(file) = first_file {
        let full = format!("{dir}\\{file}");
        let args = to_wide(&format!("/select,\"{full}\""));
        unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                w!("explorer.exe"),
                PCWSTR(args.as_ptr()),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
    } else {
        open_shell_path(dir);
    }
}
