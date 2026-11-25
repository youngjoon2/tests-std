//! How a key is written for a reader: `ctrl-shift-f5` is `Ctrl+Shift+F5`, as the palette's
//! rows (`ux.md` 2.1.2: "줄에 그 명령의 키가 보인다") and the tooltips write it.

/// The reader's spelling of one keystroke in gpui's notation (`ctrl-shift-f5`, `f8`,
/// `ctrl-space`, `ctrl-.`): each modifier and the key with a capital first letter, function
/// keys in capitals, joined with `+`. A sequence of keystrokes separated by spaces keeps its
/// spaces. The text is not checked: a key gpui does not know is written as it is given.
pub fn key_label(keystrokes: &str) -> String {
    keystrokes
        .split(' ')
        .map(|keystroke| {
            // A trailing `-` is the minus key itself (`ctrl--`).
            let (modifiers, key) = match keystroke.strip_suffix("--") {
                Some(head) => (head, "-"),
                None => match keystroke.rsplit_once('-') {
                    Some((head, key)) => (head, key),
                    None => ("", keystroke),
                },
            };
            let mut parts: Vec<String> = modifiers
                .split('-')
                .filter(|part| !part.is_empty())
                .map(capital)
                .collect();
            parts.push(key_name(key));
            parts.join("+")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn key_name(key: &str) -> String {
    match key {
        "pagedown" => "PageDown".to_owned(),
        "pageup" => "PageUp".to_owned(),
        _ if key.len() > 1
            && key.starts_with('f')
            && key[1..].bytes().all(|b| b.is_ascii_digit()) =>
        {
            key.to_ascii_uppercase()
        }
        _ => capital(key),
    }
}

fn capital(part: &str) -> String {
    let mut chars = part.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::key_label;

    /// Catches a key written otherwise than the palette's hand-written rows (`Ctrl+S`,
    /// `Ctrl+PageDown`) and the reference's notation.
    #[test]
    fn keys_are_written_as_the_palette_writes_them() {
        for (key, label) in [
            ("ctrl-s", "Ctrl+S"),
            ("ctrl-pagedown", "Ctrl+PageDown"),
            ("ctrl-shift-f5", "Ctrl+Shift+F5"),
            ("shift-f11", "Shift+F11"),
            ("f4", "F4"),
            ("ctrl-space", "Ctrl+Space"),
            ("ctrl-.", "Ctrl+."),
            ("ctrl-alt-v", "Ctrl+Alt+V"),
            ("ctrl-,", "Ctrl+,"),
            ("ctrl--", "Ctrl+-"),
            ("ctrl-k ctrl-s", "Ctrl+K Ctrl+S"),
        ] {
            assert_eq!(key_label(key), label);
        }
    }
}
