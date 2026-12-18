use crate::win32::privacy::{foreground_app_info, is_app_excluded, is_open_clipboard_sensitive};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_DIB, CF_DIBV5, CF_HDROP, CF_UNICODETEXT};
use windows::Win32::UI::Shell::{DragQueryFileW, DROPFILES, HDROP};

static IGNORE_UNTIL_MS: AtomicU64 = AtomicU64::new(0);
static START_EPOCH: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

fn now_ms() -> u64 {
    START_EPOCH
        .get_or_init(Instant::now)
        .elapsed()
        .as_millis() as u64
}

pub fn suppress_self_capture_for(ms: u64) {
    IGNORE_UNTIL_MS.store(now_ms().saturating_add(ms), Ordering::SeqCst);
}

pub fn is_self_capture_suppressed() -> bool {
    now_ms() <= IGNORE_UNTIL_MS.load(Ordering::SeqCst)
}

#[derive(Debug, Clone)]
pub enum ClipboardPayload {
    Text { text: String, source_app: String },
    Dib { bytes: Vec<u8>, source_app: String },
    Files { paths: Vec<String>, source_app: String },
}

fn open_clipboard_with_retry(owner: Option<HWND>) -> bool {
    for _ in 0..8 {
        unsafe {
            if OpenClipboard(owner).is_ok() {
                return true;
            }
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    false
}

pub fn read_clipboard(ignore_passwords: bool, excluded_apps: &[String]) -> Option<ClipboardPayload> {
    if is_self_capture_suppressed() {
        return None;
    }

    let (exe, friendly_app) = foreground_app_info();
    if exe.eq_ignore_ascii_case("sparkclip.exe") || is_app_excluded(&exe, excluded_apps) {
        return None;
    }

    if !open_clipboard_with_retry(None) {
        return None;
    }

    let result = unsafe {
        if ignore_passwords && is_open_clipboard_sensitive() {
            None
        } else if IsClipboardFormatAvailable(CF_HDROP.0 as u32).is_ok() {
            read_hdrop().map(|paths| ClipboardPayload::Files {
                paths,
                source_app: friendly_app.clone(),
            })
        } else if IsClipboardFormatAvailable(CF_DIBV5.0 as u32).is_ok() {
            read_global_bytes(CF_DIBV5.0 as u32).map(|bytes| ClipboardPayload::Dib {
                bytes,
                source_app: friendly_app.clone(),
            })
        } else if IsClipboardFormatAvailable(CF_DIB.0 as u32).is_ok() {
            read_global_bytes(CF_DIB.0 as u32).map(|bytes| ClipboardPayload::Dib {
                bytes,
                source_app: friendly_app.clone(),
            })
        } else if IsClipboardFormatAvailable(CF_UNICODETEXT.0 as u32).is_ok() {
            read_unicode_text().and_then(|text| {
                if text.trim().is_empty() {
                    None
                } else {
                    Some(ClipboardPayload::Text {
                        text,
                        source_app: friendly_app,
                    })
                }
            })
        } else {
            None
        }
    };

    unsafe {
        let _ = CloseClipboard();
    }
    result
}

pub fn read_text_simple() -> Option<String> {
    if !open_clipboard_with_retry(None) {
        return None;
    }
    let out = unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT.0 as u32).is_ok() {
            read_unicode_text()
        } else {
            None
        }
    };
    unsafe {
        let _ = CloseClipboard();
    }
    out
}

unsafe fn read_global_bytes(format: u32) -> Option<Vec<u8>> {
    let handle = GetClipboardData(format).ok()?;
    let hmem = HGLOBAL(handle.0);
    let size = GlobalSize(hmem);
    if size == 0 {
        return None;
    }
    let ptr = GlobalLock(hmem) as *const u8;
    if ptr.is_null() {
        return None;
    }
    let slice = std::slice::from_raw_parts(ptr, size);
    let bytes = slice.to_vec();
    let _ = GlobalUnlock(hmem);
    Some(bytes)
}

unsafe fn read_unicode_text() -> Option<String> {
    let handle = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
    let hmem = HGLOBAL(handle.0);
    let size = GlobalSize(hmem);
    if size < 2 {
        return None;
    }
    let ptr = GlobalLock(hmem) as *const u16;
    if ptr.is_null() {
        return None;
    }
    let max_u16 = size / 2;
    let slice = std::slice::from_raw_parts(ptr, max_u16);
    let len = slice.iter().position(|&c| c == 0).unwrap_or(max_u16);
    let text = String::from_utf16_lossy(&slice[..len]);
    let _ = GlobalUnlock(hmem);
    Some(text)
}

