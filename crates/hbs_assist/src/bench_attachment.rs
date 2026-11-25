//! Explicit projection of one selected bench device. Only its declared driver
//! is editable. Its identity, transport, bus address, settings and wiring never
//! enter the copy. Merging maps the driver token back to the original bytes.
use crate::proposal::ReviewRefusal;
use hbs_schema::{Tree, TreeEntry, TreeKind, TypeName};
use hbs_text::{ByteRange, Patch, TextDocument};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct BenchAttachment {
    pub original: Arc<TextDocument>,
    pub copy: Arc<TextDocument>,
    driver: ByteRange,
}

fn entry<'a>(tree: &'a Tree, device: &str) -> Result<&'a TreeEntry, ReviewRefusal> {
    let TreeKind::Table(devices) = &tree
        .root
        .get("device")
        .ok_or(ReviewRefusal::RedactedBench)?
        .value
        .kind
    else {
        return Err(ReviewRefusal::RedactedBench);
    };
    let TreeKind::Table(selected) = &devices
        .get(device)
        .ok_or(ReviewRefusal::RedactedBench)?
        .value
        .kind
    else {
        return Err(ReviewRefusal::RedactedBench);
    };
    selected.get("driver").ok_or(ReviewRefusal::RedactedBench)
}
fn driver_text(entry: &TreeEntry) -> Result<&str, ReviewRefusal> {
    match &entry.value.kind {
        TreeKind::Text(s) if TypeName::new(s).is_some() => Ok(s),
        _ => Err(ReviewRefusal::RedactedBench),
    }
}
impl BenchAttachment {
    pub fn selected(original: Arc<TextDocument>, device: &str) -> Result<Self, ReviewRefusal> {
        let tree = hbs_files::parse_toml(original.as_bytes()).map_err(ReviewRefusal::Toml)?;
        let driver = entry(&tree, device)?;
        let name = driver_text(driver)?;
        let source = format!("[device.selected]\ndriver = \"{name}\"\n");
        let copy =
            TextDocument::parse(source.as_bytes()).map_err(|_| ReviewRefusal::InvalidRange)?;
        Ok(Self {
            original,
            copy: Arc::new(copy),
            driver: driver.value.range,
        })
    }

    pub(super) fn merge(&self, candidate: &TextDocument) -> Result<Vec<Patch>, ReviewRefusal> {
        let tree = hbs_files::parse_toml(candidate.as_bytes()).map_err(ReviewRefusal::Toml)?;
        let driver = entry(&tree, "selected")?;
        driver_text(driver)?;
        let source = candidate
            .text(driver.value.range)
            .ok_or(ReviewRefusal::InvalidRange)?;
        // Every proposed byte outside the one allowed token must still match
        // the projected copy. This includes unknown tables, comments and identity.
        let clean = hbs_files::parse_toml(self.copy.as_bytes()).map_err(ReviewRefusal::Toml)?;
        let initial = entry(&clean, "selected")?.value.range;
        if self.copy.as_bytes().get(..initial.start)
            != candidate.as_bytes().get(..driver.value.range.start)
            || self.copy.as_bytes().get(initial.end..)
                != candidate.as_bytes().get(driver.value.range.end..)
        {
            return Err(ReviewRefusal::RedactedBench);
        }
        Ok(vec![Patch {
            range: self.driver,
            text: source.into(),
        }])
    }
}

/// The keys of `original` a copy of `device` leaves out (FR-UXB-32), in file order: the keys of
/// the bench's root but `device`, the other devices as `device.<name>`, and the device's own
/// keys but `driver` as `device.<device>.<key>` (its identity, transport, address, settings).
pub fn hidden_fields(original: &TextDocument, device: &str) -> Result<Vec<String>, ReviewRefusal> {
    let tree = hbs_files::parse_toml(original.as_bytes()).map_err(ReviewRefusal::Toml)?;
    let mut hidden = Vec::new();
    for entry in &tree.root.entries {
        if entry.key != "device" {
            hidden.push(entry.key.clone());
            continue;
        }
        let TreeKind::Table(devices) = &entry.value.kind else {
            return Err(ReviewRefusal::RedactedBench);
        };
        for other in &devices.entries {
            if other.key != device {
                hidden.push(format!("device.{}", other.key));
                continue;
            }
            let TreeKind::Table(keys) = &other.value.kind else {
                return Err(ReviewRefusal::RedactedBench);
            };
            hidden.extend(
                keys.entries
                    .iter()
                    .filter(|k| k.key != "driver")
                    .map(|k| format!("device.{device}.{}", k.key)),
            );
        }
    }
    Ok(hidden)
}

/// Only declared device keys are offered for explicit attachment.
pub fn devices(document: &TextDocument) -> Result<Vec<String>, ReviewRefusal> {
    let tree = hbs_files::parse_toml(document.as_bytes()).map_err(ReviewRefusal::Toml)?;
    let Some(devices) = tree.root.get("device") else {
        return Ok(Vec::new());
    };
    let TreeKind::Table(table) = &devices.value.kind else {
        return Err(ReviewRefusal::RedactedBench);
    };
    Ok(table
        .entries
        .iter()
        .map(|entry| entry.key.clone())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// FR-UXB-32: the chip names what the copy of a bench device leaves out. Catches a list
    /// that drops the device's address and serial, the other devices or the wiring.
    #[test]
    fn a_bench_copy_names_every_key_it_leaves_out() {
        let bench = TextDocument::parse(
            b"schema = 1\n[device.psu]\ndriver = \"std.scpi\"\naddress = \"tcp:192.0.2.10:5025\"\nserial = \"EXAMPLE0001\"\n[device.dmm]\ndriver = \"std.scpi\"\n[wiring]\nmain = \"psu/output/1\"\n",
        )
        .unwrap();
        assert_eq!(
            hidden_fields(&bench, "psu").unwrap(),
            [
                "schema",
                "device.psu.address",
                "device.psu.serial",
                "device.dmm",
                "wiring"
            ]
        );
    }
}
