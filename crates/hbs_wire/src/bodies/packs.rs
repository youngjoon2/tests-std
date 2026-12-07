use super::*;
use crate::bodies::bundle_c::{hex, unhex_in};
use crate::control::{
    CONFORMANCE_FAILURES_MAX, ConformanceDetail, ConformanceFailure, ConformanceNote,
    ConformanceResult, ConformanceVerdict, DigestExclusion, DigestMatch, DigestSubject,
    FILE_CHANGES_MAX, FileChange, FileChangeKind, PackAction, PackArgv, PackConflict, PackGrant,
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
impl FileChange {
    /// A known change has exactly the digests it is made of: both of a modified file, the one
    /// now of an added file, the one then of a removed file.
    fn check(&self) -> Result<(), WireError> {
        let held = (self.granted.is_some(), self.current.is_some());
        let shape = match &self.change {
            Known::Known(FileChangeKind::Modified) => held == (true, true),
            Known::Known(FileChangeKind::Added) => held == (false, true),
            Known::Known(FileChangeKind::Removed) => held == (true, false),
            Known::Unrecognized(_) => true,
        };
        if !shape {
            return Err(bad("a changed file has the digests its change names"));
        }
        self.granted
            .iter()
            .chain(&self.current)
            .try_for_each(|digest| digest_text(digest))
    }
}
impl Shape for FileChange {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.string("path", &self.path);
        o.string(
            "change",
            spelling(
                "change",
                &self.change,
                FileChangeKind::as_str,
                FileChangeKind::parse,
            )?,
        );
        if let Some(v) = &self.granted {
            o.string("granted", v);
        }
        if let Some(v) = &self.current {
            o.string("current", v);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let change = Self {
            path: f.string("path")?,
            change: known(f, "change", FileChangeKind::parse)?,
            granted: f.opt_string("granted")?,
            current: f.opt_string("current")?,
        };
        change.check()?;
        Ok(change)
    }
}
/// The runner's words in both languages, `{"en","ko"}`.
fn write_text(
    o: &mut Object<'_>,
    text: &hbs_schema::language::LocalizedText,
) -> Result<(), WireError> {
    o.object("text", |o| {
        o.string("en", &text.english);
        o.string("ko", &text.korean);
        Ok(())
    })
}
fn read_text(f: &mut Fields<'_, '_>) -> Result<hbs_schema::language::LocalizedText, WireError> {
    f.object("text", |f| {
        Ok(hbs_schema::language::LocalizedText {
            english: f.string("en")?,
            korean: f.string("ko")?,
        })
    })
}
impl Shape for ConformanceDetail {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("kind", &self.kind);
        write_text(o, &self.text)
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            kind: f.string("kind")?,
            text: read_text(f)?,
        })
    }
}
/// A step's bytes as hex: a member that is there holds at least one byte.
fn step_bytes(f: &mut Fields<'_, '_>, key: &'static str) -> Result<Option<Vec<u8>>, WireError> {
    let read = f
        .opt_string(key)?
        .map(|text| unhex_in(&text, key))
        .transpose()?;
    some_bytes(read.as_deref())?;
    Ok(read)
}
fn some_bytes(bytes: Option<&[u8]>) -> Result<(), WireError> {
    if bytes.is_some_and(<[u8]>::is_empty) {
        return Err(bad("a step without bytes has no member for them"));
    }
    Ok(())
}
impl Shape for ConformanceFailure {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("driver", &self.driver);
        o.string("type", &self.device_type);
        o.string("capability", &self.capability);
        o.string("vector", &self.vector);
        o.number("step", self.step);
        o.object("detail", |o| self.detail.write(o))?;
        for (key, bytes) in [("sent", &self.sent), ("received", &self.received)] {
            some_bytes(bytes.as_deref())?;
            if let Some(bytes) = bytes {
                o.string(key, &hex(bytes));
            }
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            driver: f.string("driver")?,
            device_type: f.string("type")?,
            capability: f.string("capability")?,
            vector: f.string("vector")?,
            step: f.u64("step")?,
            detail: f.object("detail", ConformanceDetail::read)?,
            sent: step_bytes(f, "sent")?,
            received: step_bytes(f, "received")?,
        })
    }
}
impl Shape for ConformanceNote {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        o.string("driver", &self.driver);
        o.string("capability", &self.capability);
        write_text(o, &self.text)
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            driver: f.string("driver")?,
            capability: f.string("capability")?,
            text: read_text(f)?,
        })
    }
}
impl ConformanceResult {
    /// A passed test has no failure: the two would contradict.
    fn check(&self) -> Result<(), WireError> {
        if self.failures.len() > CONFORMANCE_FAILURES_MAX {
            return Err(bad("more conformance failures than the bound"));
        }
        if self.verdict == Known::Known(ConformanceVerdict::Passed)
            && (!self.failures.is_empty() || self.failures_omitted != 0)
        {
            return Err(bad("a passed conformance test has no failure"));
        }
        Ok(())
    }
}
impl Shape for ConformanceResult {
    fn write(&self, o: &mut Object<'_>) -> Result<(), WireError> {
        self.check()?;
        o.string(
            "verdict",
            spelling(
                "verdict",
                &self.verdict,
                ConformanceVerdict::as_str,
                ConformanceVerdict::parse,
            )?,
        );
        o.array("failures", |a| {
            self.failures
                .iter()
                .try_for_each(|v| a.object(|o| v.write(o)))
        })?;
        o.number("failures_omitted", self.failures_omitted);
        o.array("notes", |a| {
            self.notes.iter().try_for_each(|v| a.object(|o| v.write(o)))
        })
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let result = Self {
            verdict: known(f, "verdict", ConformanceVerdict::parse)?,
            failures: f.objects("failures", ConformanceFailure::read)?,
            failures_omitted: f.u64("failures_omitted")?,
            notes: f.objects("notes", ConformanceNote::read)?,
        };
        result.check()?;
        Ok(result)
    }
}
impl PackReport {
    /// The changed files stand only beside the state they explain, at most the bound of them.
    fn check_changes(&self) -> Result<(), WireError> {
        let Some((files, _)) = &self.changes else {
            return Ok(());
        };
        if self.state != Known::Known(ReportState::Changed) {
            return Err(bad("changed files stand only with the state changed"));
        }
        if files.len() > FILE_CHANGES_MAX {
            return Err(bad("more changed files than the bound"));
        }
        Ok(())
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
        self.check_changes()?;
        if let Some((files, omitted)) = &self.changes {
            o.array("changes", |a| {
                files.iter().try_for_each(|v| a.object(|o| v.write(o)))
            })?;
            o.number("changes_omitted", omitted);
        }
        if let Some(v) = &self.conformance {
            o.object("conformance", |o| v.write(o))?;
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let changes = match (
            f.opt("changes").is_some(),
            f.opt("changes_omitted").is_some(),
        ) {
            (false, false) => None,
            (true, true) => Some((
                f.objects("changes", FileChange::read)?,
                f.u64("changes_omitted")?,
            )),
            _ => return Err(bad("changed files and their count come together")),
        };
        let report = Self {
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
            changes,
            conformance: opt_shape(f, "conformance")?,
        };
        report.check_changes()?;
        Ok(report)
    }
}
