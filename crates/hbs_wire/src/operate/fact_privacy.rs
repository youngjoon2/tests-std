//! Apply contract 59 section 7 to all successful facts, including opaque record members.
use crate::WireError;
use crate::json::{self, Kind, Node};
use std::ops::Range;

const WITHHELD: &str = r#""[path withheld]""#;

fn absolute(text: &str) -> bool {
    let bytes = text.as_bytes();
    let slash = |b: u8| matches!(b, b'/' | b'\\');
    bytes.windows(3).enumerate().any(|(at, s)| {
        s[0].is_ascii_alphabetic()
            && s[1] == b':'
            && slash(s[2])
            && !(bytes.get(at + 3) == Some(&b'/') && at > 0 && bytes[at - 1].is_ascii_alphabetic())
    }) || bytes
        .windows(2)
        .enumerate()
        .any(|(at, s)| slash(s[0]) && slash(s[1]) && (at == 0 || bytes[at - 1] != b':'))
}

// RawValue nodes borrow slices of the same encoded facts. Keep unaffected members (including
// their original order, number spellings and opaque JSON) byte for byte.
fn ranges(node: &Node<'_>, base: usize, hidden: &mut Vec<Range<usize>>) -> Result<(), WireError> {
    let conceal = match &node.kind {
        Kind::String => absolute(&node.string("facts")?),
        Kind::Object(members) if members.iter().any(|member| absolute(&member.key)) => true,
        Kind::Object(members) => {
            for member in members {
                ranges(&member.value, base, hidden)?;
            }
            false
        }
        Kind::Array(items) => {
            for item in items {
                ranges(item, base, hidden)?;
            }
            false
        }
        _ => false,
    };
    if conceal {
        let start = node.text().as_ptr().addr() - base;
        hidden.push(start..start + node.text().len());
    }
    Ok(())
}

pub(super) fn mask(encoded: String) -> Result<String, WireError> {
    if !encoded.contains('\\') && !encoded.contains(":/") && !encoded.contains("//") {
        return Ok(encoded);
    }
    let mut hidden = Vec::new();
    ranges(&json::read(&encoded)?, encoded.as_ptr().addr(), &mut hidden)?;
    if hidden.is_empty() {
        return Ok(encoded);
    }
    let mut result = String::new();
    let mut start = 0;
    for range in hidden {
        result.push_str(&encoded[start..range.start]);
        result.push_str(WITHHELD);
        start = range.end;
    }
    result.push_str(&encoded[start..]);
    Ok(result)
}
