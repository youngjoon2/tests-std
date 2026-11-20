//! The digests of input files, of the loaded types, and of one run's inputs (plan 3.11).
//!
//! Every digest is SHA-256, written `sha256:` and 64 lowercase hex digits. Paths are part of
//! no digest.

use hbs_schema::{Digest, TypeId};
use sha2::{Digest as _, Sha256};

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The digest of exactly these bytes.
pub fn digest(bytes: &[u8]) -> Digest {
    let hash = Sha256::digest(bytes);
    let mut text = String::with_capacity("sha256:".len() + 2 * hash.len());
    text.push_str("sha256:");
    for byte in hash {
        text.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    match Digest::new(&text) {
        Some(digest) => digest,
        // `sha256:` and 64 lowercase hex digits is the digest form by construction.
        None => unreachable!("hbs_files::digest wrote `{text}`, which is not a digest"),
    }
}

/// The digest of the registry: SHA-256 of one line `type <type id> <file digest>` and a line
/// feed per loaded type file, the lines sorted by their bytes. The order of `types` does not
/// matter; every entry is a line, an entry given twice included.
pub fn registry_digest(types: &[(TypeId, Digest)]) -> Digest {
    let mut lines: Vec<String> = types
        .iter()
        .map(|(id, file)| format!("type {}@{} {}\n", id.name.as_str(), id.major, file.as_str()))
        .collect();
    lines.sort_unstable();
    digest(lines.concat().as_bytes())
}

/// The digest of a pack (contract 23): SHA-256 of one line `file <path> <file digest>` and a
/// line feed per listed file, the path as the manifest lists it, the lines sorted by their
/// bytes. The order of `files` does not matter; every entry is a line, an entry given twice
/// included. The caller gives the listed files of a manifest, whose paths the manifest's path
/// rule took (no line break, `/` between segments).
pub fn pack_digest(files: &[(String, Digest)]) -> Digest {
    let mut lines: Vec<String> = files
        .iter()
        .map(|(path, file)| format!("file {path} {}\n", file.as_str()))
        .collect();
    lines.sort_unstable();
    digest(lines.concat().as_bytes())
}

/// The digest of one run's inputs: SHA-256 of the lines `test <file digest>` (one per test
/// file, in the order given, which is the command-line order), `dut <file digest>`,
/// `sim <file digest>` (only with a model) and `registry <registry digest>`, each with a line
/// feed, in this order.
pub fn run_input_digest(
    tests: &[Digest],
    dut: &Digest,
    sim: Option<&Digest>,
    registry: &Digest,
) -> Digest {
    let mut text = String::new();
    for test in tests {
        push_line(&mut text, "test", test);
    }
    push_line(&mut text, "dut", dut);
    if let Some(sim) = sim {
        push_line(&mut text, "sim", sim);
    }
    push_line(&mut text, "registry", registry);
    digest(text.as_bytes())
}

fn push_line(text: &mut String, word: &str, digest: &Digest) {
    text.push_str(word);
    text.push(' ');
    text.push_str(digest.as_str());
    text.push('\n');
}
