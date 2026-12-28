# TraySearch 6.0.0 (Rust / Native Win32)

Lightweight native Windows desktop search launcher living in the system tray, completely rewritten in **Rust + Win32** (`main_rust` branch).  
The original Java 21 version (`5.6.0`) is preserved on the `main_java` branch.

## How to Use

1. Download or build `traysearch.exe` and run it — **no installation or Java runtime required**.
2. To launch automatically with Windows, place a shortcut to `traysearch.exe` in your Windows Startup folder (`shell:startup`).
3. Press **`Win + Z`** anywhere (or click the **TraySearch** icon in the system tray) to open the search bar.
4. Type `?` (or right-click the tray icon → *Quick reference...*) to view the built-in Markdown Quick Reference.

## Features

- **File Shortcuts** (`%APPDATA%\TraySearch\TraySearchShortcuts.txt`): custom aliases for files and folders. Type `*` to list all shortcuts; double-press `Tab` to expand an alias to its full path.
- **Local File Navigation**: drives, paths, environment variables (`%APPDATA%`, `;`-separated lists), quoted / `file:///` paths, wildcards (`*contains`, `ends$`), accent-insensitive matching, and native system icons.
  - `Enter`: open with default application
  - `Shift + Enter`: edit file (configured editor, Notepad++, or VS Code) or open Command Prompt (`cmd /d`) in folder
  - `Ctrl + Enter`: open containing folder in Windows Explorer (`/select`)
  - `Alt + Enter`: open native Windows Properties dialog
  - `Shift + Alt + Enter`: open Git Bash here (if installed)
  - `Ctrl + Shift + Enter`: play media file or folder (if VLC / media player is available)
- **Calculator**: built-in Rust expression evaluator (`+`, `-`, `*`, `/`, `%`, `**`, `<<`, `>>`, `!`, `Math.*` functions, `PI`/`E`, scientific notation, `0x`/`0b`, `hex(...)`, `bin(...)`). Press `Enter` to copy the result to the clipboard.
- **Web Shortcuts** (`%APPDATA%\TraySearch\TraySearchURLs.txt`) and **Direct URLs**: supports `http://`, `https://`, `www.` (defaults to `https://`), and common TLDs (`.com`, `.org`, `.net`, `.es`, `.edu`, `.gov`, `.int`, `.mil`), with `Ctrl + Enter` for `.com` and `Shift + Enter` for `.es`.
- **Plain Text Transformations**: when typing 2+ words (≥ 4 chars) with no other match, copy formatted as `Capital case`, `lower case`, `UPPER CASE`, `lowerCamelCase`, `UpperCamelCase`, `lowercase_separated_by_underscore`, `UPPERCASE_SEPARATED_BY_UNDERSCORE`, or `C String`.
- **Built-in Markdown Quick Reference (`?`)**: localized in English and Spanish (auto-detected from Windows UI language) and rendered natively via Windows `RichEdit` with headings, tables, inline code, and clickable links.
- **Clean Exit (`exit`)**: saves preferences and history and exits cleanly.

## Changes from Java 5.6.0 (`main_java`)

- **Standalone native binary (~925 KB)**: no JVM/JRE, no Launch4j, no JNA, no JNativeHook, no JFlex/BYACC/J, and zero network/HTTP dependencies.
- **Native Win32 integration**: reliable foreground focus without `java.awt.Robot` hacks, lightweight `WH_KEYBOARD_LL` hotkey hook, native Mutex single-instance detection, `SHGetFileInfoW` icon caching, and `RichEdit` Markdown help window.
- **Modernized defaults**: `https://` by default for bare domains/`www.`, `cd /d` for cross-drive CMD folders, updated editor/player auto-detection (Notepad++ 64/32-bit, VS Code, VLC), and working `exit` command.
- **Removed obsolete features**: explicit-prefix web searches (`g ` Google, `b ` Bing, `w ` Wikipedia), SMBv1/Samba share browsing (`jcifs`), and `JiraKey` text transformation.
- **Configuration & compatibility**:
  - Fully compatible with existing `%APPDATA%\TraySearch\Preferences.json`, `TraySearchShortcuts.txt`, and `TraySearchURLs.txt`.
  - History now uses a clean JSON file (`%APPDATA%\TraySearch\History.json`); legacy `History.bin` from v5.6.0 is not migrated.

## Build & Test

Requires a Windows Rust toolchain (`x86_64-pc-windows-msvc`):

```powershell
cargo test
cargo build --release
```

The standalone native executable is generated at `target\release\traysearch.exe`.

## License

Copyright 2018-2026 Ismael Aguilera.  
Licensed under the Apache License, Version 2.0. See `https://www.apache.org/licenses/LICENSE-2.0`.
