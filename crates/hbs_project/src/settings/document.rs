use super::*;
use serde_json::Value;
use std::{collections::HashSet, ops::Range};

#[derive(Clone, Debug)]
struct Field {
    key: String,
    start: usize,
    value: Range<usize>,
}
#[derive(Clone, Debug)]
pub(super) struct Document {
    source: String,
    fields: Vec<Field>,
    open: usize,
}

impl Document {
    pub fn parse(bytes: &[u8]) -> Result<Self, SettingsProblem> {
        if bytes.len() > MAX_SETTINGS_BYTES {
            return Err(SettingsProblem::new(
                ProblemKind::TooLarge,
                "설정 파일 상한 1 MiB 초과",
            ));
        }
        let source = std::str::from_utf8(bytes).map_err(|e| {
            SettingsProblem::new(
                ProblemKind::Utf8,
                format!("UTF-8이 아님 · 바이트 {}", e.valid_up_to()),
            )
        })?;
        let offset = if source.starts_with('\u{feff}') { 3 } else { 0 };
        let value: Box<serde_json::value::RawValue> = serde_json::from_str(&source[offset..])
            .map_err(|e| SettingsProblem {
                kind: ProblemKind::Syntax,
                message: format!("JSON 구문 오류: {e}"),
                line: Some(e.line()),
                excerpt: source
                    .lines()
                    .nth(e.line().saturating_sub(1))
                    .map(|s| s.chars().take(240).collect()),
            })?;
        if !value.get().starts_with('{') {
            return Err(SettingsProblem::new(
                ProblemKind::TopLevel,
                "최상위는 JSON 객체여야 함",
            ));
        }
        let mut scanner = Scanner {
            source,
            pos: offset,
            depth: 0,
        };
        scanner.ws();
        let open = scanner.pos;
        let fields = scanner.object()?;
        Ok(Self {
            source: source.to_owned(),
            fields,
            open,
        })
    }
    pub fn empty() -> Self {
        Self {
            source: "{\n}\n".into(),
            fields: Vec::new(),
            open: 0,
        }
    }
    pub fn bytes(&self) -> &[u8] {
        self.source.as_bytes()
    }
    pub fn states(&self) -> ([ItemState; SettingKey::ALL.len()], Arc<[UnknownSetting]>) {
        let mut items = std::array::from_fn(|_| ItemState::Empty);
        let mut unknown = Vec::new();
        for field in &self.fields {
            let raw = &self.source[field.value.clone()];
            if let Some(key) = SettingKey::ALL
                .into_iter()
                .find(|key| key.name() == field.key)
            {
                items[key.index()] = parse_item(key, raw);
            } else {
                unknown.push(UnknownSetting {
                    key: field.key.as_str().into(),
                    raw: raw.into(),
                });
            }
        }
        (items, unknown.into())
    }
    pub fn edit(
        &self,
        key: SettingKey,
        value: Option<&SettingValue>,
    ) -> Result<Self, SettingsProblem> {
        let replacement = value.map(|value| encode(key, value)).transpose()?;
        let mut source = self.source.clone();
        match (
            self.fields.iter().position(|field| field.key == key.name()),
            replacement,
        ) {
            (Some(i), Some(value)) => source.replace_range(self.fields[i].value.clone(), &value),
            (Some(i), None) => {
                let field = &self.fields[i];
                let range = if let Some(next) = self.fields.get(i + 1) {
                    field.start..next.start
                } else if i > 0 {
                    self.fields[i - 1].value.end..field.value.end
                } else {
                    field.start..field.value.end
                };
                source.replace_range(range, "");
            }
            (None, Some(value)) => {
                if let Some(last) = self.fields.last() {
                    source.insert_str(last.value.end, &format!(",\n  \"{}\": {value}", key.name()));
                } else {
                    source.insert_str(self.open + 1, &format!("\n  \"{}\": {value}", key.name()));
                }
            }
            (None, None) => {}
        }
        Self::parse(source.as_bytes())
    }
}

