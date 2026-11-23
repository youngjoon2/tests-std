//! A Windows HID report includes the report ID in byte zero, even for unnumbered reports.
//! Input and output lengths come from separate HIDP_CAPS fields. One transfer is one report.
use std::num::NonZeroU16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportLayout {
    pub id: u8,
    pub length: NonZeroU16,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportError {
    Length { expected: usize, actual: usize },
    Id { expected: u8, actual: u8 },
}
impl ReportLayout {
    pub fn payload<'a>(&self, report: &'a [u8]) -> Result<&'a [u8], ReportError> {
        let expected = usize::from(self.length.get());
        if report.len() != expected {
            return Err(ReportError::Length {
                expected,
                actual: report.len(),
            });
        }
        if report[0] != self.id {
            return Err(ReportError::Id {
                expected: self.id,
                actual: report[0],
            });
        }
        Ok(&report[1..])
    }
    pub fn output(&self, payload: &[u8]) -> Result<Vec<u8>, ReportError> {
        let expected = usize::from(self.length.get()) - 1;
        if payload.len() != expected {
            return Err(ReportError::Length {
                expected,
                actual: payload.len(),
            });
        }
        let mut report = Vec::with_capacity(usize::from(self.length.get()));
        report.push(self.id);
        report.extend_from_slice(payload);
        Ok(report)
    }
}
