# Keyboard Clipboard Tracker (kct)

Personal Windows activity logger for weekly status reports. Captures:

- **Typing sessions** — grouped keystrokes with app/window context
- **Clipboard copies** — truncated to 1000 characters

All data stays **local** on your machine.

## Data format

You choose a **folder**. The app creates **one file per day** inside it:

```
YOUR_FOLDER/
  2026-08-18.jsonl
  2026-08-19.jsonl
  ...
```

Default folder if you don't specify one:

```
%LOCALAPPDATA%\kct\data\
```

### Specify your folder

```powershell
# CLI flag
cargo run -p kct-cli -- --data-dir D:\WorkLogs\kct

# Or environment variable
$env:KCT_DATA_DIR = "D:\WorkLogs\kct"
cargo run -p kct-cli

# Release binary on another PC
.\kct.exe --data-dir D:\WorkLogs\kct
```

Example lines:

```json
{"kind":"typing_session","timestamp":"2026-08-18T01:30:00+05:30","app":"Cursor.exe","window_title":"main.rs - kct","text":"hello world"}
{"kind":"clipboard_copy","timestamp":"2026-08-18T01:31:00+05:30","app":"chrome.exe","window_title":"Docs","text":"...(up to 1000 chars)...","truncated":true,"original_length":4521}
```

## Prerequisites

- [Rust](https://rustup.rs/) (tested with 1.97+)
- Windows 10/11

After installing Rust, open a **new** terminal so `cargo` is on PATH.

## Build and run (development)

```powershell
cd C:\PersonalFiles\NewProjects\Keyboard-Clipboard-Tracker

# Build
cargo build

# Run (stop any already-running kct.exe first)
cargo run -p kct-cli -- --data-dir C:\Path\To\Your\Folder
```

Type or copy something. After 2 seconds idle, typing sessions print to the terminal. Clipboard copies print immediately on Ctrl+C.

Log file path is printed on startup.

## Build a release binary (for another PC)

```powershell
cargo build --release -p kct-cli
```

The executable is at:

```
target\release\kct.exe
```

### Run on another Windows PC

1. Copy `kct.exe` to the other machine (USB, network share, etc.)
2. Double-click or run from PowerShell:

   ```powershell
   .\kct.exe --data-dir D:\WorkLogs\kct
   ```

3. Data is written to **your chosen folder** (one `YYYY-MM-DD.jsonl` file per day).

No installer required. The other PC does **not** need Rust installed — only the `.exe`.

> **Note:** Windows may show a SmartScreen warning for unsigned executables. Click "More info" → "Run anyway", or sign the binary later for distribution.

## Stop the app

Press `Ctrl+C` in the terminal where it is running.

If rebuild fails with "Access is denied", close the running `kct.exe` first.

## Project layout

```
crates/
  kct-core/      # Types, session buffer, truncation (no OS code)
  kct-windows/   # Keyboard hook + clipboard listener
  kct-storage/   # JSONL file writer
  kct-cli/       # Runnable program (kct.exe)
```

## Push to GitHub

```powershell
git init
git add .
git commit -m "Initial keyboard + clipboard tracker for Windows"
git branch -M main
git remote add origin https://github.com/YOUR_USER/Keyboard-Clipboard-Tracker.git
git push -u origin main
```

Do **not** commit `%LOCALAPPDATA%\kct\data\` — that is your private activity log.

## Privacy

- All capture is local; no network calls
- Clipboard text is truncated to 1000 characters
- Intended for personal weekly status reporting on your own machine

## Roadmap

- [ ] System tray UI + pause/resume
- [ ] Config file (exclusions, more settings)
- [ ] Weekly export command for LLM summarization
- [ ] Linux / macOS support
