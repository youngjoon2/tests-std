//! Independent control protocol bodies; only JSON mechanics are shared with device bodies.

#[path = "bench_control.rs"]
mod bench_control;
#[path = "debug_control.rs"]
mod debug_control;
#[path = "monitor_control.rs"]
mod monitor_control;
#[path = "packs.rs"]
mod packs;
#[path = "permits.rs"]
mod permits;
#[path = "person_control.rs"]
mod person_control;
use super::*;
use crate::control as c;

bodies!(
    c::Initialize,
    c::Initialized,
    c::Start,
    c::Stop,
    c::StopRequested,
    c::Heartbeat,
    c::Progress,
    c::Credit,
    c::Finished,
    c::Shutdown,
    c::ShutdownAccepted,
    c::ErrorObject
);

fn bad(detail: &str) -> WireError {
    WireError::Unencodable {
        detail: detail.to_owned(),
    }
}
fn is_digest(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
fn read_digest(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<String, WireError> {
    let text = fields.string(key)?;
    if !is_digest(&text) {
        return Err(WireError::WrongType { field: key });
    }
    Ok(text)
}
fn write_digest(out: &mut Object<'_>, key: &str, text: &str) -> Result<(), WireError> {
    if !is_digest(text) {
        return Err(bad(&format!("{key}: expected 64 lowercase hex digits")));
    }
    out.string(key, text);
    Ok(())
}
fn target(out: &mut Object<'_>, value: &Known<c::Target>) -> Result<(), WireError> {
    out.string(
        "target",
        spelling("target", value, c::Target::as_str, c::Target::parse)?,
    );
    Ok(())
}

impl Shape for c::Initialize {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("protocol", self.protocol);
        out.object("client", |out| self.client.write(out))?;
        if let Some(enabled) = self.bench_control {
            out.bool("bench_control", enabled);
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            protocol: fields.u32("protocol")?,
            client: fields.object("client", PeerInfo::read)?,
            bench_control: fields
                .opt("bench_control")
                .map(|value| value.bool("bench_control"))
                .transpose()?,
        })
    }
}
impl Shape for c::Initialized {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("protocol", self.protocol);
        out.object("engine", |out| self.engine.write(out))?;
        out.array("targets", |items| {
            for value in &self.targets {
                items.string(spelling(
                    "targets",
                    value,
                    c::Target::as_str,
                    c::Target::parse,
                )?);
            }
            Ok(())
        })
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            protocol: fields.u32("protocol")?,
            engine: fields.object("engine", PeerInfo::read)?,
            targets: fields
                .req("targets")?
                .items("targets")?
                .iter()
                .map(|node| known_of(node, "targets", c::Target::parse))
                .collect::<Result<_, _>>()?,
        })
    }
}
impl Shape for c::InputFile {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("path", &self.path);
        write_digest(out, "sha256", &self.sha256)
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            path: fields.string("path")?,
            sha256: read_digest(fields, "sha256")?,
        })
    }
}
impl Shape for c::Selection {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.strings("tests", &self.tests);
        out.strings("tags", &self.tags);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            tests: fields.strings("tests")?,
            tags: fields.strings("tags")?,
        })
    }
}
fn check_bench_session(target: &Known<c::Target>, session: Option<u64>) -> Result<(), WireError> {
    match (target, session) {
        (Known::Known(c::Target::Bench), None) => Err(WireError::Missing {
            field: "bench_session",
        }),
        (Known::Known(c::Target::Simulated), Some(_)) => Err(WireError::WrongType {
            field: "bench_session",
        }),
        _ => Ok(()),
    }
}
impl Shape for c::Start {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        for (key, files) in [
            ("tests", &self.tests),
            ("profile_chain", &self.profile_chain),
        ] {
            if files.is_empty() {
                return Err(bad(&format!("{key}: empty input list")));
            }
            out.array(key, |items| {
                files
                    .iter()
                    .try_for_each(|file| items.object(|out| file.write(out)))
            })?;
        }
        check_run_digests(self.tests.len(), &self.input_sha256, &self.test_inputs)
            .map_err(|field| bad(&format!("{field}: not the run digests of these tests")))?;
        if let Some(digest) = &self.input_sha256 {
            write_digest(out, "input_sha256", digest)?;
        }
        if !self.test_inputs.is_empty() {
            for digest in &self.test_inputs {
                if !is_digest(digest) {
                    return Err(bad("test_inputs: expected 64 lowercase hex digits"));
                }
            }
            out.strings("test_inputs", &self.test_inputs);
        }
        target(out, &self.target)?;
        check_bench_session(&self.target, self.bench_session)?;
        if let Some(session) = self.bench_session {
            out.number("bench_session", session);
        }
        out.object("selection", |out| self.selection.write(out))?;
        out.string("output_parent", &self.output_parent);
        check_monitor(&self.target, self.monitor)?;
        if let Some(monitor) = self.monitor {
            out.bool("monitor", monitor);
        }
        if !self.images.is_empty() {
            out.array("images", |items| {
                self.images.iter().try_for_each(|image| {
                    items.object(|out| {
                        out.string("name", &image.name);
                        out.string("path", &image.path);
                        Ok(())
                    })
                })
            })?;
        }
        check_simulated(&self.target, self.real_time, "real_time")?;
        if let Some(real_time) = self.real_time {
            out.bool("real_time", real_time);
        }
        // Who started the run (contract 59, 8): the last member, only for a run an AI operation
        // starts.
        if let Some(by) = &self.requested_by {
            crate::line_write::started_by(out, "requested_by", by)?;
        }
        // A run suite's start (ADR 0058): its file, after every other member. It is one run with
        // one record, so its run input digest is the whole run's.
        if let Some(suite) = &self.suite {
            if !self.test_inputs.is_empty() {
                return Err(bad(
                    "test_inputs: a suite's start has the whole run's digest",
                ));
            }
            out.object("suite", |out| suite.write(out))?;
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let tests = fields.objects("tests", c::InputFile::read)?;
        if tests.is_empty() {
            return Err(WireError::WrongType { field: "tests" });
        }
        let profile_chain = fields.objects("profile_chain", c::InputFile::read)?;
        if profile_chain.is_empty() {
            return Err(WireError::WrongType {
                field: "profile_chain",
            });
        }
        let input_sha256 = match fields.opt("input_sha256") {
            Some(_) => Some(read_digest(fields, "input_sha256")?),
            None => None,
        };
        let test_inputs = match fields.opt("test_inputs") {
            Some(_) => {
                let digests = fields.strings("test_inputs")?;
                if digests.is_empty() || !digests.iter().all(|digest| is_digest(digest)) {
                    return Err(WireError::WrongType {
                        field: "test_inputs",
                    });
                }
                digests
            }
            None => Vec::new(),
        };
        check_run_digests(tests.len(), &input_sha256, &test_inputs).map_err(|field| {
            // A start without either is missing the run input digest, as before FX-START.
            if input_sha256.is_none() && test_inputs.is_empty() {
                WireError::Missing { field }
            } else {
                WireError::WrongType { field }
            }
        })?;
        let target = known(fields, "target", c::Target::parse)?;
        let bench_session = fields
            .opt("bench_session")
            .map(|v| v.u64("bench_session"))
            .transpose()?;
        check_bench_session(&target, bench_session)?;
        let monitor = fields
            .opt("monitor")
            .map(|v| v.bool("monitor"))
            .transpose()?;
        check_monitor(&target, monitor)?;
        let images = match fields.opt("images") {
            Some(_) => {
                let images = fields.objects("images", |fields| {
                    Ok(c::ImageInput {
                        name: fields.string("name")?,
                        path: fields.string("path")?,
                    })
                })?;
                if images.is_empty() {
                    return Err(WireError::WrongType { field: "images" });
                }
                images
            }
            None => Vec::new(),
        };
        let real_time = fields
            .opt("real_time")
            .map(|v| v.bool("real_time"))
            .transpose()?;
        check_simulated(&target, real_time, "real_time")?;
        let requested_by = match fields.opt("requested_by") {
            Some(node) => Some(crate::line_read::started_by(fields, node, "requested_by")?),
            None => None,
        };
        let suite = match fields.opt("suite") {
            Some(_) => Some(fields.object("suite", c::InputFile::read)?),
            None => None,
        };
        // A run suite's start is one run with one record (ADR 0058): its digest is the whole
        // run's, never one per test file.
        if suite.is_some() && !test_inputs.is_empty() {
            return Err(WireError::WrongType {
                field: "test_inputs",
            });
        }
        Ok(Self {
            requested_by,
            suite,
            bench_session,
            tests,
            profile_chain,
            input_sha256,
            test_inputs,
            target,
            selection: fields.object("selection", c::Selection::read)?,
            output_parent: fields.string("output_parent")?,
            monitor,
            images,
            real_time,
        })
    }
}
/// The run monitor's subscription belongs to a simulated start (FX-SIMMON): a bench run's
/// evidence is its connection's monitor, which `bench.observe` subscribes.
fn check_monitor(target: &Known<c::Target>, monitor: Option<bool>) -> Result<(), WireError> {
    check_simulated(target, monitor, "monitor")
}
/// A member only a simulated start carries (the run monitor of FX-SIMMON, the real speed of
/// FX-START): a bench start with it is the wrong shape.
fn check_simulated(
    target: &Known<c::Target>,
    value: Option<bool>,
    field: &'static str,
) -> Result<(), WireError> {
    match (target, value) {
        (Known::Known(c::Target::Bench), Some(_)) => Err(WireError::WrongType { field }),
        _ => Ok(()),
    }
}
/// The run digests of a start (FX-START): the run input digest of the whole run, or one run
/// input digest per test file when there are two or more, never both and never neither. `Err`
/// names the member that does not fit.
fn check_run_digests(
    tests: usize,
    whole: &Option<String>,
    each: &[String],
) -> Result<(), &'static str> {
    match (whole, each.is_empty()) {
        (Some(_), true) => Ok(()),
        (None, false) if tests >= 2 && each.len() == tests => Ok(()),
        (None, true) => Err("input_sha256"),
        (_, false) => Err("test_inputs"),
    }
}

