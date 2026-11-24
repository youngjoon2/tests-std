//! Resolve the editable leaf with the current saved ancestors, enforcing the same chain
//! length, file-name and cycle contracts as the engine. No equipment access.
use hbs_bench::{DutProfile, decode_dut_layer, resolve_profile};
use hbs_schema::{Tree, UnitTable};
use std::path::Path;
pub struct DutDocumentReader {
    files: crate::beside::Beside,
}
impl Default for DutDocumentReader {
    fn default() -> Self {
        Self {
            files: crate::beside::Beside::new(0),
        }
    }
}
impl DutDocumentReader {
    /// Resolve both the working and saved leaf against the same snapshots of their parents.
    pub fn resolve(
        &mut self,
        path: &Path,
        bytes: &[u8],
        units: &UnitTable,
        lang: crate::Language,
    ) -> Result<(Tree, DutProfile), String> {
        let details = |ds: &[hbs_schema::Diagnostic]| {
            ds.iter()
                .map(|d| d.message_in(lang))
                .collect::<Vec<_>>()
                .join(" · ")
        };
        hbs_files::check_input_limits(bytes, hbs_files::InputClass::DutLayer.limits())
            .map_err(|e| e.message_in(lang))?;
        let leaf_name = hbs_files::profile_name_of(path).map_err(|e| e.message_in(lang))?;
        let tree = hbs_files::parse_toml(bytes).map_err(|e| e.message_in(lang))?;
        let leaf = decode_dut_layer(&tree, units, Some(&leaf_name));
        let mut layers = vec![leaf.value.ok_or_else(|| details(&leaf.diagnostics))?];
        if let Some(parent) = layers[0].extends() {
            let file = hbs_files::profile_beside(path, &parent.value);
            let mut reader = self.files.reader();
            let chain = reader.chain(&file);
            let learned = reader.learned();
            self.files.learn(0, learned);
            let parents = chain.as_ref().as_ref().map_err(|e| e.message_in(lang))?;
            if parents.files.len() >= hbs_files::PROFILE_CHAIN_MAX {
                return Err(lang
                    .label("DUT profile chain too long", "DUT 사슬 길이 초과")
                    .into());
            }
            for file in &parents.files {
                let name =
                    hbs_files::profile_name_of(&file.path).map_err(|e| e.message_in(lang))?;
                if name == leaf_name {
                    return Err(hbs_schema::human_format!(
                        lang,
                        "DUT inheritance cycle · {leaf_name}",
                        "DUT 상속 순환 · {leaf_name}"
                    ));
                }
                let input = hbs_files::parse_toml(&file.bytes).map_err(|e| e.message_in(lang))?;
                let layer = decode_dut_layer(&input, units, Some(&name));
                layers.push(layer.value.ok_or_else(|| {
                    format!("{} · {}", file.path.display(), details(&layer.diagnostics))
                })?);
            }
        }
        let resolved = resolve_profile(&layers);
        Ok((
            tree,
            resolved
                .value
                .ok_or_else(|| details(&resolved.diagnostics))?,
        ))
    }
}
