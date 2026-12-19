# Changelog

All notable changes to **SparkClip** are documented in this file.

## [0.1.3] - 2026-12-19

### Highlights
Adds a **native WiX v5 Windows Installer (`.msi`)** with clean installation option checkboxes (eliminating Inno Setup heuristic false positives: **1/61** on VirusTotal vs 5/68), a **3-mode SHA-256 verified auto-updater**, and a **smart one-time Administrator Mode tip**.

### Installers & Auto-Updater
- **Native WiX v5 `.msi` Installer (`SparkClip-v0.1.3-x64.msi`):** Per-user Windows Installer shipped alongside the bilingual EN/UK Inno Setup `.exe` and portable `.zip`/`.exe`. Features branded artwork and a clean **Installation Options** checkbox dialog (Start with Windows, Disable built-in Windows `Win+V`, Start Menu shortcut, optional Desktop shortcut) plus automatic upgrade and clean uninstall.
- **3-Mode SHA-256 Verified Auto-Updater:** Automatically detects whether SparkClip was installed via **MSI** (`msiexec /passive`), **Inno Setup** (`/SILENT`), or **Portable** (`--apply-update`), verifies `SHA256SUMS.txt`, and relaunches seamlessly.

### Usability & Fixes
- **Contextual One-Time Administrator Mode Tip:** When running non-elevated and invoked from an elevated window (Task Manager, Admin PowerShell/Terminal, Argus), SparkClip shows a subtle dismissible one-time banner linking directly to **Settings** so users immediately know how to enable `Win+V` over Admin apps.
- **Windows PE Metadata Fix:** Replaced the UTF-8 em-dash in `FileDescription` with a plain ASCII hyphen to prevent `â€”` mojibake in Windows file properties.

---

## [0.1.2] - 2026-12-18

### Highlights
This release replaces `winit` + GDI `softbuffer` with a **100% native Win32 + Direct3D 11 + DirectComposition** window backend, adds **O(1) list virtualization**, slashes paste latency across text and screenshots, and introduces an optional **Administrator windows** mode.

### Performance & Rendering
- **Native Win32 + Direct3D 11 + DirectComposition Backend:** Replaced `winit` and `softbuffer` with hardware flip-model presentation (`DXGI_SWAP_EFFECT_FLIP_DISCARD`, `WS_EX_NOREDIRECTIONBITMAP`, `IDCompositionVisual`), hardware `FrameLatencyWaitableObject` VBlank pacing (**59.2 FPS** locked to 60 Hz with `0.42 ms` DComp commit), lazy D3D11 initialization (**~4–6 MB** idle tray RAM with 0 GPU allocations while hidden), and automatic `IDXGIDevice3::Trim()` + pixel buffer release on hide.
- **Faster Software Rasterization:** Enabled `opt-level = 3` for Slint's rasterizer and added branchless, division-free `blend_slice` BGRA compositing.
- **True O(1) List Virtualization & Lightweight SQLite Summaries:** Mounts only ~19 visible rows regardless of history size (tested at 1,000+ items and 200 PNGs), stores `is_json` at insert time, queries 512-char summaries instead of full blobs, performs deep search across large pastes without loading multi-MB payloads into RAM, and manages thumbnails with a bounded LRU cache.
- **Instant Paste Pipeline:** Replaced Windows' ~15.6 ms quantum `thread::sleep` with high-resolution waitable timers (`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`) for focus restoration, deferred GPU trim by 80 ms after hiding so `Ctrl+V` fires immediately, moved PNG screenshot RGBA→DIB encoding off the UI thread (`opt-level = 3` for `png`/`fdeflate`), and tightened `OpenClipboard` retries to 4 ms.

### Features
- **Optional Administrator Windows Mode (UIPI Support):** Added an opt-in **Work in Administrator windows** toggle in **Settings → General** and an unchecked checkbox in the Inno Setup installer. When enabled, SparkClip registers a battery-safe Windows Scheduled Task (`HighestAvailable`) after a single UAC prompt so `Win + V` works inside elevated apps (Task Manager, Admin PowerShell/Terminal, Argus). Automatically cleaned up on disable or uninstall.
- **Permanent 1,000-Item CI & Release Benchmark Gate:** Added `scripts/bench-release.ps1` and `stress_1000_items_regression` to enforce binary size, idle RAM, idle CPU, DB load latency, deep search speed, and row-virtualization budgets on every commit and release.

### Bug Fixes
- Fixed 3-line text previews clipping the top of line 1 and bottom of line 3 inside `ClipRow`.
- Fixed initial `FrameLatencyWaitableObject` semaphore consumption and subpixel animation tail wake-ups.
- Made offline Cyrillic Windows OCR unit test skip gracefully on headless CI runners without Cyrillic language packs installed.

---

## [0.1.1] - 2026-12-18

- Added **60 FPS inertial `SmoothScroll`** with thin Fluent 2 overlay scrollbar and improved multi-line card geometry.
- Added **Disable built-in Windows Win+V** option in Settings & installer (frees ~150–900 MB of `TextInputHost.exe` RAM).
- Fixed dark-mode Cyrillic OCR garbling via automatic inverted-theme bitmap preprocessing (`Windows.Media.Ocr`).
- Configured automated **GitHub Build Provenance Attestations (SLSA)** and `SHA256SUMS.txt` on every release.

---

## [0.1.0] - 2026-12-17

- Initial open-source release of **SparkClip**: native Windows 11 clipboard history, pinned snippets, offline WinRT OCR, 1-click text transforms (`UPPER`, `lower`, `Trim`, `JSON Pretty`), bilingual (EN/UK) emoji & symbols picker with crisp SVG flags, password/privacy guards, Fluent Mica/Acrylic theming, Inno Setup installer, and SHA-256 verified auto-updater.
