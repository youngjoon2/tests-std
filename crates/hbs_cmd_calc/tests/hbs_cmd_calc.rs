//! `hbs-cmd-calc.exe` as a process (package CALC-N2, ADR 0059): it answers the hand transcript of
//! `fixtures/s11/calc/` byte for byte (acceptance 3, the transcript), and it ends by itself with
//! exit code 0 when its stdin ends (acceptance 4). Each case runs the program in a supervised
//! worker of `hbs_testkit` with its whole input written and closed; the end is the process's
//! exit, an event: nothing here waits for a time.

#![expect(
    clippy::unwrap_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

mod process;
