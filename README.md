# SparkClip

Ultra-fast, native Windows 11 clipboard history, pinned snippets, emoji, and symbols manager built with **Rust** and **Slint** — zero Electron, zero WebView2.

## Performance Targets
- **Idle RAM:** 10–18 MB (vs 450+ MB built-in `TextInputHost`)
- **Idle CPU / GPU:** 0% (event-driven `AddClipboardFormatListener`, paused render loop when hidden)
- **Popup open latency:** < 15 ms (pre-warmed hidden window, native Windows 11 Mica/Acrylic backdrop)
- **Search:** < 2 ms fuzzy search (`nucleo-matcher`) across text, code, URLs, colors, images, and UK+EN emojis

## Status
- [x] Repository scaffold & design specification (`docs/design-brief.md`)
- [ ] Final UI/UX concept design
- [ ] Core Win32 clipboard listener, SQLite WAL storage, privacy guard & PNG thumbnail pipeline
- [ ] Slint UI implementation (Fluent 2 Dark/Light + Mica)
- [ ] Global `Win+V` / `Alt+V` hotkey, tray menu & instant paste
- [ ] GitHub Actions CI/CD & `v0.1.0` open-source release

## License
[MIT](./LICENSE)
