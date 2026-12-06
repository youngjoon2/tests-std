//! The completion list of the analysis service (contract 27 row b; S2-CG plan 4.2, 4.3 item
//! 23; `hbs_workspace.md` 27.33). The candidates and their order are contract 25's
//! (`hbs_plan::complete`); this crate maps them and reorders and filters nothing.
//!
//! The answer is worked out on the background executor (`answer`): the closure of the
//! document's imports (`hbs_plan::close_imports`, read with `hbs_files::read_import` from the
//! saved bytes), the command files of the pack groups, the registry, the context's DUT profile
//! with every procedure file of its layers when it resolves (package S2-G11; package S2-G8
//! asked without one; package FX-GEN-W2: the bench layer's input, `hbs_plan::assemble`), then
//! the mapping of each candidate to an item.

use std::path::Path;
use std::sync::Arc;

use hbs_catalog::{CommandLookup, CommandOrigin, Generation, Registry, TypeLookup};
use hbs_plan::{Candidate, CandidateKind, CompletionInput, complete};
use hbs_schema::TypeName;
use hbs_script::Script;
use hbs_text::{Patch, Revision, TextDocument};

use crate::DocumentId;
use crate::analysis::PackNote;
use crate::beside::{Beside, Read};
use crate::derived;
use crate::registry::RegistryReady;

/// The number `Analysis::complete` answers with. The one `AnalysisEvent::Completions` that
/// answers the request carries it.
///
/// There is no public constructor. A number is never reused in one `Analysis`.
///
/// ```compile_fail
/// let request = hbs_workspace::CompletionRequest(1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CompletionRequest(u64);

impl CompletionRequest {
    /// The number with this raw value. Inside the crate only: the analysis service numbers its
    /// requests.
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// The raw value, for the number of a request of another kind that shares the counter.
    pub(crate) const fn raw(self) -> u64 {
        self.0
    }
}

/// What a request waiting for a parse asks: a completion (27.33) or a declaration (27.50,
/// package UXR-NAV). Both are answered for the revision they name, the same way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    Complete,
    Declare,
}

/// The pack of the declaration a completion item names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemPack {
    /// The item names no declaration of a pack: a keyword, a role, a `$` reference, a group of
    /// a file or a procedure, a unit of the product table.
    NoPack,
    /// The item names a declaration of this pack: a type, a group command, a unit a pack
    /// declares. The state is the registry's; a consumer shows it beside the item unless it is
    /// `Product` or `Enabled` (S2-CG plan 4.3 item 16).
    Pack(PackNote),
    /// The item names a declaration of a type (a member, an argument, an enumeration word) and
    /// contract 25 does not name the type (S2-CG plan B-5 (b) is open): its pack is not known
    /// and is never shown as enabled.
    NotNamed,
}

/// One candidate of contract 25 as the menu shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: Arc<str>,
    pub kind: CandidateKind,
    /// The declaration's help; `None` is "제공 안 됨".
    pub help: Option<Arc<str>>,
    pub pack: ItemPack,
    /// Against `CompletionList::revision`, ascending by range; applied together as one
    /// history step.
    pub patches: Arc<[Patch]>,
}

/// The answer to one completion request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionList {
    pub request: CompletionRequest,
    pub document: DocumentId,
    /// The revision the request named; a consumer drops a list of another revision.
    pub revision: Revision,
    /// The registry the candidates bound against; a consumer drops a list of another
    /// generation.
    pub registry: Option<Generation>,
    /// The context generation (the chosen DUT profile, bench and target) the candidates were
    /// made for (`Now::context`); a consumer drops a list of another one, and a shown list
    /// whose context changed is no longer chosen from (GEN-X-06).
    pub context: u64,
    /// The DUT profile the `$dut.` values and `dut.` procedures among the items came from (the
    /// context's, `ContextSnapshot::dut`); `None` without one. A view names it beside those
    /// items (GEN-R-7): they are of this profile, not of the profiles a test's `duts` names.
    pub profile: Option<Arc<Path>>,
    /// The caret the request named.
    pub offset: usize,
    /// At most `COMPLETION_ITEMS_MAX`, in contract 25's order.
    pub items: Arc<[CompletionItem]>,
    /// How many candidates contract 25 left out past its bound (`Completion::omitted`).
    pub left_out: usize,
    /// An ambiguous supplied command file invalidated this request.
    pub problem: Option<hbs_plan::ReachError>,
}

