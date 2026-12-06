//! Go to declaration (contract change UXR-C2, ADR 0071 decision 3; `ux.md` 4.9 「선언으로 가기」;
//! package UXR-NAV; `hbs_workspace.md` 27.50).
//!
//! `Analysis::declaration` asks where the name at a caret of a revision of a `.hbt` document is
//! declared. The answer is worked out on the background executor the way a completion is
//! (27.33): the parse of that revision, the closure of its imports, the context's DUT profile
//! with its procedure files and the pack groups (`hbs_plan::assemble`), then the binding's own
//! answer (`hbs_plan::name_uses`). The place is a line of a file as read: the file's path, the
//! text it was read in and the line from 1; the assembly opens the file and finds that line in
//! the open document (`Navigator::request_line`). A name the binding does not resolve is
//! [`Declaration::Unknown`] with the declared names of its kind in the order of their
//! declarations (`hbs_plan::declared_names`); nothing is chosen for the person.

use std::path::Path;
use std::sync::Arc;

use hbs_catalog::Registry;
use hbs_files::parse_toml;
use hbs_plan::{Assembly, Declared, FileOrigin, NameKind, NameUse, ProfilePlace};
use hbs_script::Script;
use hbs_text::{ByteRange, LineId, Revision, TextDocument};

use crate::DocumentId;
use crate::analysis::LayerReason;
use crate::beside::{Beside, Read, Reader};
use crate::completion::Asked;
use crate::derived::{self, BenchRead};
use crate::registry::RegistryReady;

/// The number `Analysis::declaration` answers with. The one `AnalysisEvent::Declaration` that
/// answers the request carries it. A number is never reused in one `Analysis`.
///
/// ```compile_fail
/// let request = hbs_workspace::DeclarationRequest(1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DeclarationRequest(u64);

impl DeclarationRequest {
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

/// A line of a file as the answer read it: the file, its text then, and the line from 1. The
/// open document of the file may differ; the line is found in it by comparing the lines
/// (`Navigator::request_line`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclarationPlace {
    pub path: Arc<Path>,
    pub text: Arc<TextDocument>,
    pub line: u32,
}

/// Why a declaration the binding found has no place here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaceMissing {
    /// The file of the declaration is not known: a pack's group command file the registry
    /// holds without its path.
    NoPath,
    /// The DUT profile's file that wrote the item could not be read again, or does not hold
    /// the item's key (it changed on disk since the profile was read).
    NotInProfile,
}

/// One declared name of the kind of an unresolved name (`ux.md` 4.9 「후보 목록」), in the
/// order of the declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredCandidate {
    /// The name as a use writes it.
    pub name: Arc<str>,
    /// Where it is declared; `Err` when the place could not be found.
    pub place: Result<DeclarationPlace, PlaceMissing>,
}

/// What `Analysis::declaration` found at the caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Declaration {
    /// The name under the caret and the line that declares it.
    Found {
        kind: NameKind,
        name: Arc<str>,
        place: DeclarationPlace,
    },
    /// The binding found the declaration and its place could not be found here.
    Missing {
        kind: NameKind,
        name: Arc<str>,
        why: PlaceMissing,
    },
    /// No name under the caret has a declaration to go to: a type, a verb, a reading, a unit, a
    /// keyword, a handle, a code command, or no name (`쓸 수 없음(이 이름에는 가는 선언이 없음)`).
    NoDeclaration,
    /// A role or a `$dut.` value, and no DUT profile is chosen
    /// (`쓸 수 없음(DUT 프로필을 고르지 않음)`).
    NeedsProfile { kind: NameKind, name: Arc<str> },
    /// The binding does not resolve the name (`알 수 없음`). `range` is the name's bytes in the
    /// revision asked; `candidates` the declared names of its kind, in their order, none
    /// chosen; empty when none is declared.
    Unknown {
        kind: NameKind,
        name: Arc<str>,
        range: ByteRange,
        candidates: Arc<[DeclaredCandidate]>,
    },
    /// The layer the answer needs did not run, and why: the registry, the imports, the DUT
    /// profile or the pack groups.
    Unavailable(LayerReason),
}

/// The answer to one `Analysis::declaration` request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclarationAnswer {
    pub request: DeclarationRequest,
    pub document: DocumentId,
    /// The revision and the caret the request named; a consumer drops an answer whose caret
    /// moved since.
    pub revision: Revision,
    pub offset: usize,
    /// The context generation the answer was made in (`Now::context`).
    pub context: u64,
    pub declaration: Declaration,
}