fn encode(key: SettingKey, value: &SettingValue) -> Result<String, SettingsProblem> {
    let value = match value {
        SettingValue::Theme(theme) if key == SettingKey::Theme => {
            Value::String(theme.text().into())
        }
        SettingValue::Font(size) if matches!(key, SettingKey::UiFont | SettingKey::ContentFont) => {
            Value::from(*size)
        }
        SettingValue::Path(path) if key.is_path() => Value::String(path.clone()),
        _ => {
            return Err(SettingsProblem::new(
                ProblemKind::InvalidValue,
                "항목과 값의 종류가 다름",
            ));
        }
    };
    let raw = value.to_string();
    match parse_item(key, &raw) {
        ItemState::Invalid { mut problem, .. } => {
            problem.excerpt = Some(raw.chars().take(240).collect());
            Err(problem)
        }
        _ => Ok(raw),
    }
}

fn parse_item(key: SettingKey, raw: &str) -> ItemState {
    let invalid = |kind, message| ItemState::Invalid {
        raw: raw.into(),
        problem: SettingsProblem::new(kind, message),
    };
    let value: Value = match serde_json::from_str(raw) {
        Ok(value) => value,
        Err(e) => return invalid(ProblemKind::Syntax, e.to_string()),
    };
    if key == SettingKey::Theme {
        return match value.as_str() {
            Some("system") => ItemState::Value(SettingValue::Theme(SettingsTheme::System)),
            Some("light") => ItemState::Value(SettingValue::Theme(SettingsTheme::Light)),
            Some("dark") => ItemState::Value(SettingValue::Theme(SettingsTheme::Dark)),
            Some(_) => invalid(ProblemKind::UnknownValue, "이 버전이 모르는 값".into()),
            None => invalid(
                ProblemKind::InvalidValue,
                "테마 모드는 문자열이어야 함".into(),
            ),
        };
    }
    if matches!(key, SettingKey::UiFont | SettingKey::ContentFont) {
        return match value.as_i64() {
            Some(size)
                if (i64::from(FONT_MIN)..=i64::from(FONT_MAX)).contains(&size)
                    && !raw.contains(['.', 'e', 'E']) =>
            {
                ItemState::Value(SettingValue::Font(size as i32))
            }
            _ => invalid(
                ProblemKind::InvalidValue,
                "글꼴 크기는 12~24의 JSON 정수여야 함".into(),
            ),
        };
    }
    match value.as_str() {
        Some(path)
            if valid_path(path)
                && key == SettingKey::CodexCli
                && !std::path::Path::new(path)
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("exe")) =>
        {
            invalid(ProblemKind::InvalidPath, "Codex CLI는 .exe 파일만 허용 · .cmd/.bat 실행 안 함".into())
        }
        Some(path) if valid_path(path) => ItemState::Value(SettingValue::Path(path.into())),
        _ => invalid(ProblemKind::InvalidPath, "절대 파일 경로 필요 · 빈 값/따옴표/장치/상위 이동/ADS/와일드카드/끝 점·공백은 허용하지 않음".into()),
    }
}

/// Same accepted Windows path components as the file interface, but settings
/// additionally require an absolute path (no current-directory resolution).
pub(super) fn valid_path(text: &str) -> bool {
    use std::path::{Component, Path, Prefix};
    let path = Path::new(text);
    if !path.is_absolute() || text.is_empty() {
        return false;
    }
    path.components().all(|component| match component {
        Component::Prefix(prefix) => matches!(
            prefix.kind(),
            Prefix::Disk(_)
                | Prefix::VerbatimDisk(_)
                | Prefix::UNC(_, _)
                | Prefix::VerbatimUNC(_, _)
        ),
        Component::RootDir | Component::CurDir => true,
        Component::Normal(name) => {
            let Some(name) = name.to_str() else {
                return false;
            };
            if name.ends_with([' ', '.'])
                || name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c))
            {
                return false;
            }
            let stem = name.split('.').next().map(str::to_ascii_uppercase);
            let Some(stem) = stem else {
                return false;
            };
            if matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            ) {
                return false;
            }
            !((stem.starts_with("COM") || stem.starts_with("LPT"))
                && matches!(
                    &stem[3..],
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                ))
        }
        _ => false,
    })
}

