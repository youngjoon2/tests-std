//! The digests of input files and of the loaded types (plan 3.11), the pack digest (contract
//! 23), and the registry content digest and the run input digest (contract 26, `hbs_files.md`
//! 29). The run input digest of a stage-1 input is its special case; the stage-1 function that
//! computed only that case had no caller left once `hbs_cli` loaded every run the stage-2 way,
//! and package S2-RF-N removed it.
//!
//! Every digest is SHA-256, written `sha256:` and 64 lowercase hex digits. Paths are part of
//! no digest.

use hbs_schema::{Digest, TypeId, TypeName};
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

/// The inputs of one run whose digests make the run input digest (contract 26). Each list is
/// in the order the run's header lists the inputs of that kind (contract 50).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunInputs<'a> {
    /// The test files, in command-line order.
    pub tests: &'a [Digest],
    /// The files of the run's profile chain, leaf first.
    pub dut: &'a [Digest],
    /// The simulation model, when the run has one.
    pub sim: Option<&'a Digest>,
    /// The imported command files.
    pub imports: &'a [Digest],
    /// The procedure files of the profile, when it has one: the one of each layer of its chain
    /// that writes `procedures`, nearest layer first, each followed by the files its imports
    /// reach (judgment D-22). A list given is not empty; `None` and an empty list write no
    /// line. The type keeps the form of the earlier single file (`Option`), so that a caller
    /// without procedure files writes `None` as before.
    pub procedure: Option<&'a [Digest]>,
    /// The files of the profiles the `duts` lines list (each with its chain, leaf first).
    pub listed: &'a [Digest],
    /// The registry content digest ([`registry_content_digest`]).
    pub registry: &'a Digest,
}

/// The run input digest (contract 26, `hbs_files.md` 29.3): SHA-256 of the lines `test` (one
/// per test file), `dut` (one per file of the chain), `sim` (only with a model), `import` (one
/// per imported file), `procedure` (one per procedure file, judgment D-22), `listed_dut` (one
/// per listed file) and `registry`, each `<word> <digest>` and a line feed, in this order,
/// each list in the order given. A stage-1 input (one profile file, nothing else new) gives
/// the stage-1 text byte for byte.
pub fn run_inputs_digest(inputs: &RunInputs<'_>) -> Digest {
    let mut text = String::new();
    run_inputs_lines(&mut text, inputs);
    digest(text.as_bytes())
}

/// The run input digest of a run suite's run (ADR 0058, `hbs_files.md` 41.3): the line `suite`
/// (the suite file), the line `suite_scope` when the suite has a scope file, then the lines of
/// [`run_inputs_digest`] for `inputs` (the entries' test files in entry order; the scope file's
/// imports among the imports first). A run without a suite has no such line: its text is
/// [`run_inputs_digest`]'s byte for byte.
pub fn suite_run_inputs_digest(
    suite: &Digest,
    scope: Option<&Digest>,
    inputs: &RunInputs<'_>,
) -> Digest {
    let mut text = String::new();
    push_line(&mut text, "suite", suite);
    if let Some(scope) = scope {
        push_line(&mut text, "suite_scope", scope);
    }
    run_inputs_lines(&mut text, inputs);
    digest(text.as_bytes())
}

/// The lines of [`run_inputs_digest`], appended to `text`.
fn run_inputs_lines(text: &mut String, inputs: &RunInputs<'_>) {
    for test in inputs.tests {
        push_line(text, "test", test);
    }
    for dut in inputs.dut {
        push_line(text, "dut", dut);
    }
    if let Some(sim) = inputs.sim {
        push_line(text, "sim", sim);
    }
    for import in inputs.imports {
        push_line(text, "import", import);
    }
    for procedure in inputs.procedure.unwrap_or_default() {
        push_line(text, "procedure", procedure);
    }
    for listed in inputs.listed {
        push_line(text, "listed_dut", listed);
    }
    push_line(text, "registry", inputs.registry);
}

/// The registry content digest (contract 26, `hbs_files.md` 29.2): SHA-256 of one line `pack
/// <id> <version> <pack digest>` per selected pack and one line `pin <type name> <major>` per
/// `[type]` pin, each with a line feed, all lines sorted by their bytes. The order given does
/// not matter; every entry is a line, an entry given twice included. It is
/// `RegistrySnapshot::content` and the `registry` line of [`run_inputs_digest`].
pub fn registry_content_digest(
    packs: &[(TypeName, String, Digest)],
    pins: &[(TypeName, u32)],
) -> Digest {
    let pack_lines = packs
        .iter()
        .map(|(id, version, pack)| format!("pack {} {version} {}\n", id.as_str(), pack.as_str()));
    let pin_lines = pins
        .iter()
        .map(|(name, major)| format!("pin {} {major}\n", name.as_str()));
    let mut lines: Vec<String> = pack_lines.chain(pin_lines).collect();
    lines.sort_unstable();
    digest(lines.concat().as_bytes())
}

fn push_line(text: &mut String, word: &str, digest: &Digest) {
    text.push_str(word);
    text.push(' ');
    text.push_str(digest.as_str());
    text.push('\n');
}
