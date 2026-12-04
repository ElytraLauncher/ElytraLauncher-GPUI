use super::*;

impl Shell {
    pub(crate) fn task_status(&self, task: &InstallTaskState) -> (String, BadgeTone, String) {
        let error = task.error.lock().ok().and_then(|value| value.clone());
        let finished = task.done.load(Ordering::Relaxed);
        let cancelled = task.cancel.load(Ordering::Relaxed);
        if task.paused.load(Ordering::Relaxed) {
            return (
                t!("tasks.status.paused").to_string(),
                BadgeTone::Neutral,
                String::new(),
            );
        }
        if let Some(error) = error {
            return (
                t!("tasks.status.failed").to_string(),
                BadgeTone::Danger,
                format_error_text(&error),
            );
        }
        if finished {
            return (
                t!("tasks.status.done").to_string(),
                BadgeTone::Success,
                String::new(),
            );
        }
        if cancelled {
            return (
                t!("tasks.status.cancelled").to_string(),
                BadgeTone::Neutral,
                String::new(),
            );
        }
        (
            t!("tasks.status.running").to_string(),
            BadgeTone::Brand,
            String::new(),
        )
    }

    pub(crate) fn task_status_badge(&self, label: String, tone: BadgeTone) -> AnyElement {
        let tone = match tone {
            BadgeTone::Brand => TagTone::Brand,
            BadgeTone::Success => TagTone::Success,
            BadgeTone::Danger => TagTone::Danger,
            BadgeTone::Warning => TagTone::Warning,
            BadgeTone::Neutral | BadgeTone::Color(_) => TagTone::Neutral,
        };
        Tag::tone(label, tone).into_any_element()
    }
}