/// The member `reason` of a control error's data and of a refused start: a host's words in
/// English (`en`) and Korean (`ko`), when it has them (FR-FNB-3, FX-CLI3).
fn write_words(out: &mut Object<'_>, words: Option<&c::ErrorReason>) -> Result<(), WireError> {
    if let Some(words) = words {
        out.object("reason", |out| {
            out.string("en", &words.english);
            out.string("ko", &words.korean);
            Ok(())
        })?;
    }
    Ok(())
}
fn read_words(fields: &mut Fields<'_, '_>) -> Result<Option<Box<c::ErrorReason>>, WireError> {
    if fields.opt("reason").is_none() {
        return Ok(None);
    }
    let words = fields.object("reason", |fields| {
        Ok(c::ErrorReason {
            english: fields.string("en")?,
            korean: fields.string("ko")?,
        })
    })?;
    Ok(Some(Box::new(words)))
}

fn write_refusal(out: &mut Object<'_>, reason: &c::RefusalData) -> Result<(), WireError> {
    let kind = reason.kind();
    out.string(
        "kind",
        spelling("kind", &kind, c::RefusalKind::as_str, c::RefusalKind::parse)?,
    );
    if let c::RefusalData::Unrecognized { data, .. } = reason {
        json::read(data.get())?;
        out.raw("data", data.get());
        return Ok(());
    }
    out.object("data", |out| {
        match reason {
            c::RefusalData::DigestMismatch {
                path,
                expected,
                actual,
            } => {
                if let Some(path) = path {
                    out.string("path", path);
                }
                write_digest(out, "expected", expected)?;
                write_digest(out, "actual", actual)?;
            }
            c::RefusalData::Usage { detail } => out.string("detail", detail),
            c::RefusalData::Load { path, detail } => {
                if let Some(path) = path {
                    out.string("path", path);
                }
                out.string("detail", detail);
            }
            c::RefusalData::Busy { run } => out.string("run", run),
            c::RefusalData::Unrecognized { .. } => {
                return Err(bad("unrecognized refusal requires its raw object"));
            }
        }
        Ok(())
    })
}
fn read_refusal(fields: &mut Fields<'_, '_>) -> Result<c::RefusalData, WireError> {
    let kind = fields.string("kind")?;
    if c::RefusalKind::parse(&kind).is_none() {
        let data = fields.req("data")?;
        data.entries("data")?;
        return Ok(c::RefusalData::Unrecognized {
            kind,
            data: data.raw_json(),
        });
    }
    fields.object("data", |fields| {
        Ok(match kind.as_str() {
            "digest_mismatch" => c::RefusalData::DigestMismatch {
                path: fields.opt_string("path")?,
                expected: read_digest(fields, "expected")?,
                actual: read_digest(fields, "actual")?,
            },
            "usage" => c::RefusalData::Usage {
                detail: fields.string("detail")?,
            },
            "load" => c::RefusalData::Load {
                path: fields.opt_string("path")?,
                detail: fields.string("detail")?,
            },
            "busy" => c::RefusalData::Busy {
                run: fields.string("run")?,
            },
            _ => return Err(WireError::WrongType { field: "kind" }),
        })
    })
}
impl Body for c::StartReply {
    fn encode(&self) -> Result<Box<RawValue>, WireError> {
        if let Self::Unrecognized { status, body } = self {
            if c::StartKind::parse(status).is_some() {
                return Err(bad("status: known spelling held as unrecognized"));
            }
            let node = json::read(body.get())?;
            let mut fields = Fields::root(&node)?;
            if fields.string("status")? != *status {
                return Err(bad("status does not match raw start reply"));
            }
            return json::raw_value(body.get().to_owned());
        }
        json::raw_value(json::object(|out| {
            match self {
                Self::Started(started) => {
                    out.string("status", "started");
                    target(out, &started.target)?;
                    out.string("run", &started.run);
                    out.string("directory", &started.directory);
                    out.string("started_utc", &started.started_utc);
                }
                Self::NotStarted(refusal) => {
                    out.string("status", "not_started");
                    target(out, &refusal.target)?;
                    write_refusal(out, &refusal.reason)?;
                    out.string("message", &refusal.message);
                    write_words(out, refusal.words.as_deref())?;
                }
                Self::Unrecognized { .. } => {
                    return Err(bad("unrecognized start status requires its raw object"));
                }
            }
            Ok(())
        })?)
    }
    fn decode(raw: &RawValue) -> Result<Received<Self>, WireError> {
        let node = json::read(raw.get())?;
        let mut fields = Fields::root(&node)?;
        let status = fields.string("status")?;
        let value = match status.as_str() {
            "started" => Self::Started(c::Started {
                target: known(&mut fields, "target", c::Target::parse)?,
                run: fields.string("run")?,
                directory: fields.string("directory")?,
                started_utc: fields.string("started_utc")?,
            }),
            "not_started" => Self::NotStarted(c::NotStarted {
                target: known(&mut fields, "target", c::Target::parse)?,
                reason: read_refusal(&mut fields)?,
                message: fields.string("message")?,
                words: read_words(&mut fields)?,
            }),
            _ => {
                return Ok(Received {
                    value: Self::Unrecognized {
                        status,
                        body: node.raw_json(),
                    },
                    unknown_fields: Vec::new(),
                });
            }
        };
        Ok(Received {
            value,
            unknown_fields: fields.finish(),
        })
    }
}

