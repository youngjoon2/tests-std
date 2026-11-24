//! Exact listed pack bytes and declared types. Descriptor semantic validation remains in
//! the host; the driver only decodes the declarations needed to spell and read values.
use hbs_bench::{
    DriverBody, DriverDecl, PackManifest,
    descriptor::{Descriptor, decode_descriptor},
};
use hbs_catalog::{
    DeviceType, ManifestPart, PackPart, PackPlace, PackState, PinFit, Registry, RegistryParts,
    TypeFilePart,
};
use hbs_files::{FoundPack, InputClass, InputFile};
use hbs_schema::{Digest, UnitTable};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Arguments {
    pub descriptor: String,
    pub manifest: String,
}

pub fn arguments(args: impl IntoIterator<Item = OsString>) -> Result<Arguments, String> {
    let mut args = args.into_iter();
    let mut descriptor = None;
    let mut manifest = None;
    while let Some(option) = args.next() {
        let slot = match option.to_str() {
            Some("--descriptor") => &mut descriptor,
            Some("--manifest") => &mut manifest,
            _ => return Err("expected --descriptor and --manifest exactly once".into()),
        };
        if slot.is_some() {
            return Err("repeated option".into());
        }
        let value = args
            .next()
            .ok_or("option needs a relative path")?
            .into_string()
            .map_err(|_| "path is not Unicode")?;
        relative(&value)?;
        *slot = Some(value);
    }
    Ok(Arguments {
        descriptor: descriptor.ok_or("missing --descriptor")?,
        manifest: manifest.ok_or("missing --manifest")?,
    })
}

fn relative(value: &str) -> Result<(), String> {
    if value.is_empty()
        || value.contains(['\\', ':'])
        || value.split('/').any(|part| matches!(part, "" | "." | ".."))
    {
        return Err("expected a confined slash-separated relative file path".into());
    }
    Ok(())
}

pub struct Loaded {
    pub digest: Digest,
    pub driver: DriverDecl,
    pub descriptor: Descriptor,
    pub types: Vec<DeviceType>,
    pub units: UnitTable,
}

struct Pack {
    manifest: PackManifest,
    digest: Digest,
    files: Vec<(String, InputFile)>,
}

fn no_links(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let mut path = root.to_path_buf();
    for part in std::iter::once("").chain(relative.split('/')) {
        if !part.is_empty() {
            path.push(part);
        }
        let metadata =
            std::fs::symlink_metadata(&path).map_err(|e| format!("pack metadata: {e}"))?;
        if metadata.file_type().is_symlink() {
            return Err("linked pack path is not allowed".into());
        }
    }
    Ok(path)
}

fn pack(root: &Path, manifest_path: &str) -> Result<Pack, String> {
    relative(manifest_path)?;
    let path = no_links(root, manifest_path)?;
    let source = hbs_files::read_input_limited(&path, None, InputClass::Manifest.limits())
        .map_err(|e| format!("manifest read: {e:?}"))?;
    let tree =
        hbs_files::parse_toml(&source.bytes).map_err(|e| format!("manifest syntax: {e:?}"))?;
    let decoded = hbs_bench::decode_manifest(&tree, None);
    let manifest = decoded
        .value
        .ok_or_else(|| format!("manifest: {:?}", decoded.diagnostics))?;
    if manifest
        .drivers
        .iter()
        .any(|driver| matches!(driver.body, DriverBody::Run(_)))
        || manifest
            .commands
            .iter()
            .any(|command| matches!(command, hbs_bench::CommandEntry::Code(_)))
    {
        return Err("code packs are not supported by the descriptor driver".into());
    }
    // The manifest's files are relative to the pack folder; its own canonical listed name
    // is pack.toml. A different filename cannot impersonate that hashed entry.
    if path.file_name().and_then(|name| name.to_str()) != Some("pack.toml") {
        return Err("manifest must name pack.toml".into());
    }
    let folder = path.parent().ok_or("manifest has no folder")?.to_path_buf();
    let files = hbs_files::read_pack_files(
        &FoundPack {
            folder,
            manifest: source,
        },
        &manifest,
    )
    .map_err(|e| format!("listed pack files: {e:?}"))?;
    let digest = hbs_files::pack_digest(
        &files
            .iter()
            .map(|(name, file)| (name.clone(), file.digest.clone()))
            .collect::<Vec<_>>(),
    );
    Ok(Pack {
        manifest,
        digest,
        files,
    })
}

