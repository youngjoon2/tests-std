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
    ) -> Result<(Tree, DutProfile), String> {
        hbs_files::check_input_limits(bytes, hbs_files::InputClass::DutLayer.limits())
            .map_err(|e| format!("DUT 입력 한도 · {e:?}"))?;
        let leaf_name =
            hbs_files::profile_name_of(path).map_err(|e| format!("DUT 파일 이름 · {e:?}"))?;
        let tree = hbs_files::parse_toml(bytes).map_err(|e| format!("DUT TOML · {e:?}"))?;
        let leaf = decode_dut_layer(&tree, units, Some(&leaf_name));
        let mut layers = vec![
            leaf.value
                .ok_or_else(|| format!("DUT 프로필 · {:?}", leaf.diagnostics))?,
        ];
        if let Some(parent) = layers[0].extends() {
            let file = hbs_files::profile_beside(path, &parent.value);
            let mut reader = self.files.reader();
            let chain = reader.chain(&file);
            let learned = reader.learned();
            self.files.learn(0, learned);
            let parents = chain
                .as_ref()
                .as_ref()
                .map_err(|e| format!("DUT 사슬 · {e:?}"))?;
            if parents.files.len() >= hbs_files::PROFILE_CHAIN_MAX {
                return Err("DUT 사슬 길이 초과".into());
            }
            for file in &parents.files {
                let name = hbs_files::profile_name_of(&file.path)
                    .map_err(|e| format!("상속 파일 이름 · {e:?}"))?;
                if name == leaf_name {
                    return Err(format!("DUT 상속 순환 · {leaf_name}"));
                }
                let input =
                    hbs_files::parse_toml(&file.bytes).map_err(|e| format!("상속 TOML · {e:?}"))?;
                let layer = decode_dut_layer(&input, units, Some(&name));
                layers.push(
                    layer.value.ok_or_else(|| {
                        format!("{} · {:?}", file.path.display(), layer.diagnostics)
                    })?,
                );
            }
        }
        let resolved = resolve_profile(&layers);
        Ok((
            tree,
            resolved
                .value
                .ok_or_else(|| format!("DUT 상속 · {:?}", resolved.diagnostics))?,
        ))
    }
}
