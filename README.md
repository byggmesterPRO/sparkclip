# SparkClip

Ultra-fast, native Windows 11 clipboard history, pinned snippets, emoji, and symbols/kaomoji manager built with **Rust** and **Slint** — zero Electron, zero WebView2, zero GPU/OpenGL driver overhead.

<p align="center">
  <img src="docs/screenshots/history.png" alt="SparkClip Clipboard History" width="270" />
  <img src="docs/screenshots/emoji.png" alt="SparkClip Emoji Picker" width="270" />
  <img src="docs/screenshots/settings.png" alt="SparkClip Settings" width="270" />
</p>

## Why SparkClip?

Windows 11's built-in `Win + V` host (`TextInputHost.exe` + `cbdhsvc`) routinely consumes **450–930 MB RAM** and lags seconds on open. SparkClip replaces it with a single standalone native binary:

| Metric | Windows 11 `Win + V` | **SparkClip** |
| :--- | :---: | :---: |
| **Idle Private RAM** | ~450–930 MB | **6.7 MB** (8.9 MB active) |
| **Idle CPU / GPU** | Background spikes | **0.00% CPU / 0% GPU** |
| **Runtime Dependencies** | WebView2 / XAML host | **Single 10.8 MB `.exe`** (OS DLLs only) |
| **Privacy Protection** | Basic | Auto-skips password managers & excluded `.exe` |
| **Search** | None | Instant fuzzy search + bilingual UK/EN emoji |

## Features

- **Event-driven clipboard monitoring** (`AddClipboardFormatListener`, zero polling) with SHA-256 deduplication and SQLite WAL persistence (`%LOCALAPPDATA%\SparkClip\history.db`).
- **Rich automatic classification**: plain text, code snippets (Rust, TypeScript, JavaScript, Python, PowerShell, CSS, SQL, JSON, HTML), URLs (split host + path), CSS colors (`#HEX`, `rgb()`, `hsl()` with live circular swatch), images (async PNG + thumbnail cache), and copied files (`CF_HDROP`).
- **Keyboard-first Fluent 2 UI** (440 × 580 px, Plyn design language):
  - `Win + V` (replaces built-in `Win + V` without triggering Start Menu), `Alt + V`, `Ctrl + Shift + V`, and `Alt + .` for emoji.
  - `1–9` / `Alt + 1–9` instant paste into the previous window via focus-preserving `SendInput`.
  - `Enter` normal paste, `Shift + Enter` paste as plain text, `Ctrl + C` copy with confirmation.
  - `Space` inline Quick Preview (zoomable images, scrollable code/text, file list) + working-copy inline Editor.
  - `Ctrl + P` pin/unpin without reordering history, `Delete` with 5-second Undo, `F4` type filter, `F10` / right-click menus, `Ctrl + ,` Settings.
- **Curated bilingual Emoji & Symbols picker**: Ukrainian + English search, SVG country flags (proper flag rendering on Windows while pasting real Unicode sequences), recent history, and kaomoji.
- **Privacy Guard**: respects `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `Clipboard Viewer Ignore`, custom excluded `.exe` process list, and one-click Pause Recording.
- **Native Windows 11 integration**: Dark & Light themes, automatic Windows system accent color with contrast adjustment, `DWMWCP_ROUND` rounded corners, Per-Monitor V2 DPI scaling, smart cursor/caret/center/corner positioning, system tray menu, and optional Windows autostart (`--minimized`).

## Download & Run

Download the latest `sparkclip.exe` from [GitHub Releases](https://github.com/rostikowb/sparkclip/releases) — no installer or VC++ Redistributable required.

- Launch `sparkclip.exe` normally to open the popup immediately.
- Pass `--minimized` (used automatically when **Start with Windows** is enabled) to start silently in the system tray.

## Build from Source

Requires Rust 1.95+ on Windows:

```powershell
cargo test
cargo build --release
```

The standalone executable is produced at `target/release/sparkclip.exe`.

## Credits & License

- Built with [Slint](https://slint.dev/) (Royalty-Free / GPL-3.0).
- Country flag SVGs from [flag-icons](https://github.com/lipis/flag-icons) (MIT).
- SparkClip source code is licensed under the [MIT License](./LICENSE).
