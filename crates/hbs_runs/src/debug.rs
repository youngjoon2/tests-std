//! Positions retained from a record. An incomplete record has no invented tail frame.
use crate::Frame;
use hbs_schema::{ClockName, Nanos, Source};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordedPosition {
    Frames(Arc<[Frame]>),
    End,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedPoint {
    pub number: u64,
    pub position: RecordedPosition,
    pub time: Option<Nanos>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedWalk {
    pub source: Source,
    pub clock: ClockName,
    points: Arc<[RecordedPoint]>,
    index: usize,
}
impl RecordedWalk {
    pub fn new(source: Source, clock: ClockName, points: Arc<[RecordedPoint]>) -> Option<Self> {
        if points
            .windows(2)
            .any(|p| p[0].number >= p[1].number || matches!(p[0].position, RecordedPosition::End))
        {
            return None;
        }
        Some(Self {
            source,
            clock,
            points,
            index: 0,
        })
    }
    pub fn current(&self) -> Option<&RecordedPoint> {
        self.points.get(self.index)
    }
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.points.len() {
            return false;
        }
        self.index = index;
        true
    }
    pub fn points(&self) -> &[RecordedPoint] {
        &self.points
    }
}
