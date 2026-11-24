use super::*;

impl Shape for c::EvidenceValue {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        use c::EvidenceValue::*;
        match self {
            Text(v) => {
                out.string("type", "text");
                out.string("value", v);
            }
            Bool(v) => {
                out.string("type", "bool");
                out.bool("value", *v);
            }
            Integer(v) => {
                out.string("type", "int");
                out.number("value", v);
            }
            Quantity { value, unit } => {
                out.string("type", "quantity");
                out.number("value", value);
                out.string("unit", unit);
            }
            List(v) => {
                out.string("type", "list");
                out.strings("value", v);
            }
            Range { first, last } => {
                out.string("type", "range");
                out.number("first", first);
                out.number("last", last);
            }
            Unrecognized { kind, raw } => {
                if matches!(
                    kind.as_str(),
                    "text" | "bool" | "int" | "quantity" | "list" | "range"
                ) {
                    return Err(bad("recognized evidence value type"));
                }
                out.string("type", kind);
                out.raw("value", raw.get());
            }
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let kind = f.string("type")?;
        Ok(match kind.as_str() {
            "text" => Self::Text(f.string("value")?),
            "bool" => Self::Bool(f.bool("value")?),
            "int" => Self::Integer(
                f.req("value")?
                    .text()
                    .parse()
                    .map_err(|_| WireError::WrongType { field: "value" })?,
            ),
            "quantity" => Self::Quantity {
                value: hbs_schema::Decimal::parse(f.req("value")?.text())
                    .map_err(|_| WireError::WrongType { field: "value" })?,
                unit: f.string("unit")?,
            },
            "list" => Self::List(f.strings("value")?),
            "range" => Self::Range {
                first: f.u64("first")?,
                last: f.u64("last")?,
            },
            _ => Self::Unrecognized {
                kind,
                raw: f.req("value")?.raw_json(),
            },
        })
    }
}

impl Shape for c::EvidenceSubject {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if let Some(v) = &self.role {
            out.string("role", v);
        }
        if let Some(v) = &self.endpoint {
            out.string("endpoint", v);
        }
        if let Some(v) = &self.channel {
            out.string("channel", v);
        }
        if let Some(v) = &self.member {
            out.string("member", v);
        }
        if let Some(v) = &self.name {
            out.string("name", v);
        }
        if let Some(v) = &self.profile {
            out.string("profile", v);
        }
        if let Some(v) = &self.path {
            out.string("path", v);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Self {
            role: f.opt_string("role")?,
            endpoint: f.opt_string("endpoint")?,
            channel: f.opt_string("channel")?,
            member: f.opt_string("member")?,
            name: f.opt_string("name")?,
            profile: f.opt_string("profile")?,
            path: f.opt_string("path")?,
        })
    }
}

impl Shape for c::BenchEvidence {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "kind",
            spelling(
                "kind",
                &self.kind,
                c::EvidenceKind::as_str,
                c::EvidenceKind::parse,
            )?,
        );
        out.string(
            "source",
            spelling(
                "source",
                &self.source,
                c::EvidenceSource::as_str,
                c::EvidenceSource::parse,
            )?,
        );
        out.object("subject", |out| self.subject.write(out))?;
        for (key, value) in [("requested", &self.requested), ("observed", &self.observed)] {
            if let Some(v) = value {
                out.object(key, |out| v.write(out))?;
            }
        }
        if let Some(origin) = &self.origin {
            out.string(
                "origin",
                spelling("origin", origin, Origin::as_str, Origin::parse)?,
            );
        }
        if let Some(clock) = &self.clock {
            out.string(
                "clock",
                spelling("clock", clock, ClockName::as_str, ClockName::parse)?,
            );
        }
        if let Some(reason) = &self.unavailable {
            out.string(
                "unavailable",
                spelling(
                    "unavailable",
                    reason,
                    c::EvidenceAbsence::as_str,
                    c::EvidenceAbsence::parse,
                )?,
            );
        }
        if let Some(detail) = &self.detail {
            out.string("detail", detail);
        }
        Ok(())
    }
    fn read(f: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        fn value(
            f: &mut Fields<'_, '_>,
            key: &'static str,
        ) -> Result<Option<c::EvidenceValue>, WireError> {
            f.opt(key)
                .map(|v| f.open(v, key, f.path_of(key), c::EvidenceValue::read))
                .transpose()
        }
        Ok(Self {
            kind: known(f, "kind", c::EvidenceKind::parse)?,
            source: known(f, "source", c::EvidenceSource::parse)?,
            subject: f.object("subject", c::EvidenceSubject::read)?,
            requested: value(f, "requested")?,
            observed: value(f, "observed")?,
            origin: f
                .opt("origin")
                .map(|v| known_of(v, "origin", Origin::parse))
                .transpose()?,
            clock: f
                .opt("clock")
                .map(|v| known_of(v, "clock", ClockName::parse))
                .transpose()?,
            unavailable: f
                .opt("unavailable")
                .map(|v| known_of(v, "unavailable", c::EvidenceAbsence::parse))
                .transpose()?,
            detail: f.opt_string("detail")?,
        })
    }
}