/// One completion request waiting for its answer: what it asked, the registry it binds against
/// and the context's DUT profile, taken when it was asked (27.33 item 2: the answer is the one
/// of `base`).
#[derive(Clone, Debug)]
pub(crate) struct Asked {
    pub(crate) what: Ask,
    pub(crate) request: CompletionRequest,
    pub(crate) document: DocumentId,
    pub(crate) base: Revision,
    pub(crate) offset: usize,
    /// The document at `base`.
    pub(crate) text: Arc<TextDocument>,
    /// The document's path as it was opened: the importing file of its imports.
    pub(crate) path: Arc<Path>,
    pub(crate) registry: RegistryReady,
    /// The context's DUT profile (`ContextSnapshot::dut`).
    pub(crate) dut: Option<Arc<Path>>,
    /// The context's generation the request was asked in.
    pub(crate) context: u64,
}

/// The answer to `asked` (27.33 items 3 to 6), with `script` the parse of `asked.text` from the
/// analysis of that revision; `None` when no analysis parses it, and the answer parses it once.
/// The files beside the document are read through `beside` (the imports' closure, the context's
/// profile chain and its procedure files: saved bytes, OD-34 (a)); the profile is given when it
/// resolves and its procedure files can be read, else none and only the roles of `uses` lines
/// come (27.33 item 3). Blocking. The second value is what it read that `beside` did not hold.
pub(crate) fn answer(
    asked: &Asked,
    script: Option<Arc<Script>>,
    beside: &Beside,
) -> (CompletionList, Read) {
    let script = script.unwrap_or_else(|| Arc::new(hbs_script::parse(&asked.text)));
    let digest = hbs_files::digest(asked.text.as_bytes());
    let mut reader = beside.reader();
    let ready = &asked.registry;
    let registry: &Registry = &ready.snapshot().registry;
    let closure = derived::closure(&asked.path, &asked.text, &script, &digest, &mut reader);
    let closed = derived::files_of(closure.as_ref(), &asked.text, &script, &digest);
    // The bench layer's read and input (package FX-GEN-W2): every procedure file of every layer
    // of the context's profile gives `dut.` names; a profile that cannot be used is left out,
    // as the bench layer leaves it.
    let read = asked.dut.as_deref().and_then(|leaf| {
        derived::read_bench(
            &script,
            leaf,
            registry.units(),
            &mut reader,
            &mut derived::Inputs::default(),
        )
        .ok()
    });
    let assembly = match derived::assembled(&closed, read.as_ref(), ready) {
        Ok(assembly) => assembly,
        Err(reason) => {
            return (
                CompletionList {
                    request: asked.request,
                    document: asked.document,
                    revision: asked.base,
                    registry: Some(ready.snapshot().generation),
                    context: asked.context,
                    profile: asked.dut.clone(),
                    offset: asked.offset,
                    items: Arc::from([]),
                    left_out: 0,
                    problem: Some(reason),
                },
                reader.learned(),
            );
        }
    };
    let completion = assembly.with_input(|input, layers| {
        complete(&CompletionInput {
            files: input.files,
            file: 0,
            offset: asked.offset,
            pack_groups: input.pack_groups,
            registry: input.registry,
            dut: input.dut,
            layers,
        })
    });
    let items = completion
        .candidates
        .into_iter()
        .map(|candidate| item(candidate, registry))
        .collect();
    let list = CompletionList {
        request: asked.request,
        document: asked.document,
        revision: asked.base,
        registry: Some(ready.snapshot().generation),
        context: asked.context,
        profile: asked.dut.clone(),
        offset: asked.offset,
        items,
        left_out: completion.omitted,
        problem: None,
    };
    (list, reader.learned())
}

/// One candidate of contract 25 as an item, with the pack of the declaration it names.
fn item(candidate: Candidate, registry: &Registry) -> CompletionItem {
    let pack = item_pack(candidate.kind, &candidate.label, registry);
    CompletionItem {
        label: Arc::from(candidate.label),
        kind: candidate.kind,
        help: candidate.help.map(Arc::from),
        pack,
        patches: candidate.patches.into(),
    }
}