/// The answer to `asked` (a request of kind `Ask::Declare`), with `script` the parse of its
/// revision when the analysis has it. Blocking; the second value is what it read that `beside`
/// did not hold.
pub(crate) fn answer(
    asked: &Asked,
    script: Option<Arc<Script>>,
    beside: &Beside,
) -> (DeclarationAnswer, Read) {
    let mut reader = beside.reader();
    let declaration = declaration(asked, script, &mut reader);
    (
        DeclarationAnswer {
            request: DeclarationRequest::from_raw(asked.request.raw()),
            document: asked.document,
            revision: asked.base,
            offset: asked.offset,
            context: asked.context,
            declaration,
        },
        reader.learned(),
    )
}

fn declaration(asked: &Asked, script: Option<Arc<Script>>, reader: &mut Reader<'_>) -> Declaration {
    let script = script.unwrap_or_else(|| Arc::new(hbs_script::parse(&asked.text)));
    if derived::imports_unreadable(&asked.path, &script) {
        return Declaration::Unavailable(LayerReason::PathNotUnicode);
    }
    let digest = hbs_files::digest(asked.text.as_bytes());
    let ready = &asked.registry;
    let registry: &Registry = &ready.snapshot().registry;
    let closure = derived::closure(&asked.path, &asked.text, &script, &digest, reader);
    let closed = derived::files_of(closure.as_ref(), &asked.text, &script, &digest);
    let bench = asked.dut.as_deref().map(|leaf| {
        derived::read_bench(
            &script,
            leaf,
            registry.units(),
            reader,
            &mut derived::Inputs::default(),
        )
    });
    let read = bench.as_ref().and_then(|bench| bench.as_ref().ok());
    let assembly = match derived::assembled(&closed, read, ready) {
        Ok(assembly) => assembly,
        Err(error) => return Declaration::Unavailable(LayerReason::PackGroups(error)),
    };
    let uses = assembly.with_input(|input, layers| hbs_plan::name_uses(input, layers, 0));
    let Some(found) = at_caret(&uses, asked.offset) else {
        return Declaration::NoDeclaration;
    };
    let name: Arc<str> = Arc::from(found.name.as_str());
    let placing = Placing {
        path: &asked.path,
        text: &asked.text,
        dut: asked.dut.as_deref(),
        closure: closure
            .as_ref()
            .map(|closure| closure.paths().into_iter().map(Path::new).collect())
            .unwrap_or_default(),
        assembly: &assembly,
        read,
        ready,
    };
    match &found.declared {
        Declared::NeedsProfile => match bench {
            Some(Err(problem)) => {
                Declaration::Unavailable(LayerReason::DutProfileNotLoaded(problem))
            }
            _ => Declaration::NeedsProfile {
                kind: found.kind,
                name,
            },
        },
        Declared::Unknown => {
            let candidates: Vec<DeclaredCandidate> = assembly
                .with_input(|input, layers| hbs_plan::declared_names(input, layers, 0, found))
                .into_iter()
                .map(|candidate| DeclaredCandidate {
                    name: Arc::from(candidate.name.as_str()),
                    place: placing.place(&candidate.declared, reader),
                })
                .collect();
            Declaration::Unknown {
                kind: found.kind,
                name,
                range: found.range,
                candidates: candidates.into(),
            }
        }
        declared => match placing.place(declared, reader) {
            Ok(place) => Declaration::Found {
                kind: found.kind,
                name,
                place,
            },
            Err(why) => Declaration::Missing {
                kind: found.kind,
                name,
                why,
            },
        },
    }
}

/// The use whose name holds the caret: the caret in it or right after it. Of two that touch
/// it (one ends where the other starts), the one the caret is in.
pub(crate) fn at_caret(uses: &[NameUse], offset: usize) -> Option<&NameUse> {
    uses.iter()
        .find(|found| found.range.start <= offset && offset < found.range.end)
        .or_else(|| uses.iter().find(|found| found.range.end == offset))
}

/// What a place is found in: the request, the paths of the closure, the assembled input, the
/// bench layer's read and the registry.
pub(crate) struct Placing<'p, 'a> {
    /// The document's path and text (file 0 of the input).
    pub(crate) path: &'p Arc<Path>,
    pub(crate) text: &'p Arc<TextDocument>,
    /// The context's DUT profile (the leaf of its chain).
    pub(crate) dut: Option<&'p Path>,
    pub(crate) closure: Vec<&'p Path>,
    pub(crate) assembly: &'p Assembly<'a>,
    pub(crate) read: Option<&'p BenchRead>,
    pub(crate) ready: &'p RegistryReady,
}

impl Placing<'_, '_> {
    /// The place of `declared`; `Err` when it cannot be found. `NeedsProfile` and `Unknown`
    /// have none (`NotInProfile`; not reached: the caller answers them before).
    pub(crate) fn place(
        &self,
        declared: &Declared,
        reader: &mut Reader<'_>,
    ) -> Result<DeclarationPlace, PlaceMissing> {
        match declared {
            Declared::Line { file, line, .. } => self.line_place(*file, Some(*line)),
            Declared::File { file } => self.line_place(*file, None),
            Declared::Profile(place) => self.profile_place(place, reader),
            Declared::NeedsProfile | Declared::Unknown => Err(PlaceMissing::NotInProfile),
        }
    }

