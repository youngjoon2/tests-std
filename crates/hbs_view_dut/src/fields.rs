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
    pub(super) local_quantity: Option<ByteRange>,
    pub(super) quantity: Quantity,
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
            rows: limit_rows(profile, leaf),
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
            let local_quantity = local
                .and_then(|t| t.get(key))
                .filter(|e| matches!(e.value.kind, TreeKind::Text(_)) && origin.is_none())
                .map(|e| e.value.range);
            rows.push(ProfileField {
                path: format!("{prefix}.{key}").into(),
                value: q.to_string().into(),
                inherited_from: origin.map(|name| name.to_owned().into()),
                local_quantity,
                quantity: q.clone(),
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

#[cfg(test)]
#[path = "../tests/fields/limits.rs"]
mod tests;