unsafe fn read_hdrop() -> Option<Vec<String>> {
    let handle = GetClipboardData(CF_HDROP.0 as u32).ok()?;
    let hdrop = HDROP(handle.0);
    let count = DragQueryFileW(hdrop, u32::MAX, None);
    if count == 0 {
        return None;
    }
    let mut paths = Vec::with_capacity(count as usize);
    for idx in 0..count {
        let len = DragQueryFileW(hdrop, idx, None);
        if len == 0 {
            continue;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        DragQueryFileW(hdrop, idx, Some(&mut buf));
        paths.push(String::from_utf16_lossy(&buf[..len as usize]));
    }
    if paths.is_empty() {
        None
    } else {
        Some(paths)
    }
}

pub fn write_text(text: &str) -> bool {
    suppress_self_capture_for(500);
    if !open_clipboard_with_retry(None) {
        return false;
    }
    let ok = unsafe {
        let _ = EmptyClipboard();
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let byte_len = wide.len() * std::mem::size_of::<u16>();
        match GlobalAlloc(GMEM_MOVEABLE, byte_len) {
            Ok(hmem) => {
                let ptr = GlobalLock(hmem) as *mut u16;
                if !ptr.is_null() {
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
                    let _ = GlobalUnlock(hmem);
                    SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(hmem.0))).is_ok()
                } else {
                    false
                }
            }
            Err(_) => false,
        }
    };
    unsafe {
        let _ = CloseClipboard();
    }
    ok
}

pub fn write_dib(dib: &[u8]) -> bool {
    suppress_self_capture_for(500);
    if !open_clipboard_with_retry(None) {
        return false;
    }
    let ok = unsafe {
        let _ = EmptyClipboard();
        match GlobalAlloc(GMEM_MOVEABLE, dib.len()) {
            Ok(hmem) => {
                let ptr = GlobalLock(hmem) as *mut u8;
                if !ptr.is_null() {
                    std::ptr::copy_nonoverlapping(dib.as_ptr(), ptr, dib.len());
                    let _ = GlobalUnlock(hmem);
                    SetClipboardData(CF_DIB.0 as u32, Some(HANDLE(hmem.0))).is_ok()
                } else {
                    false
                }
            }
            Err(_) => false,
        }
    };
    unsafe {
        let _ = CloseClipboard();
    }
    ok
}

pub fn write_files(paths: &[String]) -> bool {
    if paths.is_empty() {
        return false;
    }
    suppress_self_capture_for(500);
    if !open_clipboard_with_retry(None) {
        return false;
    }
    let ok = unsafe {
        let _ = EmptyClipboard();
        let mut wide_list: Vec<u16> = Vec::new();
        for p in paths {
            wide_list.extend(p.encode_utf16());
            wide_list.push(0);
        }
        wide_list.push(0); // double-null terminator

        let header_size = std::mem::size_of::<DROPFILES>();
        let total_bytes = header_size + wide_list.len() * std::mem::size_of::<u16>();

        match GlobalAlloc(GMEM_MOVEABLE, total_bytes) {
            Ok(hmem) => {
                let ptr = GlobalLock(hmem) as *mut u8;
                if !ptr.is_null() {
                    let drop = DROPFILES {
                        pFiles: header_size as u32,
                        fWide: windows::core::BOOL(1),
                        ..Default::default()
                    };
                    std::ptr::copy_nonoverlapping(
                        &drop as *const DROPFILES as *const u8,
                        ptr,
                        header_size,
                    );
                    std::ptr::copy_nonoverlapping(
                        wide_list.as_ptr() as *const u8,
                        ptr.add(header_size) as *mut c_void as *mut u8,
                        wide_list.len() * std::mem::size_of::<u16>(),
                    );
                    let _ = GlobalUnlock(hmem);
                    SetClipboardData(CF_HDROP.0 as u32, Some(HANDLE(hmem.0))).is_ok()
                } else {
                    false
                }
            }
            Err(_) => false,
        }
    };
    unsafe {
        let _ = CloseClipboard();
    }
    ok
}
