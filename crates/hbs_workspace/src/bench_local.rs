//! The 「이 PC」 / `This PC` section of a bench page (contract change P2-C, ADR 0057;
//! `hbs_view_bench.md` "P2-C"): this PC's local layer `<name>.bench.local.toml` beside the
//! bench file, shown and written key by key over the page's devices.
//!
//! The section has a row for each device the page's bench declares and each of the four keys a
//! local layer may write (`address`, `unit`, `expect`, `settings`; `hbs_bench.md` 33.2), with
//! the value both layers make and the layer that wrote it. An edit writes one key of one device
//! into the local layer's bytes by range patches (no byte outside them changes, a comment stays)
//! and is checked as the engine checks the file: decoded and layered on the page's bench. A
//! refused edit writes nothing. A write creates the file when its folder has no entry of that
//! name, and replaces it only while its bytes on disk are the ones read. A local layer that
//! cannot be read, decoded or layered is shown with its cause and never written: nothing is
//! offered to edit until it is mended in its own file.
//!
//! [`LocalSection::read`] and [`LocalSection::write`] read and write the disk: the caller runs
//! them on its background executor. [`LocalSection::edit`] reads nothing.

use std::path::{Path, PathBuf};

use hbs_bench::local::{BenchLocal, LayeredBench, decode_bench_local, layer_bench};
use hbs_files::bench_layers::{LocalExpect, bench_local_beside, read_bench_layers};
use hbs_files::{PatchError, TomlScalar};
use hbs_schema::language::{Language, LocalizedText, StatusWord};
use hbs_schema::{BenchLayer, Name, Tree, TreeKind, TreeTable};
use hbs_text::{ByteRange, Patch};

/// The suffix of a bench file's name (`desk3.bench.toml`).
const SHARED_SUFFIX: &str = ".bench.toml";

/// One of the four keys a local layer may write, in the order the section shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LocalKey {
    Address,
    Unit,
    Expect,
    Settings,
}

impl LocalKey {
    /// The four, in the section's order.
    pub const ALL: [LocalKey; 4] = [
        LocalKey::Address,
        LocalKey::Unit,
        LocalKey::Expect,
        LocalKey::Settings,
    ];

    /// The key as a file writes it.
    pub fn key(self) -> &'static str {
        match self {
            LocalKey::Address => "address",
            LocalKey::Unit => "unit",
            LocalKey::Expect => "expect",
            LocalKey::Settings => "settings",
        }
    }

    /// The key in words.
    pub fn label(self, lang: Language) -> &'static str {
        match self {
            LocalKey::Address => lang.label("Address", "주소"),
            LocalKey::Unit => "unit",
            LocalKey::Expect => lang.label("Expected identity", "기대 신원"),
            LocalKey::Settings => lang.label("Settings", "설정"),
        }
    }

    /// What an input of the key takes, in words.
    pub fn input_hint(self, lang: Language) -> &'static str {
        match self {
            LocalKey::Address => lang.label("Transport and address", "전송과 주소"),
            LocalKey::Unit => lang.label("An integer", "정수"),
            LocalKey::Expect | LocalKey::Settings => lang.label(
                "One inline table: { key = \"value\" }",
                "인라인 표 하나: { key = \"value\" }",
            ),
        }
    }
}

/// Whether the section has a local layer and whether it can be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalLayerState {
    /// The bench's folder has no entry of the local layer's name: every value is the bench
    /// file's. A write creates the file.
    Absent,
    /// Read, decoded and layered.
    Present,
    /// The local layer (or the page's bench under it) cannot be read, decoded or layered: the
    /// cause in both languages. Nothing is offered to edit and nothing is written.
    Unavailable(LocalizedText),
}

/// One row of the section: a key of a device with the value both layers make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalRow {
    pub device: Name,
    pub key: LocalKey,
    /// The value as the file writes it, without its key: `tcp:192.0.2.10:5555` (the address
    /// without its quotes), `2`, `{ model = "EXAMPLE-MODEL" }`. `None`: neither layer writes the
    /// key.
    pub value: Option<String>,
    /// The layer that wrote `value`; `None` with it.
    pub layer: Option<BenchLayer>,
}

