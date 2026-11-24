use crate::backend::{Control, Opened, remote};
use hbs_adapter::{
    CallOutput, DeviceError, DriverOutput, OutputSender, StreamSample,
    debugger::{arg, failure, names, returned, unsupported, word},
};
use hbs_driver_t32::DebuggerState;
use hbs_files::executable_pack::Files;
use hbs_schema::{Dimension, Name, Origin, Value, ValueType};
use hbs_wire::{
    Known,
    device::{self, ErrorKind},
};
use std::time::{Duration, Instant};

fn address(call: &device::Invoke, d: &Opened) -> Result<u32, DeviceError> {
    if !d.target.byte_addressed {
        return Err(unsupported("target byte addressing is undeclared"));
    }
    let Value::Address(n) = arg(call, "addr", ValueType::Address)? else {
        return Err(failure(ErrorKind::Rejected, "expected address"));
    };
    u32::try_from(n).map_err(|_| {
        failure(
            ErrorKind::OutOfRange,
            "TRACE32 byte address exceeds 32 bits",
        )
    })
}
fn integer(call: &device::Invoke, key: &str) -> Result<u64, DeviceError> {
    let Value::Int(n) = arg(call, key, ValueType::Int)? else {
        return Err(failure(ErrorKind::Rejected, "expected integer"));
    };
    u64::try_from(n).map_err(|_| failure(ErrorKind::OutOfRange, "unsigned scalar out of range"))
}
fn text(call: &device::Invoke, key: &str) -> Result<String, DeviceError> {
    let Value::Text(n) = arg(call, key, ValueType::Text)? else {
        return Err(failure(ErrorKind::Rejected, "expected text"));
    };
    Ok(n)
}
fn limit(width: u8) -> Result<u64, DeviceError> {
    match width {
        1 | 2 | 4 | 8 => Ok(u64::MAX >> (64 - width * 8)),
        _ => Err(unsupported("unsupported debugger scalar width")),
    }
}
fn checked_mask(call: &device::Invoke, width: u8) -> Result<u64, DeviceError> {
    let max = limit(width)?;
    if !call.args.iter().any(|(n, _)| n == "mask") {
        return Ok(max);
    }
    let mask = integer(call, "mask")?;
    if mask > max {
        return Err(failure(ErrorKind::OutOfRange, "mask exceeds scalar width"));
    }
    Ok(mask)
}
fn endian(d: &Opened, width: u8) -> Result<bool, DeviceError> {
    if width == 1 {
        Ok(false)
    } else {
        d.target
            .byte_order
            .ok_or_else(|| unsupported("undeclared byte order"))
    }
}
fn read(d: &Opened, addr: u32, width: u8) -> Result<u64, DeviceError> {
    let big = endian(d, width)?;
    let bytes = d.api.read_data(addr, width).map_err(remote)?;
    let mut word = [0; 8];
    if big {
        word[8 - bytes.len()..].copy_from_slice(&bytes);
        Ok(u64::from_be_bytes(word))
    } else {
        word[..bytes.len()].copy_from_slice(&bytes);
        Ok(u64::from_le_bytes(word))
    }
}
fn observe(d: &mut Opened, sender: Option<&OutputSender>) -> Result<i32, DeviceError> {
    let raw = d.api.state().map_err(remote)?;
    let previous = d.last_state.replace(raw);
    if previous == Some(3) && raw == 2 && !d.subs.is_empty() {
        let sender =
            sender.ok_or_else(|| failure(ErrorKind::Io, "missing debugger event sender"))?;
        let stamp = hbs_adapter::stamp()
            .map_err(|e| failure(ErrorKind::Io, format!("adapter clock: {e:?}")))?;
        let value = |v: &Value| {
            device::data_to_wire(v)
                .map_err(|e| failure(ErrorKind::Io, format!("debugger event value: {e:?}")))
        };
        let mut data = vec![("reason".into(), value(&word("unknown")?)?)];
        if let Some(pc) = d.target.layout.registers().iter().find(|r| r.pc) {
            let n = d.api.read_register(&pc.name).map_err(remote)?;
            if n > limit(pc.bytes)? {
                return Err(failure(
                    ErrorKind::OutcomeUnknown,
                    "PC exceeds declared width",
                ));
            }
            data.push(("pc".into(), value(&Value::Address(n))?));
        }
        for subscription in &d.subs {
            sender.try_send(DriverOutput::Sample(StreamSample {
                subscription: subscription.clone(),
                earliest: None,
                arrived: stamp,
                origin: Origin::Measured,
                data: data.clone(),
            }))?;
        }
    }
    Ok(raw)
}
fn require_halt(d: &mut Opened, sender: Option<&OutputSender>) -> Result<(), DeviceError> {
    let raw = observe(d, sender)?;
    if raw == 2 {
        Ok(())
    } else {
        Err(failure(
            ErrorKind::OutcomeUnknown,
            format!("T32_GetState = {raw}, expected halted"),
        ))
    }
}
pub fn invoke(
    d: &mut Opened,
    call: &device::Invoke,
    files: &Files,
    sender: Option<&OutputSender>,
    control: &Control,
    end: Instant,
) -> Result<CallOutput, DeviceError> {
    if let Some(e) = &d.exit_error {
        return Err(e.clone());
    }
    let verb = call.verb.as_str();
    if !d.attached && !matches!(verb, "connect" | "disconnect" | "state") {
        return Err(failure(
            ErrorKind::Rejected,
            "TRACE32 session is disconnected",
        ));
    }
    let mut values = Vec::new();
    match verb {
        "connect" | "disconnect" | "go" | "halt" | "step" | "state" => {
            names(call, &[])?;
            match verb {
                "connect" => {
                    d.connect()?;
                    observe(d, sender)?;
                }
                "disconnect" => d.disconnect()?,
                "go" => {
                    require_halt(d, sender)?;
                    control.check(end)?;
                    d.api.go().map_err(remote)?;
                    observe(d, sender)?;
                }
                "halt" => {
                    d.api.halt().map_err(remote)?;
                    require_halt(d, sender)?;
                }
                "step" => {
                    require_halt(d, sender)?;
                    control.check(end)?;
                    d.api.step().map_err(remote)?;
                    require_halt(d, sender)?;
                }
                _ => {
                    let state = if d.attached {
                        let n = observe(d, sender)?;
                        match DebuggerState::from(n) {
                            DebuggerState::Halted => "halted",
                            DebuggerState::Running => "running",
                            _ => {
                                if let Some(sender) = sender {
                                    sender.try_send(DriverOutput::Log(device::Log {
                                        level: Known::Known(device::LogLevel::Info),
                                        text: format!("TRACE32 T32_GetState = {n}"),
                                    }))?;
                                }
                                "unknown"
                            }
                        }
                    } else {
                        "disconnected"
                    };
                    values.push(returned(
                        "state",
                        word(state)?,
                        if state == "unknown" {
                            Origin::Unknown
                        } else {
                            Origin::Measured
                        },
                    )?);
                }
            }
        }
        "reset" => {
            names(call, &["mode"])?;
            let ty = ValueType::Enum(
                ["halt", "run"]
                    .iter()
                    .filter_map(|s| Name::new(s))
                    .collect(),
            );
            let Value::Word(mode) = arg(call, "mode", ty)? else {
                return Err(failure(ErrorKind::Rejected, "missing reset mode"));
            };
            d.api.reset().map_err(remote)?;
            control.check(end)?;
            if mode.as_str() == "halt" {
                d.api.halt().map_err(remote)?;
                require_halt(d, sender)?;
            } else {
                let state = observe(d, sender)?;
                if state == 2 {
                    control.check(end)?;
                    d.api.go().map_err(remote)?;
                }
                if observe(d, sender)? != 3 {
                    return Err(failure(
                        ErrorKind::OutcomeUnknown,
                        "no running readback after reset",
                    ));
                }
            }
        }
        "wait_halt" => {
            names(call, &["timeout"])?;
            let Value::Quantity(q) =
                arg(call, "timeout", ValueType::Quantity(Dimension::Duration))?
            else {
                return Err(failure(ErrorKind::Rejected, "invalid wait duration"));
            };
            let ns = q
                .to_nanos()
                .map_err(|e| failure(ErrorKind::OutOfRange, format!("wait duration: {e:?}")))?;
            let until = Instant::now()
                .checked_add(Duration::from_nanos(ns.0))
                .map_or(end, |t| t.min(end));
            loop {
                control.check(until)?;
                match observe(d, sender)? {
                    2 => break,
                    3 => control.next_sample(until)?,
                    raw => {
                        return Err(failure(
                            ErrorKind::OutcomeUnknown,
                            format!("T32_GetState = {raw}"),
                        ));
                    }
                }
            }
        }
        "break_set" | "break_clear" => {
            names(call, &["addr"])?;
            let addr = address(call, d)?;
            d.api
                .execution_breakpoint(addr, verb == "break_set")
                .map_err(remote)?;
        }
        "read8" | "read16" | "read32" | "read64" | "write8" | "write16" | "write32" | "write64" => {
            let width = match verb {
                "read8" | "write8" => 1,
                "read16" | "write16" => 2,
                "read32" | "write32" => 4,
                _ => 8,
            };
            let addr = address(call, d)?;
            if verb.starts_with("read") {
                names(call, &["addr", "mask"])?;
                let mask = checked_mask(call, width)?;
                values.push(returned(
                    verb,
                    Value::Int(i128::from(read(d, addr, width)? & mask)),
                    Origin::Measured,
                )?);
            } else {
                names(call, &["addr", "value"])?;
                let n = integer(call, "value")?;
                let big = endian(d, width)?;
                if n > limit(width)?
                    || d.target
                        .layout
                        .data_word(u64::from(addr), width, big)
                        .is_none()
                {
                    return Err(failure(
                        ErrorKind::OutOfRange,
                        "write exceeds declared data region or scalar width",
                    ));
                }
                require_halt(d, sender)?;
                control.check(end)?;
                let mut bytes = if big {
                    n.to_be_bytes()
                } else {
                    n.to_le_bytes()
                };
                let count = usize::from(width);
                d.api
                    .write_data(
                        addr,
                        if big {
                            &mut bytes[8 - count..]
                        } else {
                            &mut bytes[..count]
                        },
                    )
                    .map_err(remote)?;
            }
        }
        "reg" | "write_reg" => {
            let name = text(call, "name")?;
            let reg = d
                .target
                .layout
                .registers()
                .iter()
                .find(|r| r.name == name)
                .ok_or_else(|| unsupported("undeclared target register"))?;
            if verb == "reg" {
                names(call, &["name", "mask"])?;
                let mask = checked_mask(call, reg.bytes)?;
                let n = d.api.read_register(&name).map_err(remote)?;
                if n > limit(reg.bytes)? {
                    return Err(failure(
                        ErrorKind::OutcomeUnknown,
                        "register exceeds declared width",
                    ));
                }
                values.push(returned(
                    "reg",
                    Value::Int(i128::from(n & mask)),
                    Origin::Measured,
                )?);
            } else {
                names(call, &["name", "value"])?;
                let n = integer(call, "value")?;
                if d.target.layout.register_word(&name, false).is_none() || n > limit(reg.bytes)? {
                    return Err(failure(
                        ErrorKind::OutOfRange,
                        "register is not writable target data or value exceeds width",
                    ));
                }
                require_halt(d, sender)?;
                control.check(end)?;
                d.api.write_register(&name, n).map_err(remote)?;
            }
        }
        "var" => {
            names(call, &["name"])?;
            let name = text(call, "name")?;
            let (path, machine) = d
                .target
                .symbols
                .as_ref()
                .ok_or_else(|| unsupported("symbols group is not declared"))?;
            let input = files
                .member(path)
                .map_err(|e| failure(ErrorKind::Rejected, e))?;
            let object = hbs_files::elf_object(&input.bytes, &name)
                .map_err(|e| failure(ErrorKind::Rejected, format!("ELF: {e:?}")))?
                .ok_or_else(|| failure(ErrorKind::Rejected, "object not in selected symbols"))?;
            if *machine != object.machine || d.target.byte_order != Some(object.big_endian) {
                return Err(failure(
                    ErrorKind::Rejected,
                    "ELF differs from declared target",
                ));
            }
            let addr = u32::try_from(object.address)
                .map_err(|_| failure(ErrorKind::OutOfRange, "object address"))?;
            let width = u8::try_from(object.size)
                .map_err(|_| failure(ErrorKind::OutOfRange, "object width"))?;
            limit(width)?;
            values.push(returned(
                "var",
                Value::Int(i128::from(read(d, addr, width)?)),
                Origin::Measured,
            )?);
        }
        _ => {
            return Err(unsupported(format!(
                "no declared TRACE32 implementation for {verb}"
            )));
        }
    }
    Ok(CallOutput {
        outcome: device::Outcome::Done,
        values,
    })
}
