//! Time members, as the bodies and the record lines write them: a span `[ns, ns]` whose two
//! ends are known, and an interval `[ns, ns]` or `[null, ns]` whose earlier end may not be.
//! The order of the two ends is not looked at: they are carried as received.

use hbs_schema::{Nanos, TimeInterval, TimeSpan};

use crate::common::WireError;
use crate::json::{Array, Node};

pub(crate) fn write_span(items: &mut Array<'_>, t: &TimeSpan) {
    items.number(t.start.0);
    items.number(t.end.0);
}

pub(crate) fn write_interval(items: &mut Array<'_>, t: &TimeInterval) {
    match t.earliest {
        Some(Nanos(earliest)) => items.number(earliest),
        None => items.null(),
    }
    items.number(t.latest.0);
}

/// `[ns, ns]`; any other shape, `null` included, is [`WireError::WrongType`].
pub(crate) fn read_span(node: &Node<'_>, field: &'static str) -> Result<TimeSpan, WireError> {
    match node.items(field)? {
        [start, end] => Ok(TimeSpan {
            start: Nanos(start.u64(field)?),
            end: Nanos(end.u64(field)?),
        }),
        _ => Err(WireError::WrongType { field }),
    }
}

/// `[ns, ns]` or `[null, ns]`; any other shape is [`WireError::WrongType`].
pub(crate) fn read_interval(
    node: &Node<'_>,
    field: &'static str,
) -> Result<TimeInterval, WireError> {
    match node.items(field)? {
        [earliest, latest] => Ok(TimeInterval {
            earliest: if earliest.is_null() {
                None
            } else {
                Some(Nanos(earliest.u64(field)?))
            },
            latest: Nanos(latest.u64(field)?),
        }),
        _ => Err(WireError::WrongType { field }),
    }
}
