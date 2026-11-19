//! The stage-1 subset of a DUT profile (`*.dut.toml`) and the limits its roles are bound to.

use hbs_schema::{Name, Quantity, Spanned, TypeName};

/// The limit kind that `feeds` binds to the rail's voltage range (design 14: "전압과 전류
/// 한계를 vbat에 묶는다").
const FEEDS_VOLTAGE: &str = "voltage";

/// The limit kind that `feeds` binds to the rail's maximum current.
const FEEDS_CURRENT: &str = "current";

/// One DUT profile, the stage-1 subset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutProfile {
    pub name: Name,
    /// The simulation model's path as written, relative to the profile's folder, with the
    /// range of the value in the profile. `None` when the profile names no model.
    pub sim: Option<Spanned<String>>,
    /// In file order.
    pub rails: Vec<Rail>,
    /// In file order.
    pub roles: Vec<Role>,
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
}

/// The limit one role has for one limit kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitBinding {
    pub kind: Name,
    /// Advisory: a value below it is allowed and noted.
    pub min: Option<Quantity>,
    pub max: Quantity,
    /// The profile path that set the maximum (`rail.vbat.max`).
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

impl DutProfile {
    /// The limit of kind `kind` that role `role` is bound to.
    ///
    /// A role is bound only through `feeds`: limit kind `voltage` to the rail's `min` and
    /// `max`, limit kind `current` to its `max_current`. Every other kind is unbound; nothing
    /// is defaulted. A `feeds` that names no rail of this profile binds nothing (a decoded
    /// profile never has one: `rail-unknown`).
    pub fn limit(&self, role: &Name, kind: &Name) -> LimitLookup {
        let Some(found) = self.roles.iter().find(|candidate| candidate.name == *role) else {
            return LimitLookup::NoSuchRole;
        };
        let Some(feeds) = &found.feeds else {
            return LimitLookup::Unbound;
        };
        match self.rails.iter().find(|rail| rail.name == *feeds) {
            Some(rail) => rail.binding(kind),
            None => LimitLookup::Unbound,
        }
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
