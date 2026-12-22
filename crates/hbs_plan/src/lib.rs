//! Binding and planning: arguments bound to schemas, byte-range diagnostics, the plan IR, the
//! plan text, the import closure, completion and preflight (contracts 43 and 25).
//!
//! The description document is `docs/interfaces/hbs_plan.md`. [`build`] binds the script of
//! one `.hbt` file to the types of the registry and to the roles and limits of the DUT
//! profile, and gives the deterministic plan of the file with every diagnostic of the script
//! and of the binding. A line that does not bind has no node, and a diagnostic of the plan
//! says why; nothing missing is filled in. [`Plan::into_runnable`] lets only a plan without
//! errors and unresolved names run. [`render`] writes a plan as the text `hbs-plan 1`.
//!
//! A plan is a name for what will run, not a permission: the engine's guard reads the
//! declarations of the registry and the DUT profile for every call.
//!
//! The contract 25 widening of stage 3 (description document 18) adds what the screens and the
//! bench path draw from a plan and its inputs, each one function that every place holding the
//! rule calls: the form value of one command line ([`form`]), the projection of a test file
//! for cards and timelines ([`project`]), the pack group files a plan input reaches
//! ([`reached_pack_groups`]), and the check of a device's `settings` and a role's `target`
//! against the driver's schema ([`check_device`], [`check_target`]). These functions are pure
//! and retain unknown or refused input as explicit values. The screens draw a projection's
//! lengths, intervals and windows in the words of [`words`], already in the chunks a line may
//! break between.

mod action;
mod assemble;
mod bind;
mod build;
mod closure;
mod complete;
// Go to declaration and find uses (contract change UXR-C2, ADR 0071 decision 3; package UXR-NAV).
mod declare;
mod descriptor;
mod expand;
mod form;
mod head;
mod identity;
pub mod impact;
mod input;
mod kind;
mod limits;
mod message;
mod node;
mod observe;
mod plan;
mod preflight;
pub mod program;
mod projection;
mod reach;
mod record_lines;
mod render;
mod roles;
pub mod scenario_csv;
mod sequence;
// Sessions, handle reads and secrets (contract change P3-C1, ADR 0061 and 0062; package P3-N1):
// the plan's types, the capture estimate and the table file check; their binding.
pub mod session;
mod session_bind;
mod settings;
// The slot of a step (contract change SLOT-C, ADR 0067): the plan's types and a skeleton.
pub mod step_slot;
mod value;
pub mod words;

#[cfg(feature = "fixtures")]
pub mod fixtures;

/// The words a plan is written with; `hbs_script` defines them until its text form goes.
pub use hbs_script::{CompareOp, OnFail};

pub use assemble::{
    Assembly, FileOrigin, ListedSource, ProfileProcedures, assemble, build_assembled,
    build_suite_assembled,
};
pub use build::{
    build, build_run, build_run_selected, build_run_with, build_selected, build_suite, build_with,
};
pub use closure::{
    Closure, ClosureLimit, ImportSource, MAX_CLOSURE_FILES, RootFile, close_imports,
    listed_profiles,
};
pub use complete::{
    COMPLETION_ITEMS_MAX, Candidate, CandidateKind, Completion, CompletionInput, complete,
};
pub use declare::{
    Declared, DeclaredName, NameKind, NameUse, ProfilePlace, declared_names, name_uses,
};
pub use descriptor::{
    BoundVendor, DescriptorValidation, GivenValue, RspBinding, TypedPlaceholder,
    VendorBindingError, bind_vendor_call, validate_descriptor, validate_rsp_peer,
};
pub use form::{
    FieldLimit, Form, FormAnswer, FormCommand, FormError, FormField, WrittenArgument, form,
};
pub use identity::{
    IdentityCheck, bench_role, code_needs_identity, identity_check, identity_check_for_type,
    needs_identity,
};
pub use input::{DutInput, ImportTarget, Listed, PlanInput, ProcedureLayers, SourceFile};
pub use kind::PlanKind;
pub use limits::{MAX_EACH_VALUES, MAX_LOOP_DEPTH, MAX_PLAN_NODES, MAX_REPEAT};
pub use node::{
    CallOrigin, Invoke, Observation, ObserveMode, ObservedReading, ObservedSource, Observer,
    PlanCall, PlanLet, PlanNode, PlanNodeKind, PlanSlot, PlanStart, PlanStep, PlanTestExpr,
    PlanValue, PlanWindow, SlotId, SlotKind, WindowAnchor, WindowEntry,
};
pub use plan::{
    FileScope, Plan, PlanRole, PlanSafe, PlanTest, RoleSafe, RunnablePlan, SourceMap, SuiteScope,
};
pub use preflight::{
    ImageFact, ImageState, Preflight, PreflightInput, PreflightKind, PreflightTarget, Refusal,
    Selection, ambiguous_names, identity_refusals, model_name_refusals, model_refusals, preflight,
    required_commands, selected_tests, selection_uses_streams,
};
pub use projection::{
    Count, Lane, Length, LengthUnknown, MarkMode, Projected, ProjectedAction, ProjectedCall,
    ProjectedKind, ProjectedMark, ProjectedSlot, ProjectedStart, ProjectedWindow, Projection,
    ProjectionError, TestProjection, project,
};
pub use reach::{OfferedGroup, ReachError, ReachedGroups, reached_pack_groups};
pub use record_lines::warn_record_lines;
pub use render::render;
pub use settings::{
    DeviceCheck, DriverSchema, KeyCheck, KeyState, SchemaPart, SettingsError, TableCheck,
    TransportCheck, UnknownKey, ValueRefusal, check_device, check_table, check_target,
};
