//! The host locations in the engine's own words (judgment J91). `hbs.exe` is the product, so the
//! words it writes (a refusal's words and detail, an error reply's text, a line it sent) are the
//! host's words: an AI operation names each host location they hold by its place (contract 59,
//! 7), and a person's screen shows them as written. The wire carries those words as text and
//! not the locations in them as values, so the client finds each absolute host path the words
//! spell and names it as the caller names it. The system's text around them stays as it is.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

/// How words name the host locations they hold.
#[derive(Clone, Copy)]
pub enum Places<'a> {
    /// As written: a person's screen. The engine's words and every value stay as they came.
    Written,
    /// Each location as `show` names it: an AI operation's words (contract 59, 7), a place in
    /// the open project by its path from the project's root and any other by its role.
    Shown(&'a dyn Fn(&Path) -> String),
}

impl Places<'_> {
    /// A location the words hold as a value.
    pub fn path(&self, path: &Path) -> String {
        match self {
            Self::Written => path.display().to_string(),
            Self::Shown(show) => show(path),
        }
    }

    /// The engine's own words `words` (or a line it sent), with each absolute host path in them
    /// named by [`engine_words_with_paths`] when the locations are shown.
    pub fn engine<'t>(&self, words: &'t str) -> Cow<'t, str> {
        match self {
            Self::Written => Cow::Borrowed(words),
            Self::Shown(show) => Cow::Owned(engine_words_with_paths(words, *show)),
        }
    }
}

/// The engine's words `words` with each absolute host path they spell named as `show` names it.
///
/// A path is found as written (`C:\…`, `C:/…`, `\\?\C:\…`, `\\.\…`, `\\server\share\…`) and as a
/// quoted string spells it (a value's `Debug` form or a JSON line, which double each backslash:
/// `C:\\…`, `\\\\?\\C:\\…`). A drive path starts after no ASCII letter or digit; a path of two
/// leading backslashes after no name character. A path written as is ends before the first
/// character no Windows name holds (`"`, `<`, `>`, `|`, `*`, `?`, `:`, a control character), before
/// the start of another path, before a closing bracket it does not open, or at the end of the
/// words; a quoted one also before an escape that is no backslash or character code (`\"`, `\n`).
/// Its trailing spaces, dots, commas and semicolons stay outside it (no Windows name ends with a
/// space or a dot). A path that spans more than its name (a name followed by words without a
/// colon) is named whole: the words never keep a part of a host path.
pub fn engine_words_with_paths(words: &str, show: &dyn Fn(&Path) -> String) -> String {
    let mut out = String::with_capacity(words.len());
    let mut at = 0;
    while let Some(c) = words[at..].chars().next() {
        match found_at(words, at) {
            Some(found) => {
                let place = show(&found.path);
                if found.quoted {
                    for c in place.chars() {
                        if matches!(c, '\\' | '"') {
                            out.push('\\');
                        }
                        out.push(c);
                    }
                } else {
                    out.push_str(&place);
                }
                at = found.end;
            }
            None => {
                out.push(c);
                at += c.len_utf8();
            }
        }
    }
    out
}

/// A host path found in the words: where it ends, the path, and whether it is spelled as a
/// quoted string spells it.
struct Found {
    end: usize,
    path: PathBuf,
    quoted: bool,
}

/// Whether a Windows name can hold `c`.
fn name_char(c: char) -> bool {
    !(c.is_control() || matches!(c, '"' | '<' | '>' | '|' | '*' | '?' | ':'))
}

