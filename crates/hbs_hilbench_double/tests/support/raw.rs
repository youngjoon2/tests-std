use serde_json::Value;
// Test-only direct-member slices preserve duplicates erased by serde_json::Value.
fn raw_parts(source: &str, delimiter: u8) -> Vec<&str> {
    let mut result = Vec::new();
    let (mut depth, mut quoted, mut escaped, mut start) = (0, false, false, 0);
    for (at, byte) in source.bytes().enumerate() {
        if quoted {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quoted = false;
            }
        } else {
            match byte {
                b'"' => quoted = true,
                b'{' | b'[' => depth += 1,
                b'}' | b']' => depth -= 1,
                byte if byte == delimiter && depth == 0 => {
                    result.push(source[start..at].trim());
                    start = at + 1;
                }
                _ => {}
            }
        }
    }
    if !source[start..].trim().is_empty() {
        result.push(source[start..].trim());
    }
    result
}

pub fn raw_members<'a>(source: &'a str, key: &str) -> Vec<&'a str> {
    let source = source.trim();
    assert!(
        serde_json::from_str::<Value>(source)
            .expect("valid object")
            .is_object()
    );
    raw_parts(&source[1..source.len() - 1], b',')
        .into_iter()
        .filter_map(|part| {
            let pair = raw_parts(part, b':');
            assert_eq!(pair.len(), 2);
            let name: String = serde_json::from_str(pair[0]).expect("member name");
            (name == key).then_some(pair[1])
        })
        .collect()
}

pub fn raw_member<'a>(source: &'a str, key: &str) -> &'a str {
    let members = raw_members(source, key);
    assert_eq!(members.len(), 1, "one {key} member");
    members[0]
}
