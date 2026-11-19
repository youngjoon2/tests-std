//! Handwritten fake bytes for result/inspection link consumers. No real execution.
pub const SOURCE: &[u8] = b"TC#,Sequence,Command,Params,WindowTime,Description\n# fake\n\n1,1,Fake,,,first\n1,1,Fake,,,second\n2,1,Other,,,third\n";
// Independently computed with .NET SHA256, not copied from the product implementation.
pub const SOURCE_HASH: &str = "d2f2c63e6533dddd2edf30cfd3642507938f033973e849ef7f1def46585f2e58";
pub const RESULT: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\n";
pub const LOCATED_RESULT: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode,SourceLine\n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON,5\n";
pub const CAPABILITIES: &[u8] =
    br#"{"schema":1,"features":{"source_locator":{"schema":1,"attached":["results","inspect"]}}}"#;
