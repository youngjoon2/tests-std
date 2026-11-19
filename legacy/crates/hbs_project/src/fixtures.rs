//! Handwritten fake TC bytes for consumers of the proposed file interface.
//! Explicit escapes protect BOM and mixed line endings from editor conversion.
#[cfg(test)]
#[path = "../../hbs_plan/fixtures/relations.rs"]
pub(crate) mod plan_knowledge;
pub const MIXED_TC: &[u8] = concat!(
    "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
    "# 가짜 주석\n\r\n",
    "1,1,Fake,\"key=\"\"가짜;값\"\"\",0,설명😀\r\n",
    "broken,\"unfinished"
)
.as_bytes();
pub const PLAIN_TC: &[u8] =
    b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,fake\n";
/// T082 / script interface section 3: source bytes remain exact; generated CSV
/// normalizes structured output only. The final raw payload has no terminator.
pub const AUTHORING_SOURCE: &[u8] =
    b"\xef\xbb\xbf# fake\r\ntc 1\r\n  slot 1 window 300\n    FakeA\r\nraw \"broken,last\"";
pub const AUTHORING_CSV: &[u8] =
    b"TC#,Sequence,Command,Params,WindowTime,Description\n# fake\n1,1,FakeA,,300,\nbroken,last";
