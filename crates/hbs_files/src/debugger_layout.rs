//! Optional pack-listed target facts. No architecture, register number or word
//! width follows from a debugger product name or the spelling of a register.
use hbs_bench::ParamSchema;
use hbs_schema::{
    TreeKind, TreeTable, UnitTable, Value, human_text,
    language::{Language, LocalizedText},
};
#[derive(Debug, Default)]
pub struct Layout {
    data: Vec<DataRegion>,
    regs: Vec<Register>,
    pub breakpoint: Option<(u8, u8)>,
    pub reset: Option<Server>,
}
#[derive(Debug, Clone)]
pub struct DataRegion {
    first: u64,
    last: u64,
}
impl DataRegion {
    pub fn contains(&self, start: u64, bytes: u8) -> bool {
        start >= self.first
            && start
                .checked_add(u64::from(bytes).saturating_sub(1))
                .is_some_and(|end| end <= self.last)
    }
}
#[derive(Debug)]
pub struct Register {
    pub name: String,
    pub number: u16,
    pub bytes: u8,
    pub writable: bool,
    pub pc: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Server {
    OpenOcd,
    PyOcd,
    JLink,
}
#[derive(Debug, Clone, Copy)]
pub struct WritableScalar(Scalar);
impl WritableScalar {
    pub fn kind(&self) -> Scalar {
        self.0
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Scalar {
    Data { address: u64, width: u8, big: bool },
    Register { number: u16, width: u8, big: bool },
}
impl Layout {
    pub fn registers(&self) -> &[Register] {
        &self.regs
    }
    pub fn data_word(&self, address: u64, width: u8, big: bool) -> Option<WritableScalar> {
        (matches!(width, 1 | 2 | 4 | 8) && self.data.iter().any(|r| r.contains(address, width)))
            .then_some(WritableScalar(Scalar::Data {
                address,
                width,
                big,
            }))
    }
    pub fn register_word(&self, name: &str, big: bool) -> Option<WritableScalar> {
        let r = self
            .regs
            .iter()
            .find(|r| r.name == name && r.writable && !r.pc)?;
        Some(WritableScalar(Scalar::Register {
            number: r.number,
            width: r.bytes,
            big,
        }))
    }

    /// The layout of `bytes`, or why not in the English words of before (the words a driver
    /// writes to its error stream). [`Layout::read_paired`] gives both languages.
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        Self::read_paired(bytes).map_err(|text| text.english)
    }

    /// [`Layout::read`] with the refusal in both languages (`ux.md` 13.1, package UXR-L1). The
    /// English is the same as [`Layout::read`]'s.
    pub fn read_paired(bytes: &[u8]) -> Result<Self, LocalizedText> {
        let tree = crate::parse_toml(bytes).map_err(|e| LocalizedText {
            // The English words keep their bytes of before (the error's `Debug` form).
            english: format!("target layout syntax: {e:?}"),
            korean: format!("타깃 배치 문법 오류: {}", e.message_in(Language::Korean)),
        })?;
        let root = &tree.root;
        keys(
            root,
            &["version", "register", "breakpoint", "reset", "data"],
        )?;
        if number(root, "version")? != 1 {
            return Err(human_text!(
                "unsupported target layout version",
                "지원하지 않는 타깃 배치 버전"
            ));
        }
        let mut value = Self::default();
        if let Some(data) = root.get("data") {
            let TreeKind::Array(ranges) = &data.value.kind else {
                return Err(human_text!(
                    "target data ranges must be an array",
                    "타깃 자료 구간은 배열이어야 한다"
                ));
            };
            if ranges.len() > 64 {
                return Err(human_text!(
                    "target data range limit",
                    "타깃 자료 구간 개수 한도 초과"
                ));
            }
            for range in ranges {
                let bounds = table(&range.kind)?;
                keys(bounds, &["first", "last"])?;
                let bound = |key: &str| match bounds.get(key).map(|e| &e.value.kind) {
                    Some(TreeKind::Integer(v)) => u64::try_from(*v).map_err(|_| {
                        human_text!("invalid {key} address", "{key} 주소가 잘못되었다")
                    }),
                    _ => Err(human_text!("missing {key} address", "{key} 주소 없음")),
                };
                let (first, last) = (bound("first")?, bound("last")?);
                if first > last
                    || value
                        .data
                        .iter()
                        .any(|r| first <= r.last && last >= r.first)
                {
                    return Err(human_text!(
                        "invalid or overlapping scalar data ranges",
                        "스칼라 자료 구간이 잘못되었거나 겹친다"
                    ));
                }
                value.data.push(DataRegion { first, last });
            }
        }
        if let Some(group) = root.get("register") {
            let registers = table(&group.value.kind)?;
            if registers.entries.len() > 256 {
                return Err(human_text!(
                    "target register limit",
                    "타깃 레지스터 개수 한도 초과"
                ));
            }
            for entry in &registers.entries {
                let r = table(&entry.value.kind)?;
                keys(r, &["number", "bytes", "writable", "pc"])?;
                let n = number(r, "number")?;
                let w = number(r, "bytes")?;
                let pc = flag(r, "pc")?;
                let writable = flag(r, "writable")?;
                if (pc && writable)
                    || !matches!(w, 1 | 2 | 4 | 8)
                    || value
                        .regs
                        .iter()
                        .any(|other| other.number == n || (other.pc && pc))
                {
                    return Err(human_text!(
                        "register width, number or PC declaration conflict",
                        "레지스터의 너비, 번호나 PC 선언이 맞지 않는다"
                    ));
                }
                value.regs.push(Register {
                    name: entry.key.clone(),
                    number: n,
                    bytes: w as u8,
                    writable,
                    pc,
                });
            }
        }
        if let Some(entry) = root.get("breakpoint") {
            let b = table(&entry.value.kind)?;
            keys(b, &["kind", "size"])?;
            let kind = match text(b, "kind")? {
                "hardware" => 1,
                "software" => 0,
                _ => {
                    return Err(human_text!(
                        "unknown breakpoint kind",
                        "알 수 없는 중단점 종류"
                    ));
                }
            };
            let size = u8::try_from(number(b, "size")?)
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| {
                    human_text!("invalid breakpoint size", "중단점 크기가 잘못되었다")
                })?;
            value.breakpoint = Some((kind, size));
        }
        if let Some(entry) = root.get("reset") {
            let r = table(&entry.value.kind)?;
            keys(r, &["server", "dedicated_target"])?;
            if !flag(r, "dedicated_target")? {
                return Err(human_text!(
                    "reset requires a dedicated target declaration",
                    "reset에는 전용 타깃 선언이 필요하다"
                ));
            }
            value.reset = Some(match text(r, "server")? {
                "openocd" => Server::OpenOcd,
                "pyocd" => Server::PyOcd,
                "jlink" => Server::JLink,
                _ => {
                    return Err(human_text!(
                        "unrecognized reset protocol",
                        "알 수 없는 reset 프로토콜"
                    ));
                }
            });
        }
        Ok(value)
    }
}
fn keys(t: &TreeTable, allowed: &[&str]) -> Result<(), LocalizedText> {
    if let Some(e) = t
        .entries
        .iter()
        .find(|e| !allowed.contains(&e.key.as_str()))
    {
        let key = &e.key;
        return Err(human_text!(
            "unknown layout declaration {key}",
            "알 수 없는 배치 선언: {key}"
        ));
    }
    Ok(())
}
fn table(k: &TreeKind) -> Result<&TreeTable, LocalizedText> {
    if let TreeKind::Table(t) = k {
        Ok(t)
    } else {
        Err(human_text!(
            "target layout table required",
            "타깃 배치의 표가 필요하다"
        ))
    }
}
fn number(t: &TreeTable, key: &str) -> Result<u16, LocalizedText> {
    match t.get(key).map(|e| &e.value.kind) {
        Some(TreeKind::Integer(n)) => u16::try_from(*n)
            .map_err(|_| human_text!("invalid {key} number", "{key} 수가 잘못되었다")),
        _ => Err(human_text!(
            "layout integer {key} missing",
            "배치의 정수 {key} 없음"
        )),
    }
}
fn flag(t: &TreeTable, key: &str) -> Result<bool, LocalizedText> {
    match t.get(key).map(|e| &e.value.kind) {
        Some(TreeKind::Bool(v)) => Ok(*v),
        _ => Err(human_text!(
            "layout bool {key} missing",
            "배치의 참거짓 값 {key} 없음"
        )),
    }
}
fn text<'a>(t: &'a TreeTable, key: &str) -> Result<&'a str, LocalizedText> {
    match t.get(key).map(|e| &e.value.kind) {
        Some(TreeKind::Text(v)) => Ok(v),
        _ => Err(human_text!(
            "layout text {key} missing",
            "배치의 글 {key} 없음"
        )),
    }
}

