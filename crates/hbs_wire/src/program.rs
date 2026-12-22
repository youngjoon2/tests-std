//! The bodies between the host and the process that runs a Python or CSV test (ADR 0076).
//!
//! The connection is the one a code command's process has: `initialize`, then one request of
//! the host at a time, under which the process may ask for one thing at a time. `test.outline`
//! reads a test file's syntax without running it. `test.run` runs one test, and every line of
//! the test is a `test.ask` the process waits on: a request to the engine, never a device call.

use crate::Known;
use crate::device::Direction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Outline,
    Run,
    Ask,
}

impl Method {
    pub const ALL: [Self; 3] = [Self::Outline, Self::Run, Self::Ask];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Outline => "test.outline",
            Self::Run => "test.run",
            Self::Ask => "test.ask",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|method| method.as_str() == text)
    }

    pub fn direction(self) -> Direction {
        match self {
            Self::Outline | Self::Run => Direction::HostToAdapter,
            Self::Ask => Direction::AdapterToHost,
        }
    }
}

/// A value a test gives or gets. A number is its decimal text, so that nothing is rounded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    Int(String),
    Number(String),
    Bool(bool),
    Text(String),
    /// Two hexadecimal digits a byte.
    Bytes(String),
    /// Only a value a test gets: a number with its unit.
    Quantity {
        number: String,
        unit: String,
    },
}

/// `test.outline`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outline {
    pub source: String,
}

/// The result of `test.outline`. `error` is a syntax error, and then the lists are empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outlined {
    pub error: Option<(u32, String)>,
    pub tests: Vec<OutlinedTest>,
    pub calls: Vec<OutlinedCall>,
    /// The names taken from the command sets by name, each with its line.
    pub imports: Vec<(u32, String)>,
    /// The names called that nothing in the file defines or imports, each with its line.
    pub unbound: Vec<(u32, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlinedTest {
    pub name: String,
    pub line: u32,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlinedCall {
    pub line: u32,
    pub name: String,
    pub positional: u32,
    pub open: bool,
    pub named: Vec<String>,
    /// The literal arguments: the place by position or the name, and the Python type.
    pub literals: Vec<(Result<u32, String>, String)>,
}

/// One command set: its folder and the file of its commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSet {
    pub folder: String,
    pub file: String,
}

/// `test.run`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub sets: Vec<CommandSet>,
    pub body: TestBody,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestBody {
    /// A test function of a Python source.
    Python { source: String, test: String },
    /// The slots of one test of a CSV file.
    Rows(Vec<Slot>),
}

/// The rows of one slot; without a length they run one after another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub length_ms: Option<u64>,
    pub calls: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub line: u32,
    pub command: String,
    pub args: Vec<(String, Given)>,
    /// The time cell of the row.
    pub time_ms: u64,
}

/// The result of `test.run`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    Returned,
    /// An `assert` of the test's code failed.
    Asserted {
        line: u32,
        text: String,
    },
    /// The code raised: the text is the traceback.
    Raised {
        line: u32,
        text: String,
    },
}

/// `test.ask`: what the test asks for from the line `line` of its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The id of the `test.run` it stands under.
    pub parent: String,
    pub line: u32,
    pub want: Want,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Want {
    Do {
        role: String,
        verb: String,
        args: Vec<(String, Given)>,
    },
    Wait {
        length_ns: u64,
    },
    Read(Reading),
    Receive {
        reading: Reading,
        within_ns: u64,
    },
    Expect {
        /// The condition must not come true.
        never: bool,
        reading: Reading,
        condition: Condition,
        within_ns: Option<u64>,
    },
    /// The lines of a command call begin.
    Call(String),
    /// A slot begins.
    Slot {
        title: String,
        length_ns: u64,
    },
    /// The innermost call or slot ends.
    Leave,
    Note {
        label: String,
        text: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub role: String,
    pub reading: String,
    pub field: Option<String>,
    pub args: Vec<(String, Given)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    Occurs,
    Equals,
    Differs,
    AtLeast,
    AtMost,
    /// Two values: the lowest and the highest.
    Between,
    /// Two values: the middle and the tolerance.
    Near,
    Contains,
}

impl Test {
    const ALL: [(Self, &'static str, usize); 8] = [
        (Self::Occurs, "occurs", 0),
        (Self::Equals, "equals", 1),
        (Self::Differs, "differs", 1),
        (Self::AtLeast, "at_least", 1),
        (Self::AtMost, "at_most", 1),
        (Self::Between, "between", 2),
        (Self::Near, "near", 2),
        (Self::Contains, "contains", 1),
    ];

    pub fn as_str(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(test, ..)| *test == self)
            .map_or("", |(_, text, _)| text)
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, known, _)| *known == text)
            .map(|(test, ..)| *test)
    }

    /// How many values it compares with.
    pub fn operands(self) -> usize {
        Self::ALL
            .iter()
            .find(|(test, ..)| *test == self)
            .map_or(0, |(_, _, count)| *count)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    pub test: Known<Test>,
    pub values: Vec<Given>,
}

/// The result of `test.ask`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answered {
    /// The verdict the engine gave the line, in the record's spelling.
    pub verdict: Option<String>,
    pub value: Option<Given>,
}