/// The local layer of a bench page as read (see the module).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalSection {
    /// The local layer's one place, beside the bench file; `None` when the bench file's name is
    /// not `<name>.bench.toml` (`state` says so).
    pub path: Option<PathBuf>,
    pub state: LocalLayerState,
    /// The rows, devices in the page's order, keys in [`LocalKey::ALL`]'s; empty while
    /// `state` is unavailable.
    pub rows: Vec<LocalRow>,
    /// The bench's name a local layer gives (`bench`): the bench file's name without its
    /// suffix; `None` with `path`.
    name: Option<String>,
    /// The local layer's bytes as read; `None` while it is absent.
    read: Option<Vec<u8>>,
    /// The page's bench, decoded from the page's text.
    shared: Option<hbs_bench::Bench>,
}

impl LocalSection {
    /// Reads the local layer beside the bench file `bench` (`read_bench_layers`, absent only
    /// when the folder has no entry of its name) and layers it on `page`, the bench page's text.
    /// Blocking: run it on the background executor.
    pub fn read(bench: &Path, page: &[u8]) -> LocalSection {
        let mut section = LocalSection {
            path: bench_local_beside(bench).ok(),
            state: LocalLayerState::Absent,
            rows: Vec::new(),
            name: bench
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(SHARED_SUFFIX))
                .map(str::to_owned),
            read: None,
            shared: None,
        };
        if let Err(why) = section.layered(bench, page) {
            section.state = LocalLayerState::Unavailable(why);
            section.rows.clear();
        }
        section
    }

    /// Reads and layers; the rows and the state, or why there are none.
    fn layered(&mut self, bench: &Path, page: &[u8]) -> Result<(), LocalizedText> {
        let files = read_bench_layers(bench, None, &LocalExpect::Unchecked).map_err(|error| {
            LocalizedText::render(|lang| {
                crate::bench_pins::bench_layers_message(lang, &error, &|path| {
                    path.display().to_string()
                })
            })
        })?;
        let shared = page_bench(page)?;
        let local = match &files.local {
            None => None,
            Some(file) => Some(decoded(&file.bytes, self.name.as_deref()).map_err(|why| {
                LocalizedText::render(|lang| format!("{} · {}", local_word(lang), why.text(lang)))
            })?),
        };
        let layered = layered(&shared, local.as_ref()).map_err(|why| {
            LocalizedText::render(|lang| format!("{} · {}", local_word(lang), why.text(lang)))
        })?;
        let local_bytes = files.local.as_ref().map(|file| file.bytes.as_slice());
        self.rows = rows(&layered, page, local_bytes);
        self.state = if files.local.is_some() {
            LocalLayerState::Present
        } else {
            LocalLayerState::Absent
        };
        self.read = files.local.map(|file| file.bytes);
        self.shared = Some(shared);
        Ok(())
    }

    /// The driver the page's bench gives `device` (package UXR-W3H: the address field of the
    /// 「이 PC」 section offers the discovery's answer for that driver); `None` when the page's
    /// bench was not read or has no such device.
    pub fn driver_of(&self, device: &hbs_schema::Name) -> Option<&hbs_schema::TypeName> {
        self.shared
            .as_ref()?
            .devices
            .iter()
            .find(|d| &d.name == device)
            .map(|d| &d.driver.value)
    }

    /// Whether an edit can be made: the state is not unavailable.
    pub fn editable(&self) -> bool {
        !matches!(self.state, LocalLayerState::Unavailable(_)) && self.path.is_some()
    }

    /// The local layer's bytes with `input` written as the value of the row `index`; the
    /// bytes read, or a new layer `schema = 1`, `bench = "<name>"` when there is none. An empty
    /// input removes the key from the local layer (the bench file's value stays); `Ok(None)`
    /// when that changes nothing. The address is written as a string, the unit as an integer,
    /// `expect` and `settings` as the one inline table typed. The new bytes are decoded and
    /// layered on the page's bench as the engine does: any finding of severity error refuses
    /// the edit with its words. Nothing is written.
    pub fn edit(
        &self,
        index: usize,
        input: &str,
        lang: Language,
    ) -> Result<Option<Vec<u8>>, String> {
        if let LocalLayerState::Unavailable(why) = &self.state {
            return Err(unavailable(lang, why.text(lang)));
        }
        let (Some(row), Some(shared)) = (self.rows.get(index), self.shared.as_ref()) else {
            return Err(lang.label("No row selected", "선택한 행 없음").into());
        };
        let Some(name) = self.name.as_deref() else {
            return Err(unavailable(
                lang,
                lang.label("no local layer", "로컬 층 없음"),
            ));
        };
        let value = written(row.key, input, lang)?;
        let source = match &self.read {
            Some(bytes) => bytes.clone(),
            None if value.is_none() => return Ok(None),
            // A blank line between the root and the first device's table.
            None => {
                format!("schema = 1\nbench = {}\n\n", hbs_files::basic_string(name)).into_bytes()
            }
        };
        let place = format!("{} · {}", row.device.as_str(), row.key.key());
        let Some(bytes) = set_key(
            &source,
            row.device.as_str(),
            row.key.key(),
            value.as_deref(),
        )
        .map_err(|e| format!("{place} · {}", patch_words(lang, e)))?
        else {
            return Ok(None);
        };
        let local = decoded(&bytes, Some(name))
            .map_err(|why| format!("{} · {}", local_word(lang), why.text(lang)))?;
        layered(shared, Some(&local))
            .map_err(|why| format!("{} · {}", local_word(lang), why.text(lang)))?;
        Ok(Some(bytes))
    }

    /// Writes `bytes` (made by [`LocalSection::edit`]) to the local layer's place: a new file
    /// when it was absent (refused if one appeared since), else a replacement only while the
    /// bytes on disk are still the ones read (else changed on disk). The cause in `lang` when it
    /// was not written. Blocking: run it on the background executor.
    pub fn write(&self, bytes: &[u8], lang: Language) -> Result<(), String> {
        if let LocalLayerState::Unavailable(why) = &self.state {
            return Err(unavailable(lang, why.text(lang)));
        }
        let Some(path) = &self.path else {
            return Err(unavailable(
                lang,
                lang.label("no local layer", "로컬 층 없음"),
            ));
        };
        let baseline = match &self.read {
            Some(old) => hbs_files::SaveBaseline::Unchanged {
                bytes: old,
                missing: hbs_files::MissingFile::Refuse,
            },
            None => hbs_files::SaveBaseline::Absent,
        };
        hbs_files::prepare_save(path)
            .and_then(|target| hbs_files::save_file(target, bytes, baseline))
            .map_err(|failure| {
                crate::document_words::save_cause_system_text_in(
                    lang,
                    &crate::disk::save_error(failure),
                )
            })
    }
}

