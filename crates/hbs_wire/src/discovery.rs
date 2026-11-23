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
/// Original metadata of a rejected interface or candidate. Missing properties stay absent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryIssue {
    pub kind: crate::Known<crate::control::DiscoveryIssueKind>,
    pub address: Option<String>,
    pub transport: Option<String>,
    pub index: Option<u64>,
    pub operation: Option<String>,
    pub code: Option<i64>,
    pub detail: Option<String>,
}
impl DiscoveryIssue {
    pub fn new(kind: crate::control::DiscoveryIssueKind) -> Self {
        Self {
            kind: crate::Known::Known(kind),
            address: None,
            transport: None,
            index: None,
            operation: None,
            code: None,
            detail: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryResult {
    pub candidates: Vec<DiscoveryCandidate>,
    /// Per-interface metadata diagnostics. Their presence does not invalidate other candidates.
    pub issues: Vec<DiscoveryIssue>,
}
