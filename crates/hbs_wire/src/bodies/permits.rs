//! `permit.manage` (contract change UXR-C4, package UXR-W3I): the request and the answer.
use super::*;
use crate::control::{
    DeviceIdentity, PermitAction, PermitDevice, PermitEntry, PermitOperation, PermitReport,
};
bodies!(PermitAction, PermitReport);

/// A test bundle has the one text form of a digest (`sha256:` and 64 lowercase hexadecimal
/// digits), as the permit file stores it.
fn bundle_text(value: &str) -> Result<(), WireError> {
    if hbs_schema::Digest::new(value).is_none() {
        return Err(bad(
            "test_bundle is not sha256: and 64 lowercase hexadecimal digits",
        ));
    }
    Ok(())
}

impl Shape for PermitAction {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string(
            "operation",
            spelling(
                "operation",
                &self.operation,
                PermitOperation::as_str,
                PermitOperation::parse,
            )?,
        );
        if let Some(permit) = &self.permit {
            o.string("permit", permit);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            operation: known(f, "operation", PermitOperation::parse)?,
            permit: f.opt_string("permit")?,
        })
    }
}

impl Shape for PermitDevice {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("device", &self.device);
        o.string(
            "identity",
            spelling(
                "identity",
                &self.identity,
                DeviceIdentity::as_str,
                DeviceIdentity::parse,
            )?,
        );
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            device: f.string("device")?,
            identity: known(f, "identity", DeviceIdentity::parse)?,
        })
    }
}

impl Shape for PermitEntry {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("permit", &self.permit);
        o.string("bench", &self.bench);
        o.string("profile", &self.profile);
        o.array("devices", |a| {
            self.devices
                .iter()
                .try_for_each(|v| a.object(|o| v.write(o)))
        })?;
        o.number("expires_utc", self.expires_utc);
        if let Some(expired) = self.expired {
            o.bool("expired", expired);
        }
        if let Some(bundle) = &self.test_bundle {
            bundle_text(bundle)?;
            o.string("test_bundle", bundle);
        }
        o.bool("without_watchdog", self.without_watchdog);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let entry = Self {
            permit: f.string("permit")?,
            bench: f.string("bench")?,
            profile: f.string("profile")?,
            devices: f.objects("devices", PermitDevice::read)?,
            expires_utc: f.req("expires_utc")?.i64("expires_utc")?,
            expired: f.opt("expired").map(|v| v.bool("expired")).transpose()?,
            test_bundle: f.opt_string("test_bundle")?,
            without_watchdog: f.bool("without_watchdog")?,
        };
        if let Some(bundle) = &entry.test_bundle {
            bundle_text(bundle)?;
        }
        Ok(entry)
    }
}

/// Every entry says whether it has expired exactly when the answer says when it was made: an
/// expiry state without that moment, or a moment with an entry that does not say, is no answer
/// of this contract.
fn expiry_shape(report: &PermitReport) -> Result<(), WireError> {
    let timed = report.listed_utc.is_some();
    if report.permits.iter().any(|p| p.expired.is_some() != timed) {
        return Err(bad("expired is present exactly when listed_utc is"));
    }
    Ok(())
}

impl Shape for PermitReport {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        expiry_shape(self)?;
        if let Some(listed) = self.listed_utc {
            o.number("listed_utc", listed);
        }
        o.array("permits", |a| {
            self.permits
                .iter()
                .try_for_each(|v| a.object(|o| v.write(o)))
        })?;
        if let Some(revoked) = &self.revoked {
            o.string("revoked", revoked);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let report = Self {
            listed_utc: f
                .opt("listed_utc")
                .map(|v| v.i64("listed_utc"))
                .transpose()?,
            permits: f.objects("permits", PermitEntry::read)?,
            revoked: f.opt_string("revoked")?,
        };
        expiry_shape(&report)?;
        Ok(report)
    }
}
