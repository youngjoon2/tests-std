//! Preflight: whether a runnable plan can run on a target, before anything is opened (design 7,
//! CHK-3; description document, section 6).

use hbs_bench::{Bench, DutProfile, SimModel};
use hbs_catalog::Registry;
use hbs_schema::{AddressRange, Digest, Name};

use crate::plan::{RunnablePlan, SourceMap};

/// Where the plan is to run.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub enum PreflightTarget<'a> {
    /// The simulator, with the profile's simulation model when it has one.
    Simulated { model: Option<&'a SimModel> },
    /// A bench, as its file declares it. Nothing is opened (plan OD-36 (a)).
    Bench(&'a Bench),
}

/// What preflight looks at besides the plan.
#[derive(Clone, Copy, Debug)]
pub struct PreflightInput<'a> {
    pub target: PreflightTarget<'a>,
    pub registry: &'a Registry,
    pub dut: &'a DutProfile,
    /// What the IO layer found for the images of `dut`.
    pub images: &'a [ImageFact],
    pub selection: &'a Selection,
}

/// What the IO layer found for one image of the profile. Opaque here: computed by
/// `hbs_files` from the image's bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageFact {
    /// The name of the `[image]` entry.
    pub name: Name,
    pub state: ImageState,
}

/// The state of one image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageState {
    /// Read, with the digest of its bytes and the address ranges its segments occupy.
    Present {
        digest: Digest,
        segments: Vec<AddressRange>,
    },
    /// No file is at the image's path.
    Missing,
    /// The file is there and could not be read, or is of a form the reader does not take;
    /// `detail` says why in the reader's words.
    Unreadable { detail: String },
}

/// The tests a run selects (`--test`, `--tag`). Empty lists select every test.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Titles or ids, as written.
    pub tests: Vec<String>,
    pub tags: Vec<Name>,
}

/// The answer of [`preflight`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preflight {
    /// Why the plan cannot run on the target. Empty: nothing refuses.
    pub refusals: Vec<Refusal>,
    /// What does not refuse the plan and is shown with it (a profile without a simulation
    /// model).
    pub notes: Vec<Refusal>,
    /// The indices in [`Plan::tests`](crate::Plan::tests) of the tests the selection chose, in
    /// plan order, skipped tests included: the caller gives them to the engine with
    /// [`RunnablePlan::with_selected`], and the engine runs a skipped one as its skipped scope.
    /// No index of a test the plan does not skip (an empty list among them) is a run that runs
    /// no test (exit 3), not a refusal (plan section 2 item 19).
    pub selected: Vec<usize>,
}

/// One refusal or note of preflight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub kind: PreflightKind,
    /// The line it is about, when it is about one. `None` for a refusal about the profile or
    /// the target alone (an image no line names, a role's type without a twin): the record
    /// writes it without a place (`hbs_record::PreflightRefusal`).
    pub source: Option<SourceMap>,
    /// What it is about, as named in the declarations: a role, a member, an image.
    pub subject: String,
}

/// The kinds of preflight refusals and notes (description document, section 6).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreflightKind {
    /// Simulated target: a role's type has no twin, or a member a line uses or the engine
    /// calls for the role has no twin entry ("시뮬레이션할 수 없음"). No partly simulated run.
    CannotSimulate,
    /// Simulated target, a note: the profile names no simulation model.
    DutModelMissing,
    /// An image the plan loads is missing.
    ImageMissing,
    /// An image the plan loads could not be read.
    ImageUnreadable,
    /// The profile pins a digest of an image and the bytes have another.
    ImageDigestMismatch,
    /// A segment of an image the plan loads lies outside the role's `flash_regions`.
    ImageOutsideRegions,
    /// Bench: a role of the plan has no wire.
    RoleNotWired,
    /// Bench: the wired driver does not implement the role's type.
    DriverTypeMismatch,
    /// Bench: the wired driver does not declare a group the role needs.
    GroupNotOffered,
    /// Bench: the wired driver belongs to a pack that is not enabled on this machine.
    DriverNotEnabled,
    /// A code command (stage 5).
    NotSupportedYet,
    /// The stage stub of [`preflight`]: nothing was looked at. The wave package of this crate
    /// removes it.
    NotInThisStage,
}

impl PreflightKind {
    /// The fixed spelling of the kind (description document, section 6.3): the `kind` of a
    /// refusal of preflight in the record's `refused` line. Kebab case, as the kinds of
    /// diagnostics. A refusal has no layer (`hbs_schema::Layer` is the checks that build the
    /// plan): it stands in the line's list `refusals`, and that list, not a layer, is the
    /// stage that tells it from a diagnostic of the same spelling, which stands with its layer
    /// in `diagnostics`.
    pub fn as_str(&self) -> &'static str {
        match self {
            PreflightKind::CannotSimulate => "cannot-simulate",
            PreflightKind::DutModelMissing => "dut-model-missing",
            PreflightKind::ImageMissing => "image-missing",
            PreflightKind::ImageUnreadable => "image-unreadable",
            PreflightKind::ImageDigestMismatch => "image-digest-mismatch",
            PreflightKind::ImageOutsideRegions => "image-outside-regions",
            PreflightKind::RoleNotWired => "role-not-wired",
            PreflightKind::DriverTypeMismatch => "driver-type-mismatch",
            PreflightKind::GroupNotOffered => "group-not-offered",
            PreflightKind::DriverNotEnabled => "driver-not-enabled",
            PreflightKind::NotSupportedYet => "not-supported-yet",
            PreflightKind::NotInThisStage => "not-in-this-stage",
        }
    }
}

/// Whether `plan` can run on the target of `input`. Opens nothing and reads no file: every
/// fact comes in `input`.
///
/// Stage stub: one refusal `NotInThisStage`, no note, no selected test.
pub fn preflight(plan: &RunnablePlan, input: &PreflightInput<'_>) -> Preflight {
    let _ = (plan, input);
    Preflight {
        refusals: vec![Refusal {
            kind: PreflightKind::NotInThisStage,
            source: None,
            subject: String::new(),
        }],
        notes: Vec::new(),
        selected: Vec::new(),
    }
}
