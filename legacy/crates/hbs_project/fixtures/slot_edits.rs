//! Small fake CSV source for consumers of the slot-command service (not runner evidence).
pub const HEADER: &str = "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n";
pub const FIRST: &str = "1,1,FakeAction,key=FAKE-A,100,first\r\n";
pub const BETWEEN: &str = "# keep\n\n";
pub const OTHER: &str = "2,1,FakeAction,key=FAKE-X,200,other\n";
pub const SECOND_SLOT: &str = "1,2,FakeAction,key=FAKE-C,300,second slot\r\n";
pub const LAST: &str = "1,1,FakeExpect,key=FAKE-A,1000,last\n";
pub const TAIL: &str = "# tail\n3,1,FakeAction,,0,eof";

pub fn source() -> String {
    [HEADER, FIRST, BETWEEN, OTHER, SECOND_SLOT, LAST, TAIL].concat()
}
