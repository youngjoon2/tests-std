//! Revision-bound editing of a bench document using only the selected driver schemas.
use crate::{DocumentSnapshot, RegistryReady};
use hbs_bench::ParamSchema;
use hbs_catalog::PackState;
use hbs_files::{TomlScalar, patch_append_table, patch_insert_key, patch_set_value};
use hbs_plan::{KeyState, TableCheck};
use hbs_schema::{Name, Tree, TreeKind, TypeId, TypeName, UnitTable, ValueType};
use hbs_text::{ByteRange, Patch};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchDriverFields {
    pub pack: TypeName,
    pub state: PackState,
    pub unverified_template: bool,
    pub driver: TypeName,
    pub implements: Vec<TypeId>,
    pub groups: Vec<Name>,
    pub transports: Vec<Name>,
    pub settings: Vec<ParamSchema>,
    pub target: Vec<ParamSchema>,
}

impl BenchDriverFields {
    pub fn selectable(&self) -> bool {
        matches!(
            self.state,
            PackState::Enabled | PackState::Product | PackState::Development
        )
    }
    pub fn pack_status(&self, lang: crate::Language) -> &'static str {
        pack_state_text(self.state, lang)
    }
    pub fn identity_label(&self, lang: crate::Language) -> String {
        let template = if self.unverified_template {
            lang.label(" · Template (unverified)", " · 템플릿(미검증)")
        } else {
            ""
        };
        format!(
            "{} · {}{template}",
            self.driver.as_str(),
            self.pack.as_str()
        )
    }
    pub fn description(&self, lang: crate::Language) -> String {
        format!("{} · {}", self.identity_label(lang), self.pack_status(lang))
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchFieldState {
    Written,
    Default,
    Missing,
    Invalid(String),
    Undeclared,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchField {
    pub device: Name,
    pub key: String,
    pub word: Option<String>,
    pub range: Option<String>,
    pub value: Option<String>,
    pub state: BenchFieldState,
    pub kind: Option<ValueType>,
    schema: Option<ParamSchema>,
}
/// Construct and prepare patches on a background executor. Applying the patch still checks
/// the same revision on Documents; saving uses the document's conflict-checked write.
pub struct BenchForm {
    language: crate::Language,
    pub document: Arc<DocumentSnapshot>,
    pub fields: Vec<BenchField>,
    pub issues: Vec<String>,
    pub drivers: Vec<(Name, String)>,
    pub generation: hbs_catalog::Generation,
    tree: Tree,
    units: UnitTable,
}

impl BenchForm {
    pub fn read(
        document: Arc<DocumentSnapshot>,
        ready: &RegistryReady,
        lang: crate::Language,
    ) -> Result<Self, String> {
        Self::from_schemas(
            lang,
            document,
            ready.snapshot().generation,
            ready.bench_drivers(),
            ready.snapshot().registry.units(),
        )
    }
    fn from_schemas(
        lang: crate::Language,
        document: Arc<DocumentSnapshot>,
        generation: hbs_catalog::Generation,
        drivers: &[BenchDriverFields],
        units: &UnitTable,
    ) -> Result<Self, String> {
        let tree =
            hbs_files::parse_toml(document.text.as_bytes()).map_err(|e| e.message_in(lang))?;
        let decoded = hbs_bench::decode_bench(&tree, None);
        let bench = decoded.value.ok_or_else(|| {
            hbs_schema::human_format!(
                lang,
                "Bench file · {}",
                "벤치 파일 · {}",
                decoded
                    .diagnostics
                    .iter()
                    .map(|d| format!("{} · {}", d.kind.0, d.message_in(lang)))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        })?;
        let mut fields = Vec::new();
        let mut issues = Vec::new();
        let mut shown = Vec::new();
        for device in bench.devices {
            let mut found = drivers.iter().filter(|d| d.driver == device.driver.value);
            let schema = match (found.next(), found.next()) {
                (Some(driver), None) => {
                    shown.push((device.name.clone(), driver.description(lang)));
                    driver.settings.as_slice()
                }
                (first, _) => {
                    let reason = if first.is_some() {
                        lang.label("Multiple driver declarations", "드라이버 선언이 둘 이상")
                    } else {
                        lang.label("No settings schema", "설정 스키마 없음")
                    };
                    issues.push(format!(
                        "{} · {} · {reason}",
                        device.name.as_str(),
                        device.driver.value.as_str()
                    ));
                    &[]
                }
            };
            let TableCheck::Checked { keys, unknown } =
                hbs_plan::check_table(device.settings.as_ref(), schema, units)
                    .map_err(|e| settings_error(lang, e))?
            else {
                return Err(hbs_schema::human_format!(
                    lang,
                    "{} · No settings schema",
                    "{} · 설정 스키마 없음",
                    device.name.as_str()
                ));
            };
            let written = |key: &str| device.settings.as_ref()?.get(key).map(|e| &e.value);
            for (param, checked) in schema.iter().zip(keys) {
                let key = param.name.as_str();
                let value = written(key).and_then(|v| match &v.kind {
                    TreeKind::Text(s) => Some(s.clone()),
                    _ => document.text.text(v.range).map(str::to_owned),
                });
                let (state, value) = match checked.state {
                    KeyState::Written { .. } => (BenchFieldState::Written, value),
                    KeyState::Filled { .. } => (
                        BenchFieldState::Default,
                        param.default.as_ref().map(|d| d.value.clone()),
                    ),
                    KeyState::Missing => (BenchFieldState::Missing, None),
                    KeyState::Refused { refusal, .. } => (
                        BenchFieldState::Invalid(refusal_text(lang, &refusal)),
                        value,
                    ),
                    KeyState::SchemaFault { part, kind } => (
                        BenchFieldState::Invalid(schema_text(lang, part, kind)),
                        value,
                    ),
                };
                fields.push(BenchField {
                    device: device.name.clone(),
                    key: key.into(),
                    word: Some(param.type_word.value.clone()),
                    range: param.range.as_ref().map(|r| r.value.clone()),
                    state,
                    value,
                    kind: hbs_catalog::read_type_word(&param.type_word.value, units).ok(),
                    schema: Some(param.clone()),
                });
            }
            for unknown in unknown {
                let value = written(&unknown.key)
                    .and_then(|v| document.text.text(v.range))
                    .map(str::to_owned);
                fields.push(BenchField {
                    device: device.name.clone(),
                    key: unknown.key,
                    word: None,
                    range: None,
                    state: BenchFieldState::Undeclared,
                    value,
                    kind: None,
                    schema: None,
                });
            }
        }
        Ok(Self {
            language: lang,
            document,
            fields,
            issues,
            drivers: shown,
            tree,
            units: units.clone(),
            generation,
        })
    }

    pub fn edit(&self, index: usize, input: &str) -> Result<Patch, String> {
        let lang = self.language;
        let field = self
            .fields
            .get(index)
            .ok_or(lang.label("No setting selected", "선택한 설정 없음"))?;
        let param = field.schema.as_ref().ok_or(lang.label(
            "Edit undeclared settings in the file",
            "선언되지 않은 설정은 파일에서 편집",
        ))?;
        let scalar = match field
            .kind
            .as_ref()
            .ok_or(lang.label("Setting type unavailable", "설정 타입을 확인할 수 없음"))?
        {
            ValueType::Bool => TomlScalar::Bool(
                input
                    .parse()
                    .map_err(|_| lang.label("Enter true or false", "true 또는 false 필요"))?,
            ),
            ValueType::Int => TomlScalar::Integer(
                input
                    .parse()
                    .map_err(|_| lang.label("Enter an integer", "정수 필요"))?,
            ),
            _ => TomlScalar::Text(input.into()),
        };
        let kind = match &scalar {
            TomlScalar::Bool(b) => TreeKind::Bool(*b),
            TomlScalar::Integer(i) => TreeKind::Integer(*i),
            TomlScalar::Text(s) => TreeKind::Text(s.clone()),
        };
        let range = ByteRange { start: 0, end: 0 };
        let value = hbs_schema::TreeTable {
            range,
            entries: vec![hbs_schema::TreeEntry {
                key: field.key.clone(),
                key_range: range,
                value: hbs_schema::TreeValue { range, kind },
            }],
        };
        let check = hbs_plan::check_table(Some(&value), std::slice::from_ref(param), &self.units)
            .map_err(|e| settings_error(lang, e))?;
        let state = match &check {
            TableCheck::Checked { keys, .. } => keys.first().map(|key| &key.state),
            TableCheck::SchemaNotGiven => None,
        };
        match state {
            Some(KeyState::Written { .. }) => {}
            Some(KeyState::Refused { refusal, .. }) => {
                return Err(hbs_schema::human_format!(
                    lang,
                    "Setting rejected · {input} · {}",
                    "설정 값 거부 · {input} · {}",
                    refusal_text(lang, refusal)
                ));
            }
            Some(KeyState::SchemaFault { part, kind }) => {
                return Err(schema_text(lang, *part, *kind));
            }
            _ => {
                return Err(lang
                    .label(
                        "Could not verify the written setting",
                        "쓴 설정 값을 확인할 수 없음",
                    )
                    .into());
            }
        }
        let source = self.document.text.as_bytes();
        let path = [
            "device",
            field.device.as_str(),
            "settings",
            field.key.as_str(),
        ];
        let result = match field.state {
            BenchFieldState::Default | BenchFieldState::Missing => {
                let has_settings = self
                    .tree
                    .root
                    .get("device")
                    .and_then(|e| table(&e.value))
                    .and_then(|t| t.get(field.device.as_str()))
                    .and_then(|e| table(&e.value))
                    .is_some_and(|t| t.get("settings").is_some());
                if has_settings {
                    patch_insert_key(source, &self.tree, &path[..3], &field.key, &scalar)
                } else {
                    patch_append_table(
                        source,
                        &self.tree,
                        &path[..3],
                        &[(field.key.clone(), scalar)],
                    )
                }
            }
            _ => patch_set_value(source, &self.tree, &path, &scalar),
        };
        result.map_err(|e| {
            let cause = match e {
                hbs_files::PatchError::NoSuchPath => lang.label("Key missing", "키가 없음"),
                hbs_files::PatchError::NotAScalar => {
                    lang.label("Value cannot be edited here", "여기서 고칠 수 없는 값")
                }
                hbs_files::PatchError::KeyExists => {
                    lang.label("Key already exists", "키가 이미 있음")
                }
                hbs_files::PatchError::NotATable => {
                    lang.label("No table for this setting", "설정을 넣을 표가 없음")
                }
                hbs_files::PatchError::StaleTree => lang.label("Document is stale", "문서가 낡음"),
            };
            format!("{} · {} · {cause}", field.device.as_str(), field.key)
        })
    }
}
fn settings_error(lang: crate::Language, e: hbs_plan::SettingsError) -> String {
    let hbs_plan::SettingsError::NameTwice { name } = e;
    hbs_schema::human_format!(
        lang,
        "Duplicate setting name · {}",
        "설정 이름이 중복됨 · {}",
        name.as_str()
    )
}
fn setting_kind(lang: crate::Language, kind: hbs_catalog::CatalogKind) -> String {
    use hbs_catalog::CatalogKind as K;
    match kind {
        K::UnitMissing => lang.label("Quantity has no unit", "단위가 없는 양").into(),
        K::UnitUnknown => lang
            .label("Unknown unit spelling", "단위 표에 없는 철자")
            .into(),
        K::DimensionMismatch => lang
            .label(
                "Quantity has a different dimension",
                "선언과 다른 차원의 양",
            )
            .into(),
        K::ValueType => lang
            .label("Value has a different type", "선언된 타입의 값이 아님")
            .into(),
        K::RangeInvalid => lang.label("Invalid range", "범위 형식이 잘못됨").into(),
        K::RangeOrder => lang
            .label(
                "Lower bound exceeds upper bound",
                "범위의 아래 끝이 위 끝보다 큼",
            )
            .into(),
        other => hbs_schema::human_format!(
            lang,
            "Setting diagnostic · {}",
            "설정 진단 · {}",
            other.as_str()
        ),
    }
}
fn refusal_text(lang: crate::Language, reason: &hbs_plan::ValueRefusal) -> String {
    match reason {
        hbs_plan::ValueRefusal::Type(kind) => setting_kind(lang, *kind),
        hbs_plan::ValueRefusal::OutOfRange { range } => hbs_schema::human_format!(
            lang,
            "Outside range · {} .. {}",
            "범위 밖 · {} .. {}",
            crate::value_text_in(&range.0, lang),
            crate::value_text_in(&range.1, lang)
        ),
        hbs_plan::ValueRefusal::Incomparable => lang
            .label(
                "Cannot compare to the setting range",
                "설정 범위와 견줄 수 없음",
            )
            .into(),
    }
}
fn schema_text(
    lang: crate::Language,
    part: hbs_plan::SchemaPart,
    kind: hbs_catalog::CatalogKind,
) -> String {
    let what = match part {
        hbs_plan::SchemaPart::Type => lang.label("Type", "타입"),
        hbs_plan::SchemaPart::Range => lang.label("Range", "범위"),
        hbs_plan::SchemaPart::Default => lang.label("Default", "기본값"),
    };
    hbs_schema::human_format!(
        lang,
        "Settings schema · {what} · {}",
        "설정 스키마 · {what} · {}",
        setting_kind(lang, kind)
    )
}
fn table(value: &hbs_schema::TreeValue) -> Option<&hbs_schema::TreeTable> {
    match &value.kind {
        TreeKind::Table(t) => Some(t),
        _ => None,
    }
}

#[cfg(all(test, feature = "fixtures"))]
#[path = "../tests/bench_document/mod.rs"]
mod tests;

/// The fixed word of a pack's state in `lang` (`ux.md` 3): the word a driver's pack shows, and
/// the bench setup wizard's template row for a pack placed in the project (package UXR-W3H).
pub fn pack_state_text(state: PackState, lang: crate::Language) -> &'static str {
    use hbs_schema::language::StatusWord as W;
    match state {
        PackState::Product => W::ProductLocationVerified.text(lang),
        PackState::ProductUnverified => W::ProductLocationUnverified.text(lang),
        PackState::NotEnabled => W::NotPermitted.text(lang),
        PackState::Development => W::InDevelopment.text(lang),
        PackState::Changed => W::ChangedSinceApproval.text(lang),
        PackState::Enabled => W::ExplicitlyPermitted.text(lang),
    }
}
