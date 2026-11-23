//! Recorded monitor samples carry their own source and clock. No polling.
use hbs_schema::{ClockName, Nanos, Origin, Source, TimeInterval, Value};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorReading {
    pub role: Arc<str>,
    pub reading: Arc<str>,
    pub value: Option<Value>,
    pub origin: Origin,
    pub source: Source,
    pub clock: ClockName,
    pub interval: Option<TimeInterval>,
}
impl MonitorReading {
    /// Age since the latest possible observation, only on the same clock.
    pub fn age(&self, clock: ClockName, now: Nanos) -> Option<Nanos> {
        (self.clock == clock).then_some(())?;
        now.0.checked_sub(self.interval?.latest.0).map(Nanos)
    }
}
