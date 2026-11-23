//! Inventory returned by the selected driver without opening equipment (design 4).
pub const CANDIDATES_MAX: usize = 4096;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryQuery {
    pub driver: String,
    pub transport: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveryHint {
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub location: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryCandidate {
    pub address: String,
    pub hint: DiscoveryHint,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryResult {
    pub candidates: Vec<DiscoveryCandidate>,
    /// Per-interface metadata diagnostics. Their presence does not invalidate other candidates.
    pub issues: Vec<String>,
}
