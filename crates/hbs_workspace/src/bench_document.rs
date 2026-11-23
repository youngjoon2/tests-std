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
        matches!(self.state, PackState::Enabled | PackState::Product)
    }
    pub fn pack_status(&self) -> &'static str {
        match self.state {
            PackState::Product => "제품 자리(확인됨)",
            PackState::ProductUnverified => "제품 자리(미검증)",
            PackState::NotEnabled => "허용 안 됨",
            PackState::Development => "개발 중",
            PackState::Changed => "허용 뒤 바뀜",
            PackState::Enabled => "허용 기록",
        }
    }
    pub fn identity_label(&self) -> String {
        let template = if self.unverified_template {
            " · 템플릿(미검증)"
        } else {
            ""
        };
        format!(
            "{} · {}{template}",
            self.driver.as_str(),
            self.pack.as_str()
        )
    }
    pub fn description(&self) -> String {
        format!("{} · {}", self.identity_label(), self.pack_status())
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
    pub document: Arc<DocumentSnapshot>,
    pub fields: Vec<BenchField>,
    pub issues: Vec<String>,
    pub drivers: Vec<(Name, String)>,
    pub generation: hbs_catalog::Generation,
    tree: Tree,
    units: UnitTable,
}

impl BenchForm {
    pub fn read(document: Arc<DocumentSnapshot>, ready: &RegistryReady) -> Result<Self, String> {
        Self::from_schemas(
            document,
            ready.snapshot().generation,
            ready.bench_drivers(),
            ready.snapshot().registry.units(),
        )
    }
    fn from_schemas(
        document: Arc<DocumentSnapshot>,
        generation: hbs_catalog::Generation,
        drivers: &[BenchDriverFields],
        units: &UnitTable,
    ) -> Result<Self, String> {
        let tree = hbs_files::parse_toml(document.text.as_bytes())
            .map_err(|e| format!("벤치 TOML · {e:?}"))?;
        let decoded = hbs_bench::decode_bench(&tree, None);
        let bench = decoded
            .value
            .ok_or_else(|| format!("벤치 파일 · {:?}", decoded.diagnostics))?;
        let mut fields = Vec::new();
        let mut issues = Vec::new();
        let mut shown = Vec::new();
        for device in bench.devices {
            let mut found = drivers.iter().filter(|d| d.driver == device.driver.value);
            let schema = match (found.next(), found.next()) {
                (Some(driver), None) => {
                    shown.push((device.name.clone(), driver.description()));
                    driver.settings.as_slice()
                }
                (first, _) => {
                    let reason = if first.is_some() {
                        "드라이버 선언이 둘 이상"
                    } else {
                        "설정 스키마 없음"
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
                    .map_err(|e| format!("설정 스키마 · {e:?}"))?
            else {
                return Err(format!("{} · 설정 스키마 없음", device.name.as_str()));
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
                    KeyState::Refused { refusal, .. } => {
                        (BenchFieldState::Invalid(format!("{refusal:?}")), value)
                    }
                    KeyState::SchemaFault { part, kind } => (
                        BenchFieldState::Invalid(format!("{part:?} · {kind:?}")),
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
        let field = self.fields.get(index).ok_or("선택한 설정 없음")?;
        let param = field
            .schema
            .as_ref()
            .ok_or("선언되지 않은 설정은 파일에서 편집")?;
        let scalar = match field.kind.as_ref().ok_or("설정 타입을 확인할 수 없음")? {
            ValueType::Bool => TomlScalar::Bool(input.parse().map_err(|_| "true 또는 false 필요")?),
            ValueType::Int => TomlScalar::Integer(input.parse().map_err(|_| "정수 필요")?),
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
            .map_err(|e| format!("{e:?}"))?;
        match &check {
            TableCheck::Checked { keys, .. }
                if matches!(
                    keys.as_slice(),
                    [hbs_plan::KeyCheck {
                        state: KeyState::Written { .. },
                        ..
                    }]
                ) => {}
            _ => return Err(format!("설정 값 거부 · {input} · {check:?}")),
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
        result.map_err(|e| format!("{} · {} · {e:?}", field.device.as_str(), field.key))
    }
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
