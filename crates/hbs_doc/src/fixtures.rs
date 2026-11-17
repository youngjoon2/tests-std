//! Shared, compile-time fixture bytes. No runtime filesystem access.

#[derive(Clone, Copy, Debug)]
pub struct Fixture {
    pub name: &'static str,
    pub bytes: &'static [u8],
}

/// Paired fake proposal: two separated changes; the second changes slot membership.
/// Base also has two nonadjacent FakeEcho rows in slot 1/1 for ambiguous lookup.
pub const DIFF_BASE: Fixture = Fixture {
    name: "diff-base.csv",
    bytes: include_bytes!("../fixtures/diff-base.csv"),
};
pub const DIFF_TARGET: Fixture = Fixture {
    name: "diff-target.csv",
    bytes: include_bytes!("../fixtures/diff-target.csv"),
};

/// Fake names for shared command reading: readable, whitespace, empty, dash, malformed CSV.
pub const COMMAND_NAMES: Fixture = Fixture {
    name: "command-names.csv",
    bytes: include_bytes!("../fixtures/command-names.csv"),
};

/// T075 insertion boundary: BOM, CRLF rows, LF comment/blank line, unterminated final row.
pub const ROW_AFTER: Fixture = Fixture {
    name: "row-after.csv",
    bytes: include_bytes!("../fixtures/row-after.csv"),
};

/// Fake generated snapshots and caller-owned source keys for model integration tests.
/// The identical whitespace candidates swap position; FakeBeta changes and FakeNew is added.
/// Explicit bytes preserve BOM, mixed endings and the target's unterminated final row.
pub mod generated {
    pub const BASE: &[u8] = concat!(
        "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
        "1,1,FakeAlpha,key=0,300,unchanged\n",
        " \n",
        " \n",
        "1,1,FakeBeta,key=false,300,edit\n",
        "# fake comment\n",
        "\n",
    )
    .as_bytes();
    pub const BASE_SOURCES: &[Option<&str>] = &[
        None,
        Some("fake-alpha"),
        Some("fake-raw-a"),
        Some("fake-raw-b"),
        Some("fake-beta"),
        Some("fake-comment"),
        Some("fake-blank"),
    ];
    pub const TARGET: &[u8] = concat!(
        "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
        " \n",
        "1,1,FakeBeta,key=false,400,changed\n",
        "1,1,FakeAlpha,key=0,300,unchanged\n",
        " \r",
        "# fake comment\n",
        "\n",
        "2,1,FakeNew,,0,new",
    )
    .as_bytes();
    pub const TARGET_SOURCES: &[Option<&str>] = &[
        None,
        Some("fake-raw-b"),
        Some("fake-beta"),
        Some("fake-alpha"),
        Some("fake-raw-a"),
        Some("fake-comment"),
        Some("fake-blank"),
        Some("fake-new"),
    ];
}

pub const ALL: &[Fixture] = &[
    DIFF_BASE,
    DIFF_TARGET,
    COMMAND_NAMES,
    ROW_AFTER,
    Fixture {
        name: "doc02-csv.csv",
        bytes: include_bytes!("../fixtures/doc02-csv.csv"),
    },
    Fixture {
        name: "doc02-context.csv",
        bytes: include_bytes!("../fixtures/doc02-context.csv"),
    },
    Fixture {
        name: "nested-params.csv",
        bytes: include_bytes!("../fixtures/nested-params.csv"),
    },
    Fixture {
        name: "order-alias.csv",
        bytes: include_bytes!("../fixtures/order-alias.csv"),
    },
    Fixture {
        name: "malformed.csv",
        bytes: include_bytes!("../fixtures/malformed.csv"),
    },
    Fixture {
        name: "input-states.csv",
        bytes: include_bytes!("../fixtures/input-states.csv"),
    },
    Fixture {
        name: "bom-crlf.csv",
        bytes: include_bytes!("../fixtures/bom-crlf.csv"),
    },
    Fixture {
        name: "mixed-no-final.csv",
        bytes: include_bytes!("../fixtures/mixed-no-final.csv"),
    },
    Fixture {
        name: "quoted-newline.csv",
        bytes: include_bytes!("../fixtures/quoted-newline.csv"),
    },
    Fixture {
        name: "한글 공백.csv",
        bytes: include_bytes!("../fixtures/한글 공백.csv"),
    },
    Fixture {
        name: "unknown-params.csv",
        bytes: include_bytes!("../fixtures/unknown-params.csv"),
    },
];
