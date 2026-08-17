use std::time::{Duration, Instant};

/// A finished burst of typing in one app/window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypingSession {
    pub app: String,
    pub window_title: String,
    pub text: String,
    pub started_at: Instant,
    pub ended_at: Instant,
}

struct ActiveSession {
    app: String,
    window_title: String,
    text: String,
    started_at: Instant,
    last_activity: Instant,
}

/// Groups characters into sessions using app context + idle timeout.
pub struct SessionBuffer {
    idle_limit: Duration,
    current: Option<ActiveSession>,
}

impl SessionBuffer {
    pub fn new(idle_limit: Duration) -> Self {
        Self {
            idle_limit,
            current: None,
        }
    }

    pub fn push_char(
        &mut self,
        app: &str,
        window_title: &str,
        ch: char,
        now: Instant,
    ) -> Option<TypingSession> {
        let mut flushed = None;

        if let Some(active) = &self.current {
            let app_changed = active.app != app || active.window_title != window_title;
            let idle = now.duration_since(active.last_activity) > self.idle_limit;
            if app_changed || idle {
                flushed = self.flush_inner(now);
            }
        }

        if self.current.is_none() {
            self.current = Some(ActiveSession {
                app: app.to_owned(),
                window_title: window_title.to_owned(),
                text: String::new(),
                started_at: now,
                last_activity: now,
            });
        }

        if let Some(active) = &mut self.current {
            active.text.push(ch);
            active.last_activity = now;
        }

        flushed
    }

    pub fn push_backspace(&mut self, now: Instant) {
        if let Some(active) = &mut self.current {
            active.text.pop();
            active.last_activity = now;
        }
    }

    pub fn flush_if_idle(&mut self, now: Instant) -> Option<TypingSession> {
        let should_flush = self
            .current
            .as_ref()
            .is_some_and(|active| now.duration_since(active.last_activity) > self.idle_limit);

        if should_flush {
            self.flush_inner(now)
        } else {
            None
        }
    }

    pub fn flush(&mut self, now: Instant) -> Option<TypingSession> {
        self.flush_inner(now)
    }

    fn flush_inner(&mut self, now: Instant) -> Option<TypingSession> {
        let active = self.current.take()?;
        if active.text.is_empty() {
            return None;
        }

        Some(TypingSession {
            app: active.app,
            window_title: active.window_title,
            text: active.text,
            started_at: active.started_at,
            ended_at: now,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_chars_until_idle() {
        let mut buffer = SessionBuffer::new(Duration::from_secs(2));
        let t0 = Instant::now();

        assert!(buffer
            .push_char("code.exe", "lib.rs", 'h', t0)
            .is_none());
        assert!(buffer
            .push_char("code.exe", "lib.rs", 'i', t0)
            .is_none());

        let session = buffer
            .flush_if_idle(t0 + Duration::from_secs(3))
            .expect("session");
        assert_eq!(session.text, "hi");
        assert_eq!(session.app, "code.exe");
    }

    #[test]
    fn backspace_edits_current_session() {
        let mut buffer = SessionBuffer::new(Duration::from_secs(2));
        let t0 = Instant::now();

        buffer.push_char("code.exe", "lib.rs", 'h', t0);
        buffer.push_char("code.exe", "lib.rs", 'i', t0);
        buffer.push_backspace(t0);

        let session = buffer.flush(t0).expect("session");
        assert_eq!(session.text, "h");
    }
}
