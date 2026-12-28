# TraySearch Quick Reference

Press **`Windows + Z`** anywhere (or click the **TraySearch** icon in the system tray) to open the floating search bar.

---

## File Paths & Shortcuts

Start typing any local drive, path, or environment variable (e.g. `C:\Windows\`, `%APPDATA%\`):

- **`Tab`** — Autocomplete common prefix or select the only matching suggestion.
- **`Tab` twice** — Expand a shortcut into its real file path or URL.
- **`Enter`** — Open the selected file or folder with the default application.
- **`Shift + Enter`** — Edit file in the configured editor, or open Command Prompt (`cmd`) if it is a folder.
- **`Ctrl + Enter`** — Open containing folder in Windows Explorer (`/select`).
- **`Alt + Enter`** — Display the native Windows **Properties** dialog.
- **`Shift + Alt + Enter`** — Open **Git Bash** here (if installed).
- **`Ctrl + Shift + Enter`** — Play media file or folder (if VLC / media player is available).
- **Right-click / Menu key** — Open context menu (copy path, copy as C String, add/edit/remove shortcuts).

### Wildcards in File Names

- `*text` *(prefix)* — Matches any file name containing `text` (e.g. `C:\Windows\*32`).
- `text$` *(suffix)* — Matches exact file name or names ending with `text` (e.g. `C:\Windows\*exe$`).

---

## Web Pages & Web Shortcuts

Type an address starting with `http://`, `https://`, `www.`, or ending in `.com`, `.org`, `.net`, `.es`, `.edu`, `.gov`, `.int`, or `.mil`:

- **`Enter`** — Open in your default browser.
- **`Ctrl + Enter`** — Complete and open as `.com`.
- **`Shift + Enter`** — Complete and open as `.es`.

You can save any URL as a web shortcut from its context menu and launch it later with just a few letters.

---

## Calculator

Write any mathematical expression to evaluate it live; press **`Enter`** to copy the result to the clipboard. Numbers support scientific notation (`1.234e2`), hexadecimal (`0xFF`), and binary (`0b1010`).

| Operator / Function | Example | Description |
| :--- | :--- | :--- |
| `+` `-` `*` `/` `%` | `2 + 3 * 4` | Basic arithmetic and modulus |
| `**` / `pow(x, y)` | `2**8` / `pow(2, 8)` | Exponentiation |
| `<<` `>>` | `1 << 4` | Bitwise left / right shift |
| `!` | `5!` | Factorial (`0..=20`) |
| `sqrt(n)` / `cbrt(n)` | `sqrt(16)` | Square root / cubic root |
| `log(n)` / `log10(n)` / `exp(n)` | `log10(1000)` | Natural log, base-10 log, and `e^n` |
| `sin`, `cos`, `tan`, `asin`, `acos`, `atan` | `sin(pi/4)` | Trigonometric functions |
| `sinh`, `cosh`, `tanh` | `cosh(0)` | Hyperbolic functions |
| `atan2(y, x)` / `hypot(x, y)` | `hypot(3, 4)` | Polar angle and Euclidean hypotenuse |
| `max(a, b)` / `min(a, b)` | `max(2, 9)` | Maximum / minimum of two values |
| `abs`, `floor`, `round`, `ceil` | `floor(2.7)` | Absolute value and rounding |
| `toDegrees(a)` / `toRadians(a)` | `toDegrees(pi)` | Angle unit conversions |
| `hex(n)` / `bin(n)` | `hex(255)` / `bin(7)` | Format integer as `0x...` or `0b...` |
| `PI` / `pi`, `E` / `e` | `2 * pi` | Mathematical constants (optional `Math.` prefix) |

---

## Plain Text Transformations

Write two or more words (at least 4 characters) with no other matching suggestion to copy the text formatted as:

- `Capital case`, `lower case`, `UPPER CASE`
- `lowerCamelCase`, `UpperCamelCase`
- `lowercase_separated_by_underscore`, `UPPERCASE_SEPARATED_BY_UNDERSCORE`
- `C String` (quoted and escaped)

---

## Shortcuts, History & Commands

- `*` — List all defined file and web shortcuts.
- `?` — Open this Quick Reference window.
- `exit` — Save preferences and history, then close TraySearch.
- **`Ctrl + C` / `Ctrl + X`** — Pin current suggestion to history.
- **`Del` / `Backspace`** — Remove selected suggestion from history.

---

## Licensing

Copyright 2018-2026 **Ismael Aguilera**. Licensed under the **Apache License, Version 2.0** (`https://www.apache.org/licenses/LICENSE-2.0`).