/// `쓸 수 없음(<why>)` in `lang`.
fn unavailable(lang: Language, why: &str) -> String {
    hbs_schema::human_format!(lang, "Unavailable ({why})", "쓸 수 없음({why})")
}

/// The source word of the local layer (`ux.md` 3).
fn local_word(lang: Language) -> &'static str {
    StatusWord::BenchLocalLayer.text(lang)
}

/// The bench page's text decoded as the analysis decodes a bench file.
fn page_bench(page: &[u8]) -> Result<hbs_bench::Bench, LocalizedText> {
    let tree =
        hbs_files::parse_toml(page).map_err(|e| LocalizedText::render(|l| e.message_in(l)))?;
    let decoded = hbs_bench::decode_bench(&tree, None);
    decoded.value.ok_or_else(|| {
        LocalizedText::render(|lang| {
            format!(
                "{} · {}",
                StatusWord::BenchFile.text(lang),
                crate::bench_pins::findings(lang, &decoded.diagnostics)
            )
        })
    })
}

/// A local layer's bytes decoded under the bench's name (`hbs_bench.md` 33.2).
fn decoded(bytes: &[u8], name: Option<&str>) -> Result<BenchLocal, LocalizedText> {
    let tree =
        hbs_files::parse_toml(bytes).map_err(|e| LocalizedText::render(|l| e.message_in(l)))?;
    let decoded = decode_bench_local(&tree, name);
    decoded.value.ok_or_else(|| {
        LocalizedText::render(|lang| crate::bench_pins::findings(lang, &decoded.diagnostics))
    })
}

