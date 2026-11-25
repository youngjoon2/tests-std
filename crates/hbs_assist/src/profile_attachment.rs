//! The agent sees only editable profile values. Private tables, unknown keys and comments
//! have no representation in the copy. Acceptance maps semantic changes into the original.
use crate::proposal::ReviewRefusal;
use hbs_files::{
    TomlScalar, basic_string, parse_toml, patch_append_table, patch_insert_key, patch_remove_key,
};
use hbs_schema::{Tree, TreeEntry, TreeKind, TreeValue};
use hbs_text::{Patch, TextBuffer, TextDocument, changed_lines};
use std::sync::Arc;

const MARKER: &str = "# [redacted]\n";

#[derive(Clone, Debug)]
pub struct ProfileAttachment {
    pub original: Arc<TextDocument>,
    pub copy: Arc<TextDocument>,
}
fn value_text(value: &TreeValue) -> Result<String, ReviewRefusal> {
    Ok(match &value.kind {
        TreeKind::Text(v) => basic_string(v),
        TreeKind::Integer(v) => v.to_string(),
        TreeKind::Bool(v) => v.to_string(),
        TreeKind::Other { raw } => raw.clone(),
        TreeKind::Array(items) => format!(
            "[{}]",
            items
                .iter()
                .map(value_text)
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        ),
        TreeKind::Table(_) => return Err(ReviewRefusal::RedactedProfile),
    })
}
fn field(source: &mut String, entry: &TreeEntry) -> Result<(), ReviewRefusal> {
    source.push_str(&basic_string(&entry.key));
    source.push_str(" = ");
    source.push_str(&value_text(&entry.value)?);
    source.push('\n');
    Ok(())
}
fn lookup<'a>(tree: &'a Tree, path: &[&str]) -> Option<&'a TreeEntry> {
    let (key, tables) = path.split_last()?;
    let mut here = &tree.root;
    for name in tables {
        let TreeKind::Table(table) = &here.get(name)?.value.kind else {
            return None;
        };
        here = table;
    }
    here.get(key)
}
/// The keys of `original` the copy leaves out (FR-UXB-32): every key of the profile's root but
/// `features` and `var`, in file order. The copy has those two and nothing else; the chip of the
/// attachment names the rest, so the panel shows what was hidden.
pub fn hidden_fields(original: &TextDocument) -> Result<Vec<String>, ReviewRefusal> {
    let tree = parse_toml(original.as_bytes()).map_err(ReviewRefusal::Toml)?;
    Ok(tree
        .root
        .entries
        .iter()
        .filter(|e| e.key != "features" && e.key != "var")
        .map(|e| e.key.clone())
        .collect())
}
impl ProfileAttachment {
    pub fn new(original: Arc<TextDocument>) -> Result<Self, ReviewRefusal> {
        let tree = parse_toml(original.as_bytes()).map_err(ReviewRefusal::Toml)?;
        let mut source = String::from(MARKER);
        if let Some(features) = tree.root.get("features") {
            field(&mut source, features)?;
        }
        source.push_str("[var]\n");
        if let Some(entry) = tree.root.get("var") {
            let TreeKind::Table(vars) = &entry.value.kind else {
                return Err(ReviewRefusal::RedactedProfile);
            };
            for var in &vars.entries {
                field(&mut source, var)?;
            }
        }
        let copy =
            TextDocument::parse(source.as_bytes()).map_err(|_| ReviewRefusal::InvalidRange)?;
        Ok(Self {
            original,
            copy: Arc::new(copy),
        })
    }
    pub(crate) fn merge(&self, candidate: &TextDocument) -> Result<Vec<Patch>, ReviewRefusal> {
        if !candidate.as_bytes().starts_with(MARKER.as_bytes()) {
            return Err(ReviewRefusal::RedactedProfile);
        }
        let base = parse_toml(self.copy.as_bytes()).map_err(ReviewRefusal::Toml)?;
        let proposed = parse_toml(candidate.as_bytes()).map_err(ReviewRefusal::Toml)?;
        if !matches!(
            proposed.root.get("var").map(|v| &v.value.kind),
            Some(TreeKind::Table(_))
        ) {
            return Err(ReviewRefusal::RedactedProfile);
        }
        let changes = hbs_bench::profile_edit(
            (&base, self.copy.as_bytes()),
            (&proposed, candidate.as_bytes()),
        )
        .map_err(ReviewRefusal::Profile)?;
        if let Some(change) = changes.iter().find(|c| !c.permitted) {
            return Err(ReviewRefusal::ProtectedKey(change.path.clone()));
        }
        if changes.is_empty() && candidate.as_bytes() != self.copy.as_bytes() {
            return Err(ReviewRefusal::RedactedProfile);
        }
        let mut buffer = TextBuffer::new((*self.original).clone());
        for change in changes {
            let path: Vec<_> = change.path.iter().map(String::as_str).collect();
            let Some((key, table)) = path.split_last() else {
                return Err(ReviewRefusal::InvalidRange);
            };
            let mut doc = buffer.snapshot();
            let mut tree = parse_toml(doc.as_bytes()).map_err(ReviewRefusal::Toml)?;
            if table == ["var"] && tree.root.get("var").is_none() {
                let header = patch_append_table(doc.as_bytes(), &tree, table, &[])
                    .map_err(|_| ReviewRefusal::RedactedProfile)?;
                buffer.apply(&[header]).map_err(ReviewRefusal::Patch)?;
                doc = buffer.snapshot();
                tree = parse_toml(doc.as_bytes()).map_err(ReviewRefusal::Toml)?;
            }
            if lookup(&tree, &path).is_none() && lookup(&proposed, &path).is_some() {
                // Let the TOML editor locate the insertion. The temporary token exists
                // only in this private buffer until the candidate token replaces it below.
                let anchor =
                    patch_insert_key(doc.as_bytes(), &tree, table, key, &TomlScalar::Bool(false))
                        .map_err(|_| ReviewRefusal::RedactedProfile)?;
                buffer.apply(&[anchor]).map_err(ReviewRefusal::Patch)?;
                doc = buffer.snapshot();
                tree = parse_toml(doc.as_bytes()).map_err(ReviewRefusal::Toml)?;
            }
            let patch = match (lookup(&tree, &path), lookup(&proposed, &path)) {
                (Some(old), Some(new)) => Patch {
                    range: old.value.range,
                    text: candidate
                        .text(new.value.range)
                        .ok_or(ReviewRefusal::InvalidRange)?
                        .into(),
                },
                (Some(_), None) => patch_remove_key(doc.as_bytes(), &tree, &path)
                    .map_err(|_| ReviewRefusal::RedactedProfile)?,
                (None, _) => return Err(ReviewRefusal::InvalidRange),
            };
            buffer.apply(&[patch]).map_err(ReviewRefusal::Patch)?;
        }
        let target = buffer.snapshot();
        let before = parse_toml(self.original.as_bytes()).map_err(ReviewRefusal::Toml)?;
        let after = parse_toml(target.as_bytes()).map_err(ReviewRefusal::Toml)?;
        let actual = hbs_bench::profile_edit(
            (&before, self.original.as_bytes()),
            (&after, target.as_bytes()),
        )
        .map_err(ReviewRefusal::Profile)?;
        if let Some(denied) = actual.into_iter().find(|c| !c.permitted) {
            return Err(ReviewRefusal::ProtectedKey(denied.path));
        }
        changed_lines(&self.original, &target)
            .map_err(ReviewRefusal::Comparison)?
            .into_iter()
            .map(|c| c.patch(&target).ok_or(ReviewRefusal::InvalidRange))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// FR-UXB-32: the chip names what the copy of a DUT profile leaves out. Catches a list that
    /// drops a table the copy does not carry, or that names `features` or `var`, which it does.
    #[test]
    fn a_profile_copy_names_every_key_it_leaves_out() {
        let profile = TextDocument::parse(
            b"schema = 1\nname = \"example\"\nfeatures = [\"sleep\"]\n[var]\nlevel = 3\n[role.main]\ntype = \"supply\"\n[identify]\nread = \"serial\"\n",
        )
        .unwrap();
        assert_eq!(
            hidden_fields(&profile).unwrap(),
            ["schema", "name", "role", "identify"]
        );
    }
}