/// The debugger settings of `pairs` read with `schema`, or why not in the English words of
/// before. [`settings_paired`] gives both languages.
pub fn settings(
    pairs: &[(String, TreeKind)],
    schema: &[ParamSchema],
) -> Result<Vec<(String, Value)>, String> {
    settings_paired(pairs, schema).map_err(|text| text.english)
}

/// [`settings`] with the refusal in both languages (`ux.md` 13.1, package UXR-L1). The English
/// is the same as [`settings`]'s.
pub fn settings_paired(
    pairs: &[(String, TreeKind)],
    schema: &[ParamSchema],
) -> Result<Vec<(String, Value)>, LocalizedText> {
    if pairs
        .iter()
        .any(|(key, _)| !schema.iter().any(|p| p.name.as_str() == key))
    {
        return Err(human_text!(
            "undeclared debugger setting",
            "선언되지 않은 디버거 설정"
        ));
    }
    let units = UnitTable::product();
    schema
        .iter()
        .map(|p| {
            let name = p.name.as_str();
            let ty = hbs_catalog::read_type_word(&p.type_word.value, &units).map_err(|e| {
                // The English keeps its bytes of before (the kind's `Debug` form); the Korean
                // names the kind by its spelling.
                LocalizedText {
                    english: format!("setting type: {e:?}"),
                    korean: format!("설정 타입 오류: {}", e.as_str()),
                }
            })?;
            let raw = pairs
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| v.clone())
                .or_else(|| p.default.as_ref().map(|v| TreeKind::Text(v.value.clone())))
                .ok_or_else(|| human_text!("missing setting {name}", "설정 없음: {name}"))?;
            let value =
                hbs_catalog::read_setting_value(&raw, &ty, &units).map_err(|e| LocalizedText {
                    english: format!("debugger setting {name}: {e:?}"),
                    korean: format!("디버거 설정 {name}: {}", e.as_str()),
                })?;
            Ok((name.to_owned(), value))
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../../../fixtures/s5/debugger/target-layout.toml");
    #[test]
    fn only_complete_data_words_and_explicitly_writable_data_registers_are_admitted() {
        let layout = Layout::read(EXAMPLE.as_bytes()).unwrap();
        assert!(layout.data_word(4096, 4, false).is_some());
        assert!(layout.data_word(4097, 4, false).is_none());
        assert!(layout.data_word(u64::MAX, 2, true).is_none());
        assert!(layout.register_word("counter", false).is_some());
        assert!(layout.register_word("position", false).is_none());
        for wrong in [
            EXAMPLE.replace("number = 7", "number = 2"),
            EXAMPLE.replace("writable = false", "writable = true"),
            EXAMPLE.replace("bytes = 2", "bytes = 3"),
            EXAMPLE.replace("dedicated_target = true", "dedicated_target = false"),
            EXAMPLE.replace("version = 1", "version = 2"),
        ] {
            assert!(Layout::read(wrong.as_bytes()).is_err());
        }
    }
}