/// The two layers layered (`hbs_bench.md` 33.3).
fn layered(
    shared: &hbs_bench::Bench,
    local: Option<&BenchLocal>,
) -> Result<LayeredBench, LocalizedText> {
    let layered = layer_bench(shared, local);
    layered.value.ok_or_else(|| {
        LocalizedText::render(|lang| crate::bench_pins::findings(lang, &layered.diagnostics))
    })
}

/// The section's rows of a layered bench. A value's text is in the words of the file of the
/// layer that wrote it: `settings` is cut from those bytes.
fn rows(layered: &LayeredBench, page: &[u8], local: Option<&[u8]>) -> Vec<LocalRow> {
    let mut rows = Vec::with_capacity(layered.bench.devices.len() * LocalKey::ALL.len());
    for (device, layers) in layered.bench.devices.iter().zip(&layered.layers) {
        for key in LocalKey::ALL {
            let (value, layer) = match key {
                LocalKey::Address => (
                    device
                        .address
                        .as_ref()
                        .map(|a| format!("{}:{}", a.value.transport.as_str(), a.value.rest)),
                    layers.address,
                ),
                LocalKey::Unit => (device.unit.map(|unit| unit.to_string()), layers.unit),
                LocalKey::Expect => (
                    layers.expect.map(|_| clues_text(&device.expect)),
                    layers.expect,
                ),
                LocalKey::Settings => {
                    // The file of the layer that wrote the table holds its ranges.
                    let bytes = match layers.settings {
                        Some(BenchLayer::Local) => local,
                        _ => Some(page),
                    };
                    (
                        device
                            .settings
                            .as_ref()
                            .zip(bytes)
                            .and_then(|(table, bytes)| table_text(bytes, table)),
                        layers.settings,
                    )
                }
            };
            rows.push(LocalRow {
                device: device.name.clone(),
                key,
                layer: value.as_ref().and(layer),
                value,
            });
        }
    }
    rows
}

/// Identity clues as one inline table: `{ model = "EXAMPLE-MODEL" }`, `{}` for none.
fn clues_text(clues: &[(Name, String)]) -> String {
    if clues.is_empty() {
        return "{}".into();
    }
    let pairs: Vec<String> = clues
        .iter()
        .map(|(key, value)| format!("{} = {}", key.as_str(), hbs_files::basic_string(value)))
        .collect();
    format!("{{ {} }}", pairs.join(", "))
}

/// A table as one inline table cut from `bytes`, the file it was read from: an inline table
/// as written, a header table as `{ key = value, … }` of its pairs as written. `None` only for
/// ranges outside `bytes`, which a tree parsed from them does not have.
fn table_text(bytes: &[u8], table: &TreeTable) -> Option<String> {
    let cut = |range: ByteRange| {
        bytes
            .get(range.start..range.end)
            .map(|cut| String::from_utf8_lossy(cut).into_owned())
    };
    if bytes.get(table.range.start) == Some(&b'{') {
        return cut(table.range);
    }
    let pairs = table
        .entries
        .iter()
        .map(|entry| {
            Some(format!(
                "{} = {}",
                cut(entry.key_range)?,
                cut(entry.value.range)?
            ))
        })
        .collect::<Option<Vec<String>>>()?;
    Some(if pairs.is_empty() {
        "{}".into()
    } else {
        format!("{{ {} }}", pairs.join(", "))
    })
}

/// The value text an input gives the key: `None` for an empty input (the key leaves the local
/// layer).
fn written(key: LocalKey, input: &str, lang: Language) -> Result<Option<String>, String> {
    let input = input.trim();
    if input.is_empty() {
        return Ok(None);
    }
    match key {
        LocalKey::Address => Ok(Some(hbs_files::basic_string(input))),
        LocalKey::Unit => input
            .parse::<u32>()
            .map(|unit| Some(unit.to_string()))
            .map_err(|_| lang.label("Enter an integer", "정수 필요").into()),
        LocalKey::Expect | LocalKey::Settings => {
            let snippet = format!("value = {input}\n");
            let tree = hbs_files::parse_toml(snippet.as_bytes()).map_err(|e| e.message_in(lang))?;
            let one_table = lang.label(
                "Enter one inline table: { key = \"value\" }",
                "인라인 표 하나 필요: { key = \"value\" }",
            );
            match tree.root.entries.as_slice() {
                [entry] if matches!(entry.value.kind, TreeKind::Table(_)) => snippet
                    .get(entry.value.range.start..entry.value.range.end)
                    .map(|value| Some(value.to_owned()))
                    .ok_or_else(|| one_table.into()),
                _ => Err(one_table.into()),
            }
        }
    }
}

