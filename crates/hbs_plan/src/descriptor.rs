//! Contract 35: one host-side type check for descriptor declarations and vendor calls.
//! The driver process has no registry and never guesses types.

use hbs_bench::{descriptor::Descriptor, template::TemplateContext};
use hbs_catalog::{DeviceType, VendorDeclaration, VendorSet};
use hbs_schema::{Decoded, Name, TypeId, TypeName, UnitTable, Value, ValueType};
use hbs_text::ByteRange;

mod check;
mod parameters;
mod rsp;
mod simulation;
mod templates;
mod vendor;

pub use rsp::{GivenValue, RspBinding, validate_rsp_peer};
pub(crate) use vendor::providers;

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
    units: &UnitTable,
) -> Decoded<DescriptorValidation> {
    check::validate(descriptor, types, groups, pack, driver, units)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundVendor {
    /// All compatible providers. Selecting a bench driver belongs to preflight.
    pub declarations: Vec<VendorDeclaration>,
    pub arguments: Vec<(Name, Value)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VendorBindingError {
    Missing,
    Conflict,
    /// An argument does not fit the vendor action's parameters: `detail` says why, in both
    /// languages (UXR-L1).
    Arguments {
        key: Name,
        detail: hbs_schema::language::LocalizedText,
    },
}

pub fn bind_vendor_call(
    vendors: &VendorSet,
    device_type: &TypeId,
    vendor: &Name,
    action: &Name,
    arguments: &[(Name, Value)],
) -> Result<BoundVendor, VendorBindingError> {
    vendor::bind(vendors, device_type, vendor, action, arguments)
}
