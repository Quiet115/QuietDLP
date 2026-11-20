//! Process and persistence adapters; never depend on the UI shell.
#[cfg(windows)]
pub mod app_update;
mod capture;
pub mod conversion;
pub mod diagnostics;
mod download_work;
#[cfg(windows)]
pub mod engine_schedule;
#[cfg(windows)]
pub mod engine_update;
pub mod engines;
#[cfg(windows)]
mod explorer;
pub mod follow_scheduler;
pub mod following;
pub mod gate;
pub mod instance;
pub mod languages;
pub mod network;
#[cfg(windows)]
pub mod power;
pub mod probe;
pub mod process;
pub mod queue;
pub mod roots;
pub mod scratch;
pub mod secrets;
#[cfg(windows)]
pub mod sessions;
pub mod space;
pub mod storage;
#[cfg(windows)]
pub mod transport;
#[cfg(all(windows, feature = "desktop-fixtures"))]
pub mod windows_fixture;
