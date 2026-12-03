//! Contract change SLOT-C (ADR 0067; `hbs_record.md` "기록 판 6", `hbs_wire.md` "SLOT-C"): the
//! hand lines of record version 6 (`fixtures/s13/slot/record6/v6.lines`) are not read yet. The
//! codec of this stage refuses the `slot` line by its kind, an end read by its mode and the
//! overrun note by its spelling, and reads the header's `record` as written. Package SLOT-N2
//! writes and reads every line of the file and replaces this test with their round trips.

use hbs_schema::UnitTable;
use hbs_wire::WireError;
use hbs_wire::record::decode_line;

const V6: &str = include_str!("../../../../fixtures/s13/slot/record6/v6.lines");

fn lines() -> Vec<&'static str> {
    let mut lines = V6.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 record"));
    lines.collect()
}

/// The slot lines, the end reads and the overrun notes are refused with the member that is
/// new, never read as something else. Catches a version 6 line this stage would take as an
/// older one (an end read read as a plain `expect`, an overrun note dropped).
#[test]
fn the_lines_of_version_6_are_not_read_in_this_stage() {
    let lines = lines();
    assert_eq!(lines.len(), 19);
    assert!(lines[0].contains("\"record\":6"));
    let mut refused = (0, 0, 0);
    for line in &lines[1..] {
        let read = decode_line(line, &UnitTable::product());
        if line.contains("\"k\":\"slot\"") {
            assert_eq!(
                read.err(),
                Some(WireError::WrongType { field: "k" }),
                "{line}"
            );
            refused.0 += 1;
        } else if line.contains("\"mode\":\"expect_at_end\"") {
            assert_eq!(
                read.err(),
                Some(WireError::WrongType { field: "mode" }),
                "{line}"
            );
            refused.1 += 1;
        } else if line.contains("slot_overrun") {
            assert_eq!(
                read.err(),
                Some(WireError::WrongType { field: "notes" }),
                "{line}"
            );
            refused.2 += 1;
        }
    }
    assert_eq!(refused, (10, 2, 2));
}
