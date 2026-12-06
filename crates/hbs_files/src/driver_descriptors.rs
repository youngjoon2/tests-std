//! One descriptor read and parse, then the common pure decoder and host type checker.

use std::sync::Arc;

use hbs_bench::{
    DriverBody, DriverDecl, PackManifest,
    descriptor::{Descriptor, DescriptorKind, decode_descriptor},
};
use hbs_catalog::{PackPart, PackPlace, PartProblem, Registry, RegistryParts, TypeFilePart};
use hbs_plan::{DescriptorValidation, DriverSchema, validate_descriptor};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Digest, Severity, Tree, TreeKind, TypeName,
    UnitTable, language::LocalizedText,
};
use hbs_text::ByteRange;

use crate::{InputFile, TomlError, parse_toml};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedRegistry {
    pub parts: RegistryParts,
    /// Only selected, structurally valid, type-checked descriptors. A failed driver is
    /// absent here and from its manifest summary; its file problem remains in parts.
    pub drivers: Vec<LoadedDescriptor>,
    /// Program declarations are data even before trust is granted. Match their exact
    /// place and digest against the selected registry before preparing a launch.
    pub programs: Vec<ProgramDriver>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramDriver {
    pub place: PackPlace,
    pub folder: String,
    pub declaration: DriverDecl,
}
#[derive(Default)]
pub(crate) struct PendingDrivers {
    descriptors: Vec<Pending>,
    programs: Vec<ProgramDriver>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedDescriptor {
    pub pack: TypeName,
    pub driver: DriverDecl,
    pub file: Arc<TypeFilePart>,
    pub descriptor: Descriptor,
    pub validation: DescriptorValidation,
}

impl LoadedDescriptor {
    pub fn schema(&self) -> DriverSchema<'_> {
        DriverSchema {
            transports: &self.driver.transports,
            settings: &self.descriptor.settings,
            target: &self.descriptor.target,
        }
    }
}

struct Pending {
    place: PackPlace,
    folder: String,
    pack: TypeName,
    digest: Option<Digest>,
    driver: DriverDecl,
    file: Option<Arc<TypeFilePart>>,
    manifest_text: Arc<str>,
    conflicts: Vec<(String, ByteRange)>,
}

pub(crate) fn gather(
    part: &mut PackPart,
    manifest: &PackManifest,
    tree: &Tree,
    manifest_file: &InputFile,
    listed: &[(&str, InputFile)],
    out: &mut PendingDrivers,
) {
    let manifest_text: Arc<str> = match std::str::from_utf8(&manifest_file.bytes) {
        Ok(text) => Arc::from(text),
        Err(error) => {
            part.problems.push(PartProblem::NotText {
                file: "pack.toml".into(),
                valid_up_to: error.valid_up_to(),
                bytes: manifest_file.bytes.clone(),
            });
            return;
        }
    };
    let mut cache: Vec<(String, Option<Arc<TypeFilePart>>)> = Vec::new();
    for (index, driver) in manifest.drivers.iter().enumerate() {
        let DriverBody::Descriptor(path) = &driver.body else {
            out.programs.push(ProgramDriver {
                place: part.place,
                folder: part.folder.clone(),
                declaration: driver.clone(),
            });
            continue;
        };
        if !cache.iter().any(|(name, _)| *name == path.value) {
            let file = listed
                .iter()
                .find(|(name, _)| *name == path.value)
                .and_then(|(_, input)| parse(&path.value, input, &mut part.problems))
                .map(Arc::new);
            cache.push((path.value.clone(), file));
        }
        let file = cache
            .iter()
            .find(|(name, _)| *name == path.value)
            .and_then(|(_, file)| file.clone());
        let conflicts = tree
            .root
            .get("driver")
            .and_then(|entry| {
                let TreeKind::Array(drivers) = &entry.value.kind else {
                    return None;
                };
                let TreeKind::Table(table) = &drivers.get(index)?.kind else {
                    return None;
                };
                Some(
                    ["settings", "target", "open_effects", "identify"]
                        .iter()
                        .filter_map(|key| {
                            table
                                .get(key)
                                .map(|entry| ((*key).to_owned(), entry.key_range))
                        })
                        .collect(),
                )
            })
            .unwrap_or_default();
        out.descriptors.push(Pending {
            place: part.place,
            folder: part.folder.clone(),
            pack: manifest.id.clone(),
            digest: part.digest.clone(),
            driver: driver.clone(),
            file,
            manifest_text: manifest_text.clone(),
            conflicts,
        });
    }
}

fn parse(name: &str, input: &InputFile, problems: &mut Vec<PartProblem>) -> Option<TypeFilePart> {
    match parse_toml(&input.bytes) {
        Ok(tree) => match String::from_utf8(input.bytes.clone()) {
            Ok(text) => Some(TypeFilePart {
                file: name.into(),
                digest: input.digest.clone(),
                tree,
                text,
            }),
            Err(error) => {
                problems.push(PartProblem::NotText {
                    file: name.into(),
                    valid_up_to: error.utf8_error().valid_up_to(),
                    bytes: error.into_bytes(),
                });
                None
            }
        },
        Err(TomlError::InvalidUtf8 { valid_up_to }) => {
            problems.push(PartProblem::NotText {
                file: name.into(),
                valid_up_to,
                bytes: input.bytes.clone(),
            });
            None
        }
        Err(TomlError::Syntax { range, detail, .. }) => {
            problems.push(PartProblem::NotToml {
                file: name.into(),
                range,
                detail,
                text: String::from_utf8_lossy(&input.bytes).into_owned(),
            });
            None
        }
    }
}

/// A finding this loader writes, in both languages (`ux.md` 13.1).
fn diagnostic(kind: DescriptorKind, range: ByteRange, text: LocalizedText) -> Diagnostic {
    Diagnostic::paired(
        Severity::Error,
        kind.layer(),
        DiagnosticKind(kind.as_str()),
        range,
        text,
        DiagnosticData::None,
    )
}

pub(crate) fn finish(mut parts: RegistryParts, pending: PendingDrivers) -> LoadedRegistry {
    // Selection and type decoding stay in catalog; no IO is repeated to obtain their answer.
    let base = Registry::build(parts.clone(), UnitTable::product());
    let mut drivers: Vec<LoadedDescriptor> = Vec::new();
    for pending in pending.descriptors {
        let Some(part) = parts
            .packs
            .iter_mut()
            .find(|part| part.place == pending.place && part.folder == pending.folder)
        else {
            continue;
        };
        let selected = base.packs().iter().any(|pack| {
            pack.selected
                && pack.id == pending.pack
                && Some(&pack.digest) == pending.digest.as_ref()
                && pack.places.contains(&pending.place)
        });
        if !selected {
            continue;
        }
        let mut diagnostics = Vec::new();
        let mut loaded = None;
        if let Some(file) = pending.file {
            for (key, range) in &pending.conflicts {
                let descriptor = &file.file;
                part.problems.push(PartProblem::Manifest {
                    diagnostics: vec![diagnostic(
                        DescriptorKind::KeyConflict,
                        *range,
                        hbs_schema::human_text!(
                            "{key} belongs to descriptor {descriptor}",
                            "{key} 키는 기술 파일 {descriptor}에 속한다"
                        ),
                    )],
                    text: pending.manifest_text.to_string(),
                });
                let range = file
                    .tree
                    .root
                    .get(key)
                    .map_or(file.tree.root.range, |entry| entry.key_range);
                diagnostics.push(diagnostic(
                    DescriptorKind::KeyConflict,
                    range,
                    hbs_schema::human_text!(
                        "{key} is also declared by pack.toml",
                        "{key} 키를 pack.toml도 선언한다"
                    ),
                ));
            }
            let decoded = decode_descriptor(&file.tree, base.units());
            diagnostics.extend(decoded.diagnostics);
            if let Some(descriptor) = decoded.value {
                let mut kinds = Vec::new();
                for id in &pending.driver.implements {
                    match base.type_by_id(id) {
                        Some(kind) => kinds.push(kind.clone()),
                        None => diagnostics.push(diagnostic(
                            DescriptorKind::TemplateType,
                            descriptor.range,
                            hbs_schema::human_text!(
                                "implemented type {id} is unavailable",
                                "구현하는 타입을 쓸 수 없다: {id}"
                            ),
                        )),
                    }
                }
                if let Some(transport) = &descriptor.transport
                    && !pending.driver.transports.contains(&transport.kind.value)
                {
                    diagnostics.push(diagnostic(
                        DescriptorKind::TemplateType,
                        transport.kind.range,
                        hbs_schema::human_text!(
                            "transport is not declared by the driver manifest",
                            "드라이버의 매니페스트가 선언하지 않은 전송이다"
                        ),
                    ));
                }
                if kinds.len() == pending.driver.implements.len() {
                    let checked = validate_descriptor(
                        &descriptor,
                        &kinds,
                        &pending.driver.groups,
                        &pending.pack,
                        &pending.driver.id,
                        base.units(),
                    );
                    diagnostics.extend(checked.diagnostics);
                    if let Some(validation) = checked.value
                        && diagnostics.is_empty()
                    {
                        loaded = Some(LoadedDescriptor {
                            pack: pending.pack,
                            driver: pending.driver.clone(),
                            file: file.clone(),
                            descriptor,
                            validation,
                        });
                    }
                }
            }
            if !diagnostics.is_empty() {
                diagnostics.sort_by(|a, b| {
                    (a.range.start, a.range.end, a.kind.0).cmp(&(
                        b.range.start,
                        b.range.end,
                        b.kind.0,
                    ))
                });
                part.problems.push(PartProblem::Findings {
                    file: file.file.clone(),
                    diagnostics,
                    text: file.text.clone(),
                });
            }
        }
        match loaded {
            Some(loaded) => {
                // Equal bytes found in two places represent one selected pack, not two providers.
                if !drivers
                    .iter()
                    .any(|held| held.pack == loaded.pack && held.driver.id == loaded.driver.id)
                {
                    parts.vendor.extend(loaded.validation.vendor.clone());
                    drivers.push(loaded);
                }
            }
            None => {
                if let Some(manifest) = &mut part.manifest {
                    manifest
                        .drivers
                        .retain(|driver| driver.id != pending.driver.id);
                }
            }
        }
    }
    LoadedRegistry {
        parts,
        drivers,
        programs: pending.programs,
    }
}
