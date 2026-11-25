//! Recorded times and lengths in readable words (FR-UXB-26). A record and the engine count in
//! nanoseconds; a screen shows the same value in the largest unit it reaches, exact (nothing
//! is rounded), with its unit. The clock name and the position word stay beside it, as before.

/// A unit of time a screen writes a nanosecond count in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeUnit {
    pub symbol: &'static str,
    /// How many nanoseconds one unit is.
    pub nanos: u64,
}

const UNITS: [TimeUnit; 4] = [
    TimeUnit {
        symbol: "s",
        nanos: 1_000_000_000,
    },
    TimeUnit {
        symbol: "ms",
        nanos: 1_000_000,
    },
    TimeUnit {
        symbol: "us",
        nanos: 1_000,
    },
    TimeUnit {
        symbol: "ns",
        nanos: 1,
    },
];

/// The largest unit `nanos` reaches: a second from one second on, a millisecond from one
/// millisecond on, and so on. Zero is in nanoseconds.
pub fn unit_for(nanos: u64) -> TimeUnit {
    UNITS
        .into_iter()
        .find(|u| nanos >= u.nanos)
        .unwrap_or(UNITS[3])
}

/// `nanos` as a number of `unit`, exact: the whole part, then the remainder as decimals without
/// trailing zeros (`1500000000` in seconds is `1.5`, `130` in seconds is `0.00000013`).
pub fn number_in(nanos: u64, unit: TimeUnit) -> String {
    let whole = nanos / unit.nanos;
    let rest = nanos % unit.nanos;
    if rest == 0 {
        return whole.to_string();
    }
    let digits = unit.nanos.ilog10() as usize;
    let fraction = format!("{rest:0digits$}");
    format!("{whole}.{}", fraction.trim_end_matches('0'))
}

/// `nanos` in the largest unit it reaches, with the unit: `1.5 s`, `130 ns`.
pub fn nanos_text(nanos: u64) -> String {
    let unit = unit_for(nanos);
    format!("{} {}", number_in(nanos, unit), unit.symbol)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Catches a big count left as a bare integer, a rounded value or a lost remainder.
    #[test]
    fn a_count_reads_in_its_largest_unit_and_keeps_every_nanosecond() {
        for (nanos, text) in [
            (0, "0 ns"),
            (130, "130 ns"),
            (1_000, "1 us"),
            (1_500, "1.5 us"),
            (300_000_000, "300 ms"),
            (1_500_000_000, "1.5 s"),
            (2_000_000_130, "2.00000013 s"),
            (3_000_000_000, "3 s"),
            (1_234_567, "1.234567 ms"),
        ] {
            assert_eq!(nanos_text(nanos), text, "{nanos}");
        }
        assert_eq!(number_in(200_000_000, unit_for(1_000_000_000)), "0.2");
        assert_eq!(number_in(130, unit_for(1_000_000_000)), "0.00000013");
    }
}
