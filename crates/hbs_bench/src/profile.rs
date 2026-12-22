//! A DUT profile (`*.dut.toml`) with every key of contract 23, the limits its roles are bound
//! to, and the values a test reads with `$dut.<path>`.

use hbs_schema::{AddressRange, Digest, Name, Quantity, Spanned, TreeTable, TypeId, TypeName};
use hbs_script::Condition;

/// The limit kind that `feeds` binds to the rail's voltage range (design 14: "전압과 전류
/// 한계를 vbat에 묶는다").
const FEEDS_VOLTAGE: &str = "voltage";

/// The limit kind that `feeds` binds to the rail's maximum current.
const FEEDS_CURRENT: &str = "current";

/// One DUT profile. A decoded profile is resolved: a profile that `extends` another holds the
/// inherited items too, and `inherited` says which ones came from an ancestor.
///
/// A range of a value is in the file of the layer that wrote the value: the leaf's file, or
/// the file of the ancestor that `inherited` names for that item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutProfile {
    pub name: Name,
    /// The profile this one extends, as written in the leaf file.
    pub extends: Option<Spanned<Name>>,
    /// The simulation model's path as written, relative to the profile's folder, with the
    /// range of the value in the profile. `None` when the profile names no model.
    pub sim: Option<Spanned<String>>,
    /// The DUT procedure file's path as written (`call dut.<name>`), relative to the profile's
    /// folder. `None` when the profile names none.
    pub procedures: Option<Spanned<String>>,
    /// Feature marks, in file order.
    pub features: Vec<Name>,
    /// The declared safe order of roles. `None` when the profile declares none; a declared
    /// empty order is refused by the decoder, so `Some` is never empty in a decoded profile.
    pub safe_order: Option<Vec<Name>>,
    /// How long an armed session may pause; the profile can only shorten the engine's limit.
    pub pause_limit: Option<Quantity>,
    /// How long an armed session may stay idle; the profile can only shorten it.
    pub idle_limit: Option<Quantity>,
    /// The `unguarded` verbs the profile allows, in file order.
    pub allow_unguarded: Vec<UnguardedRef>,
    /// The command sets a Python or CSV test of this board calls (ADR 0076), in file order,
    /// each id once.
    pub command_sets: Vec<Spanned<TypeId>>,
    /// The conditions of `[identify]`, in file order. Their ranges are offsets into each
    /// condition's own text. Empty when the profile declares no identity check.
    pub identify: Vec<Condition>,
    /// In file order.
    pub rails: Vec<Rail>,
    /// The named limits `[limit.<name>]`, in file order.
    pub limits: Vec<Limit>,
    /// In file order.
    pub roles: Vec<Role>,
    /// `[image]`, in file order.
    pub images: Vec<Image>,
    /// `[var]`, in file order.
    pub vars: Vec<Var>,
    /// The top-level items that came from an ancestor, in the order of the resolved profile.
    /// Empty for a profile without `extends`.
    pub inherited: Vec<Inherited>,
}

/// A supply rail: its voltages and its maximum current.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rail {
    pub name: Name,
    pub nominal: Quantity,
    pub min: Quantity,
    pub max: Quantity,
    pub max_current: Quantity,
}

/// A named limit `[limit.<name>]`: a range of one dimension. `min` is advisory as a rail's is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit {
    pub name: Name,
    pub min: Option<Quantity>,
    pub max: Quantity,
}

/// A logical device the board needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Role {
    pub name: Name,
    /// The type as written, without a major. The registry resolves it.
    pub type_name: TypeName,
    /// The groups the role needs, in file order.
    pub needs: Vec<Name>,
    /// The rail whose limits bind the role.
    pub feeds: Option<Name>,
    /// The rail the role switches (a relay on a supply line). It binds no limit.
    pub switches: Option<Name>,
    /// `[role.<r>.limits]`: limit kinds bound to named limits of the profile, in file order.
    pub limits: Vec<RoleLimit>,
    /// The role's safe position word as written. Whether the type has it is the plan's
    /// question.
    pub safe: Option<Spanned<Name>>,
    /// The regions a debugger role may write, in file order, both ends included.
    pub flash_regions: Vec<AddressRange>,
    /// `[role.<r>.target]` as written: the DUT-side settings, checked against the target
    /// schema of the driver the role is wired to, never here.
    pub target: Option<TreeTable>,
    /// Other spellings of the role in a Python or CSV test (ADR 0076), in file order. No alias
    /// is another role's name or alias.
    pub aliases: Vec<Spanned<String>>,
}

