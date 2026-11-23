//! Monitor snapshot retained by the station and shared by its views.
pub use hbs_engine_client::MonitorReading;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonitorSnapshot {
    pub readings: Arc<[MonitorReading]>,
    pub console: Arc<[Arc<str>]>,
    pub lost: Option<u64>,
}
