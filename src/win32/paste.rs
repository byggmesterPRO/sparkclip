use crate::win32::window::force_foreground;
use std::ffi::c_void;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_CONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsWindow};

pub fn capture_foreground_window() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

/// Restores focus to `prev_hwnd` and synthesizes a clean `Ctrl+V` keystroke.
pub fn paste_into_window(prev_hwnd_raw: isize) {
    if prev_hwnd_raw == 0 {
        return;
    }
    let target = HWND(prev_hwnd_raw as *mut c_void);
    unsafe {
        if !IsWindow(Some(target)).as_bool() {
            return;
        }
        force_foreground(target);
    }

    // Give target app a short moment to regain focus and avoid colliding with held Shift/Alt/Win
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(160) {
        if !any_interfering_modifier_down() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(28));

    send_ctrl_v();
}

fn is_key_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { (GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000) != 0 }
}

fn any_interfering_modifier_down() -> bool {
    is_key_down(VK_LSHIFT)
        || is_key_down(VK_RSHIFT)
        || is_key_down(VK_LMENU)
        || is_key_down(VK_RMENU)
        || is_key_down(VK_LWIN)
        || is_key_down(VK_RWIN)
}

fn send_ctrl_v() {
    let inputs = [
        kbd_input(VK_CONTROL, false),
        kbd_input(VK_V, false),
        kbd_input(VK_V, true),
        kbd_input(VK_CONTROL, true),
    ];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn kbd_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up {
                    KEYEVENTF_KEYUP
                } else {
                    Default::default()
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}
