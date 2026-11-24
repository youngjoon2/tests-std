//! Values of the plan impact comparison (contract 25).
use crate::Plan;
use hbs_bench::DutProfile;
use hbs_catalog::Registry;
use hbs_text::ByteRange;

#[derive(Clone, Copy)]
pub struct ImpactInput<'a> {
    pub plan: &'a Plan,
    pub registry: &'a Registry,
    pub profile: Option<&'a DutProfile>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImpactKind {
    Energize,
    Peak,
    Observer,
    Held,
    UnguardedOrVendor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImpactSite {
    pub file: u32,
    pub range: ByteRange,
    pub line: Option<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impact {
    pub kind: ImpactKind,
    pub subject: String,
    pub before: Option<ImpactSite>,
    pub after: Option<ImpactSite>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanImpact {
    pub findings: Vec<Impact>,
    pub unknown_before: Vec<ImpactSite>,
    pub unknown_after: Vec<ImpactSite>,
}
