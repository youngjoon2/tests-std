//! The unit table of each line of a record (`hbs_run_store.md` 5 and 6): one rule, followed
//! by the writing side and the reading side alike, for the record and its attachments
//! (`hbs_run_store.md` 14.2).

use hbs_record::EventBody;
use hbs_schema::UnitTable;
use hbs_wire::record::unit_table;

/// The unit table of the lines of one record, line after line: the product table for the
/// lines up to and with the first header, the table [`unit_table`] builds from that header
/// for every line after it. A later header changes nothing (it is fold's `Misplaced`).
///
/// `RunStore::append` and `read_run` both take the table of a line from here, so a line is
/// read with the table it was written with. The header line itself has the table of the
/// lines before it: the reading side cannot know the header's table before it has read the
/// header. `RunStore::append_attachment` writes with the table the record's lines have
/// reached, and `read_attachment` reads with the table the record reaches at its first
/// header; an attachment line moves nothing.
#[derive(Debug)]
pub(crate) struct LineUnits {
    table: UnitTable,
    /// Whether the first header was passed, so `table` is that header's.
    header_passed: bool,
}

impl LineUnits {
    pub(crate) fn new() -> LineUnits {
        LineUnits {
            table: UnitTable::product(),
            header_passed: false,
        }
    }

    /// The table of the next line.
    pub(crate) fn table(&self) -> &UnitTable {
        &self.table
    }

    /// The table of the next line, taken.
    pub(crate) fn into_table(self) -> UnitTable {
        self.table
    }

    /// `body` was written or read as the next line: the first header gives the table of the
    /// lines after it. The problems of its declarations need no place here: the header keeps
    /// every declaration as written, `unit_table` gives the problems to a reader that shows
    /// them, and a symbol the table leaves out shows on the line that uses it: read, the value
    /// keeps the text it was written with (`UnknownUnit`, `UnknownUnitValue`); written, a
    /// known value in a unit the table does not hold is refused (`Unencodable`;
    /// `hbs_record.md` 4.5).
    pub(crate) fn passed(&mut self, body: &EventBody) {
        if let EventBody::Header(header) = body
            && !self.header_passed
        {
            self.table = unit_table(header).0;
            self.header_passed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LineUnits;
    use hbs_record::{EventBody, PackUnit};
    use hbs_schema::{Decimal, TypeName, UnitDecl, UnitTable};
    use hbs_wire::record::decode_line;

    /// The reference record `pass` (the fixture modules are for `tests\` only, `tools/README.md`).
    const PASS: &str = include_str!("../../../fixtures/s1/runs/pass.run.jsonl");

    /// Line `index` (from 0) of `pass` as a body.
    fn line_of_pass(index: usize) -> EventBody {
        let line = PASS.lines().nth(index).unwrap();
        let received = decode_line(line, &UnitTable::product()).unwrap();
        assert!(received.unknown_fields.is_empty(), "{line}");
        received.value.body
    }

    /// The header of `pass` with the units `symbols` of pack `alpha` declared (dimension
    /// `alpha.speed`), a made-up pack: product source names no pack of the fixtures (S2-C plan,
    /// contract 30, proof rule L-7).
    fn header_declaring(symbols: &[&str]) -> EventBody {
        let EventBody::Header(mut header) = line_of_pass(0) else {
            panic!("the first line of pass is no header");
        };
        header.units = symbols
            .iter()
            .map(|symbol| PackUnit {
                pack: TypeName::new("alpha").unwrap(),
                unit: UnitDecl {
                    symbol: (*symbol).to_owned(),
                    dimension: "alpha.speed".to_owned(),
                    factor: Decimal::parse("1").unwrap(),
                },
            })
            .collect();
        EventBody::Header(header)
    }

    /// `hbs_run_store.md` 5 item 4 and 6 item 5, the one rule of both sides: the lines up to
    /// and with the first header have the product table, the lines after it that header's
    /// table, and a second header changes nothing. Through the public surface one part cannot
    /// be seen, the table of the header line itself (a header line holds no quantity); the
    /// rest shows there (`tests/append`,
    /// `the_header_line_has_the_product_table_and_the_lines_after_it_that_headers_table`). This
    /// test holds the whole rule in one place.
    #[test]
    fn the_first_header_gives_the_table_of_the_lines_after_it_not_its_own_line() {
        let first = header_declaring(&["rpm"]);
        let second = header_declaring(&["krpm"]);
        let mut units = LineUnits::new();
        assert_eq!(units.table(), &UnitTable::product());
        // A line before the header leaves the product table.
        units.passed(&line_of_pass(1));
        assert_eq!(units.table(), &UnitTable::product());
        // The header line itself is written and read with the product table.
        assert_eq!(units.table().lookup("rpm"), None);
        units.passed(&first);
        assert!(units.table().lookup("rpm").is_some());
        assert_ne!(units.table(), &UnitTable::product());
        let after_first = units.table().clone();
        // A second header does not change the table.
        units.passed(&second);
        assert_eq!(units.table(), &after_first);
        assert_eq!(units.table().lookup("krpm"), None);
    }
}