/// One entry of `[role.<r>.limits]`: limit kind `kind` is bound to the limit `limit`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleLimit {
    pub kind: Name,
    pub limit: Name,
}

/// One entry of `allow_unguarded`: `<role>.<verb>` or `<role>.<vendor>.<verb>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnguardedRef {
    pub role: Name,
    pub vendor: Option<Name>,
    pub verb: Name,
}

/// One entry of `[image]`: a path, with a pinned digest, a load address and a declared format
/// when the table form gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub name: Name,
    /// As written, relative to the profile's folder.
    pub path: Spanned<String>,
    pub sha256: Option<Digest>,
    /// The load address of a raw binary.
    pub base: Option<u64>,
    /// The format the profile declares for the file (`format`). `None` when it declares none:
    /// then the file's content tells, and a raw binary is not read (design 7, OD-34).
    pub format: Option<ImageFormat>,
}

/// A format an `[image]` entry declares (`format = "elf" | "ihex" | "binary"`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    /// An ELF file, read by its program headers.
    Elf,
    /// An Intel HEX text.
    IntelHex,
    /// A raw binary, loaded at the entry's `base`.
    Binary,
}

impl ImageFormat {
    /// The format a word of `format` declares. `None` for any other text, letter case
    /// included.
    pub fn parse(word: &str) -> Option<ImageFormat> {
        match word {
            "elf" => Some(ImageFormat::Elf),
            "ihex" => Some(ImageFormat::IntelHex),
            "binary" => Some(ImageFormat::Binary),
            _ => None,
        }
    }

    /// The word of `format` that declares this format.
    pub fn as_str(&self) -> &'static str {
        match self {
            ImageFormat::Elf => "elf",
            ImageFormat::IntelHex => "ihex",
            ImageFormat::Binary => "binary",
        }
    }
}

/// One entry of `[var]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Var {
    pub name: Name,
    pub value: VarValue,
}

/// The value of a variable, by its TOML kind: a string is text, a quantity is written
/// `{ quantity = "5 V" }`. No meaning is read from the spelling of a string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VarValue {
    Quantity(Quantity),
    Text(String),
    Int(i128),
    Bool(bool),
}

/// A top-level item of a resolved profile that an ancestor wrote: `rail.vbat` from `ecu_a`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inherited {
    /// `<root key>` or `<table>.<entry>` (`sim`, `rail.vbat`, `role.probe`, `image`).
    pub path: String,
    pub from: Name,
}

/// The limit one role has for one limit kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitBinding {
    pub kind: Name,
    /// Advisory: a value below it is allowed and noted.
    pub min: Option<Quantity>,
    pub max: Quantity,
    /// The profile path that set the maximum (`rail.vbat.max`, `limit.fan_speed.max`).
    pub origin: String,
    /// The profile path that set the minimum (`rail.vbat.min`).
    pub min_origin: Option<String>,
}

/// What a profile binds for one role and one limit kind.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "contract 16 fixes the variant as plain data that tests match and fixtures write as a literal; a lookup is a short-lived value, so its size is not a cost"
)]
pub enum LimitLookup {
    Bound(LimitBinding),
    /// The role exists and has no limit of this kind.
    Unbound,
    /// The profile has no role of this name.
    NoSuchRole,
}

/// What `$dut.<path>` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DutValue {
    Quantity(Quantity),
    Text(String),
    Int(i128),
    Bool(bool),
    /// `image.<name>`: the image of that name. Whether its file is readable is not said.
    Image(Name),
    /// A path of the readable set that this profile does not hold.
    Missing,
    /// A path outside the readable set.
    NotAValue,
}

