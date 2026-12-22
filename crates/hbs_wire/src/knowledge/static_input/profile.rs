use super::*;
use hbs_bench as bench;
use hbs_schema::Spanned;
use hbs_text::ByteRange;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProfileBindings {
    links: Vec<RoleLinks>,
    safe_order: Option<Vec<String>>,
    allow_unguarded: Vec<(String, Option<String>, String)>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RoleLinks {
    role: String,
    feeds: Option<String>,
    switches: Option<String>,
    limits: Vec<(String, String)>,
    safe: Option<(String, usize, usize)>,
}
impl ProfileBindings {
    pub(super) fn capture(p: &bench::DutProfile) -> Self {
        Self {
            links: p
                .roles
                .iter()
                .map(|r| RoleLinks {
                    role: r.name.as_str().into(),
                    feeds: raw_name(&r.feeds),
                    switches: raw_name(&r.switches),
                    limits: r
                        .limits
                        .iter()
                        .map(|l| (l.kind.as_str().into(), l.limit.as_str().into()))
                        .collect(),
                    safe: r
                        .safe
                        .as_ref()
                        .map(|s| (s.value.as_str().into(), s.range.start, s.range.end)),
                })
                .collect(),
            safe_order: p.safe_order.as_deref().map(raw_names),
            allow_unguarded: p
                .allow_unguarded
                .iter()
                .map(|a| {
                    (
                        a.role.as_str().into(),
                        raw_name(&a.vendor),
                        a.verb.as_str().into(),
                    )
                })
                .collect(),
        }
    }
    pub(super) fn restore(&self, s: &Snapshot, u: &UnitTable) -> Result<bench::DutProfile> {
        let mut links = BTreeMap::new();
        for l in &self.links {
            if links.insert(&l.role, l).is_some() {
                return Err(format!("Duplicate role bindings: {}", l.role));
            }
        }
        let mut p = bench::DutProfile {
            name: name(s.selected_profile.as_deref().ok_or("Profile name absent")?)?,
            features: vec![],
            rails: vec![],
            roles: vec![],
            limits: vec![],
            vars: vec![],
            safe_order: self.safe_order.as_deref().map(names).transpose()?,
            allow_unguarded: self
                .allow_unguarded
                .iter()
                .map(|(r, v, a)| {
                    Ok(bench::UnguardedRef {
                        role: name(r)?,
                        vendor: opt_name(v)?,
                        verb: name(a)?,
                    })
                })
                .collect::<Result<_>>()?,
            extends: None,
            sim: None,
            procedures: None,
            identify: vec![],
            images: vec![],
            inherited: vec![],
            pause_limit: None,
            idle_limit: None,
            command_sets: vec![],
        };
        for entry in &s.entries {
            match entry {
                Entry::Role {
                    name: n,
                    device_type,
                    needs,
                    ..
                } => {
                    let link = links
                        .remove(n)
                        .ok_or_else(|| format!("Role bindings absent: {n}"))?;
                    let safe = link
                        .safe
                        .as_ref()
                        .map(|(word, start, end)| {
                            if end < start {
                                return Err(String::from("Invalid safe position range"));
                            }
                            Ok(Spanned {
                                value: name(word)?,
                                range: ByteRange {
                                    start: *start,
                                    end: *end,
                                },
                            })
                        })
                        .transpose()?;
                    p.roles.push(bench::Role {
                        name: name(n)?,
                        type_name: tyname(device_type)?,
                        needs: names(needs)?,
                        feeds: opt_name(&link.feeds)?,
                        switches: opt_name(&link.switches)?,
                        limits: link
                            .limits
                            .iter()
                            .map(|(k, l)| {
                                Ok(bench::RoleLimit {
                                    kind: name(k)?,
                                    limit: name(l)?,
                                })
                            })
                            .collect::<Result<_>>()?,
                        safe,
                        flash_regions: vec![],
                        target: None,
                        aliases: vec![],
                    });
                }
                Entry::Feature { name: n } => p.features.push(name(n)?),
                Entry::Rail {
                    name: n,
                    nominal,
                    minimum,
                    maximum,
                    max_current,
                } => p.rails.push(bench::Rail {
                    name: name(n)?,
                    nominal: quantity(nominal, u)?,
                    min: quantity(minimum, u)?,
                    max: quantity(maximum, u)?,
                    max_current: quantity(max_current, u)?,
                }),
                Entry::Limit {
                    name: n,
                    minimum,
                    maximum,
                } => p.limits.push(bench::Limit {
                    name: name(n)?,
                    min: minimum.as_deref().map(|s| quantity(s, u)).transpose()?,
                    max: quantity(maximum, u)?,
                }),
                Entry::Variable { name: n, value } => {
                    let value = match value.restore(u)? {
                        Value::Quantity(v) => bench::VarValue::Quantity(v),
                        Value::Int(v) => bench::VarValue::Int(v),
                        Value::Bool(v) => bench::VarValue::Bool(v),
                        Value::Text(v) => bench::VarValue::Text(v),
                        _ => return Err(format!("Invalid variable: {n}")),
                    };
                    p.vars.push(bench::Var {
                        name: name(n)?,
                        value,
                    });
                }
                _ => {}
            }
        }
        if !links.is_empty() {
            return Err("Role binding has no matching declaration".into());
        }
        Ok(p)
    }
}
