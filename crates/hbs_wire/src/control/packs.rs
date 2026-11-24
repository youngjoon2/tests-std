use crate::Known;
spelling_table!(PackOperation,5,{
    Inspect=>"inspect",Install=>"install",Enable=>"enable",Disable=>"disable",Develop=>"develop"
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
}
