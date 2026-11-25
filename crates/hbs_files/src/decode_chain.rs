//! Shared decoding of the already read, leaf-first profile chain (S3-CX c).

use std::path::PathBuf;

use hbs_bench::{DutProfile, decode_dut_layer, resolve_profile};
use hbs_schema::{Diagnostic, Spanned, UnitTable};

use crate::{ChainError, ProfileChain, profile_name_of};

/// Findings of one file, including files without findings, in the input chain's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileLayerFindings {
    pub path: PathBuf,
    pub name: String,
    pub diagnostics: Vec<Diagnostic>,
    /// The `procedures` value this layer writes, with its range in this file; `None` when it
    /// writes none or the layer did not decode (judgment D-22: the procedure files of a chain
    /// merge by group name, so the caller reads every layer's).
    pub procedures: Option<Spanned<String>>,
}

/// A profile, when every layer and the resolution succeeded, and every file's findings.
/// Warnings do not remove the profile. Resolution findings belong to the leaf.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedProfileChain {
    pub profile: Option<DutProfile>,
    pub layers: Vec<ProfileLayerFindings>,
}

/// A malformed caller-built chain. `read_profile_chain` never yields an empty chain or a
/// file with an invalid name, invalid UTF-8 or invalid TOML.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileDecodeError {
    EmptyChain,
    File(ChainError),
}

/// Decodes all layers even after a layer has failed. A resolution is attempted only when
/// every layer decoded; its findings are appended to the leaf's findings. No file is read
/// again, and no digest or path is recomputed. See `hbs_files.md` 37.
pub fn decode_profile_chain(
    chain: &ProfileChain,
    units: &UnitTable,
) -> Result<DecodedProfileChain, ProfileDecodeError> {
    if chain.files.is_empty() {
        return Err(ProfileDecodeError::EmptyChain);
    }
    let mut layers = Vec::with_capacity(chain.files.len());
    let mut decoded = Vec::with_capacity(chain.files.len());
    for file in &chain.files {
        let name = profile_name_of(&file.path)
            .map_err(|error| ProfileDecodeError::File(ChainError::Input(error)))?;
        let tree = crate::chain::tree_of(file).map_err(ProfileDecodeError::File)?;
        let layer = decode_dut_layer(&tree, units, Some(&name));
        layers.push(ProfileLayerFindings {
            path: file.path.clone(),
            name,
            diagnostics: layer.diagnostics,
            procedures: layer
                .value
                .as_ref()
                .and_then(|layer| layer.procedures().cloned()),
        });
        if let Some(layer) = layer.value {
            decoded.push(layer);
        }
    }
    let profile = if decoded.len() == layers.len() {
        let resolved = resolve_profile(&decoded);
        // The nonempty chain and the one-result-per-file loop establish a leaf.
        if let Some(leaf) = layers.first_mut() {
            leaf.diagnostics.extend(resolved.diagnostics);
        }
        resolved.value
    } else {
        None
    };
    Ok(DecodedProfileChain { profile, layers })
}