macro_rules! run_body {
    ($body:ty) => {
        impl Shape for $body {
            fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
                out.string("run", &self.run);
                Ok(())
            }
            fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
                Ok(Self {
                    run: fields.string("run")?,
                })
            }
        }
    };
}
run_body!(c::Stop);
run_body!(c::Credit);

impl Shape for c::StopRequested {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("status", "requested");
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        if fields.string("status")? != "requested" {
            return Err(WireError::WrongType { field: "status" });
        }
        Ok(Self {})
    }
}
macro_rules! empty_body {
    ($body:ty) => {
        impl Shape for $body {
            fn write(&self, _out: &mut Object<'_>) -> Result<(), WireError> {
                Ok(())
            }
            fn read(_fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
                Ok(Self {})
            }
        }
    };
}
empty_body!(c::Heartbeat);
empty_body!(c::Shutdown);
empty_body!(c::ShutdownAccepted);

impl Shape for c::Frame {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "kind",
            spelling(
                "kind",
                &self.kind,
                c::FrameKind::as_str,
                c::FrameKind::parse,
            )?,
        );
        out.string("title", &self.title);
        out.object("step", |out| {
            crate::line_write::step_members(out, &self.step)
        })?;
        out.array("iteration", |items| {
            for iteration in &self.iteration {
                if *iteration == 0 {
                    return Err(bad("iteration: zero is not a repetition number"));
                }
                items.number(iteration);
            }
            Ok(())
        })
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            kind: known(fields, "kind", c::FrameKind::parse)?,
            title: fields.string("title")?,
            step: fields.object("step", crate::line_read::step_members)?,
            iteration: fields
                .req("iteration")?
                .items("iteration")?
                .iter()
                .map(|node| {
                    let value = node.u32("iteration")?;
                    if value == 0 {
                        return Err(WireError::WrongType { field: "iteration" });
                    }
                    Ok(value)
                })
                .collect::<Result<_, _>>()?,
        })
    }
}
impl Shape for c::Progress {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        target(out, &self.target)?;
        out.string("run", &self.run);
        out.array("frames", |items| {
            self.frames
                .iter()
                .try_for_each(|frame| items.object(|out| frame.write(out)))
        })
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            target: known(fields, "target", c::Target::parse)?,
            run: fields.string("run")?,
            frames: fields.objects("frames", c::Frame::read)?,
        })
    }
}
impl Shape for c::Finished {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        target(out, &self.target)?;
        out.string("run", &self.run);
        out.number("exit_code", self.exit_code);
        out.bool("complete", self.complete);
        out.string("directory", &self.directory);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            target: known(fields, "target", c::Target::parse)?,
            run: fields.string("run")?,
            exit_code: u8::try_from(fields.u64("exit_code")?)
                .map_err(|_| WireError::WrongType { field: "exit_code" })?,
            complete: fields.bool("complete")?,
            directory: fields.string("directory")?,
        })
    }
}
impl Shape for c::ErrorData {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "kind",
            spelling(
                "kind",
                &self.kind,
                c::ErrorKind::as_str,
                c::ErrorKind::parse,
            )?,
        );
        if let Some(detail) = &self.detail {
            out.string("detail", detail);
        }
        write_words(out, self.reason.as_deref())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let kind = known(fields, "kind", c::ErrorKind::parse)?;
        let detail = fields.opt_string("detail")?;
        let reason = read_words(fields)?;
        Ok(Self {
            kind,
            detail,
            reason,
        })
    }
}
impl Shape for c::ErrorObject {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("code", self.code);
        out.string("message", &self.message);
        out.object("data", |out| self.data.write(out))
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            code: fields.req("code")?.i64("code")?,
            message: fields.string("message")?,
            data: fields.object("data", c::ErrorData::read)?,
        })
    }
}
