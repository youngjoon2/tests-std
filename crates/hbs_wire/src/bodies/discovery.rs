use super::*;
use crate::discovery::{
    CANDIDATES_MAX, DiscoveryCandidate, DiscoveryHint, DiscoveryQuery, DiscoveryResult,
};
use crate::{control::DiscoveryIssueKind, discovery::DiscoveryIssue};

bodies!(DiscoveryQuery, DiscoveryResult);
impl Shape for DiscoveryQuery {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("driver", &self.driver);
        out.string("transport", &self.transport);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            driver: fields.string("driver")?,
            transport: fields.string("transport")?,
        })
    }
}
impl Shape for DiscoveryHint {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        for (key, value) in [
            ("vendor", &self.vendor),
            ("model", &self.model),
            ("serial", &self.serial),
            ("location", &self.location),
        ] {
            if let Some(text) = value {
                out.string(key, text);
            }
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            vendor: fields.opt_string("vendor")?,
            model: fields.opt_string("model")?,
            serial: fields.opt_string("serial")?,
            location: fields.opt_string("location")?,
        })
    }
}
impl Shape for DiscoveryCandidate {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("address", &self.address);
        out.object("hint", |out| self.hint.write(out))
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            address: fields.string("address")?,
            hint: fields.object("hint", DiscoveryHint::read)?,
        })
    }
}
impl Shape for DiscoveryIssue {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "kind",
            spelling(
                "kind",
                &self.kind,
                DiscoveryIssueKind::as_str,
                DiscoveryIssueKind::parse,
            )?,
        );
        if let Some(v) = &self.address {
            out.string("address", v);
        }
        if let Some(v) = &self.transport {
            out.string("transport", v);
        }
        if let Some(v) = self.index {
            out.number("index", v);
        }
        if let Some(v) = &self.operation {
            out.string("operation", v);
        }
        if let Some(v) = self.code {
            out.number("code", v);
        }
        if let Some(v) = &self.detail {
            out.string("detail", v);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            kind: known(f, "kind", DiscoveryIssueKind::parse)?,
            address: f.opt_string("address")?,
            transport: f.opt_string("transport")?,
            index: f.opt("index").map(|v| v.u64("index")).transpose()?,
            operation: f.opt_string("operation")?,
            code: f.opt("code").map(|v| v.i64("code")).transpose()?,
            detail: f.opt_string("detail")?,
        })
    }
}
impl Shape for DiscoveryResult {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if self.candidates.len() > CANDIDATES_MAX || self.issues.len() > CANDIDATES_MAX {
            return Err(WireError::Unencodable {
                detail: "candidate list exceeds its limit".into(),
            });
        }
        out.array("candidates", |items| {
            self.candidates
                .iter()
                .try_for_each(|v| items.object(|out| v.write(out)))
        })?;
        if !self.issues.is_empty() {
            out.array("issues", |items| {
                self.issues
                    .iter()
                    .try_for_each(|issue| items.object(|out| issue.write(out)))
            })?;
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        if fields.req("candidates")?.items("candidates")?.len() > CANDIDATES_MAX {
            return Err(WireError::WrongType {
                field: "candidates",
            });
        }
        Ok(Self {
            issues: if let Some(list) = fields.opt("issues") {
                if list.items("issues")?.len() > CANDIDATES_MAX {
                    return Err(WireError::WrongType { field: "issues" });
                }
                fields.objects("issues", DiscoveryIssue::read)?
            } else {
                Vec::new()
            },
            candidates: fields.objects("candidates", DiscoveryCandidate::read)?,
        })
    }
}
