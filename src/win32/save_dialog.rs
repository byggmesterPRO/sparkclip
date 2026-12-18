use crate::win32::system::to_wide;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::Dialogs::{
    GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

pub fn save_png_dialog(owner_hwnd_raw: isize, src_png_path: &Path) -> Result<Option<PathBuf>, String> {
    if !src_png_path.exists() {
        return Err("Source PNG file missing".into());
    }

    let filter: Vec<u16> = "PNG Image (*.png)\0*.png\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let def_ext = to_wide("png");

    let mut file_buf = [0u16; 1024];
    let default_name = to_wide("sparkclip-image.png");
    let copy_len = default_name.len().min(file_buf.len());
    file_buf[..copy_len].copy_from_slice(&default_name[..copy_len]);

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: HWND(owner_hwnd_raw as *mut c_void),
        lpstrFilter: PCWSTR(filter.as_ptr()),
        nFilterIndex: 1,
        lpstrFile: PWSTR(file_buf.as_mut_ptr()),
        nMaxFile: file_buf.len() as u32,
        lpstrDefExt: PCWSTR(def_ext.as_ptr()),
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };

    let accepted = unsafe { GetSaveFileNameW(&mut ofn).as_bool() };
    if !accepted {
        return Ok(None);
    }

    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let dest = PathBuf::from(String::from_utf16_lossy(&file_buf[..end]));
    std::fs::copy(src_png_path, &dest).map_err(|e| format!("copy failed: {e}"))?;
    Ok(Some(dest))
}
