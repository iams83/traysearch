# TraySearch (Rust / Native Win32)

Lightweight native Windows desktop search launcher living in the system tray, migrated from Java to Rust (`main_rust` branch). The original Java 21 version is preserved on the `main_java` branch.

## Features

Press **Win + Z** (or click the TraySearch icon in the system tray) to open the floating search bar:

- **File Shortcuts** (`%APPDATA%\TraySearch\TraySearchShortcuts.txt`): quick aliases for files and folders. Type `*` to list all shortcuts; double-press `Tab` to expand to the full path.
- **Local File Navigation**: drives, paths, environment variables (`%APPDATA%`, `;`-separated lists), quoted/`file:///` paths, wildcards (`*contains`, `ends$`), accent-insensitive matching.
  - `Enter`: open with default application
  - `Shift+Enter`: edit file (configured editor / Notepad++ / VS Code) or open Command Prompt in folder
  - `Ctrl+Enter`: open folder location in Explorer (`/select`)
  - `Alt+Enter`: open native Windows Properties dialog
  - `Shift+Alt+Enter`: open Git Bash here
  - `Shift+Ctrl+Enter`: play media file/folder
- **Calculator**: live math evaluator (`+`, `-`, `*`, `/`, `%`, `**`, `<<`, `>>`, `!`, `Math.*` functions, `PI`/`E`, scientific notation, `0x`/`0b`, `hex(...)`, `bin(...)`). `Enter` copies the result to the clipboard.
- **Web Shortcuts** (`%APPDATA%\TraySearch\TraySearchURLs.txt`) and **Direct URLs** (`http://`, `https://`, `www.`, `.com`/`.org`/`.net`/`.es`... with `Ctrl+Enter` for `.com` and `Shift+Enter` for `.es`).
- **Text Transformations**: when typing 2+ words with no other match, copy as `Capital case`, `lower case`, `UPPER CASE`, `lowerCamelCase`, `UpperCamelCase`, `lower_underscores`, `UPPER_UNDERSCORES`, or `C String`.
- **Quick Reference (`?`)** and **Clean Exit (`exit`)**.
- **History** (`%APPDATA%\TraySearch\History.json`) & **Preferences** (`%APPDATA%\TraySearch\Preferences.json`).

## Build

```powershell
cargo build --release
```

The standalone native executable is generated at `target\release\traysearch.exe`.

## License

Copyright 2018-2026 Ismael Aguilera. Licensed under the Apache License, Version 2.0.
