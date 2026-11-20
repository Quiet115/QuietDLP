//! Optional progress on the main window's Windows taskbar button.
use qdlp_engine::queue::Queue;
use std::time::Duration;
use tauri::{
    WebviewWindow,
    window::{ProgressBarState, ProgressBarStatus},
};
use tokio::sync::{broadcast::error::RecvError, watch};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Progress {
    Hidden,
    WaitingForPercent,
    Percent(u64),
}

impl Progress {
    fn new(progress: Option<f64>) -> Self {
        match progress {
            None => Self::Hidden,
            Some(value) if value < 1.0 => Self::WaitingForPercent,
            Some(value) => Self::Percent(value.floor() as u64),
        }
    }

    fn taskbar_state(self) -> ProgressBarState {
        let (status, progress) = match self {
            Self::Hidden => (ProgressBarStatus::None, None),
            Self::WaitingForPercent => (ProgressBarStatus::Indeterminate, None),
            Self::Percent(value) => (ProgressBarStatus::Normal, Some(value)),
        };
        ProgressBarState {
            status: Some(status),
            progress,
        }
    }
}

pub async fn run(window: WebviewWindow, queue: Queue, mut enabled: watch::Receiver<bool>) {
    let mut events = queue.subscribe();
    let mut current = Progress::Hidden;
    let mut dirty = *enabled.borrow();
    let mut interval = tokio::time::interval(Duration::from_millis(200));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        let tracking = *enabled.borrow();
        tokio::select! {
            result = enabled.changed() => {
                if result.is_err() {
                    break;
                }
                dirty = true;
            }
            result = events.recv(), if tracking => {
                if matches!(result, Err(RecvError::Closed)) {
                    break;
                }
                dirty = true;
            }
            _ = interval.tick(), if dirty => {
                dirty = false;
                let progress = if *enabled.borrow() {
                    Progress::new(queue.active_progress())
                } else {
                    Progress::Hidden
                };
                if progress != current && window.set_progress_bar(progress.taskbar_state()).is_ok() {
                    current = progress;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_progress_hides_when_idle_and_reports_active_values() {
        let hidden = Progress::new(None).taskbar_state();
        assert!(matches!(hidden.status, Some(ProgressBarStatus::None)));
        assert_eq!(hidden.progress, None);
        let waiting = Progress::new(Some(0.5)).taskbar_state();
        assert!(matches!(
            waiting.status,
            Some(ProgressBarStatus::Indeterminate)
        ));
        assert_eq!(waiting.progress, None);
        let active = Progress::new(Some(46.9)).taskbar_state();
        assert!(matches!(active.status, Some(ProgressBarStatus::Normal)));
        assert_eq!(active.progress, Some(46));
    }
}
