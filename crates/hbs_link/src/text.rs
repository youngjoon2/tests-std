//! The connection diagnostics retained from the CLI contract.

use std::time::Duration;

pub fn millis(limit: Duration) -> String {
    format!("{} ms", limit.as_millis())
}

use std::io::Write;
const MESSAGE_SHOWN: usize = 512;
pub fn say(err: &mut dyn Write, text: &str) {
    let _ = writeln!(err, "{text}");
}

/// A message the simulator sent on its own: the first [`MESSAGE_SHOWN`] bytes of its text,
/// read as UTF-8.
pub fn message_received(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let shown = bytes.get(..MESSAGE_SHOWN).unwrap_or(bytes);
    format!(
        "hbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: {}",
        String::from_utf8_lossy(shown)
    )
}

/// A line of the simulator that `hbs_rpc` could not read: the text of its error.
pub fn line_unread(text: &str) -> String {
    format!("hbs: 시뮬레이터의 줄을 읽지 못했다: {text}")
}

pub fn dropped(messages: u64, faults: u64) -> String {
    format!("hbs: 시뮬레이터의 메시지 {messages}개와 형식 위반 {faults}개를 버렸다")
}

pub fn stderr_dropped(bytes: u64) -> String {
    format!("hbs: 시뮬레이터의 stderr {bytes}바이트를 버렸다")
}

// 21.5: the adapter's `log` and the count of the lines not written; 21.3: the abort path.

/// A `log` of the simulator: its level as received and its text, a CR and an LF in it written
/// as the pictures of those control characters, so that one message is one line.
pub fn log(level: &str, text: &str) -> String {
    let text: String = text
        .chars()
        .map(|character| match character {
            '\r' => '\u{240D}',
            '\n' => '\u{240A}',
            other => other,
        })
        .collect();
    format!("hbs: 시뮬레이터 log {level}: {text}")
}