/// The pack of the declaration an item names (27.33 item 5): found in the registry from the
/// candidate's kind and label only.
fn item_pack(kind: CandidateKind, label: &str, registry: &Registry) -> ItemPack {
    match kind {
        CandidateKind::Type => {
            let pack = TypeName::new(label).and_then(|name| match registry.lookup(&name) {
                TypeLookup::Found(found) => registry.pack_of_type(&found.id),
                TypeLookup::Missing | TypeLookup::Ambiguous(_) => None,
            });
            match pack {
                Some(pack) => ItemPack::Pack(PackNote {
                    pack: pack.id.clone(),
                    state: pack.state,
                }),
                None => ItemPack::NoPack,
            }
        }
        // A pack's group and a code command (package CALC-G): the pack the registry's command
        // of that name comes from.
        CandidateKind::Group | CandidateKind::Command => {
            let found = TypeName::new(label).and_then(|name| match registry.command(&name) {
                CommandLookup::Found(command) => match &command.origin {
                    CommandOrigin::Pack(pack) => Some(pack.clone()),
                    CommandOrigin::Type(_)
                    | CommandOrigin::ProjectFile
                    | CommandOrigin::DutProcedure => None,
                },
                CommandLookup::Missing | CommandLookup::Ambiguous(_) => None,
            });
            match found {
                Some(pack) => pack_of(registry, &pack),
                None => ItemPack::NoPack,
            }
        }
        CandidateKind::Unit => match registry
            .pack_units()
            .iter()
            .find(|(_, declared)| declared.symbol == label)
        {
            Some((pack, _)) => pack_of(registry, pack),
            None => ItemPack::NoPack,
        },
        CandidateKind::Member | CandidateKind::Argument | CandidateKind::Word => {
            declaring_pack(kind, label, registry)
        }
        // `Keyword`, `Role`, `DutValue`, `Reference`, and the kinds a later contract 25 adds:
        // "그 밖" of the table of 27.33 item 5.
        _ => ItemPack::NoPack,
    }
}

/// The pack of the types that declare a member, an argument or an enumeration word named
/// `label` (FR-UXA-29). Contract 25 does not name the type the candidate belongs to, so the
/// registry's types are asked which declare that name: when every such type's pack is the same
/// (or none declares a pack), that is the item's pack; when they differ, or no type declares
/// it, the pack is not known (`NotNamed`). `true` and `false` are the words of every boolean
/// and name no declaration.
fn declaring_pack(kind: CandidateKind, label: &str, registry: &Registry) -> ItemPack {
    if kind == CandidateKind::Word && matches!(label, "true" | "false") {
        return ItemPack::NoPack;
    }
    let params_hold = |params: &[hbs_catalog::Param]| {
        params.iter().any(|param| match kind {
            CandidateKind::Argument => param.name.as_str() == label,
            _ => matches!(
                &param.value_type,
                hbs_schema::ValueType::Enum(words) if words.iter().any(|w| w.as_str() == label)
            ),
        })
    };
    let mut found: Option<Option<PackNote>> = None;
    for ty in registry.types() {
        let vendors = registry
            .vendors()
            .actions
            .iter()
            .filter(|entry| entry.device_type == ty.id);
        let declares = match kind {
            CandidateKind::Member => {
                ty.verbs.iter().any(|verb| verb.name.as_str() == label)
                    || ty
                        .readings
                        .iter()
                        .any(|reading| reading.name.as_str() == label)
                    || ty
                        .streams
                        .iter()
                        .any(|stream| stream.name.as_str() == label)
                    || vendors.clone().any(|entry| {
                        label.split_once('.').is_some_and(|(vendor, action)| {
                            entry.vendor.as_str() == vendor && entry.action.as_str() == action
                        })
                    })
            }
            _ => {
                ty.verbs.iter().any(|verb| params_hold(&verb.params))
                    || vendors.clone().any(|entry| params_hold(&entry.params))
            }
        };
        if !declares {
            continue;
        }
        let note = registry.pack_of_type(&ty.id).map(|pack| PackNote {
            pack: pack.id.clone(),
            state: pack.state,
        });
        match &found {
            None => found = Some(note),
            Some(seen) if *seen == note => {}
            Some(_) => return ItemPack::NotNamed,
        }
    }
    // The arguments and words of the packs' commands a `call` names, a code command's or a
    // group's (package CALC-G): the pack of the command that declares them.
    if kind != CandidateKind::Member {
        for command in registry.commands() {
            let CommandOrigin::Pack(pack) = &command.origin else {
                continue;
            };
            if !params_hold(&command.params) {
                continue;
            }
            let note = match pack_of(registry, pack) {
                ItemPack::Pack(note) => Some(note),
                _ => return ItemPack::NotNamed,
            };
            match &found {
                None => found = Some(note),
                Some(seen) if *seen == note => {}
                Some(_) => return ItemPack::NotNamed,
            }
        }
    }
    match found {
        Some(Some(note)) => ItemPack::Pack(note),
        Some(None) => ItemPack::NoPack,
        None => ItemPack::NotNamed,
    }
}

/// The pack `id` of the registry with its state. A pack the registry does not list among its
/// selected packs has no state to show: the item is not shown as allowed (`NotNamed`).
fn pack_of(registry: &Registry, id: &TypeName) -> ItemPack {
    match registry
        .packs()
        .iter()
        .find(|pack| pack.selected && pack.id == *id)
    {
        Some(pack) => ItemPack::Pack(PackNote {
            pack: pack.id.clone(),
            state: pack.state,
        }),
        None => ItemPack::NotNamed,
    }
}