    /// Line `line` (the first line when `None`) of file `file` of the input.
    fn line_place(
        &self,
        file: usize,
        line: Option<LineId>,
    ) -> Result<DeclarationPlace, PlaceMissing> {
        let path = self.path_of(file).ok_or(PlaceMissing::NoPath)?;
        let source = self
            .assembly
            .files()
            .get(file)
            .ok_or(PlaceMissing::NoPath)?;
        let text = if file == 0 {
            Arc::clone(self.text)
        } else {
            Arc::new(source.document.clone())
        };
        let number = match line {
            Some(line) => text
                .lines()
                .iter()
                .position(|found| found.id == line)
                .ok_or(PlaceMissing::NoPath)?,
            None => 0,
        };
        Ok(DeclarationPlace {
            path,
            text,
            line: u32::try_from(number + 1).map_err(|_| PlaceMissing::NoPath)?,
        })
    }

    /// The path of file `file` of the input, by where it comes from.
    pub(crate) fn path_of(&self, file: usize) -> Option<Arc<Path>> {
        match self.assembly.origins().get(file)? {
            FileOrigin::Closure(0) => Some(Arc::clone(self.path)),
            FileOrigin::Closure(index) => self.closure.get(*index).map(|path| Arc::from(*path)),
            FileOrigin::Run { layer, file } => {
                let read = self.read?;
                let layer = read.run.procedures.get(*layer)?;
                layer
                    .files()
                    .nth(*file)
                    .map(|found| Arc::from(found.path()))
            }
            FileOrigin::Listed { entry, layer, file } => {
                let read = self.read?;
                let name = self.assembly.listed().get(*entry)?.name();
                let profile = read.listed.iter().find_map(|(listed, found)| match found {
                    derived::ListedRead::Loaded(profile) if listed == name => Some(profile),
                    _ => None,
                })?;
                let layer = profile.procedures.get(*layer)?;
                layer
                    .files()
                    .nth(*file)
                    .map(|found| Arc::from(found.path()))
            }
            FileOrigin::Group(offer) => {
                let first = self.ready.offers().get(*offer)?.first;
                self.ready.pack_groups().get(first)?.path.clone()
            }
        }
    }

    /// The line of the key of `place` in the file of the DUT profile's chain that wrote its
    /// item (`DutProfile::source_of`), read again from the chain's bytes.
    fn profile_place(
        &self,
        place: &ProfilePlace,
        reader: &mut Reader<'_>,
    ) -> Result<DeclarationPlace, PlaceMissing> {
        let read = self.read.ok_or(PlaceMissing::NotInProfile)?;
        let leaf = self.dut.ok_or(PlaceMissing::NotInProfile)?;
        let loaded = &read.run.loaded;
        let layer = loaded.layer_of(loaded.profile.source_of(&place.item));
        let chain = reader.chain(leaf);
        let chain = chain
            .as_ref()
            .as_ref()
            .map_err(|_| PlaceMissing::NotInProfile)?;
        let file = chain
            .files
            .iter()
            .find(|file| file.path == layer)
            .ok_or(PlaceMissing::NotInProfile)?;
        let offset = key_offset(&file.bytes, &place.keys).ok_or(PlaceMissing::NotInProfile)?;
        let text = TextDocument::parse(&file.bytes).map_err(|_| PlaceMissing::NotInProfile)?;
        let number = line_number(&text, offset).ok_or(PlaceMissing::NotInProfile)?;
        Ok(DeclarationPlace {
            path: Arc::from(file.path.as_path()),
            text: Arc::new(text),
            line: number,
        })
    }
}

/// The offset of the last key of `keys` in the TOML `bytes`, walking the tables from the root.
fn key_offset(bytes: &[u8], keys: &[String]) -> Option<usize> {
    let tree = parse_toml(bytes).ok()?;
    let mut table = &tree.root;
    let mut at = None;
    for (index, key) in keys.iter().enumerate() {
        let entry = table.get(key)?;
        at = Some(entry.key_range.start);
        if index + 1 < keys.len() {
            match &entry.value.kind {
                hbs_schema::TreeKind::Table(inner) => table = inner,
                _ => return None,
            }
        }
    }
    at
}

/// The line (from 1) of `text` that holds byte `offset`.
pub(crate) fn line_number(text: &TextDocument, offset: usize) -> Option<u32> {
    let lines = text.lines();
    let at = lines.partition_point(|line| line.content.start <= offset);
    u32::try_from(at.checked_sub(1)? + 1).ok()
}