/// The start of a host path at `at`: whether it is quoted, the bytes of its prefix, and the
/// prefix as written.
fn start(words: &str, at: usize) -> Option<(bool, usize, &'static str)> {
    let before = words[..at].chars().next_back();
    let rest = &words[at..];
    let bytes = rest.as_bytes();
    let drive = bytes.first().is_some_and(u8::is_ascii_alphabetic) && bytes.get(1) == Some(&b':');
    if drive {
        if before.is_some_and(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        return match (bytes.get(2), bytes.get(3)) {
            (Some(b'\\'), Some(b'\\')) => Some((true, 4, "")),
            (Some(b'\\' | b'/'), _) => Some((false, 3, "")),
            _ => None,
        };
    }
    if !rest.starts_with(r"\\")
        || before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | '/' | '\\'))
    {
        return None;
    }
    let server = |offset: usize| bytes.get(offset).is_some_and(u8::is_ascii_alphanumeric);
    if rest.starts_with(r"\\\\?\\") {
        Some((true, 7, r"\\?\"))
    } else if rest.starts_with(r"\\\\.\\") {
        Some((true, 7, r"\\.\"))
    } else if rest.starts_with(r"\\\\") && server(4) {
        Some((true, 4, r"\\"))
    } else if rest.starts_with(r"\\?\") {
        Some((false, 4, r"\\?\"))
    } else if rest.starts_with(r"\\.\") {
        Some((false, 4, r"\\.\"))
    } else if server(2) {
        Some((false, 2, r"\\"))
    } else {
        None
    }
}

/// The host path that starts at `at`, if one does.
fn found_at(words: &str, at: usize) -> Option<Found> {
    let (quoted, mut prefix, written) = start(words, at)?;
    let mut path = String::from(written);
    // A drive (after a verbatim prefix too): its letter, its colon and its first separator.
    let drive = &words[at + prefix..];
    let separator = if quoted { r"\\" } else { r"\" };
    let verbatim_drive = written == r"\\?\"
        && drive
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
        && drive.get(1..2) == Some(":")
        && (drive[2..].starts_with(separator) || (!quoted && drive[2..].starts_with('/')));
    if written.is_empty() || verbatim_drive {
        let letter = if written.is_empty() { at } else { at + prefix };
        path.push_str(&words[letter..letter + 2]);
        path.push('\\');
        if verbatim_drive {
            prefix += 2 + if drive[2..].starts_with('/') {
                1
            } else {
                separator.len()
            };
        }
    }
    let mut end = at + prefix;
    // The end of the path and its text without the trailing characters it does not hold.
    let mut kept = (end, path.len());
    loop {
        let rest = &words[end..];
        let Some(c) = rest.chars().next() else {
            break;
        };
        // Another path of the same spelling starts here (in a quoted path a backslash pair is
        // a separator, not the start of a share).
        if end > at + prefix && start(words, end).is_some_and(|(other, _, _)| other == quoted) {
            break;
        }
        if quoted && c == '\\' {
            if rest.starts_with(r"\\") {
                path.push('\\');
                end += 2;
            } else if let Some((decoded, length)) =
                character_code(rest).filter(|(decoded, _)| name_char(*decoded))
            {
                path.push(decoded);
                end += length;
            } else {
                break;
            }
        } else if name_char(c) && !unopened(&path, c) {
            path.push(c);
            end += c.len_utf8();
        } else {
            break;
        }
        if !trailing(&path) {
            kept = (end, path.len());
        }
    }
    let (end, length) = kept;
    path.truncate(length);
    Some(Found {
        end,
        path: PathBuf::from(path),
        quoted,
    })
}

/// Whether `c` closes a bracket the path text does not open: the words' own bracket.
fn unopened(path: &str, c: char) -> bool {
    let open = match c {
        ')' => '(',
        ']' => '[',
        _ => return false,
    };
    path.matches(open).count() <= path.matches(c).count()
}

/// Whether the path text ends with a character a host path does not end with in these words.
fn trailing(path: &str) -> bool {
    path.ends_with([' ', '.', ',', ';'])
}

/// A character code of a quoted string at the start of `rest` (`\u{…}` of a `Debug` form,
/// `\uXXXX` of JSON with its pair): the character and the length of its spelling.
fn character_code(rest: &str) -> Option<(char, usize)> {
    let code = rest.strip_prefix(r"\u")?;
    if let Some(braced) = code.strip_prefix('{') {
        let close = braced.find('}')?;
        let value = u32::from_str_radix(&braced[..close], 16).ok()?;
        return Some((char::from_u32(value)?, 4 + close));
    }
    let unit = |text: &str| u16::from_str_radix(text.get(..4)?, 16).ok();
    let first = unit(code)?;
    if let Some(c) = char::from_u32(u32::from(first)) {
        return Some((c, 6));
    }
    let second = unit(code.get(4..)?.strip_prefix(r"\u")?)?;
    let c = char::decode_utf16([first, second]).next()?.ok()?;
    Some((c, 12))
}

#[cfg(test)]
#[path = "../tests/protocol/places.rs"]
mod found;
