use std::path::Path;
use windows::Graphics::Imaging::BitmapDecoder;
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

pub fn recognize_image_file(png_path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(png_path).map_err(|e| format!("read image: {e}"))?;

    unsafe {
        let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        let did_init = hr.is_ok();
        let res = recognize_bytes_inner(&bytes);
        if did_init {
            CoUninitialize();
        }
        res
    }
}

fn recognize_bytes_inner(bytes: &[u8]) -> Result<String, String> {
    let stream = InMemoryRandomAccessStream::new().map_err(|e| format!("stream: {e}"))?;
    let writer = DataWriter::CreateDataWriter(&stream).map_err(|e| format!("writer: {e}"))?;
    writer
        .WriteBytes(bytes)
        .map_err(|e| format!("write bytes: {e}"))?;
    writer
        .StoreAsync()
        .map_err(|e| format!("store async: {e}"))?
        .join()
        .map_err(|e| format!("store join: {e}"))?;
    writer
        .FlushAsync()
        .map_err(|e| format!("flush async: {e}"))?
        .join()
        .map_err(|e| format!("flush join: {e}"))?;
    let _ = writer.DetachStream();

    stream.Seek(0).map_err(|e| format!("seek: {e}"))?;

    let decoder = BitmapDecoder::CreateAsync(&stream)
        .map_err(|e| format!("decoder create: {e}"))?
        .join()
        .map_err(|e| format!("decoder join: {e}"))?;
    let bitmap = decoder
        .GetSoftwareBitmapAsync()
        .map_err(|e| format!("bitmap async: {e}"))?
        .join()
        .map_err(|e| format!("bitmap join: {e}"))?;

    let engine = match OcrEngine::TryCreateFromUserProfileLanguages() {
        Ok(eng) => eng,
        Err(_) => {
            let langs = OcrEngine::AvailableRecognizerLanguages()
                .map_err(|e| format!("no OCR languages: {e}"))?;
            let count = langs.Size().unwrap_or(0);
            let mut found = None;
            for i in 0..count {
                if let Ok(lang) = langs.GetAt(i) {
                    if let Ok(eng) = OcrEngine::TryCreateFromLanguage(&lang) {
                        found = Some(eng);
                        break;
                    }
                }
            }
            found.ok_or_else(|| "no_language_pack".to_string())?
        }
    };

    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("ocr async: {e}"))?
        .join()
        .map_err(|e| format!("ocr join: {e}"))?;

    let mut lines_out = Vec::new();
    if let Ok(lines) = result.Lines() {
        let count = lines.Size().unwrap_or(0);
        for i in 0..count {
            if let Ok(line) = lines.GetAt(i) {
                if let Ok(txt) = line.Text() {
                    let s = txt.to_string();
                    if !s.trim().is_empty() {
                        lines_out.push(s);
                    }
                }
            }
        }
    }

    let joined = if !lines_out.is_empty() {
        lines_out.join("\n")
    } else {
        result
            .Text()
            .map(|h| h.to_string())
            .unwrap_or_default()
    };

    let trimmed = joined.trim().to_string();
    if trimmed.is_empty() {
        Err("no_text".to_string())
    } else {
        Ok(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, DeleteDC, DeleteObject,
        GetDIBits, SelectObject, SetBkColor, SetTextColor, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, FONT_CHARSET, FONT_CLIP_PRECISION, FONT_OUTPUT_PRECISION, FONT_QUALITY,
        SRCCOPY,
    };

    #[test]
    fn recognizes_rendered_png_text_offline() {
        // Render clean dark-on-white text onto a 520x120 GDI DIB and save as PNG
        let w = 520i32;
        let h = 120i32;
        let dir = tempfile::tempdir().unwrap();
        let png_path = dir.path().join("ocr_sample.png");

        let mut rgba = RgbaImage::from_pixel(w as u32, h as u32, Rgba([255, 255, 255, 255]));
        unsafe {
            let hdc = CreateCompatibleDC(None);
            let hbmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(hdc, hbmp.into());

            // Fill white
            let white = windows::Win32::Graphics::Gdi::CreateSolidBrush(
                windows::Win32::Foundation::COLORREF(0x00FFFFFF),
            );
            let rect = windows::Win32::Foundation::RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: h,
            };
            windows::Win32::Graphics::Gdi::FillRect(hdc, &rect, white);
            let _ = DeleteObject(white.into());

            let font_name: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
            let hfont = CreateFontW(
                36,
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                FONT_CHARSET(0),
                FONT_OUTPUT_PRECISION(0),
                FONT_CLIP_PRECISION(0),
                FONT_QUALITY(4),
                0,
                windows::core::PCWSTR(font_name.as_ptr()),
            );
            let old_font = SelectObject(hdc, hfont.into());
            SetBkColor(hdc, windows::Win32::Foundation::COLORREF(0x00FFFFFF));
            SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x00000000));

            let txt: Vec<u16> = "SparkClip Rust OCR 2026".encode_utf16().collect();
            let _ = windows::Win32::Graphics::Gdi::TextOutW(hdc, 24, 38, &txt);

            let _ = BitBlt(hdc, 0, 0, w, h, Some(hdc), 0, 0, SRCCOPY);

            let mut bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut raw = vec![0u8; (w * h * 4) as usize];
            GetDIBits(
                hdc,
                hbmp,
                0,
                h as u32,
                Some(raw.as_mut_ptr() as *mut _),
                &mut bi,
                DIB_RGB_COLORS,
            );

            for y in 0..h as u32 {
                for x in 0..w as u32 {
                    let i = ((y * w as u32 + x) * 4) as usize;
                    rgba.put_pixel(x, y, Rgba([raw[i + 2], raw[i + 1], raw[i], 255]));
                }
            }

            SelectObject(hdc, old_font);
            SelectObject(hdc, old_bmp);
            let _ = DeleteObject(hfont.into());
            let _ = DeleteObject(hbmp.into());
            let _ = DeleteDC(hdc);
        }

        rgba.save(&png_path).unwrap();
        let recognized = recognize_image_file(&png_path).expect("Windows OCR should recognize text");
        let lower = recognized.to_ascii_lowercase();
        assert!(
            lower.contains("sparkclip") && lower.contains("ocr") && lower.contains("2026"),
            "Unexpected OCR result: {recognized:?}"
        );
    }
}
