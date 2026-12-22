//! The bodies of a running Python or CSV test (ADR 0076).
use super::*;
use crate::program::{
    Answered, Ask, CommandSet, Condition, Ended, Given, Outline, Outlined, OutlinedCall,
    OutlinedTest, Reading, Row, Run, Slot, Test, TestBody, Want,
};
bodies!(Outline, Outlined, Run, Ended, Ask, Answered);

const NOT_KNOWN: WireError = WireError::WrongType { field: "want" };

fn args(
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<Vec<(String, Given)>, WireError> {
    command::read_named(fields, key)
}

impl Shape for Given {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        match self {
            Given::Int(text) => out.string("int", text),
            Given::Number(text) => out.string("number", text),
            Given::Bool(value) => out.bool("bool", *value),
            Given::Text(text) => out.string("text", text),
            Given::Bytes(text) => out.string("bytes", text),
            Given::Quantity { number, unit } => {
                out.string("number", number);
                out.string("unit", unit);
            }
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        if let Some(text) = fields.opt_string("int")? {
            return Ok(Given::Int(text));
        }
        if let Some(number) = fields.opt_string("number")? {
            return Ok(match fields.opt_string("unit")? {
                Some(unit) => Given::Quantity { number, unit },
                None => Given::Number(number),
            });
        }
        if let Some(value) = fields.opt("bool") {
            return Ok(Given::Bool(value.bool("bool")?));
        }
        if let Some(text) = fields.opt_string("text")? {
            return Ok(Given::Text(text));
        }
        Ok(Given::Bytes(fields.string("bytes")?))
    }
}

impl Shape for Outline {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("source", &self.source);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Outline {
            source: fields.string("source")?,
        })
    }
}

/// `line, text`: a place of a test file with a text about it.
fn at_line(fields: &mut Fields<'_, '_>) -> Result<(u32, String), WireError> {
    Ok((fields.u32("line")?, fields.string("text")?))
}
fn write_at_line(out: &mut Object<'_>, line: u32, text: &str) {
    out.number("line", line);
    out.string("text", text);
}

impl Shape for Outlined {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if let Some((line, text)) = &self.error {
            out.object("error", |out| {
                write_at_line(out, *line, text);
                Ok(())
            })?;
        }
        out.array("tests", |out| {
            self.tests
                .iter()
                .try_for_each(|test| out.object(|out| test.write(out)))
        })?;
        out.array("calls", |out| {
            self.calls
                .iter()
                .try_for_each(|call| out.object(|out| call.write(out)))
        })?;
        for (key, names) in [("imports", &self.imports), ("unbound", &self.unbound)] {
            out.array(key, |out| {
                names.iter().try_for_each(|(line, name)| {
                    out.object(|out| {
                        write_at_line(out, *line, name);
                        Ok(())
                    })
                })
            })?;
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let error = match fields.opt("error") {
            Some(node) => {
                let path = fields.path_of("error");
                Some(fields.open(node, "error", path, at_line)?)
            }
            None => None,
        };
        Ok(Outlined {
            error,
            tests: fields.objects("tests", OutlinedTest::read)?,
            calls: fields.objects("calls", OutlinedCall::read)?,
            imports: fields.objects("imports", at_line)?,
            unbound: fields.objects("unbound", at_line)?,
        })
    }
}

impl Shape for OutlinedTest {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("name", &self.name);
        out.number("line", self.line);
        out.string("title", &self.title);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(OutlinedTest {
            name: fields.string("name")?,
            line: fields.u32("line")?,
            title: fields.string("title")?,
        })
    }
}

impl Shape for OutlinedCall {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("line", self.line);
        out.string("name", &self.name);
        out.number("positional", self.positional);
        out.bool("open", self.open);
        out.strings("named", &self.named);
        out.array("literals", |out| {
            self.literals.iter().try_for_each(|(place, kind)| {
                out.object(|out| {
                    match place {
                        Ok(at) => out.number("at", at),
                        Err(name) => out.string("name", name),
                    }
                    out.string("type", kind);
                    Ok(())
                })
            })
        })
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(OutlinedCall {
            line: fields.u32("line")?,
            name: fields.string("name")?,
            positional: fields.u32("positional")?,
            open: fields.bool("open")?,
            named: fields.strings("named")?,
            literals: fields.objects("literals", |fields| {
                let place = match fields.opt("at") {
                    Some(at) => Ok(at.u32("at")?),
                    None => Err(fields.string("name")?),
                };
                Ok((place, fields.string("type")?))
            })?,
        })
    }
}

