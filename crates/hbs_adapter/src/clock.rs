//! The system counter shared by Windows processes; never a process-relative replacement.
use crate::AdapterError;
use hbs_schema::{ClockName, Nanos};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamp(Nanos);

impl Stamp {
    pub fn nanos(self) -> Nanos {
        self.0
    }
    pub fn clock(self) -> ClockName {
        ClockName::Adapter
    }
    #[cfg(test)]
    pub(crate) fn injected(ns: u64) -> Self {
        Self(Nanos(ns))
    }
}

fn convert(counter: i64, frequency: i64) -> Result<Stamp, AdapterError> {
    if counter < 0 || frequency <= 0 {
        return Err(AdapterError::Clock {
            code: None,
            detail: format!("invalid system counter {counter} or frequency {frequency}"),
        });
    }
    let nanos = (counter as u128)
        .checked_mul(1_000_000_000)
        .and_then(|scaled| scaled.checked_div(frequency as u128))
        .and_then(|nanos| u64::try_from(nanos).ok())
        .ok_or_else(|| AdapterError::Clock {
            code: None,
            detail: "system counter nanoseconds exceed u64".into(),
        })?;
    Ok(Stamp(Nanos(nanos)))
}

#[cfg(windows)]
pub fn stamp() -> Result<Stamp, AdapterError> {
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
    let mut counter = 0;
    let mut frequency = 0;
    let failed = |error: windows::core::Error| AdapterError::Clock {
        code: Some(error.code().0),
        detail: error.to_string(),
    };
    // Both pointers name live i64 outputs. These calls do not own handles or open a device.
    unsafe {
        QueryPerformanceFrequency(&mut frequency).map_err(failed)?;
        QueryPerformanceCounter(&mut counter).map_err(failed)?;
    }
    convert(counter, frequency)
}

#[cfg(not(windows))]
pub fn stamp() -> Result<Stamp, AdapterError> {
    Err(AdapterError::Clock {
        code: None,
        detail: "the declared Windows system counter is unavailable".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_counter_conversion_preserves_origin_and_refuses_invalid_or_overflowing_values() {
        assert_eq!(
            convert(123_456_789, 10_000_000).unwrap().nanos(),
            Nanos(12_345_678_900)
        );
        assert_eq!(convert(1, 3).unwrap().nanos(), Nanos(333_333_333));
        assert_eq!(convert(0, 1).unwrap().nanos(), Nanos(0));
        assert_eq!(convert(1, 1).unwrap().clock(), ClockName::Adapter);
        for (counter, frequency) in [(-1, 1), (1, 0), (1, -1), (i64::MAX, 1)] {
            assert!(matches!(
                convert(counter, frequency),
                Err(AdapterError::Clock { code: None, .. })
            ));
        }
    }

    #[test]
    fn actual_counter_has_a_non_decreasing_adapter_clock_without_waiting() {
        let first = stamp().unwrap();
        let second = stamp().unwrap();
        assert_eq!(first.clock(), ClockName::Adapter);
        assert!(second >= first);
    }
}
