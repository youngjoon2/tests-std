//! The packs of a registry as the registry holds them (contract 26): where a pack was found,
//! the state it was used in, its digest and what it declares besides types.

use hbs_schema::{Digest, Name, TypeId, TypeName};

/// A place packs are found in (design 4 "위치"). The user place is not read in stage 2 (plan
/// OD-62 (a)); it is named by the registry problem that says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PackPlace {
    Product,
    User,
    Project,
}

impl PackPlace {
    /// `product`, `user`, `project`: the words of the record header (`hbs_record.md` 4.3).
    pub fn as_str(&self) -> &'static str {
        match self {
            PackPlace::Product => "product",
            PackPlace::User => "user",
            PackPlace::Project => "project",
        }
    }
}

/// The state a pack was used in. The loader gives it (`hbs_files::load_registry`); the
/// registry carries it and never interprets it. In stage 2 no trust record exists, so a pack
/// is `ProductUnverified` in the product place and `NotEnabled` in the project place unless
/// the caller names another state (`hbs_catalog.md` 23.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PackState {
    /// A product pack the build's table verified. Needs no admission. No stage-2 loader gave
    /// it (plan OD-46 (a)); since the contract change S3-CS the loader gives it to a pack of the
    /// product place whose id, version and pack digest are an entry of the table `hbs.exe` is
    /// built with (`hbs_files::PRODUCT_PACK_TABLE`, `hbs_files::product_state`): the shipped std
    /// 0.7.0.
    Product,
    /// A pack in the product place that nothing verified. Not the state that needs no
    /// admission.
    ProductUnverified,
    /// Allowed on this PC for its current digest (stage 3).
    Enabled,
    /// Not allowed on this PC.
    NotEnabled,
    /// Allowed for another digest: a listed file changed after the allowing (stage 3).
    Changed,
    /// A project pack a person marked as in development (stage 3).
    Development,
}

impl PackState {
    /// The spelling the record header writes as the pack item's `state` (`hbs_record.md`
    /// 4.2, 14 #23).
    pub fn as_str(&self) -> &'static str {
        match self {
            PackState::Product => "product",
            PackState::ProductUnverified => "product_unverified",
            PackState::Enabled => "enabled",
            PackState::NotEnabled => "not_enabled",
            PackState::Changed => "changed",
            PackState::Development => "development",
        }
    }
}

/// One pack of a registry: a pack whose manifest decoded, whose listed files were all read and
/// that declares no code (`hbs_catalog.md` 23.4, steps 1 to 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackEntry {
    pub id: TypeName,
    /// The manifest's version, `major.minor.patch`.
    pub version: String,
    /// Every place the pack was found in with these bytes, in the order of [`PackPlace`].
    pub places: Vec<PackPlace>,
    pub state: PackState,
    /// The pack digest over its listed files (`hbs_files.md` 20).
    pub digest: Digest,
    /// The SPDX expression as the manifest writes it.
    pub license: String,
    /// Whether the pack contributes its declarations. `false` for a pack in conflict or whose
    /// pin it does not fit.
    pub selected: bool,
    pub drivers: Vec<DriverSummary>,
    /// The types the pack contributed to the registry, in type id order.
    pub types: Vec<TypeId>,
}

/// What a `[[driver]]` of a manifest declares, as the registry lists it. Nothing here starts
/// or admits a driver. In stage 2 every listed driver is a descriptor driver: a pack that
/// declares `run` anywhere is not in the registry (plan OD-4 (b)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverSummary {
    pub id: TypeName,
    pub implements: Vec<TypeId>,
    pub groups: Vec<Name>,
    pub transports: Vec<Name>,
}