impl DutProfile {
    /// The limit of kind `kind` that role `role` is bound to.
    ///
    /// In this order: no role of that name is `NoSuchRole`; an entry of the role's `limits`
    /// for `kind` binds the named limit of the profile; else `feeds` binds limit kind
    /// `voltage` to the rail's `min` and `max` and limit kind `current` to its
    /// `max_current`; else `Unbound`. Nothing is defaulted. A name that names no limit or no
    /// rail of this profile binds nothing (a decoded profile has none, and none that binds one
    /// kind both ways: `limit-unknown`, `rail-unknown`, `limit-binding-conflict`).
    pub fn limit(&self, role: &Name, kind: &Name) -> LimitLookup {
        let Some(found) = self.roles.iter().find(|candidate| candidate.name == *role) else {
            return LimitLookup::NoSuchRole;
        };
        if let Some(entry) = found.limits.iter().find(|entry| entry.kind == *kind) {
            return match self.limits.iter().find(|limit| limit.name == entry.limit) {
                Some(limit) => limit.binding(kind),
                None => LimitLookup::Unbound,
            };
        }
        let Some(feeds) = &found.feeds else {
            return LimitLookup::Unbound;
        };
        match self.rails.iter().find(|rail| rail.name == *feeds) {
            Some(rail) => rail.binding(kind),
            None => LimitLookup::Unbound,
        }
    }

    /// The value `$dut.<path>` reads, `path` split at its dots.
    ///
    /// The readable set is exactly `rail.<r>.nominal|min|max|max_current`,
    /// `limit.<n>.min|max`, `var.<v>`, `image.<i>` and `role.<r>.rail.nominal|min|max|
    /// max_current` (the rail the role feeds, FX-MEAS, GEN-V-09). A path of that set that this
    /// profile does not hold is `Missing` (a limit without `min` included, a role that feeds no
    /// rail); every other path is `NotAValue`, a role the profile does not declare included
    /// (the rule every `role` path had before). Nothing else of a profile is a value.
    pub fn value_at(&self, path: &[&str]) -> DutValue {
        match path {
            ["rail", rail, field] => {
                let Some(field) = RailField::of(field) else {
                    return DutValue::NotAValue;
                };
                self.rail_value(rail, field)
            }
            ["role", role, "rail", field] => {
                let Some(field) = RailField::of(field) else {
                    return DutValue::NotAValue;
                };
                let Some(found) = self
                    .roles
                    .iter()
                    .find(|candidate| candidate.name.as_str() == *role)
                else {
                    return DutValue::NotAValue;
                };
                match &found.feeds {
                    Some(rail) => self.rail_value(rail.as_str(), field),
                    None => DutValue::Missing,
                }
            }
            ["limit", limit, field @ ("min" | "max")] => {
                let Some(found) = self
                    .limits
                    .iter()
                    .find(|candidate| candidate.name.as_str() == *limit)
                else {
                    return DutValue::Missing;
                };
                let bound = if *field == "min" {
                    found.min.as_ref()
                } else {
                    Some(&found.max)
                };
                bound.map_or(DutValue::Missing, |bound| DutValue::Quantity(bound.clone()))
            }
            ["var", var] => match self
                .vars
                .iter()
                .find(|candidate| candidate.name.as_str() == *var)
            {
                Some(found) => found.value.as_dut_value(),
                None => DutValue::Missing,
            },
            ["image", image] => match self
                .images
                .iter()
                .find(|candidate| candidate.name.as_str() == *image)
            {
                Some(found) => DutValue::Image(found.name.clone()),
                None => DutValue::Missing,
            },
            _ => DutValue::NotAValue,
        }
    }

    /// Every path that [`DutProfile::value_at`] answers with a value, with that value, for
    /// completion: the rails' four fields, each limit's `min` (when it has one) and `max`,
    /// every variable, every image, and the four fields of the rail each role feeds (a role
    /// without `feeds`, or whose rail the profile does not hold, has none), in this order and
    /// in the order of the profile.
    pub fn values(&self) -> Vec<(String, DutValue)> {
        let mut values = Vec::new();
        for rail in &self.rails {
            for field in RailField::ALL {
                values.push((
                    format!("rail.{}.{}", rail.name.as_str(), field.word()),
                    DutValue::Quantity(field.of_rail(rail).clone()),
                ));
            }
        }
        for limit in &self.limits {
            if let Some(min) = &limit.min {
                values.push((
                    format!("limit.{}.min", limit.name.as_str()),
                    DutValue::Quantity(min.clone()),
                ));
            }
            values.push((
                format!("limit.{}.max", limit.name.as_str()),
                DutValue::Quantity(limit.max.clone()),
            ));
        }
        for var in &self.vars {
            values.push((
                format!("var.{}", var.name.as_str()),
                var.value.as_dut_value(),
            ));
        }
        for image in &self.images {
            values.push((
                format!("image.{}", image.name.as_str()),
                DutValue::Image(image.name.clone()),
            ));
        }
        for role in &self.roles {
            let Some(rail) = role
                .feeds
                .as_ref()
                .and_then(|feeds| self.rail(feeds.as_str()))
            else {
                continue;
            };
            for field in RailField::ALL {
                values.push((
                    format!("role.{}.rail.{}", role.name.as_str(), field.word()),
                    DutValue::Quantity(field.of_rail(rail).clone()),
                ));
            }
        }
        values
    }

