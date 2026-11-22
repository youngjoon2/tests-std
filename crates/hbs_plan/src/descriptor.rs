//! Contract 35: one host-side type check for descriptor declarations and vendor calls.
//! S3-N9d fills both boundaries. The driver process has no registry and never guesses types.

use hbs_bench::{descriptor::Descriptor, template::TemplateContext};
use hbs_catalog::{DeviceType, VendorDeclaration, VendorSet};
use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Layer, Name, Severity, TypeId, TypeName,
    Value, ValueType,
};
use hbs_text::ByteRange;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptorValidation {
    pub placeholders: Vec<TypedPlaceholder>,
    /// All safe verbs declared by every implemented type, including every role position.
    pub safety: Vec<(TypeId, Name)>,
    pub vendor: Vec<VendorDeclaration>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedPlaceholder {
    pub template_range: ByteRange,
    pub local_range: ByteRange,
    pub context: TemplateContext,
    pub name: Name,
    pub value_type: ValueType,
}

pub fn validate_descriptor(
    descriptor: &Descriptor,
    types: &[DeviceType],
    groups: &[Name],
    pack: &TypeName,
    driver: &TypeName,
) -> Decoded<DescriptorValidation> {
    let _ = (types, groups, pack, driver);
    Decoded {
        value: None,
        diagnostics: vec![Diagnostic {
            severity: Severity::Error,
            layer: Layer::Binding,
            kind: DiagnosticKind("not-in-this-stage"),
            range: descriptor.range,
            message: "NotInThisStage: descriptor type validation is filled by S3-N9d".into(),
            data: DiagnosticData::None,
        }],
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundVendor {
    pub declaration: VendorDeclaration,
    pub arguments: Vec<(Name, Value)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VendorBindingError {
    NotInThisStage,
    Missing,
    Conflict,
    Arguments { key: Name, detail: String },
}

pub fn bind_vendor_call(
    vendors: &VendorSet,
    device_type: &TypeId,
    vendor: &Name,
    action: &Name,
    arguments: &[(Name, Value)],
) -> Result<BoundVendor, VendorBindingError> {
    let _ = (vendors, device_type, vendor, action, arguments);
    Err(VendorBindingError::NotInThisStage)
}
