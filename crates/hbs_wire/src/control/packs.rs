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
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackReport {
    pub pin: PackPin,
    pub folder: String,
    pub place: String,
    pub state: String,
    pub license: String,
    pub argv: Vec<Vec<String>>,
    pub transports: Vec<String>,
    pub files: Vec<String>,
    pub digest_exclusions: Vec<String>,
    pub verification: Vec<String>,
    pub sandbox: bool,
    pub needs_interpreter: bool,
    pub conflict: Option<String>,
}