impl Shape for CommandSet {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("folder", &self.folder);
        out.string("file", &self.file);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(CommandSet {
            folder: fields.string("folder")?,
            file: fields.string("file")?,
        })
    }
}

impl Shape for Run {
    /// `sets`, then `source, test` for a Python test or `slots` for a CSV test.
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.array("sets", |out| {
            self.sets
                .iter()
                .try_for_each(|set| out.object(|out| set.write(out)))
        })?;
        match &self.body {
            TestBody::Python { source, test } => {
                out.string("source", source);
                out.string("test", test);
                Ok(())
            }
            TestBody::Rows(slots) => out.array("slots", |out| {
                slots
                    .iter()
                    .try_for_each(|slot| out.object(|out| slot.write(out)))
            }),
        }
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let sets = fields.objects("sets", CommandSet::read)?;
        let body = match fields.opt_string("source")? {
            Some(source) => TestBody::Python {
                source,
                test: fields.string("test")?,
            },
            None => TestBody::Rows(fields.objects("slots", Slot::read)?),
        };
        Ok(Run { sets, body })
    }
}

impl Shape for Slot {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if let Some(length) = self.length_ms {
            out.number("length_ms", length);
        }
        out.array("calls", |out| {
            self.calls
                .iter()
                .try_for_each(|row| out.object(|out| row.write(out)))
        })
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Slot {
            length_ms: fields
                .opt("length_ms")
                .map(|node| node.u64("length_ms"))
                .transpose()?,
            calls: fields.objects("calls", Row::read)?,
        })
    }
}

impl Shape for Row {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.number("line", self.line);
        out.string("command", &self.command);
        command::write_named(out, "args", &self.args)?;
        out.number("time_ms", self.time_ms);
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Row {
            line: fields.u32("line")?,
            command: fields.string("command")?,
            args: args(fields, "args")?,
            time_ms: fields.u64("time_ms")?,
        })
    }
}

impl Shape for Ended {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        match self {
            Ended::Returned => out.string("end", "returned"),
            Ended::Asserted { line, text } => {
                out.string("end", "asserted");
                write_at_line(out, *line, text);
            }
            Ended::Raised { line, text } => {
                out.string("end", "raised");
                write_at_line(out, *line, text);
            }
        }
        Ok(())
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        match fields.string("end")?.as_str() {
            "returned" => Ok(Ended::Returned),
            "asserted" => at_line(fields).map(|(line, text)| Ended::Asserted { line, text }),
            "raised" => at_line(fields).map(|(line, text)| Ended::Raised { line, text }),
            _ => Err(WireError::WrongType { field: "end" }),
        }
    }
}

impl Shape for Reading {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("role", &self.role);
        out.string("reading", &self.reading);
        if let Some(field) = &self.field {
            out.string("field", field);
        }
        command::write_named(out, "args", &self.args)
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        Ok(Reading {
            role: fields.string("role")?,
            reading: fields.string("reading")?,
            field: fields.opt_string("field")?,
            args: args(fields, "args")?,
        })
    }
}

impl Shape for Condition {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string(
            "test",
            spelling("test", &self.test, |test| test.as_str(), Test::parse)?,
        );
        out.array("values", |out| {
            self.values
                .iter()
                .try_for_each(|value| out.object(|out| value.write(out)))
        })
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let test = known(fields, "test", Test::parse)?;
        let values = fields.objects("values", Given::read)?;
        if let Known::Known(test) = &test
            && test.operands() != values.len()
        {
            return Err(WireError::WrongType { field: "values" });
        }
        Ok(Condition { test, values })
    }
}

