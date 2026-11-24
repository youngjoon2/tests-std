use super::*;
use crate::control::{PackAction, PackOperation, PackPin, PackReport};
bodies!(PackAction, PackReport);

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
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            operation: known(f, "operation", PackOperation::parse)?,
            folder: f.string("folder")?,
            project: f.opt_string("project")?,
            interpreter: f.opt_string("interpreter")?,
            expected: f
                .opt("expected")
                .map(|v| f.open(v, "expected", f.path_of("expected"), PackPin::read))
                .transpose()?,
            confirmation: f.opt_string("confirmation")?,
        })
    }
}
impl Shape for PackReport {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.object("pin", |o| self.pin.write(o))?;
        o.string("folder", &self.folder);
        o.string("place", &self.place);
        o.string("state", &self.state);
        o.string("license", &self.license);
        o.array("commands", |a| {
            self.argv.iter().try_for_each(|argv| {
                a.object(|o| {
                    o.strings("argv", argv);
                    Ok(())
                })
            })
        })?;
        o.strings("transports", &self.transports);
        o.strings("files", &self.files);
        o.strings("digest_exclusions", &self.digest_exclusions);
        o.strings("verification", &self.verification);
        o.bool("sandbox", self.sandbox);
        o.bool("needs_interpreter", self.needs_interpreter);
        if let Some(v) = &self.conflict {
            o.string("conflict", v);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            pin: f.object("pin", PackPin::read)?,
            folder: f.string("folder")?,
            place: f.string("place")?,
            state: f.string("state")?,
            license: f.string("license")?,
            argv: f.objects("commands", |f| f.strings("argv"))?,
            transports: f.strings("transports")?,
            files: f.strings("files")?,
            digest_exclusions: f.strings("digest_exclusions")?,
            verification: f.strings("verification")?,
            sandbox: f.bool("sandbox")?,
            needs_interpreter: f.bool("needs_interpreter")?,
            conflict: f.opt_string("conflict")?,
        })
    }
}
