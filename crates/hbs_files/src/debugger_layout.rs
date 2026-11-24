//! Optional pack-listed target facts. No architecture, register number or word
//! width follows from a debugger product name or the spelling of a register.
use hbs_bench::ParamSchema;
use hbs_schema::{TreeKind, TreeTable, UnitTable, Value};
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

    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        let tree = crate::parse_toml(bytes).map_err(|e| format!("target layout syntax: {e:?}"))?;
        let root = &tree.root;
        keys(
            root,
            &["version", "register", "breakpoint", "reset", "data"],
        )?;
        if number(root, "version")? != 1 {
            return Err("unsupported target layout version".into());
        }
        let mut value = Self::default();
        if let Some(data) = root.get("data") {
            let TreeKind::Array(ranges) = &data.value.kind else {
                return Err("target data ranges must be an array".into());
            };
            if ranges.len() > 64 {
                return Err("target data range limit".into());
            }
            for range in ranges {
                let bounds = table(&range.kind)?;
                keys(bounds, &["first", "last"])?;
                let bound = |key: &str| match bounds.get(key).map(|e| &e.value.kind) {
                    Some(TreeKind::Integer(v)) => {
                        u64::try_from(*v).map_err(|_| format!("invalid {key} address"))
                    }
                    _ => Err(format!("missing {key} address")),
                };
                let (first, last) = (bound("first")?, bound("last")?);
                if first > last
                    || value
                        .data
                        .iter()
                        .any(|r| first <= r.last && last >= r.first)
                {
                    return Err("invalid or overlapping scalar data ranges".into());
                }
                value.data.push(DataRegion { first, last });
            }
        }
        if let Some(group) = root.get("register") {
            let registers = table(&group.value.kind)?;
            if registers.entries.len() > 256 {
                return Err("target register limit".into());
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
                    return Err("register width, number or PC declaration conflict".into());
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
                _ => return Err("unknown breakpoint kind".into()),
            };
            let size = u8::try_from(number(b, "size")?)
                .ok()
                .filter(|n| *n > 0)
                .ok_or("invalid breakpoint size")?;
            value.breakpoint = Some((kind, size));
        }
        if let Some(entry) = root.get("reset") {
            let r = table(&entry.value.kind)?;
            keys(r, &["server", "dedicated_target"])?;
            if !flag(r, "dedicated_target")? {
                return Err("reset requires a dedicated target declaration".into());
            }
            value.reset = Some(match text(r, "server")? {
                "openocd" => Server::OpenOcd,
                "pyocd" => Server::PyOcd,
                "jlink" => Server::JLink,
                _ => return Err("unrecognized reset protocol".into()),
            });
        }
        Ok(value)
    }
}
fn keys(t: &TreeTable, allowed: &[&str]) -> Result<(), String> {
    if let Some(e) = t
        .entries
        .iter()
        .find(|e| !allowed.contains(&e.key.as_str()))
    {
        return Err(format!("unknown layout declaration {}", e.key));
    }
    Ok(())
}
fn table(k: &TreeKind) -> Result<&TreeTable, String> {
    if let TreeKind::Table(t) = k {
        Ok(t)
    } else {
        Err("target layout table required".into())
    }
}
fn number(t: &TreeTable, key: &str) -> Result<u16, String> {
    match t.get(key).map(|e| &e.value.kind) {
        Some(TreeKind::Integer(n)) => {
            u16::try_from(*n).map_err(|_| format!("invalid {key} number"))
        }
        _ => Err(format!("layout integer {key} missing")),
    }
}
fn flag(t: &TreeTable, key: &str) -> Result<bool, String> {
    match t.get(key).map(|e| &e.value.kind) {
        Some(TreeKind::Bool(v)) => Ok(*v),
        _ => Err(format!("layout bool {key} missing")),
    }
}
fn text<'a>(t: &'a TreeTable, key: &str) -> Result<&'a str, String> {
    match t.get(key).map(|e| &e.value.kind) {
        Some(TreeKind::Text(v)) => Ok(v),
        _ => Err(format!("layout text {key} missing")),
    }
}

pub fn settings(
    pairs: &[(String, TreeKind)],
    schema: &[ParamSchema],
) -> Result<Vec<(String, Value)>, String> {
    if pairs
        .iter()
        .any(|(key, _)| !schema.iter().any(|p| p.name.as_str() == key))
    {
        return Err("undeclared debugger setting".into());
    }
    let units = UnitTable::product();
    schema
        .iter()
        .map(|p| {
            let ty = hbs_catalog::read_type_word(&p.type_word.value, &units)
                .map_err(|e| format!("setting type: {e:?}"))?;
            let raw = pairs
                .iter()
                .find(|(n, _)| n == p.name.as_str())
                .map(|(_, v)| v.clone())
                .or_else(|| p.default.as_ref().map(|v| TreeKind::Text(v.value.clone())))
                .ok_or_else(|| format!("missing setting {}", p.name.as_str()))?;
            let value = hbs_catalog::read_setting_value(&raw, &ty, &units)
                .map_err(|e| format!("debugger setting {}: {e:?}", p.name.as_str()))?;
            Ok((p.name.as_str().to_owned(), value))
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
