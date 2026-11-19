//! Synthetic bytes for the sample and headless tests. No real installation data.
pub const CSV: &str = "TC#,Sequence,Command,Params,WindowTime,Description\r\n1,1,FakeAlias,FakeKey=한글;Extra=0,0,가짜 전체\r\n1,2,FakeOffset,-,0,가짜 부분 offset\r\n1,3,FakePart,-,0,가짜 부분 part\r\n1,4,FakeFailure,-,0,가짜 오류\r\n1,5,FakeLong,-,0,가짜 긴 본문\r\n1,6,FakeAmbiguous,-,0,가짜 모호\r\n1,7,FakeMissing,-,0,가짜 없음\r\n1,8,,-,0,빈 명령\r\n";
pub const CAPABILITIES: &[u8] = br#"{"schema":"FAKE","features":{"command_classification":{"schema":1}},"hbstudio_surrogate":{"scenario":"FAKE-command-panel"}}"#;
pub const CATALOG: &[u8] = br#"{"schema":"FAKE","tool":"FAKE","commands":[
 {"name":"FakeComplete","aliases":["FakeAlias"],"allowed_keys":["FakeKey"],"lifecycle":{"role":"FAKE-role","family":"FAKE-family","context_param":"FAKE-context"},"effect":"FAKE-effect","kind":"action","wait":{"kind":"direct"},"roles":{"complete":true,"items":["resource_start"]},"evidence":"reception_window"},
 {"name":"FakeOffset"},{"name":"FakePart"},{"name":"FakeFailure"},{"name":"FakeLong"},
 {"name":"FakeOne","aliases":["FakeAmbiguous"]},{"name":"FakeTwo","aliases":["FakeAmbiguous"]}
]}"#;
#[cfg(test)]
pub const EMPTY: &[u8] = br#"{"schema":"FAKE","tool":"FAKE","commands":[]}"#;
pub const STATUS: &[u8] = br#"{"schema_version":1,"ok":true,"data":{}}"#;
pub const COMPLETE: &str = "{\"schema_version\":1,\"ok\":true,\"data\":{\"id\":\"cmd:FakeReplyDifferent\",\"body\":\"가짜 첫 줄\\r\\n둘째 줄\\n끝\\r\",\"sources\":[\"FAKE-source:1\",\"FAKE-source:1\",\"\"]}}";
pub const OFFSET: &[u8] = br#"{"schema_version":1,"ok":true,"data":{"body":"FAKE offset","next_offset": { "fake":1.00, "raw":"\u0061" }}}"#;
pub const PART: &[u8] = br#"{"schema_version":1,"ok":true,"data":{"body":"FAKE part","next_part": ["FAKE-part", 7.00]}}"#;
pub const ERROR: &[u8] = br#"{"schema_version":1,"ok":false,"error":{"code":"FAKE-error","message":"FAKE failure\r\noriginal"}}"#;

pub fn long_card() -> Vec<u8> {
    let mut reply = String::from("{\"schema_version\":1,\"ok\":true,\"data\":{\"body\":\"");
    for i in 0..10_000 {
        reply.push_str(&format!(
            "FAKE {i} · 한글 본문 {}\\r\\n",
            "긴 글자 ".repeat(25)
        ));
    }
    reply.push_str("\"}}");
    reply.into_bytes()
}
