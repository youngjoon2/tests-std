use super::*;
use crate::control::{
    DigestExclusion, DigestMatch, DigestSubject, PackAction, PackArgv, PackConflict, PackGrant,
    PackInspection, PackMember, PackOperation, PackPin, PackReport, PackTransport,
    PackVerification, ReportPlace, ReportState, VerificationLevel,
};
bodies!(PackAction, PackReport);

/// A stated or matched digest has the one text form of a digest (ADR 0060).
fn digest_text(value: &str) -> Result<(), WireError> {
    if hbs_schema::Digest::new(value).is_none() {
        return Err(bad(
            "digest is not sha256: and 64 lowercase hexadecimal digits",
        ));
    }
    Ok(())
}
impl Shape for DigestMatch {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        digest_text(&self.digest)?;
        o.string(
            "subject",
            spelling(
                "subject",
                &self.subject,
                DigestSubject::as_str,
                DigestSubject::parse,
            )?,
        );
        o.string("digest", &self.digest);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let read = Self {
            subject: known(f, "subject", DigestSubject::parse)?,
            digest: f.string("digest")?,
        };
        digest_text(&read.digest)?;
        Ok(read)
    }
}

impl Shape for PackPin {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        if hbs_schema::TypeName::new(&self.id).is_none()
            || self.version.is_empty()
            || hbs_schema::Digest::new(&self.digest).is_none()
        {
            return Err(bad("pack identity or digest missing"));
        }
        o.string("id", &self.id);
        o.string("version", &self.version);
        o.string("digest", &self.digest);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let pin = Self {
            id: f.string("id")?,
            version: f.string("version")?,
            digest: f.string("digest")?,
        };
        if hbs_schema::TypeName::new(&pin.id).is_none()
            || pin.version.is_empty()
            || hbs_schema::Digest::new(&pin.digest).is_none()
        {
            return Err(bad("pack identity or digest missing"));
        }
        Ok(pin)
    }
}
impl Shape for PackAction {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string(
            "operation",
            spelling(
                "operation",
                &self.operation,
                PackOperation::as_str,
                PackOperation::parse,
            )?,
        );
        o.string("folder", &self.folder);
        if let Some(v) = &self.project {
            o.string("project", v);
        }
        if let Some(v) = &self.interpreter {
            o.string("interpreter", v);
        }
        if let Some(pin) = &self.expected {
            o.object("expected", |o| pin.write(o))?;
        }
        if let Some(v) = &self.confirmation {
            o.string("confirmation", v);
        }
        if let Some(v) = &self.revoke {
            o.object("revoke", |o| v.write(o))?;
        }
        if let Some(v) = &self.expected_digest {
            digest_text(v)?;
            o.string("expected_digest", v);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let action = Self {
            operation: known(f, "operation", PackOperation::parse)?,
            folder: f.string("folder")?,
            project: f.opt_string("project")?,
            interpreter: f.opt_string("interpreter")?,
            expected: f
                .opt("expected")
                .map(|v| f.open(v, "expected", f.path_of("expected"), PackPin::read))
                .transpose()?,
            confirmation: f.opt_string("confirmation")?,
            revoke: opt_shape(f, "revoke")?,
            expected_digest: f.opt_string("expected_digest")?,
        };
        if let Some(v) = &action.expected_digest {
            digest_text(v)?;
        }
        Ok(action)
    }
}
fn opt_shape<T: Shape>(f: &mut Fields<'_, '_>, key: &'static str) -> Result<Option<T>, WireError> {
    f.opt(key)
        .map(|node| f.open(node, key, f.path_of(key), T::read))
        .transpose()
}
impl Shape for PackArgv {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        if let Some(value) = &self.program {
            o.string("program", value);
        }
        o.strings("args", &self.args);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            program: f.opt_string("program")?,
            args: f.strings("args")?,
        })
    }
}
impl Shape for PackMember {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("path", &self.path);
        o.string("digest", &self.digest);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            path: f.string("path")?,
            digest: f.string("digest")?,
        })
    }
}
impl Shape for PackTransport {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("driver", &self.driver);
        o.string("transport", &self.transport);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            driver: f.string("driver")?,
            transport: f.string("transport")?,
        })
    }
}
impl Shape for PackVerification {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("driver", &self.driver);
        o.string("capability", &self.capability);
        o.string(
            "level",
            spelling(
                "level",
                &self.level,
                VerificationLevel::as_str,
                VerificationLevel::parse,
            )?,
        );
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            driver: f.string("driver")?,
            capability: f.string("capability")?,
            level: known(f, "level", VerificationLevel::parse)?,
        })
    }
}
impl Shape for PackGrant {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.object("pin", |o| self.pin.write(o))?;
        o.bool("development", self.development);
        if let Some(value) = &self.interpreter {
            o.string("interpreter", value);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            pin: f.object("pin", PackPin::read)?,
            development: f.bool("development")?,
            interpreter: f.opt_string("interpreter")?,
        })
    }
}
impl Shape for PackInspection {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("license", &self.license);
        o.array("commands", |a| {
            self.commands
                .iter()
                .try_for_each(|v| a.object(|o| v.write(o)))
        })?;
        o.array("transports", |a| {
            self.transports
                .iter()
                .try_for_each(|v| a.object(|o| v.write(o)))
        })?;
        o.array("files", |a| {
            self.files.iter().try_for_each(|v| a.object(|o| v.write(o)))
        })?;
        o.array("digest_exclusions", |a| {
            self.digest_exclusions.iter().try_for_each(|v| {
                a.string(spelling(
                    "digest_exclusions",
                    v,
                    DigestExclusion::as_str,
                    DigestExclusion::parse,
                )?);
                Ok(())
            })
        })?;
        o.array("verification", |a| {
            self.verification
                .iter()
                .try_for_each(|v| a.object(|o| v.write(o)))
        })?;
        o.bool("sandbox", self.sandbox);
        o.bool("needs_interpreter", self.needs_interpreter);
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            license: f.string("license")?,
            commands: f.objects("commands", PackArgv::read)?,
            transports: f.objects("transports", PackTransport::read)?,
            files: f.objects("files", PackMember::read)?,
            digest_exclusions: f
                .req("digest_exclusions")?
                .items("digest_exclusions")?
                .iter()
                .map(|v| known_of(v, "digest_exclusions", DigestExclusion::parse))
                .collect::<Result<_, _>>()?,
            verification: f.objects("verification", PackVerification::read)?,
            sandbox: f.bool("sandbox")?,
            needs_interpreter: f.bool("needs_interpreter")?,
        })
    }
}
impl Shape for PackReport {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.object("pin", |o| self.pin.write(o))?;
        o.string("folder", &self.folder);
        o.string(
            "place",
            spelling(
                "place",
                &self.place,
                ReportPlace::as_str,
                ReportPlace::parse,
            )?,
        );
        o.string(
            "state",
            spelling(
                "state",
                &self.state,
                ReportState::as_str,
                ReportState::parse,
            )?,
        );
        if let Some(v) = &self.inspection {
            o.object("inspection", |o| v.write(o))?;
        }
        if let Some(v) = &self.grant {
            o.object("grant", |o| v.write(o))?;
        }
        if let Some(v) = &self.conflict {
            o.string(
                "conflict",
                spelling("conflict", v, PackConflict::as_str, PackConflict::parse)?,
            );
        }
        if let Some(v) = &self.digest_match {
            o.object("digest_match", |o| v.write(o))?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            pin: f.object("pin", PackPin::read)?,
            folder: f.string("folder")?,
            place: known(f, "place", ReportPlace::parse)?,
            state: known(f, "state", ReportState::parse)?,
            inspection: opt_shape(f, "inspection")?,
            grant: opt_shape(f, "grant")?,
            conflict: f
                .opt("conflict")
                .map(|v| known_of(v, "conflict", PackConflict::parse))
                .transpose()?,
            digest_match: opt_shape(f, "digest_match")?,
        })
    }
}
