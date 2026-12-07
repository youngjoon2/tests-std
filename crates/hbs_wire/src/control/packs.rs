use crate::Known;
use hbs_schema::language::LocalizedText;
// `template` (contract change UXR-C4, package UXR-W3H): a shipped template placed in the
// project's pack place; `folder` is the template folder and `project` is required.
// `test` (package UXR-W3O): the conformance test of the folder's pack, as `hbs pack test` runs it.
spelling_table!(PackOperation,7,{
    Inspect=>"inspect",Install=>"install",Enable=>"enable",Disable=>"disable",Develop=>"develop",Template=>"template",Test=>"test"
});
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackPin {
    pub id: String,
    pub version: String,
    pub digest: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackAction {
    pub operation: Known<PackOperation>,
    pub folder: String,
    pub project: Option<String>,
    pub interpreter: Option<String>,
    pub expected: Option<PackPin>,
    pub confirmation: Option<String>,
    pub revoke: Option<PackGrant>,
    /// The digest the person states (ADR 0060): the pack digest of a folder, the SHA-256 of an
    /// archive's bytes (`sha256:` and 64 lowercase hexadecimal digits). An archive needs it.
    pub expected_digest: Option<String>,
}
spelling_table!(DigestSubject,2,{Pack=>"pack",Archive=>"archive"});
/// The stated digest the engine found equal to the bytes it read (ADR 0060): of the pack
/// folder's listed files (`pack`) or of the archive file (`archive`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigestMatch {
    pub subject: Known<DigestSubject>,
    pub digest: String,
}
spelling_table!(ReportPlace,4,{Input=>"input",Product=>"product",User=>"user",Project=>"project"});
spelling_table!(ReportState,7,{Product=>"product",ProductUnverified=>"product_unverified",Enabled=>"enabled",NotEnabled=>"not_enabled",Changed=>"changed",Development=>"development",Unavailable=>"unavailable"});
spelling_table!(VerificationLevel,2,{Declared=>"declared",SelfSimulation=>"self_simulation"});
spelling_table!(PackConflict,2,{Conflict=>"conflict",AmbiguousPin=>"ambiguous_pin"});
spelling_table!(DigestExclusion,5,{ExternalCode=>"external_code",SitePackages=>"site_packages",Interpreter=>"interpreter",VendorDll=>"vendor_dll",Equipment=>"equipment"});
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackArgv {
    pub program: Option<String>,
    pub args: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackMember {
    pub path: String,
    pub digest: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackTransport {
    pub driver: String,
    pub transport: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackVerification {
    pub driver: String,
    pub capability: String,
    pub level: Known<VerificationLevel>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackInspection {
    pub license: String,
    pub commands: Vec<PackArgv>,
    pub transports: Vec<PackTransport>,
    pub files: Vec<PackMember>,
    pub digest_exclusions: Vec<Known<DigestExclusion>>,
    pub verification: Vec<PackVerification>,
    pub sandbox: bool,
    pub needs_interpreter: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackGrant {
    pub pin: PackPin,
    pub development: bool,
    pub interpreter: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackReport {
    pub pin: PackPin,
    pub folder: String,
    pub place: Known<ReportPlace>,
    pub state: Known<ReportState>,
    pub inspection: Option<PackInspection>,
    pub grant: Option<PackGrant>,
    pub conflict: Option<Known<PackConflict>>,
    /// Present when the request stated a digest and the bytes were equal to it. A difference is
    /// a refused request, never a report.
    pub digest_match: Option<DigestMatch>,
    /// The listed files that differ from those the grant was given for, and how many more differ
    /// than the [`FILE_CHANGES_MAX`] here (package UXR-W3O). Only with the state `changed`, and
    /// only when the grant holds the files' digests: `None` with that state is not known, never
    /// "no file changed".
    pub changes: Option<(Vec<FileChange>, u64)>,
    /// What the conformance test found: in the answer of `test` only.
    pub conformance: Option<ConformanceResult>,
}
/// How many changed files a report lists at most.
pub const FILE_CHANGES_MAX: usize = 256;
/// How many failures of a conformance test a report lists at most.
pub const CONFORMANCE_FAILURES_MAX: usize = 64;
spelling_table!(FileChangeKind,3,{Modified=>"modified",Added=>"added",Removed=>"removed"});
/// A listed file that differs from the grant's: its digest then (none of an added one) and its
/// digest now (none of a removed one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub change: Known<FileChangeKind>,
    pub granted: Option<String>,
    pub current: Option<String>,
}
spelling_table!(ConformanceVerdict,2,{Passed=>"passed",Failed=>"failed"});
impl ConformanceVerdict {
    pub fn passed(self) -> bool {
        self == Self::Passed
    }
}
/// A conformance test's result: held against the pack's own simulation, never real equipment.
/// The levels it left are the report's `inspection.verification`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceResult {
    pub verdict: Known<ConformanceVerdict>,
    pub failures: Vec<ConformanceFailure>,
    /// How many more failures there are than the listed.
    pub failures_omitted: u64,
    pub notes: Vec<ConformanceNote>,
}
/// Why a vector's step failed: the runner's spelling and its words in both languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceDetail {
    pub kind: String,
    pub text: LocalizedText,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceFailure {
    pub driver: String,
    pub device_type: String,
    pub capability: String,
    pub vector: String,
    /// Counted from 0.
    pub step: u64,
    pub detail: ConformanceDetail,
    /// The step's bytes as written and read, `None` when there were none.
    pub sent: Option<Vec<u8>>,
    pub received: Option<Vec<u8>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceNote {
    pub driver: String,
    pub capability: String,
    pub text: LocalizedText,
}
