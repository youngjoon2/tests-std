use crate::backend::{Control, Opened, log, remote};
use crate::fault::{Fault, clock_korean, failure, image_korean, kept_debug, unsupported};
use hbs_adapter::{
    CallOutput, DriverOutput, OutputSender, StreamSample,
    debugger::{arg, names, returned, word},
};
use hbs_driver_t32::DebuggerState;
use hbs_files::executable_pack::Files;
use hbs_schema::{Dimension, Name, Origin, Value, ValueType, human_text, language::Language};
use hbs_wire::device::{self, ErrorKind};
use std::time::{Duration, Instant};

fn address(call: &device::Invoke, d: &Opened) -> Result<u32, Fault> {
    if !d.target.byte_addressed {
        return Err(unsupported(human_text!(
            "target byte addressing is undeclared",
            "타깃의 바이트 단위 주소가 선언되지 않음"
        )));
    }
    let Value::Address(n) = arg(call, "addr", ValueType::Address)? else {
        return Err(failure(
            ErrorKind::Rejected,
            human_text!("expected address", "주소 값이 필요함"),
        ));
    };
    u32::try_from(n).map_err(|_| {
        failure(
            ErrorKind::OutOfRange,
            human_text!(
                "TRACE32 byte address exceeds 32 bits",
                "TRACE32 바이트 주소가 32비트를 넘음"
            ),
        )
    })
}
fn integer(call: &device::Invoke, key: &str) -> Result<u64, Fault> {
    let Value::Int(n) = arg(call, key, ValueType::Int)? else {
        return Err(failure(
            ErrorKind::Rejected,
            human_text!("expected integer", "정수 값이 필요함"),
        ));
    };
    u64::try_from(n).map_err(|_| {
        failure(
            ErrorKind::OutOfRange,
            human_text!("unsigned scalar out of range", "부호 없는 스칼라가 범위 밖"),
        )
    })
}
fn text(call: &device::Invoke, key: &str) -> Result<String, Fault> {
    let Value::Text(n) = arg(call, key, ValueType::Text)? else {
        return Err(failure(
            ErrorKind::Rejected,
            human_text!("expected text", "글 값이 필요함"),
        ));
    };
    Ok(n)
}
fn limit(width: u8) -> Result<u64, Fault> {
    match width {
        1 | 2 | 4 | 8 => Ok(u64::MAX >> (64 - width * 8)),
        _ => Err(unsupported(human_text!(
            "unsupported debugger scalar width",
            "지원하지 않는 디버거 스칼라 폭"
        ))),
    }
}
fn checked_mask(call: &device::Invoke, width: u8) -> Result<u64, Fault> {
    let max = limit(width)?;
    if !call.args.iter().any(|(n, _)| n == "mask") {
        return Ok(max);
    }
    let mask = integer(call, "mask")?;
    if mask > max {
        return Err(failure(
            ErrorKind::OutOfRange,
            human_text!("mask exceeds scalar width", "마스크가 스칼라 폭을 넘음"),
        ));
    }
    Ok(mask)
}
fn endian(d: &Opened, width: u8) -> Result<bool, Fault> {
    if width == 1 {
        Ok(false)
    } else {
        d.target.byte_order.ok_or_else(|| {
            unsupported(human_text!(
                "undeclared byte order",
                "선언되지 않은 바이트 순서"
            ))
        })
    }
}
fn read(d: &Opened, addr: u32, width: u8) -> Result<u64, Fault> {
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
fn observe(d: &mut Opened, sender: Option<&OutputSender>) -> Result<i32, Fault> {
    let raw = d.api.state().map_err(remote)?;
    let previous = d.last_state.replace(raw);
    if previous == Some(3) && raw == 2 && !d.subs.is_empty() {
        let sender = sender.ok_or_else(|| {
            failure(
                ErrorKind::Io,
                human_text!("missing debugger event sender", "디버거 사건 송신자 없음"),
            )
        })?;
        let stamp = hbs_adapter::stamp().map_err(|e| {
            failure(
                ErrorKind::Io,
                kept_debug(format!("adapter clock: {e:?}"), clock_korean(&e)),
            )
        })?;
        let value = |v: &Value| {
            device::data_to_wire(v).map_err(|e| {
                failure(
                    ErrorKind::Io,
                    kept_debug(
                        format!("debugger event value: {e:?}"),
                        format!(
                            "디버거 사건 값을 쓰지 못함: {}",
                            e.message_in(Language::Korean)
                        ),
                    ),
                )
            })
        };
        let mut data = vec![("reason".into(), value(&word("unknown")?)?)];
        if let Some(pc) = d.target.layout.registers().iter().find(|r| r.pc) {
            let n = d.api.read_register(&pc.name).map_err(remote)?;
            if n > limit(pc.bytes)? {
                return Err(failure(
                    ErrorKind::OutcomeUnknown,
                    human_text!("PC exceeds declared width", "PC 값이 선언된 폭을 넘음"),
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
fn require_halt(d: &mut Opened, sender: Option<&OutputSender>) -> Result<(), Fault> {
    let raw = observe(d, sender)?;
    if raw == 2 {
        Ok(())
    } else {
        Err(failure(
            ErrorKind::OutcomeUnknown,
            human_text!(
                "T32_GetState = {raw}, expected halted",
                "T32_GetState = {raw}, 기대한 상태는 정지"
            ),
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
) -> Result<CallOutput, Fault> {
    if let Some(e) = &d.exit_error {
        return Err(e.clone());
    }
    let verb = call.verb.as_str();
    if !d.attached && !matches!(verb, "connect" | "disconnect" | "state") {
        return Err(failure(
            ErrorKind::Rejected,
            human_text!(
                "TRACE32 session is disconnected",
                "TRACE32 세션 연결이 끊김"
            ),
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
                                    sender.try_send(DriverOutput::Log(log(
                                        device::LogLevel::Info,
                                        human_text!(
                                            "TRACE32 T32_GetState = {n}",
                                            "TRACE32 T32_GetState = {n}"
                                        ),
                                    )))?;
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
                return Err(failure(
                    ErrorKind::Rejected,
                    human_text!("missing reset mode", "리셋 모드 없음"),
                ));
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
                        human_text!(
                            "no running readback after reset",
                            "리셋 뒤 실행 중 되읽기 없음"
                        ),
                    ));
                }
            }
        }
        "wait_halt" => {
            names(call, &["timeout"])?;
            let Value::Quantity(q) =
                arg(call, "timeout", ValueType::Quantity(Dimension::Duration))?
            else {
                return Err(failure(
                    ErrorKind::Rejected,
                    human_text!("invalid wait duration", "기다림 시간이 올바르지 않음"),
                ));
            };
            let ns = q.to_nanos().map_err(|e| {
                failure(
                    ErrorKind::OutOfRange,
                    kept_debug(
                        format!("wait duration: {e:?}"),
                        "기다림 시간을 나노초로 바꾸지 못함".to_owned(),
                    ),
                )
            })?;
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
                            human_text!("T32_GetState = {raw}", "T32_GetState = {raw}"),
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
                        human_text!(
                            "write exceeds declared data region or scalar width",
                            "쓰기가 선언된 자료 구간이나 스칼라 폭을 넘음"
                        ),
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
                .ok_or_else(|| {
                    unsupported(human_text!(
                        "undeclared target register",
                        "선언되지 않은 타깃 레지스터"
                    ))
                })?;
            if verb == "reg" {
                names(call, &["name", "mask"])?;
                let mask = checked_mask(call, reg.bytes)?;
                let n = d.api.read_register(&name).map_err(remote)?;
                if n > limit(reg.bytes)? {
                    return Err(failure(
                        ErrorKind::OutcomeUnknown,
                        human_text!(
                            "register exceeds declared width",
                            "레지스터 값이 선언된 폭을 넘음"
                        ),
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
                        human_text!(
                            "register is not writable target data or value exceeds width",
                            "레지스터가 쓰기 허용 타깃 자료가 아니거나 값이 폭을 넘음"
                        ),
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
            let (path, machine) = d.target.symbols.as_ref().ok_or_else(|| {
                unsupported(human_text!(
                    "symbols group is not declared",
                    "`symbols` 그룹이 선언되지 않음"
                ))
            })?;
            let input = files
                .member_paired(path)
                .map_err(|e| failure(ErrorKind::Rejected, e))?;
            let object = hbs_files::elf_object(&input.bytes, &name)
                .map_err(|e| {
                    failure(
                        ErrorKind::Rejected,
                        kept_debug(format!("ELF: {e:?}"), format!("ELF: {}", image_korean(&e))),
                    )
                })?
                .ok_or_else(|| {
                    failure(
                        ErrorKind::Rejected,
                        human_text!("object not in selected symbols", "고른 심벌에 객체 없음"),
                    )
                })?;
            if *machine != object.machine || d.target.byte_order != Some(object.big_endian) {
                return Err(failure(
                    ErrorKind::Rejected,
                    human_text!(
                        "ELF differs from declared target",
                        "ELF 파일이 선언된 타깃과 다름"
                    ),
                ));
            }
            let addr = u32::try_from(object.address).map_err(|_| {
                failure(
                    ErrorKind::OutOfRange,
                    human_text!("object address", "객체 주소"),
                )
            })?;
            let width = u8::try_from(object.size).map_err(|_| {
                failure(
                    ErrorKind::OutOfRange,
                    human_text!("object width", "객체 폭"),
                )
            })?;
            limit(width)?;
            values.push(returned(
                "var",
                Value::Int(i128::from(read(d, addr, width)?)),
                Origin::Measured,
            )?);
        }
        _ => {
            return Err(unsupported(human_text!(
                "no declared TRACE32 implementation for {verb}",
                "`{verb}`에 대한 선언된 TRACE32 구현 없음"
            )));
        }
    }
    Ok(CallOutput {
        outcome: device::Outcome::Done,
        values,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call_with(args: &[(&str, Value)]) -> device::Invoke {
        device::Invoke {
            device: "d1".into(),
            endpoint: "ep1".into(),
            call: "c1".into(),
            verb: "read8".into(),
            channel: Some("ep1".into()),
            args: args
                .iter()
                .map(|(name, value)| {
                    let value = device::value_to_wire(value).unwrap();
                    ((*name).to_owned(), value.into())
                })
                .collect(),
            deadline_ms: 400,
            artifact_dir: None,
        }
    }

    /// UXR-L1 (`ux.md` 13.1): the argument checks a call goes through before the vendor DLL
    /// (an unsupported width, a negative scalar, a mask wider than the reading) carry a Korean
    /// text without English prose and send their English unchanged. Catches a Korean template
    /// reverted to the English sentence and a changed English text.
    #[test]
    fn the_argument_refusals_are_paired_and_send_their_english_unchanged() {
        for (fault, english) in [
            (limit(3).unwrap_err(), "unsupported debugger scalar width"),
            (
                integer(&call_with(&[("value", Value::Int(-1))]), "value").unwrap_err(),
                "unsigned scalar out of range",
            ),
            (
                checked_mask(&call_with(&[("mask", Value::Int(0x1ff))]), 1).unwrap_err(),
                "mask exceeds scalar width",
            ),
        ] {
            let Fault::Driver { text, .. } = &fault else {
                panic!("a failure of another crate where this driver words it: {fault:?}");
            };
            assert_eq!(crate::fault::english_prose(&text.korean), None, "{english}");
            assert_eq!(text.english, english);
            assert_eq!(fault.wire().detail.as_deref(), Some(english));
        }
    }
}
