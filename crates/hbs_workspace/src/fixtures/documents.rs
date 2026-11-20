//! Byte documents and file names. The texts are `.hbt`-like, but the service does not parse
//! the language; only their bytes matter. Each line of a document is one literal below, with
//! its ending written as an escape.

use crate::OpenError;

/// LF endings only, a final newline, no byte order mark. 116 bytes, six lines; the third is a
/// Hangul test name.
pub const DOC_LF: &[u8] = concat!(
    "uses supply main\n",
    "\n",
    "test 전원 켜기\n",
    "  main.set voltage=5V limit=1A\n",
    "  main.on\n",
    "  expect main.voltage in 4.9V .. 5.1V\n",
)
.as_bytes();

/// A byte order mark (EF BB BF) and CRLF endings only, a final CRLF. 69 bytes, five lines;
/// the second is empty.
pub const DOC_CRLF_BOM: &[u8] = concat!(
    "\u{feff}uses relay ign\r\n",
    "\r\n",
    "test 점화 릴레이\r\n",
    "  ign.close\r\n",
    "  ign.open\r\n",
)
.as_bytes();

/// CRLF and LF endings mixed, no byte order mark, and the last line without an ending.
/// 97 bytes, five lines ending in CRLF, LF, LF, CRLF and nothing.
pub const DOC_MIXED_NO_FINAL_NEWLINE: &[u8] = concat!(
    "uses console uart\r\n",
    "\n",
    "test 부팅 배너\n",
    "  expect uart.line contains BOOT\r\n",
    "  # 끝 줄바꿈 없음",
)
.as_bytes();

/// The oddities of TS-3 in one LF document of 305 bytes: a comment line with a Hangul title,
/// a line that starts with a tab, a full-width space (U+3000), curly quotes (U+201C, U+201D,
/// U+2018, U+2019), merge-conflict marks (`<<<<<<<`, `=======`, `>>>>>>>` at line starts), a
/// comment after a statement, and a broken line (the last line holds a quote that is never
/// closed).
pub const DOC_ODDITIES: &[u8] = concat!(
    "# 한글 제목: 전원 시험의 이상한 줄\n",
    "uses supply main\n",
    "\n",
    "test 이상한 줄\n",
    "\tmain.set voltage=5V limit=1A\n",
    "  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n",
    "<<<<<<< 내 쪽\n",
    "  main.on\n",
    "=======\n",
    "  main.on  # 남의 쪽\n",
    ">>>>>>> 남의 쪽\n",
    "  expect main.voltage in 4.9V .. \"5.1V\n",
)
.as_bytes();

/// Bytes that are not UTF-8: a file written in the Korean ANSI code page. `C0 FC BF F8` is
/// the test name `전원` in code page 949. The first byte that is not UTF-8 is `C0` at offset
/// 23; it starts no UTF-8 sequence, so the error length is 1.
pub const NOT_UTF8: &[u8] = b"uses supply main\n\ntest \xC0\xFC\xBF\xF8\n";

/// The open error of [`NOT_UTF8`], written by hand.
pub const NOT_UTF8_ERROR: OpenError = OpenError::InvalidUtf8 {
    valid_up_to: 23,
    error_len: Some(1),
};

/// One line of the two limit documents: 8 bytes.
const LIMIT_LINE: &str = "main.on\n";

/// How often the limit documents repeat [`LIMIT_LINE`]: 262 144 × 8 bytes = 2 097 152 bytes
/// = 2 MiB, the limit of GD-15.
const LIMIT_LINES: usize = 262_144;

/// A UTF-8 document of exactly 2 MiB (2 097 152 bytes), the largest a service opens: the line
/// `main.on` with LF, 262 144 times. Also the document for a measurement at the limit.
pub fn doc_at_limit() -> Vec<u8> {
    LIMIT_LINE.repeat(LIMIT_LINES).into_bytes()
}

/// A UTF-8 document one byte over the limit (2 097 153 bytes): [`doc_at_limit`] and one more
/// LF. Its only fault is its size.
pub fn doc_over_limit() -> Vec<u8> {
    let mut bytes = doc_at_limit();
    bytes.push(b'\n');
    bytes
}

/// The open error of [`doc_over_limit`], written by hand (S1-CG decisions 4.5).
pub const OVER_LIMIT_ERROR: OpenError = OpenError::TooLarge {
    bytes: 2_097_153,
    limit: 2_097_152,
};

/// Relative names with Hangul and spaces (WU-4): a folder, and a file to put in it. The file
/// name's extension has ASCII letters, so a path to the file can be written in another letter
/// case.
pub const FILE_NAMES: [&str; 2] = ["한글 폴더", "벤치 시험 1.hbt"];