impl Shape for Ask {
    /// `parent, line, want`, then what `want` needs.
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        out.string("parent", &self.parent);
        out.number("line", self.line);
        match &self.want {
            Want::Do { role, verb, args } => {
                out.string("want", "do");
                out.string("role", role);
                out.string("verb", verb);
                command::write_named(out, "args", args)
            }
            Want::Wait { length_ns } => {
                out.string("want", "wait");
                out.number("length_ns", length_ns);
                Ok(())
            }
            Want::Read(reading) => {
                out.string("want", "read");
                reading.write(out)
            }
            Want::Receive { reading, within_ns } => {
                out.string("want", "receive");
                reading.write(out)?;
                out.number("within_ns", within_ns);
                Ok(())
            }
            Want::Expect {
                never,
                reading,
                condition,
                within_ns,
            } => {
                out.string("want", if *never { "never" } else { "expect" });
                reading.write(out)?;
                condition.write(out)?;
                if let Some(within) = within_ns {
                    out.number("within_ns", within);
                }
                Ok(())
            }
            Want::Call(title) => {
                out.string("want", "call");
                out.string("title", title);
                Ok(())
            }
            Want::Slot { title, length_ns } => {
                out.string("want", "slot");
                out.string("title", title);
                out.number("length_ns", length_ns);
                Ok(())
            }
            Want::Leave => {
                out.string("want", "leave");
                Ok(())
            }
            Want::Note { label, text } => {
                out.string("want", "note");
                out.string("label", label);
                out.string("text", text);
                Ok(())
            }
        }
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let parent = fields.string("parent")?;
        let line = fields.u32("line")?;
        let want = match fields.string("want")?.as_str() {
            "do" => Want::Do {
                role: fields.string("role")?,
                verb: fields.string("verb")?,
                args: args(fields, "args")?,
            },
            "wait" => Want::Wait {
                length_ns: fields.u64("length_ns")?,
            },
            "read" => Want::Read(Reading::read(fields)?),
            "receive" => Want::Receive {
                reading: Reading::read(fields)?,
                within_ns: fields.u64("within_ns")?,
            },
            want @ ("expect" | "never") => Want::Expect {
                never: want == "never",
                reading: Reading::read(fields)?,
                condition: Condition::read(fields)?,
                within_ns: fields
                    .opt("within_ns")
                    .map(|node| node.u64("within_ns"))
                    .transpose()?,
            },
            "call" => Want::Call(fields.string("title")?),
            "slot" => Want::Slot {
                title: fields.string("title")?,
                length_ns: fields.u64("length_ns")?,
            },
            "leave" => Want::Leave,
            "note" => Want::Note {
                label: fields.string("label")?,
                text: fields.string("text")?,
            },
            _ => return Err(NOT_KNOWN),
        };
        Ok(Ask { parent, line, want })
    }
}

impl Shape for Answered {
    fn write(&self, out: &mut Object<'_>) -> Result<(), WireError> {
        if let Some(verdict) = &self.verdict {
            out.string("verdict", verdict);
        }
        match &self.value {
            Some(value) => out.object("value", |out| value.write(out)),
            None => Ok(()),
        }
    }
    fn read(fields: &mut Fields<'_, '_>) -> Result<Self, WireError> {
        let verdict = fields.opt_string("verdict")?;
        let value = match fields.opt("value") {
            Some(node) => {
                let path = fields.path_of("value");
                Some(fields.open(node, "value", path, Given::read)?)
            }
            None => None,
        };
        Ok(Answered { verdict, value })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::value::RawValue;

    /// The lines the runner writes and reads (`hbs_wire.md`, "PY1"), by hand. Catches a member
    /// renamed on one side only.
    #[test]
    fn the_lines_of_a_running_test_read_and_write_as_the_contract_spells_them() {
        fn same<T: Body>(line: &str) {
            let raw = RawValue::from_string(line.to_owned()).unwrap();
            let got = T::decode(&raw).unwrap();
            assert!(got.unknown_fields.is_empty(), "{line}");
            assert_eq!(got.value.encode().unwrap().get(), line);
        }
        same::<Run>(
            r#"{"sets":[{"folder":"D:\\packs\\a","file":"commands.py"}],"slots":[{"length_ms":10,"calls":[{"line":2,"command":"Send","args":{"id":{"int":"256"}},"time_ms":10}]},{"calls":[]}]}"#,
        );
        same::<Run>(r#"{"sets":[],"source":"def test_a(): ...\n","test":"test_a"}"#);
        same::<Ask>(
            r#"{"parent":"rpc:2","line":4,"want":"do","role":"main","verb":"set","args":{"voltage":{"text":"12 V"}}}"#,
        );
        same::<Ask>(
            r#"{"parent":"rpc:2","line":5,"want":"never","role":"BUS_B","reading":"frame","args":{"id":{"int":"256"}},"test":"occurs","values":[],"within_ns":5000000}"#,
        );
        same::<Ask>(r#"{"parent":"rpc:2","line":6,"want":"leave"}"#);
        same::<Answered>(r#"{"verdict":"pass"}"#);
        same::<Answered>(r#"{"value":{"number":"11.98","unit":"V"}}"#);
        same::<Ended>(r#"{"end":"asserted","line":9,"text":"assert v > 1"}"#);
        same::<Outlined>(
            r#"{"tests":[{"name":"test_a","line":3,"title":"A"}],"calls":[{"line":4,"name":"Send","positional":1,"open":false,"named":["id"],"literals":[{"at":0,"type":"str"},{"name":"id","type":"int"}]}],"imports":[{"line":1,"text":"Send"}],"unbound":[]}"#,
        );
    }
}
