//! Handwritten fake TC bytes for consumers of the proposed file interface.
//! Explicit escapes protect BOM and mixed line endings from editor conversion.
pub const MIXED_TC: &[u8] = concat!(
    "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
    "# 가짜 주석\n\r\n",
    "1,1,Fake,\"key=\"\"가짜;값\"\"\",0,설명😀\r\n",
    "broken,\"unfinished"
)
.as_bytes();
pub const PLAIN_TC: &[u8] =
    b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,fake\n";
