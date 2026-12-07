//! The pack templates the app folder carries (`<app folder>\templates\`, `hbs_files::
//! PRODUCT_TEMPLATES`), read for what their manifests declare: the bench setup wizard's driver
//! step lists the templates whose manifest declares a driver of the chosen type (`ux.md` 2.3
//! 「드라이버 걸음이 빌 때」, ADR 0072 decision 1). Only the declarations are read; a folder's
//! name means nothing. Placing a template in a project is the engine's (`pack.manage`
//! `template`), never this crate's.
use hbs_schema::{Name, TypeId, TypeName, language::LocalizedText};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// A driver a template's manifest declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateDriver {
    pub id: TypeName,
    pub implements: Vec<TypeId>,
    pub transports: Vec<Name>,
}
/// One template of the app folder: its folder and what its manifest declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShippedTemplate {
    pub folder: Arc<Path>,
    /// The manifest's `id`: the folder name the template takes in a project's pack place.
    pub pack: TypeName,
    pub drivers: Vec<TemplateDriver>,
}
/// The templates of the app folder, in the order of their folder names, and the folders whose
/// manifest could not be read, with why. A folder without `pack.toml` is no pack template.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TemplateShelf {
    pub templates: Vec<ShippedTemplate>,
    pub unreadable: Vec<(Arc<Path>, LocalizedText)>,
}
impl TemplateShelf {
    /// The templates with a driver that implements `kind`, each with that driver.
    pub fn of_type<'a>(
        &'a self,
        kind: &'a TypeId,
    ) -> impl Iterator<Item = (&'a ShippedTemplate, &'a TemplateDriver)> + 'a {
        self.templates.iter().flat_map(move |t| {
            t.drivers
                .iter()
                .filter(move |d| d.implements.contains(kind))
                .map(move |d| (t, d))
        })
    }
}
/// The greatest number of folders [`read_templates`] looks at.
pub const TEMPLATE_FOLDERS_MAX: usize = 256;

/// Reads the manifest of every folder of `place` (the app folder's `templates\`). The place
/// that cannot be listed is the answer's error. Blocking: it reads the disk.
pub fn read_templates(place: &Path) -> Result<TemplateShelf, LocalizedText> {
    let system = |e: std::io::Error| {
        hbs_schema::human_text!(
            |lang| "{} · {}",
            "{} · {}",
            place.display(),
            crate::document_words::system_text_in(lang, &crate::disk::io_failure(&e))
        )
    };
    let mut folders: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(place).map_err(system)? {
        let entry = entry.map_err(system)?;
        if entry.file_type().map_err(system)?.is_dir() {
            folders.push(entry.path());
        }
        if folders.len() > TEMPLATE_FOLDERS_MAX {
            return Err(hbs_schema::human_text!(
                |_lang| "{} · template folders over the limit of {}",
                "{} · 템플릿 폴더가 한도 {}개를 넘음",
                place.display(),
                TEMPLATE_FOLDERS_MAX
            ));
        }
    }
    folders.sort();
    let mut shelf = TemplateShelf::default();
    for folder in folders {
        let manifest = folder.join("pack.toml");
        if matches!(std::fs::symlink_metadata(&manifest), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        {
            continue;
        }
        let folder: Arc<Path> = Arc::from(folder);
        match read_manifest(&manifest) {
            Ok(m) => shelf.templates.push(ShippedTemplate {
                folder,
                pack: m.id,
                drivers: m
                    .drivers
                    .into_iter()
                    .map(|d| TemplateDriver {
                        id: d.id,
                        implements: d.implements,
                        transports: d.transports,
                    })
                    .collect(),
            }),
            Err(why) => shelf.unreadable.push((folder, why)),
        }
    }
    Ok(shelf)
}
fn read_manifest(path: &Path) -> Result<hbs_bench::PackManifest, LocalizedText> {
    let file = hbs_files::read_input_limited(path, None, hbs_files::InputClass::Manifest.limits())
        .map_err(|e| LocalizedText::render(|lang| e.message_in(lang)))?;
    let tree = hbs_files::parse_toml(&file.bytes)
        .map_err(|e| LocalizedText::render(|lang| e.message_in(lang)))?;
    let decoded = hbs_bench::decode_manifest(&tree, None);
    decoded.value.ok_or_else(|| {
        LocalizedText::render(|lang| {
            decoded
                .diagnostics
                .iter()
                .map(|d| d.message_in(lang))
                .collect::<Vec<_>>()
                .join("\n")
        })
    })
}