// serde_json first validates grammar without converting unknown numbers to f64.
// This bounded walk finds source
// spans and rejects duplicate *decoded* keys, including nested unknown objects.
struct Scanner<'a> {
    source: &'a str,
    pos: usize,
    depth: usize,
}
impl Scanner<'_> {
    fn enter(&mut self) -> Result<(), SettingsProblem> {
        // ST-3: bound recursive stack independently of the byte limit. Settings
        // have no nesting; 128 allows unknown data without unbounded recursion.
        const MAX_DEPTH: usize = 128;
        if self.depth == MAX_DEPTH {
            return Err(SettingsProblem::new(
                ProblemKind::Syntax,
                "JSON 중첩 깊이 상한 128 초과",
            ));
        }
        self.depth += 1;
        Ok(())
    }
    fn ws(&mut self) {
        while self
            .source
            .as_bytes()
            .get(self.pos)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.pos += 1;
        }
    }
    fn string(&mut self) -> Range<usize> {
        let start = self.pos;
        self.pos += 1;
        while let Some(&byte) = self.source.as_bytes().get(self.pos) {
            self.pos += 1;
            if byte == b'\\' {
                self.pos += 1;
            } else if byte == b'"' {
                break;
            }
        }
        start..self.pos
    }
    fn object(&mut self) -> Result<Vec<Field>, SettingsProblem> {
        self.enter()?;
        self.pos += 1;
        self.ws();
        let mut fields = Vec::new();
        let mut keys = HashSet::new();
        while self.source.as_bytes().get(self.pos) != Some(&b'}') {
            let start = self.pos;
            let span = self.string();
            let key: String = serde_json::from_str(&self.source[span])
                .map_err(|e| SettingsProblem::new(ProblemKind::Syntax, e.to_string()))?;
            if !keys.insert(key.clone()) {
                return Err(SettingsProblem {
                    kind: ProblemKind::DuplicateKey,
                    message: format!("한 객체에 같은 키가 둘: {key}"),
                    line: Some(self.source[..start].bytes().filter(|b| *b == b'\n').count() + 1),
                    excerpt: Some(key),
                });
            }
            self.ws();
            self.pos += 1;
            self.ws();
            let value_start = self.pos;
            self.value()?;
            fields.push(Field {
                key,
                start,
                value: value_start..self.pos,
            });
            self.ws();
            if self.source.as_bytes().get(self.pos) == Some(&b',') {
                self.pos += 1;
                self.ws();
            } else {
                break;
            }
        }
        self.pos += 1;
        self.depth -= 1;
        Ok(fields)
    }
    fn value(&mut self) -> Result<(), SettingsProblem> {
        match self.source.as_bytes().get(self.pos) {
            Some(b'{') => {
                self.object()?;
            }
            Some(b'[') => {
                self.enter()?;
                self.pos += 1;
                self.ws();
                while self.source.as_bytes().get(self.pos) != Some(&b']') {
                    self.value()?;
                    self.ws();
                    if self.source.as_bytes().get(self.pos) == Some(&b',') {
                        self.pos += 1;
                        self.ws();
                    } else {
                        break;
                    }
                }
                self.pos += 1;
                self.depth -= 1;
            }
            Some(b'"') => {
                self.string();
            }
            _ => {
                while self
                    .source
                    .as_bytes()
                    .get(self.pos)
                    .is_some_and(|b| !b.is_ascii_whitespace() && !b",]}".contains(b))
                {
                    self.pos += 1;
                }
            }
        }
        Ok(())
    }
}
