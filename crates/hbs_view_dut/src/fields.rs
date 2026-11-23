use gpui::SharedString;
use hbs_bench::DutProfile;
use hbs_schema::{Quantity, Tree, TreeKind, TreeTable};
use hbs_text::{ByteRange, Revision};
use hbs_workspace::DocumentId;
use std::collections::HashMap;

pub struct ProfileFields {
    pub document: DocumentId,
    pub revision: Revision,
    pub rows: Vec<ProfileField>,
}
pub struct ProfileField {
    pub path: SharedString,
    pub value: SharedString,
    pub inherited_from: Option<SharedString>,
    pub(super) local_value: Option<ByteRange>,
    pub(super) kind: FieldKind,
}
#[derive(Clone)]
pub(super) enum FieldKind {
    Quantity(Quantity),
    TypeName,
    Name,
    Display,
}

fn table<'a>(parent: &'a TreeTable, key: &str) -> Option<&'a TreeTable> {
    match &parent.get(key)?.value.kind {
        TreeKind::Table(t) => Some(t),
        _ => None,
    }
}
impl ProfileFields {
    /// Projects resolved limits and their defining layers. Call on the executor that prepared the profile.
    pub fn limits(
        document: DocumentId,
        revision: Revision,
        profile: &DutProfile,
        leaf: &Tree,
    ) -> Self {
        Self {
            document,
            revision,
            rows: {
                let mut rows = limit_rows(profile, leaf);
                role_rows(&mut rows, profile, leaf);
                rows
            },
        }
    }
}

fn limit_rows(profile: &DutProfile, leaf: &Tree) -> Vec<ProfileField> {
    let inherited: HashMap<_, _> = profile
        .inherited
        .iter()
        .map(|i| (i.path.as_str(), i.from.as_str()))
        .collect();
    let mut rows = Vec::new();
    let mut group = |kind: &str, name: &str, fields: &[(&str, &Quantity)]| {
        let prefix = format!("{kind}.{name}");
        let origin = inherited.get(prefix.as_str()).copied();
        let local = table(&leaf.root, kind).and_then(|t| table(t, name));
        for &(key, q) in fields {
            let local_value = local
                .and_then(|t| t.get(key))
                .filter(|e| matches!(e.value.kind, TreeKind::Text(_)) && origin.is_none())
                .map(|e| e.value.range);
            rows.push(ProfileField {
                path: format!("{prefix}.{key}").into(),
                value: q.to_string().into(),
                inherited_from: origin.map(|name| name.to_owned().into()),
                local_value,
                kind: FieldKind::Quantity(q.clone()),
            });
        }
    };
    for rail in &profile.rails {
        group(
            "rail",
            rail.name.as_str(),
            &[
                ("nominal", &rail.nominal),
                ("min", &rail.min),
                ("max", &rail.max),
                ("max_current", &rail.max_current),
            ],
        );
    }
    for limit in &profile.limits {
        if let Some(min) = &limit.min {
            group("limit", limit.name.as_str(), &[("min", min)]);
        }
        group("limit", limit.name.as_str(), &[("max", &limit.max)]);
    }
    rows
}

fn role_rows(rows: &mut Vec<ProfileField>, profile: &DutProfile, leaf: &Tree) {
    let origins: HashMap<_, _> = profile
        .inherited
        .iter()
        .map(|i| (i.path.as_str(), i.from.as_str()))
        .collect();
    for role in &profile.roles {
        let name = role.name.as_str();
        let prefix = format!("role.{name}");
        let origin = origins.get(prefix.as_str()).copied();
        let local = table(&leaf.root, "role").and_then(|roles| table(roles, name));
        let mut add =
            |key: &str, value: String, kind: FieldKind, entry: Option<&hbs_schema::TreeEntry>| {
                rows.push(ProfileField {
                    path: format!("{prefix}.{key}").into(),
                    value: value.into(),
                    inherited_from: origin.map(|n| n.to_owned().into()),
                    local_value: entry
                        .filter(|e| origin.is_none() && matches!(e.value.kind, TreeKind::Text(_)))
                        .map(|e| e.value.range),
                    kind,
                });
            };
        add(
            "type",
            role.type_name.as_str().into(),
            FieldKind::TypeName,
            local.and_then(|t| t.get("type")),
        );
        for (key, v) in [
            ("feeds", role.feeds.as_ref()),
            ("switches", role.switches.as_ref()),
            ("safe", role.safe.as_ref().map(|v| &v.value)),
        ] {
            if let Some(v) = v {
                add(
                    key,
                    v.as_str().into(),
                    FieldKind::Name,
                    local.and_then(|t| t.get(key)),
                );
            }
        }
        if !role.needs.is_empty() {
            add(
                "needs",
                role.needs
                    .iter()
                    .map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                FieldKind::Display,
                None,
            );
        }
        for binding in &role.limits {
            let kind = binding.kind.as_str();
            add(
                &format!("limits.{kind}"),
                binding.limit.as_str().into(),
                FieldKind::Name,
                local
                    .and_then(|t| table(t, "limits"))
                    .and_then(|t| t.get(kind)),
            );
        }
        if !role.flash_regions.is_empty() {
            add(
                "flash_regions",
                role.flash_regions
                    .iter()
                    .map(|r| format!("{:#x}..={:#x}", r.first, r.last))
                    .collect::<Vec<_>>()
                    .join(", "),
                FieldKind::Display,
                None,
            );
        }
    }
}

#[cfg(test)]
#[path = "../tests/fields/limits.rs"]
mod tests;
