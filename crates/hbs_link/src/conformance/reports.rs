//! Independent byte-peer interpretation of HID envelope declarations.
use super::Selection;
use crate::conformance::Said;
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
fn not_integer(key: &str) -> Said {
    human!(
        "peer: {key} must be an integer",
        "상대: {key}는 정수여야 한다"
    )
}
impl Layouts {
    pub(super) fn read(desc: &Descriptor, settings: &[Selection]) -> Result<Self, Said> {
        let Some(transport) = desc
            .transport
            .as_ref()
            .filter(|t| t.kind.value.as_str() == "hid")
        else {
            return Ok(Self::default());
        };
        let number = |key: &str| -> Result<i128, Said> {
            let declared = transport
                .values
                .iter()
                .find(|(n, _)| n.value.as_str() == key);
            let selected = settings.iter().find(|v| v.name.as_str() == key);
            match (declared, selected) {
                (Some((_, v)), None) => match v.value {
                    SettingAtom::Integer(n) => Ok(n),
                    _ => Err(not_integer(key)),
                },
                (None, Some(v)) => match v.value {
                    Value::Int(n) => Ok(n),
                    _ => Err(not_integer(key)),
                },
                _ => Err(human!(
                    "peer: expected one declaration of {key}",
                    "상대: {key}의 선언은 하나여야 한다"
                )),
            }
        };
        let report = |id, size| -> Result<Option<Report>, Said> {
            let id = u8::try_from(number(id)?).map_err(|_| {
                human!(
                    "peer: HID identifier out of range",
                    "상대: HID 보고서 번호가 범위 밖이다"
                )
            })?;
            let len = u16::try_from(number(size)?)
                .ok()
                .filter(|n| *n != 0)
                .ok_or_else(|| {
                    human!(
                        "peer: HID length out of range",
                        "상대: HID 보고서 길이가 범위 밖이다"
                    )
                })?;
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
pub(super) fn envelope(layout: Option<Report>, mut payload: Vec<u8>) -> Result<Vec<u8>, Said> {
    if let Some(report) = layout {
        if payload.len() + 1 != report.len {
            return Err(human!(
                "peer: HID payload differs from declared report length",
                "상대: HID 몸이 선언한 보고서 길이와 다르다"
            ));
        }
        payload.insert(0, report.id);
    }
    Ok(payload)
}
pub(super) fn payload(layout: Option<Report>, bytes: &[u8]) -> Result<&[u8], Said> {
    match layout {
        None => Ok(bytes),
        Some(report) if bytes.len() == report.len && bytes.first() == Some(&report.id) => {
            Ok(&bytes[1..])
        }
        Some(_) => Err(human!(
            "peer: HID report ID or length differs",
            "상대: HID 보고서 번호나 길이가 다르다"
        )),
    }
}
