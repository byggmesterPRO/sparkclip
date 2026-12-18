use crate::config::{MaterialMode, WindowPosition};
use std::ffi::c_void;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, GetCursorPos, GetForegroundWindow, GetGUIThreadInfo,
    GetWindowLongPtrW, GetWindowThreadProcessId, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, GUITHREADINFO, GWL_EXSTYLE, HWND_TOPMOST, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
    WS_EX_APPWINDOW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};

const DWMSBT_NONE: i32 = 1;
const DWMSBT_MAINWINDOW: i32 = 2; // Mica
const DWMSBT_TRANSIENTWINDOW: i32 = 3; // Acrylic

pub fn configure_popup_window(hwnd_raw: isize, dark: bool, material: MaterialMode) {
    let hwnd = HWND(hwnd_raw as *mut c_void);
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        // Hide from taskbar & Alt+Tab, stay topmost
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new_style = (ex_style & !(WS_EX_APPWINDOW.0 as isize))
            | (WS_EX_TOOLWINDOW.0 as isize)
            | (WS_EX_TOPMOST.0 as isize);
        if new_style != ex_style {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }

        // Native Windows 11 rounded corners (DWMWCP_ROUND)
        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const c_void,
            std::mem::size_of_val(&corner) as u32,
        );

        // Extend glass frame over whole client area for Mica/Acrylic + DirectComposition
        let margins = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

        apply_dwm_appearance(hwnd_raw, dark, material);
    }
}

pub fn apply_dwm_appearance(hwnd_raw: isize, dark: bool, material: MaterialMode) {
    let hwnd = HWND(hwnd_raw as *mut c_void);
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        let dark_val: BOOL = BOOL(if dark { 1 } else { 0 });
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const _ as *const c_void,
            std::mem::size_of_val(&dark_val) as u32,
        );

        let backdrop: i32 = match material {
            MaterialMode::Mica => DWMSBT_MAINWINDOW,
            MaterialMode::Acrylic => DWMSBT_TRANSIENTWINDOW,
            MaterialMode::Solid => DWMSBT_NONE,
        };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const _ as *const c_void,
            std::mem::size_of_val(&backdrop) as u32,
        );
    }
}

pub fn position_and_show_popup(
    hwnd_raw: isize,
    logical_w: f32,
    logical_h: f32,
    position: WindowPosition,
    prev_hwnd_raw: isize,
) {
    let hwnd = HWND(hwnd_raw as *mut c_void);
    if hwnd.0.is_null() {
        return;
    }

    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
        let w = (logical_w * scale).round() as i32;
        let h = (logical_h * scale).round() as i32;
        let pad = (12.0 * scale).round() as i32;
        let edge_margin = (8.0 * scale).round() as i32;

        let mut cursor = POINT { x: 0, y: 0 };
        let _ = GetCursorPos(&mut cursor);

        let anchor = match position {
            WindowPosition::Caret => caret_screen_point(prev_hwnd_raw).unwrap_or(cursor),
            _ => cursor,
        };

        let hmon = MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            mi.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1040,
            }
        };

        let (raw_x, raw_y) = match position {
            WindowPosition::Center => (
                work.left + (work.right - work.left - w) / 2,
                work.top + (work.bottom - work.top - h) / 2,
            ),
            WindowPosition::Corner => (work.right - w - pad, work.bottom - h - pad),
            WindowPosition::Cursor | WindowPosition::Caret => {
                let x = if anchor.x + w + pad + edge_margin > work.right {
                    anchor.x - w - pad
                } else {
                    anchor.x + pad
                };
                let y = if anchor.y + h + pad + edge_margin > work.bottom {
                    anchor.y - h - pad
                } else {
                    anchor.y + pad
                };
                (x, y)
            }
        };

        let max_x = (work.right - w - edge_margin).max(work.left + edge_margin);
        let max_y = (work.bottom - h - edge_margin).max(work.top + edge_margin);
        let x = raw_x.clamp(work.left + edge_margin, max_x);
        let y = raw_y.clamp(work.top + edge_margin, max_y);

        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            w,
            h,
            SWP_SHOWWINDOW | SWP_NOACTIVATE,
        );
        let _ = ShowWindow(hwnd, SW_SHOW);
        force_foreground(hwnd);
    }
}

pub fn hide_popup(hwnd_raw: isize) {
    let hwnd = HWND(hwnd_raw as *mut c_void);
    if hwnd.0.is_null() {
        return;
    }
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

fn caret_screen_point(prev_hwnd_raw: isize) -> Option<POINT> {
    if prev_hwnd_raw == 0 {
        return None;
    }
    unsafe {
        let prev = HWND(prev_hwnd_raw as *mut c_void);
        let tid = GetWindowThreadProcessId(prev, None);
        if tid == 0 {
            return None;
        }
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(tid, &mut info).is_ok() && !info.hwndCaret.0.is_null() {
            let mut pt = POINT {
                x: info.rcCaret.right,
                y: info.rcCaret.bottom,
            };
            if ClientToScreen(info.hwndCaret, &mut pt).as_bool() {
                return Some(pt);
            }
        }
    }
    None
}

pub fn force_foreground(target: HWND) {
    unsafe {
        let fg = GetForegroundWindow();
        if fg == target {
            return;
        }
        let fg_tid = if !fg.0.is_null() {
            GetWindowThreadProcessId(fg, None)
        } else {
            0
        };
        let cur_tid = GetCurrentThreadId();
        let attached = fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(cur_tid, fg_tid, true).as_bool();
        let _ = BringWindowToTop(target);
        let _ = SetForegroundWindow(target);
        if attached {
            let _ = AttachThreadInput(cur_tid, fg_tid, false);
        }
    }
}