fn part(pack: &Pack, place: PackPlace) -> Result<PackPart, String> {
    let mut types = Vec::new();
    for declared in &pack.manifest.types {
        let file = pack
            .files
            .iter()
            .find(|(name, _)| name == &declared.value)
            .ok_or("listed type is absent")?;
        let tree =
            hbs_files::parse_toml(&file.1.bytes).map_err(|e| format!("type syntax: {e:?}"))?;
        types.push(TypeFilePart {
            file: declared.value.clone(),
            digest: file.1.digest.clone(),
            tree,
            text: String::from_utf8(file.1.bytes.clone()).map_err(|e| format!("type text: {e}"))?,
        });
    }
    let version = pack.manifest.version;
    Ok(PackPart {
        place,
        folder: pack.manifest.id.as_str().into(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: pack.manifest.id.clone(),
            version: format!("{}.{}.{}", version.major, version.minor, version.patch),
            license: pack.manifest.license.clone(),
            has_program_driver: false,
            code_commands: Vec::new(),
            drivers: Vec::new(),
        }),
        state: if place == PackPlace::Product {
            PackState::Product
        } else {
            PackState::NotEnabled
        },
        digest: Some(pack.digest.clone()),
        pin: PinFit::NotPinned,
        types,
        groups: Vec::new(),
        problems: Vec::new(),
    })
}

pub fn load(args: Arguments, root: &Path, executable: &Path) -> Result<Arc<Loaded>, String> {
    let own = pack(root, &args.manifest)?;
    let pack_root = Path::new(&args.manifest)
        .parent()
        .ok_or("manifest has no relative parent")?;
    let descriptor_relative = Path::new(&args.descriptor)
        .strip_prefix(pack_root)
        .map_err(|_| "descriptor is outside its pack")?
        .to_str()
        .ok_or("descriptor path is not Unicode")?;
    let candidates = own
        .manifest
        .drivers
        .iter()
        .filter(|driver| {
            matches!(&driver.body,
        DriverBody::Descriptor(path) if path.value == descriptor_relative)
        })
        .collect::<Vec<_>>();
    let [driver] = candidates.as_slice() else {
        return Err("descriptor must identify exactly one declared driver".into());
    };
    let install = executable
        .parent()
        .ok_or("executable has no install directory")?;
    let mut parts = Vec::new();
    // The installed product pack table is the explicit second declaration source, never
    // a search path, a user place, or a replacement for a missing pack file.
    for expected in hbs_files::PRODUCT_PACK_TABLE {
        if own.manifest.id.as_str() == expected.id {
            return Err("descriptor pack shadows a product pack".into());
        }
        let product = pack(
            &install.join(hbs_files::PRODUCT_PACKS).join(expected.id),
            "pack.toml",
        )?;
        let version = product.manifest.version;
        if hbs_files::product_state(
            &product.manifest.id,
            &format!("{}.{}.{}", version.major, version.minor, version.patch),
            Some(&product.digest),
        ) != PackState::Product
        {
            return Err("installed product pack digest differs".into());
        }
        parts.push(part(&product, PackPlace::Product)?);
    }
    parts.push(part(&own, PackPlace::Project)?);
    let registry = Registry::build(
        RegistryParts {
            packs: parts,
            type_pins: Vec::new(),
            vendor: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    );
    if !registry.problems().is_empty() {
        return Err(format!("type declarations: {:?}", registry.problems()));
    }
    let types = driver
        .implements
        .iter()
        .map(|id| {
            registry.type_by_id(id).cloned().ok_or_else(|| {
                format!("implemented type absent: {}@{}", id.name.as_str(), id.major)
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let descriptor_file = own
        .files
        .iter()
        .find(|(name, _)| name == descriptor_relative)
        .ok_or("listed descriptor absent")?;
    let tree = hbs_files::parse_toml(&descriptor_file.1.bytes)
        .map_err(|e| format!("descriptor syntax: {e:?}"))?;
    let decoded = decode_descriptor(&tree, registry.units());
    let descriptor = decoded
        .value
        .ok_or_else(|| format!("descriptor: {:?}", decoded.diagnostics))?;
    Ok(Arc::new(Loaded {
        digest: own.digest,
        driver: (*driver).clone(),
        descriptor,
        types,
        units: registry.units().clone(),
    }))
}
