//! Byte assertions for event streams that explicitly report skipped stderr.
use std::fmt;

#[derive(Default, Debug)]
pub struct StreamedStderr {
    received: Vec<u8>,
    // The position in received immediately before each reported hole.
    gaps: Vec<(usize, usize)>,
    lost: usize,
}

impl StreamedStderr {
    pub fn push(&mut self, bytes: &[u8]) {
        self.received.extend_from_slice(bytes);
    }

    pub fn dropped(&mut self, bytes: u64) {
        let Ok(bytes) = usize::try_from(bytes) else {
            panic!("stderr count exceeds address space");
        };
        assert!(bytes <= usize::MAX - self.lost, "unbounded test stderr");
        self.lost += bytes;
        self.gaps.push((self.received.len(), bytes));
    }

    /// Call after wait and full event consumption. The total includes earlier notifications.
    pub fn finish(&mut self, total: u64, overflowed: bool) {
        assert!(
            !overflowed,
            "unbounded stderr loss cannot establish byte evidence"
        );
        assert!(total >= self.lost as u64, "stderr delta exceeds total");
        let remaining = total - self.lost as u64;
        if remaining != 0 {
            self.dropped(remaining);
        }
    }

    /// Used by tests that wait for a live diagnostic before sending the next request.
    pub fn uninterrupted_bytes(&self) -> &[u8] {
        assert_eq!(
            self.lost, 0,
            "a reported loss interrupted the expected live signal"
        );
        &self.received
    }

    /// Every observed byte must occupy its expected position. Only explicitly counted
    /// bytes may be absent, including a suffix after the final connection event.
    pub fn assert_bytes(&self, expected: impl AsRef<[u8]>) {
        let expected = expected.as_ref();
        assert_eq!(self.received.len() + self.lost, expected.len(), "{self}");
        let mut start = 0;
        let mut missing = 0;
        for &(end, skipped) in &self.gaps {
            assert_eq!(
                &self.received[start..end],
                &expected[start + missing..end + missing],
                "{self}"
            );
            start = end;
            missing += skipped;
        }
        assert_eq!(
            &self.received[start..],
            &expected[start + missing..],
            "{self}"
        );
    }
}

impl fmt::Display for StreamedStderr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({} stderr bytes dropped)",
            String::from_utf8_lossy(&self.received),
            self.lost
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_reported_gaps_and_the_final_loss_account_for_missing_bytes() {
        let mut seen = StreamedStderr::default();
        seen.push(b"HB");
        seen.dropped(2);
        seen.push(b"S");
        seen.finish(5, false);
        seen.assert_bytes(b"HB01SEND");
        for wrong in [b"XH01SEND".as_slice(), b"HB0S1END", b"HB01SEND!"] {
            assert!(std::panic::catch_unwind(|| seen.assert_bytes(wrong)).is_err());
        }
    }
}
