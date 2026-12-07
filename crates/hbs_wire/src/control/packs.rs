use crate::Known;
// `template` (contract change UXR-C4, package UXR-W3H): a shipped template placed in the
// project's pack place; `folder` is the template folder and `project` is required.
spelling_table!(PackOperation,6,{
    Inspect=>"inspect",Install=>"install",Enable=>"enable",Disable=>"disable",Develop=>"develop",Template=>"template"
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
}
