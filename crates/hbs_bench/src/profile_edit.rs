//! Contract 23. Check the semantic paths a reviewed DUT profile edit touches.
//! Both trees must come from the exact snapshots supplied. An unavailable
//! span is a refusal, including for a proposed delete or key rename.
use hbs_schema::{Tree, TreeEntry, TreeKind, TreeTable};
use hbs_text::ByteRange;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileKeyChange {
    pub path: Vec<String>,
    pub before: Option<ByteRange>,
    pub after: Option<ByteRange>,
    pub permitted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileEditError {
    InvalidSpan,
    AmbiguousPath,
}

struct Field<'a> {
    key: &'a [u8],
    value: Option<&'a [u8]>,
    range: ByteRange,
}

pub fn profile_edit(
    before: (&Tree, &[u8]),
    after: (&Tree, &[u8]),
) -> Result<Vec<ProfileKeyChange>, ProfileEditError> {
    let old = fields(before)?;
    let new = fields(after)?;
    let paths: BTreeSet<_> = old.keys().chain(new.keys()).collect();
    let mut changes = Vec::new();
    for path in paths {
        let left = old.get(path);
        let right = new.get(path);
        if let (Some(left), Some(right)) = (left, right)
            && left.key == right.key
            && left.value == right.value
        {
            continue;
        }
        let permitted = match path.as_slice() {
            [key] if key == "features" => true,
            [table] if table == "var" => left
                .into_iter()
                .chain(right)
                .all(|field| field.value.is_none()),
            [table, _] if table == "var" => left
                .into_iter()
                .chain(right)
                .all(|field| field.value.is_some()),
            _ => false,
        };
        changes.push(ProfileKeyChange {
            path: path.clone(),
            before: left.map(|field| field.range),
            after: right.map(|field| field.range),
            permitted,
        });
    }
    Ok(changes)
}

fn fields<'a>(
    (tree, bytes): (&Tree, &'a [u8]),
) -> Result<BTreeMap<Vec<String>, Field<'a>>, ProfileEditError> {
    let mut fields = BTreeMap::new();
    collect(&tree.root, bytes, &mut Vec::new(), &mut fields)?;
    Ok(fields)
}

fn collect<'a>(
    table: &TreeTable,
    bytes: &'a [u8],
    path: &mut Vec<String>,
    fields: &mut BTreeMap<Vec<String>, Field<'a>>,
) -> Result<(), ProfileEditError> {
    for entry in &table.entries {
        path.push(entry.key.clone());
        let field = field(entry, bytes)?;
        if fields.insert(path.clone(), field).is_some() {
            return Err(ProfileEditError::AmbiguousPath);
        }
        if let TreeKind::Table(child) = &entry.value.kind {
            collect(child, bytes, path, fields)?;
        } else if let TreeKind::Array(items) = &entry.value.kind
            && items.first().is_some_and(|item| {
                item.range == entry.value.range && matches!(item.kind, TreeKind::Table(_))
            })
        {
            for (index, item) in items.iter().enumerate() {
                if let TreeKind::Table(child) = &item.kind {
                    path.push(format!("[{index}]"));
                    collect(child, bytes, path, fields)?;
                    path.pop();
                }
            }
        }
        path.pop();
    }
    Ok(())
}
fn field<'a>(entry: &TreeEntry, bytes: &'a [u8]) -> Result<Field<'a>, ProfileEditError> {
    let key = bytes
        .get(entry.key_range.start..entry.key_range.end)
        .ok_or(ProfileEditError::InvalidSpan)?;
    let range = entry.value.range;
    let written = bytes
        .get(range.start..range.end)
        .ok_or(ProfileEditError::InvalidSpan)?;
    let value = (!matches!(entry.value.kind, TreeKind::Table(_))).then_some(written);
    Ok(Field { key, value, range })
}
