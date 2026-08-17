use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use kct_core::{ActivityRecord, TypingSession};

/// Append-only JSONL log: one JSON object per line, one file per day.
pub struct ActivityLog {
    data_dir: PathBuf,
}

impl ActivityLog {
    pub fn new(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(&data_dir)
            .with_context(|| format!("create data dir {}", data_dir.display()))?;
        Ok(Self { data_dir })
    }

    pub fn default_data_dir() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("kct").join("data")
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Path to today's log file inside [`Self::data_dir`].
    pub fn today_file(&self) -> PathBuf {
        self.path_for_today()
    }

    pub fn append(&self, record: &ActivityRecord) -> Result<()> {
        let path = self.path_for_today();
        let line = serde_json::to_string(record).context("serialize activity record")?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .with_context(|| format!("open log file {}", path.display()))?;
        writeln!(file, "{line}").with_context(|| format!("append to {}", path.display()))?;
        Ok(())
    }

    pub fn append_typing_session(&self, session: &TypingSession) -> Result<()> {
        let record = ActivityRecord::typing_session(
            format_timestamp(Local::now()),
            session.app.clone(),
            session.window_title.clone(),
            session.text.clone(),
        );
        self.append(&record)
    }

    pub fn append_clipboard_copy(&self, copy: kct_core::ClipboardCopy) -> Result<()> {
        let record = ActivityRecord::clipboard_copy(copy, format_timestamp(Local::now()));
        self.append(&record)
    }

    fn path_for_today(&self) -> PathBuf {
        let day = Local::now().format("%Y-%m-%d");
        self.data_dir.join(format!("{day}.jsonl"))
    }
}

fn format_timestamp(dt: DateTime<Local>) -> String {
    dt.to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;
    use kct_core::ClipboardCopy;

    #[test]
    fn writes_jsonl_line() {
        let dir = std::env::temp_dir().join("kct-test-log");
        let _ = fs::remove_dir_all(&dir);
        let log = ActivityLog::new(&dir).unwrap();

        let copy = ClipboardCopy::from_raw(
            "notepad.exe".into(),
            "Untitled".into(),
            "hello".into(),
        );
        log.append_clipboard_copy(copy).unwrap();

        let path = log.path_for_today();
        let contents = fs::read_to_string(path).unwrap();
        assert!(contents.contains("\"kind\":\"clipboard_copy\""));
        assert!(contents.contains("\"text\":\"hello\""));

        let _ = fs::remove_dir_all(dir);
    }
}
