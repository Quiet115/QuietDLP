//! Windows taskbar and sleep requests for work in progress.
use qdlp_core::settings::Settings;
use qdlp_engine::{power::KeepAwakeRequest, queue::Queue};
use std::time::Duration;
use tauri::{
    Emitter, Manager, WebviewWindow,
    window::{ProgressBarState, ProgressBarStatus},
};
use tokio::sync::{broadcast::error::RecvError, watch};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Preferences {
    progress: bool,
    keep_awake: bool,
    spanish: bool,
    tray: bool,
}

impl Preferences {
    pub fn from_settings(settings: &Settings) -> Self {
        let values = settings.values();
        Self {
            progress: values["win_taskbar_progress"] == true,
            keep_awake: values["win_keep_awake"] == true,
            spanish: values["language"] == "es",
            tray: values["win_tray"] == true,
        }
    }
}

struct SleepHold<T> {
    required: bool,
    request: Option<T>,
}

impl<T> SleepHold<T> {
    fn update(&mut self, required: bool, acquire: impl FnOnce() -> Option<T>) {
        if required != self.required {
            self.request = if required { acquire() } else { None };
            self.required = required;
        }
    }
}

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

pub async fn run(window: WebviewWindow, queue: Queue, mut settings: watch::Receiver<Preferences>) {
    let mut events = queue.subscribe();
    let mut current = Progress::Hidden;
    let mut sleep = SleepHold {
        required: false,
        request: None,
    };
    let mut dirty = true;
    let mut tray = (false, false);
    let mut interval = tokio::time::interval(Duration::from_millis(200));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        let preferences = *settings.borrow();
        let next_tray = (preferences.tray, preferences.tray && preferences.spanish);
        if tray != next_tray {
            if crate::tray::synchronize(window.app_handle(), next_tray.0, next_tray.1).is_err() {
                let _ = window.emit_to("main", "desktop-work-warning", "trayUnavailable");
            }
            tray = next_tray;
        }
        let tracking = preferences.progress || preferences.keep_awake;
        tokio::select! {
            result = settings.changed() => {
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
                let preferences = *settings.borrow();
                let (percent, active_download) = if preferences.progress || preferences.keep_awake {
                    queue.desktop_activity()
                } else {
                    (None, false)
                };
                sleep.update(preferences.keep_awake && active_download, || {
                    match KeepAwakeRequest::acquire(preferences.spanish) {
                        Ok(request) => Some(request),
                        Err(_) => {
                            let _ = window.emit_to("main", "desktop-work-warning", "keepAwakeUnavailable");
                            None
                        }
                    }
                });
                let progress = if preferences.progress {
                    Progress::new(percent)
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
    use std::cell::Cell;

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

    #[test]
    fn sleep_request_is_kept_once_during_active_downloads_and_released_on_stop() {
        struct Request<'a>(&'a Cell<usize>);
        impl Drop for Request<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        let releases = Cell::new(0);
        let mut hold = SleepHold {
            required: false,
            request: None,
        };
        hold.update(false, || panic!("request while idle"));
        hold.update(true, || None);
        hold.update(true, || panic!("retry while the same work is still active"));
        hold.update(false, || {
            panic!("request while completing failed acquisition")
        });
        hold.update(true, || Some(Request(&releases)));
        hold.update(true, || panic!("second request during the same work"));
        assert_eq!(releases.get(), 0);
        hold.update(false, || panic!("request while turning off"));
        assert_eq!(releases.get(), 1);
        hold.update(true, || Some(Request(&releases)));
        drop(hold);
        assert_eq!(releases.get(), 2);
    }
}
