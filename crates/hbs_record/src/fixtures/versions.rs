//! The reports of the hand references of an earlier export version, as this version writes
//! them (`hbs_record.md`, "기록 판 6": export version 3 is version 2 with the warnings, the line
//! report version 2 is version 1 with the notes). The hand bytes stay the references; these
//! functions add what the later version adds and nothing else, so a test holds the writer of
//! this version to the hand bytes of the version before.

/// The rows of a CSV text whose rows end in CRLF, each without its CRLF: a CR or an LF inside a
/// quoted cell belongs to its row.
fn rows(csv: &str) -> Vec<&str> {
    let mut rows = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    let bytes = csv.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'"' => quoted = !quoted,
            b'\r' if !quoted && bytes.get(at + 1) == Some(&b'\n') => {
                rows.push(&csv[start..at]);
                at += 1;
                start = at + 1;
            }
            _ => {}
        }
        at += 1;
    }
    assert_eq!(start, csv.len(), "a CSV report ends in CRLF");
    rows
}

/// The cells of one row, unquoted.
fn cells(row: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = row.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => cells.push(std::mem::take(&mut cell)),
            other => cell.push(other),
        }
    }
    cells.push(cell);
    cells
}

/// The report of export version 3 whose bytes of version 2 are `v2`, for a run whose tests have
/// no warning: in JUnit the property `export_version` is 3; in CSV the cell `export_version` of
/// each row is 3, the header row ends in the column `warnings` and every other row in its empty
/// cell.
pub fn export_v3_of_v2(v2: &str) -> String {
    if v2.starts_with("<?xml") {
        // One property per suite: a report of several records holds one suite each.
        let old = "<property name=\"export_version\" value=\"2\"/>";
        assert!(v2.contains(old), "a JUnit report of version 2");
        return v2.replace(old, "<property name=\"export_version\" value=\"3\"/>");
    }
    let mut out = String::with_capacity(v2.len() + 64);
    for (index, row) in rows(v2).into_iter().enumerate() {
        if index == 0 {
            out.push_str(row);
            out.push_str(",warnings\r\n");
            continue;
        }
        let rest = row
            .strip_prefix("2,")
            .unwrap_or_else(|| panic!("a row of export version 2: {row}"));
        out.push_str("3,");
        out.push_str(rest);
        out.push_str(",\r\n");
    }
    out
}

/// The line report of version 2 whose bytes of version 1 are `v1`: the cell `export_version` of
/// each row is 2, the header row ends in the column `notes`, and every other row in the notes
/// `notes` gives by hand for the line its cell `n` names (the notes of its verdict line, joined
/// by `;`), empty for every other row. The record has no `slot` line.
pub fn line_export_v2_of_v1(v1: &str, notes: &[(u64, &str)]) -> String {
    let notes = |n: u64| -> &str {
        notes
            .iter()
            .find(|(line, _)| *line == n)
            .map_or("", |(_, notes)| notes)
    };
    let mut out = String::with_capacity(v1.len() + 64);
    for (index, row) in rows(v1).into_iter().enumerate() {
        if index == 0 {
            out.push_str(row);
            out.push_str(",notes\r\n");
            continue;
        }
        let rest = row
            .strip_prefix("1,")
            .unwrap_or_else(|| panic!("a row of line report version 1: {row}"));
        let n: u64 = cells(row)
            .get(8)
            .and_then(|cell| cell.parse().ok())
            .unwrap_or_else(|| panic!("a row with its line number: {row}"));
        out.push_str("2,");
        out.push_str(rest);
        out.push(',');
        out.push_str(notes(n));
        out.push_str("\r\n");
    }
    out
}
