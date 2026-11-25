//! What a plan is built from: the test file with the closure of its imports, the command
//! files of the pack groups a call can reach, the registry, the DUT profile of the run and the
//! other profiles a `duts` line names (description document, section 2).
//!
//! Every input is a reference: the plan holds none of it.

use hbs_bench::DutProfile;
use hbs_catalog::{CommandId, Registry};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Digest, Name};
use hbs_script::Script;
use hbs_text::{LineId, TextDocument};

/// One file of the input: its document snapshot, the script parsed from it, the digest of its
/// bytes, and what each of its `import` lines resolved to.
#[derive(Clone, Debug)]
pub struct SourceFile<'a> {
    pub document: &'a TextDocument,
    pub script: &'a Script,
    /// The digest of the file's bytes: the `input` of the step reference of every line of it.
    pub digest: &'a Digest,
    /// One entry per `import` line of this file, by the line's id, in line order. A file
    /// without `import` lines has none.
    pub imports: Vec<(LineId, ImportTarget)>,
}

impl<'a> SourceFile<'a> {
    /// A file without resolved imports: the stage-1 input and every file that imports nothing.
    pub fn new(document: &'a TextDocument, script: &'a Script, digest: &'a Digest) -> Self {
        SourceFile {
            document,
            script,
            digest,
            imports: Vec::new(),
        }
    }
}

/// What one `import` line resolved to (design 6.8). The IO layer resolves the path and reads
/// the file (`hbs_files::read_import`); [`close_imports`](crate::close_imports) follows the
/// imports of the files it read. An `import` line with no entry in its file's
/// [`SourceFile::imports`] was given no file: the binding says `import-missing` there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportTarget {
    /// The file, as an index into the slice of files the import line's file belongs to.
    File(usize),
    /// No file is at the path.
    Missing,
    /// A file is there under a name of other letter case; `on_disk` is the name on disk.
    CaseMismatch { on_disk: String },
    /// The bytes of the file are not UTF-8.
    NotText,
    /// The written path is not a relative path with `/` between segments, as written
    /// (`hbs_files::ImportRead::PathForm`; S2-C decisions 23 item 10).
    PathForm { text: String },
    /// The file is there and could not be read; `detail` is the system's message
    /// (`hbs_files::ImportRead::Unreadable`; S2-C decisions 23 item 10).
    Unreadable { detail: String },
}

/// The DUT profile of the run, or one a `duts` line names, with the index of its procedure file
/// (`call dut.<name>`) in the input's files when the profile names one and it was read.
#[derive(Clone, Copy, Debug)]
pub struct DutInput<'a> {
    pub profile: &'a DutProfile,
    pub procedures: Option<usize>,
}

/// The procedure files of the farther layers of each profile of an input, beyond the one
/// [`DutInput::procedures`] names (judgment D-22): an `extends` chain merges its procedures by
/// group name, the nearer layer's group of a name first and a farther layer's other groups
/// kept. Each list is nearest first, as indices into [`PlanInput::files`]; a layer that writes
/// no `procedures` has no entry. The default is no farther layer anywhere, which is what
/// [`build`](crate::build) and [`build_run`](crate::build_run) take.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcedureLayers<'a> {
    /// The run's profile.
    pub run: &'a [usize],
    /// Each entry of [`PlanInput::listed`], in its order; an entry past the end has none.
    pub listed: &'a [&'a [usize]],
}

/// A profile a `duts` line of the test file names, other than the run's.
#[derive(Clone, Debug)]
pub enum Listed<'a> {
    /// The profile, read and resolved.
    Profile(DutInput<'a>),
    /// The loader could not read or resolve it: the name the `duts` line writes and the reason
    /// in the loader's words, in both languages (plan OD-69 (a); FX-CLEAN, FR judgment 96 on the
    /// FX-CLI5 request 2). Never left out of the input. The plan's sentence of each language
    /// carries the reason of that language, whoever put the input together
    /// ([`assemble`](crate::assemble) from
    /// [`ListedSource::Unreadable`](crate::ListedSource::Unreadable), or a caller by hand).
    NotLoaded { name: Name, reason: LocalizedText },
}

impl Listed<'_> {
    /// The name the `duts` line writes for this entry.
    pub fn name(&self) -> &Name {
        match self {
            Listed::Profile(input) => &input.profile.name,
            Listed::NotLoaded { name, .. } => name,
        }
    }
}

/// Everything a plan of one test file is built from. The plan holds none of it.
#[derive(Clone, Copy, Debug)]
pub struct PlanInput<'a> {
    /// `files[0]` is the test file. The others are the files its `import` lines reach and the
    /// procedure files of the profiles, and the command files of [`PlanInput::pack_groups`].
    pub files: &'a [SourceFile<'a>],
    /// The command file of each pack group a `call <pack>.<name>` can reach, as an index into
    /// `files`. The registry holds the definition of the command; the lines it expands are in
    /// this file.
    pub pack_groups: &'a [(CommandId, usize)],
    /// The types, commands and units the roles and lines bind to.
    pub registry: &'a Registry,
    /// The DUT profile of the run. `None`: the plan binds roles to the types their `uses`
    /// lines name and every check that needs a profile does not run (plan OD-70 (a)).
    pub dut: Option<DutInput<'a>>,
    /// Every other profile a `duts` line of `files[0]` names, in the order of the lines.
    pub listed: &'a [Listed<'a>],
}
