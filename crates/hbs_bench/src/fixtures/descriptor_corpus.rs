//! Hand-written negative cases of contract 35; no diagnostic is produced by a decoder.
pub struct DescriptorCase {
    pub name: &'static str,
    pub text: &'static str,
    pub diagnostics: &'static str,
    /// Check with relay@1, acme.relay8, no groups, after successful structural decoding.
    pub check_types: bool,
}

macro_rules! case {
    ($name:literal, $check:literal) => {
        DescriptorCase {
            name: $name,
            text: include_str!(concat!(
                "../../../../fixtures/s3/descriptors/corpus/",
                $name,
                ".driver.toml"
            )),
            diagnostics: include_str!(concat!(
                "../../../../fixtures/s3/descriptors/corpus/",
                $name,
                ".diag"
            )),
            check_types: $check,
        }
    };
}

pub const DESCRIPTOR_CORPUS: &[DescriptorCase] = &[
    case!("key-unknown", false),
    case!("key-missing", false),
    case!("value-type", false),
    case!("word-unknown", false),
    case!("value-out-of-range", false),
    case!("key-conflict", false),
    case!("template-syntax", false),
    case!("template-limit", false),
    case!("template-type", true),
    case!("safe-verb-missing", true),
    case!("safe-send-mismatch", true),
    case!("toml-syntax", false),
];

pub const TEXT_DIGESTS_DESCRIPTORS: &str =
    include_str!("../../../../fixtures/s3/digests/descriptors.txt");
