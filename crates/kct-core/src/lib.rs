mod record;
mod session;
mod truncate;

pub use record::{ActivityRecord, ClipboardCopy};
pub use session::{SessionBuffer, TypingSession};
pub use truncate::{truncate_text, CLIPBOARD_MAX_CHARS};

/// The kind of structured event we store (not raw keypresses).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// A burst of typing in one app/window, grouped by idle time.
    TypingSession,
    /// Something copied to the clipboard.
    ClipboardCopy,
}

/// Events sent from Windows capture threads to the main loop.
#[derive(Debug, Clone)]
pub enum CaptureEvent {
    Key(KeyAction),
    Clipboard(String),
}

/// What the Windows hook sends after translating a virtual key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Char(char),
    Backspace,
    Enter,
    Ignore,
}
