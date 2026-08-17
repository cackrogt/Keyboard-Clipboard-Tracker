use serde::Serialize;

use crate::{truncate_text, CLIPBOARD_MAX_CHARS, EventKind};

/// A clipboard copy event ready for storage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClipboardCopy {
    pub app: String,
    pub window_title: String,
    pub text: String,
    pub truncated: bool,
    pub original_length: usize,
}

impl ClipboardCopy {
    pub fn from_raw(app: String, window_title: String, raw_text: String) -> Self {
        let (text, truncated, original_length) = truncate_text(&raw_text, CLIPBOARD_MAX_CHARS);
        Self {
            app,
            window_title,
            text,
            truncated,
            original_length,
        }
    }
}

/// One line in the JSONL activity log.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ActivityRecord {
    TypingSession {
        timestamp: String,
        app: String,
        window_title: String,
        text: String,
    },
    ClipboardCopy {
        timestamp: String,
        app: String,
        window_title: String,
        text: String,
        truncated: bool,
        original_length: usize,
    },
}

impl ActivityRecord {
    pub fn typing_session(
        timestamp: String,
        app: String,
        window_title: String,
        text: String,
    ) -> Self {
        Self::TypingSession {
            timestamp,
            app,
            window_title,
            text,
        }
    }

    pub fn clipboard_copy(copy: ClipboardCopy, timestamp: String) -> Self {
        Self::ClipboardCopy {
            timestamp,
            app: copy.app,
            window_title: copy.window_title,
            text: copy.text,
            truncated: copy.truncated,
            original_length: copy.original_length,
        }
    }

    pub fn event_kind(&self) -> EventKind {
        match self {
            Self::TypingSession { .. } => EventKind::TypingSession,
            Self::ClipboardCopy { .. } => EventKind::ClipboardCopy,
        }
    }
}
