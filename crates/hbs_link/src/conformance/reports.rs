//! Independent byte-peer interpretation of HID envelope declarations.
use super::Selection;
use hbs_bench::descriptor::{Descriptor, SettingAtom};
use hbs_schema::Value;

#[derive(Clone, Copy, Default)]
pub(super) struct Layouts {
    pub(super) input: Option<Report>,
    pub(super) output: Option<Report>,
}
#[derive(Clone, Copy)]
pub(super) struct Report {
    id: u8,
    len: usize,
}
impl Layouts {
    pub(super) fn read(desc: &Descriptor, settings: &[Selection]) -> Result<Self, String> {
        let Some(transport) = desc
            .transport
            .as_ref()
            .filter(|t| t.kind.value.as_str() == "hid")
        else {
            return Ok(Self::default());
        };
        let number = |key: &str| -> Result<i128, String> {
            let declared = transport
                .values
                .iter()
                .find(|(n, _)| n.value.as_str() == key);
            let selected = settings.iter().find(|v| v.name.as_str() == key);
            match (declared, selected) {
                (Some((_, v)), None) => match v.value {
                    SettingAtom::Integer(n) => Ok(n),
                    _ => Err(format!("peer: {key} must be an integer")),
                },
                (None, Some(v)) => match v.value {
                    Value::Int(n) => Ok(n),
                    _ => Err(format!("peer: {key} must be an integer")),
                },
                _ => Err(format!("peer: expected one declaration of {key}")),
            }
        };
        let report = |id, size| -> Result<Option<Report>, String> {
            let id = u8::try_from(number(id)?).map_err(|_| "peer: HID identifier out of range")?;
            let len = u16::try_from(number(size)?)
                .ok()
                .filter(|n| *n != 0)
                .ok_or("peer: HID length out of range")?;
            Ok(Some(Report {
                id,
                len: usize::from(len),
            }))
        };
        Ok(Self {
            input: report("input_id", "input_bytes")?,
            output: report("output_id", "output_bytes")?,
        })
    }
}
pub(super) fn envelope(layout: Option<Report>, mut payload: Vec<u8>) -> Result<Vec<u8>, String> {
    if let Some(report) = layout {
        if payload.len() + 1 != report.len {
            return Err("peer: HID payload differs from declared report length".into());
        }
        payload.insert(0, report.id);
    }
    Ok(payload)
}
pub(super) fn payload(layout: Option<Report>, bytes: &[u8]) -> Result<&[u8], String> {
    match layout {
        None => Ok(bytes),
        Some(report) if bytes.len() == report.len && bytes.first() == Some(&report.id) => {
            Ok(&bytes[1..])
        }
        Some(_) => Err("peer: HID report ID or length differs".into()),
    }
}
