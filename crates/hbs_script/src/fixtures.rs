//! Shared examples for the F2 editor/importer and F3 model integration.
//! Values are from document 02 section 1 or explicitly fictional.

/// T072 decision 4; document 03 section 1 L20 / section 3 L45.
pub const SLOT_WINDOW: &str = concat!(
    "# 문서 03 §1 L20, §3 L45\n",
    "tc 1\n",
    "  slot 1  window 300\n",
    "    SendCanMsgOnce  network=A;id=0x123;data=01 02  | 송신 1\n",
    "    SendCanMsgOnce  network=A;id=0x123;data=03 04  | 송신 2\n",
    "    ExpectCanRx     network=B;id=0x123;data=01 02  | 수신\n",
    "  slot 2  window 100\n",
    "    Wait            waitTime=50                    | 직접 대기\n",
);

pub const ROW_WINDOWS: &str = concat!(
    "tc 1\n",
    "  slot 1\n",
    "    SendCanMsgOnce @100   network=A;id=0x123;data=01 02 | 송신 1\n",
    "    SendCanMsgOnce @300   network=A;id=0x123;data=03 04 | 송신 2\n",
    "    ExpectCanRx    @1000  network=B;id=0x123;data=01 02 | 수신\n",
    "  slot 2 window 100\n",
    "    Wait waitTime=50 | 직접 대기\n",
);

pub const RAW: &str = concat!(
    "tc 1\n  slot 1\n    FakeBefore\n",
    "raw \"broken,too,few\\r\\n\"\n",
    "    FakeAfter\n",
    "raw \"broken,last\"",
);

pub const ERRORS: &str = concat!(
    "   tc 1\n",         // wrong indentation
    "    FakeOutside\n", // row outside slot
    "  slot 1\n",        // slot outside tc
    "unknown 1\n",       // unknown heading
    "tc 1\n",
    "  slot 1 window\n", // missing window value
    "  slot 2\n",
    "    \"\" | 빈 명령\n",
);

/// Explicit bytes/escapes: BOM, CRLF/LF/CR, tab, Korean, invalid final line, no EOL.
pub const LOSSLESS: &str = "\u{feff}# 한글😀\r\ntc 01\n  slot -\r    Fake\tCommand\r\n\t깨진 줄";
/// T081: one source for form/history consumers, with explicit BOM, mixed EOLs and EOF.
pub const EDIT_HISTORY: &str = "\u{feff}tc \"1\"\r\n  slot 1  window \"300\"\n    \"Fake\"  @\"100\"  \"p=0\"   | \" note \"\r# keep\n    Fake";

/// T081: fake CSV import with different row windows, a preserved raw line and a comment.
pub const IMPORT_CSV: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,p=0,300,first\n# keep\nbroken\r\n1,1,Fake,p=false,,last\n";
