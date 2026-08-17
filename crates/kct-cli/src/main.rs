use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use clap::Parser;
use kct_core::{CaptureEvent, ClipboardCopy, KeyAction, SessionBuffer};
use kct_storage::ActivityLog;
use kct_windows::{get_foreground_info, start_clipboard_listener, start_keyboard_hook};

/// Capture keyboard sessions and clipboard copies to daily JSONL log files.
#[derive(Parser, Debug)]
#[command(name = "kct", version, about)]
struct Args {
    /// Folder where daily log files are written (one `YYYY-MM-DD.jsonl` per day).
    #[arg(short, long, env = "KCT_DATA_DIR")]
    data_dir: Option<PathBuf>,
}

fn main() {
    let args = Args::parse();
    let data_dir = args
        .data_dir
        .unwrap_or_else(ActivityLog::default_data_dir);

    let log = match ActivityLog::new(&data_dir) {
        Ok(log) => log,
        Err(err) => {
            eprintln!("failed to open activity log: {err}");
            std::process::exit(1);
        }
    };

    println!("kct: keyboard + clipboard capture running. Press Ctrl+C to stop.");
    println!("Data folder:  {}", log.data_dir().display());
    println!("Today's file: {}", log.today_file().display());
    println!("Typing sessions print after 2s idle or app/window change.\n");

    let (tx, rx) = std::sync::mpsc::channel();
    let _hook_thread = start_keyboard_hook(tx.clone());
    let _clipboard_thread = start_clipboard_listener(tx);

    let mut buffer = SessionBuffer::new(Duration::from_secs(2));

    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(event) => match event {
                CaptureEvent::Key(action) => {
                    let fg = get_foreground_info();
                    let now = Instant::now();

                    if let Some(session) =
                        handle_key(&mut buffer, &fg.app, &fg.window_title, action, now)
                    {
                        print_and_store_session(&log, &session);
                    }
                }
                CaptureEvent::Clipboard(text) => {
                    let fg = get_foreground_info();
                    let copy = ClipboardCopy::from_raw(fg.app, fg.window_title, text);
                    print_and_store_clipboard(&log, &copy);
                }
            },
            Err(RecvTimeoutError::Timeout) => {
                if let Some(session) = buffer.flush_if_idle(Instant::now()) {
                    print_and_store_session(&log, &session);
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                eprintln!("capture thread stopped");
                break;
            }
        }
    }
}

fn handle_key(
    buffer: &mut SessionBuffer,
    app: &str,
    window_title: &str,
    action: KeyAction,
    now: Instant,
) -> Option<kct_core::TypingSession> {
    match action {
        KeyAction::Char(ch) => buffer.push_char(app, window_title, ch, now),
        KeyAction::Backspace => {
            buffer.push_backspace(now);
            None
        }
        KeyAction::Enter => buffer.push_char(app, window_title, '\n', now),
        KeyAction::Ignore => None,
    }
}

fn print_and_store_session(log: &ActivityLog, session: &kct_core::TypingSession) {
    println!("--- TypingSession ---");
    println!("app:   {}", session.app);
    println!("title: {}", session.window_title);
    println!("text:  {:?}", session.text);
    println!();

    if let Err(err) = log.append_typing_session(session) {
        eprintln!("failed to write typing session: {err}");
    }
}

fn print_and_store_clipboard(log: &ActivityLog, copy: &ClipboardCopy) {
    println!("--- ClipboardCopy ---");
    println!("app:   {}", copy.app);
    println!("title: {}", copy.window_title);
    println!(
        "text:  {:?}{}",
        copy.text,
        if copy.truncated {
            format!(" (truncated from {} chars)", copy.original_length)
        } else {
            String::new()
        }
    );
    println!();

    if let Err(err) = log.append_clipboard_copy(copy.clone()) {
        eprintln!("failed to write clipboard copy: {err}");
    }
}