/// `source` with the key `key` of `[device.<device>]` set to the value text `value`, or
/// removed when `value` is `None`; `Ok(None)` when a removal finds no such key. Each step is a
/// range patch of `hbs_files` (a new key or table first takes a placeholder value, which the
/// value text then replaces), so no byte outside the edited key changes.
fn set_key(
    source: &[u8],
    device: &str,
    key: &str,
    value: Option<&str>,
) -> Result<Option<Vec<u8>>, PatchError> {
    let tree = tree_of(source)?;
    let table = device_table(&tree, device);
    let Some(value) = value else {
        return match table.and_then(|table| table.get(key)) {
            Some(_) => {
                let patch = hbs_files::patch_remove_key(source, &tree, &["device", device, key])?;
                Ok(Some(applied(source, &patch)))
            }
            None => Ok(None),
        };
    };
    let placeholder = TomlScalar::Integer(0);
    let source = match table {
        Some(table) if table.get(key).is_some() => source.to_vec(),
        Some(_) => applied(
            source,
            &hbs_files::patch_insert_key(source, &tree, &["device", device], key, &placeholder)?,
        ),
        None => applied(
            source,
            &hbs_files::patch_append_table(
                source,
                &tree,
                &["device", device],
                &[(key.to_owned(), placeholder)],
            )?,
        ),
    };
    let tree = tree_of(&source)?;
    let entry = device_table(&tree, device)
        .and_then(|table| table.get(key))
        .ok_or(PatchError::NoSuchPath)?;
    // A table under its own header (`[device.psu1.settings]`) is not a value to replace.
    if matches!(entry.value.kind, TreeKind::Table(_))
        && source.get(entry.value.range.start) == Some(&b'[')
    {
        return Err(PatchError::NotAScalar);
    }
    let patch = Patch {
        range: entry.value.range,
        text: value.to_owned(),
    };
    Ok(Some(applied(&source, &patch)))
}

/// The tree of `source`; a document that does not parse is not the tree the patches need.
fn tree_of(source: &[u8]) -> Result<Tree, PatchError> {
    hbs_files::parse_toml(source).map_err(|_| PatchError::StaleTree)
}

/// The table `[device.<device>]` of `tree`, when it is one.
fn device_table<'t>(tree: &'t Tree, device: &str) -> Option<&'t TreeTable> {
    let table = |kind: &'t TreeKind| match kind {
        TreeKind::Table(table) => Some(table),
        _ => None,
    };
    let devices = table(&tree.root.get("device")?.value.kind)?;
    table(&devices.get(device)?.value.kind)
}

/// `source` with `patch` applied.
fn applied(source: &[u8], patch: &Patch) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(source.len() + patch.text.len());
    bytes.extend_from_slice(&source[..patch.range.start]);
    bytes.extend_from_slice(patch.text.as_bytes());
    bytes.extend_from_slice(&source[patch.range.end..]);
    bytes
}

/// Why no patch was made, in `lang` (the bench page's words, `BenchForm::edit`).
fn patch_words(lang: Language, error: PatchError) -> &'static str {
    match error {
        PatchError::NoSuchPath => lang.label("Key missing", "키가 없음"),
        PatchError::NotAScalar => lang.label(
            "Value cannot be edited here; edit it in the file",
            "여기서 고칠 수 없는 값 · 파일에서 편집",
        ),
        PatchError::KeyExists => lang.label("Key already exists", "키가 이미 있음"),
        PatchError::NotATable => lang.label(
            "No table for this key here; edit it in the file",
            "여기서 넣을 표가 없음 · 파일에서 편집",
        ),
        PatchError::StaleTree => lang.label("Document is stale", "문서가 낡음"),
    }
}

#[cfg(test)]
#[path = "../tests/bench_local/mod.rs"]
mod tests;
