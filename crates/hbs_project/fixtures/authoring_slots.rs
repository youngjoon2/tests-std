//! Fake authoring source for F4 consumers: separated blocks, override, raw and CRLF.
pub const SOURCE: &str = concat!(
    "# lead\r\n",
    "tc 1\r\n  slot 1 window 10\r\n    FakeA p=one | first\r\n    FakeB @7 | second\r\n# between\r\n\r\n",
    "  slot 2 window 20\r\n    FakeC\r\n",
    "tc 2\r\n  slot 1\r\n    FakeD\r\n",
    "tc 1\r\n  slot 1 window 30\r\n    FakeE\r\n",
    "tc 3\r\n  slot 1\r\nraw \"broken,line\\n\"",
);
pub const CSV: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n# lead\n",
    "1,1,FakeA,p=one,10,first\n1,1,FakeB,,7,second\n# between\n\n",
    "1,2,FakeC,,20,\n2,1,FakeD,,,\n1,1,FakeE,,30,\nbroken,line\n",
);
