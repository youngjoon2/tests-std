//! The completion list of the analysis service (contract 27 row b; S2-CG plan 4.2, 4.3 item
//! 23; `hbs_workspace.md` 27.33). The candidates and their order are contract 25's
//! (`hbs_plan::complete`); this crate maps them and reorders and filters nothing.

use std::sync::Arc;

use hbs_catalog::Generation;
use hbs_plan::CandidateKind;
use hbs_text::{Patch, Revision};

use crate::DocumentId;
use crate::analysis::PackNote;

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
    /// The caret the request named.
    pub offset: usize,
    /// At most `COMPLETION_ITEMS_MAX`, in contract 25's order.
    pub items: Arc<[CompletionItem]>,
    /// How many candidates contract 25 left out past its bound (`Completion::omitted`).
    pub left_out: usize,
}