    /// The rail named `name`.
    fn rail(&self, name: &str) -> Option<&Rail> {
        self.rails
            .iter()
            .find(|candidate| candidate.name.as_str() == name)
    }

    /// The `field` of the rail named `rail`; `Missing` when the profile holds no such rail.
    fn rail_value(&self, rail: &str, field: RailField) -> DutValue {
        self.rail(rail).map_or(DutValue::Missing, |found| {
            DutValue::Quantity(field.of_rail(found).clone())
        })
    }

    /// The ancestor that wrote the top-level item at `path` (`rail.vbat`, `sim`), from
    /// `inherited`. `None` when this profile's own file wrote it or nothing holds it.
    pub fn source_of(&self, path: &str) -> Option<&Name> {
        self.inherited
            .iter()
            .find(|item| item.path == path)
            .map(|item| &item.from)
    }
}

impl VarValue {
    fn as_dut_value(&self) -> DutValue {
        match self {
            VarValue::Quantity(quantity) => DutValue::Quantity(quantity.clone()),
            VarValue::Text(text) => DutValue::Text(text.clone()),
            VarValue::Int(number) => DutValue::Int(*number),
            VarValue::Bool(value) => DutValue::Bool(*value),
        }
    }
}

/// The four readable fields of a rail.
#[derive(Clone, Copy)]
enum RailField {
    Nominal,
    Min,
    Max,
    MaxCurrent,
}

impl RailField {
    const ALL: [RailField; 4] = [
        RailField::Nominal,
        RailField::Min,
        RailField::Max,
        RailField::MaxCurrent,
    ];

    fn of(word: &str) -> Option<RailField> {
        RailField::ALL
            .into_iter()
            .find(|field| field.word() == word)
    }

    fn word(self) -> &'static str {
        match self {
            RailField::Nominal => "nominal",
            RailField::Min => "min",
            RailField::Max => "max",
            RailField::MaxCurrent => "max_current",
        }
    }

    fn of_rail(self, rail: &Rail) -> &Quantity {
        match self {
            RailField::Nominal => &rail.nominal,
            RailField::Min => &rail.min,
            RailField::Max => &rail.max,
            RailField::MaxCurrent => &rail.max_current,
        }
    }
}

impl Limit {
    /// The binding of limit kind `kind` to this limit.
    fn binding(&self, kind: &Name) -> LimitLookup {
        let path = format!("limit.{}", self.name.as_str());
        LimitLookup::Bound(LimitBinding {
            kind: kind.clone(),
            min: self.min.clone(),
            max: self.max.clone(),
            origin: format!("{path}.max"),
            min_origin: self.min.as_ref().map(|_| format!("{path}.min")),
        })
    }
}

impl Rail {
    /// The binding that `feeds` gives a role on this rail for one limit kind.
    fn binding(&self, kind: &Name) -> LimitLookup {
        let path = format!("rail.{}", self.name.as_str());
        match kind.as_str() {
            FEEDS_VOLTAGE => LimitLookup::Bound(LimitBinding {
                kind: kind.clone(),
                min: Some(self.min.clone()),
                max: self.max.clone(),
                origin: format!("{path}.max"),
                min_origin: Some(format!("{path}.min")),
            }),
            FEEDS_CURRENT => LimitLookup::Bound(LimitBinding {
                kind: kind.clone(),
                min: None,
                max: self.max_current.clone(),
                origin: format!("{path}.max_current"),
                min_origin: None,
            }),
            _ => LimitLookup::Unbound,
        }
    }
}
