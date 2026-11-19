//! Times in nanoseconds on a named clock.
//!
//! A time value means something only together with its clock name
//! ([`ClockName`](crate::ClockName)); the types here carry the number, the place that holds
//! them carries the name.

/// A time on a named clock, in nanoseconds. The engine clock and the virtual clock count
/// from the start of the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Nanos(pub u64);

/// An interval both of whose ends are known: a window, or the send-to-reply interval of a
/// call. `start <= end`; the fields are public and the one who builds a value keeps that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeSpan {
    pub start: Nanos,
    pub end: Nanos,
}

/// When something happened, as a bound.
///
/// `earliest` is `None` when the earlier bound is not known. Such an interval is never
/// inside a window. `None` is not zero and is not `latest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeInterval {
    pub earliest: Option<Nanos>,
    pub latest: Nanos,
}
