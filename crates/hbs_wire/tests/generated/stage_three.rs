//! The existing fixed-seed generator exercises C bodies without adding a test dependency.

use super::*;
use hbs_wire::{control as c, device as d};

/// Catches timestamp rounding, loss of failed checks, duplicate identity fields and raw data.
#[test]
fn generated_stage_three_records_preserve_values_and_canonical_bytes() {
    let units = UnitTable::product();
    let variants = hbs_record::fixtures::line_variants_c();
    for seed in [0, u64::MAX, 0xaa02_7b10_3c54_19ff] {
        let mut generator = Gen(seed);
        for _ in 0..CASES {
            let mut event = generator.pick(&variants);
            event.n = generator.u64();
            let at = Nanos(generator.u64());
            let end = Nanos(at.0.saturating_add(generator.u64()));
            let text = generator.nonempty_text();
            let detail = Detail {
                kind: "example".into(),
                text: Some(text.clone()),
            };
            match &mut event.body {
                EventBody::Header(header) => {
                    if let Some(arming) = &mut header.arming {
                        for job in &mut arming.jobs {
                            job.in_job = Ok(generator.flag());
                            job.kill_on_close = Err(text.clone());
                            job.breakaway = Ok(generator.flag());
                        }
                    }
                    if let Some(bench) = &mut header.bench {
                        for device in &mut bench.devices {
                            device.reported = hbs_record::IdentityReport::Fields(vec![
                                (text.clone(), String::new()),
                                (text.clone(), text.clone()),
                            ]);
                        }
                    }
                }
                EventBody::Arm(value) => value.at = at,
                EventBody::Pause(value) => {
                    value.at = at;
                    if value.until.is_some() {
                        value.until = Some(end);
                    }
                }
                EventBody::Ladder(value) => {
                    value.at = at;
                    if value.deadline.is_some() {
                        value.deadline = Some(end);
                    }
                    value.detail = Some(detail.clone());
                }
                EventBody::Connection(value) => {
                    value.at = at;
                    value.detail = Some(detail.clone());
                }
                EventBody::ControlLost(value) => value.at = at,
                EventBody::JournalFailure(value) => {
                    value.at = at;
                    value.detail = detail;
                }
                _ => {}
            }
            let bytes = encode_line(&event, &units).unwrap();
            let received = decode_line(&bytes, &units).unwrap();
            assert!(received.unknown_fields.is_empty());
            assert_eq!(received.value, event);
            assert_eq!(encode_line(&received.value, &units).unwrap(), bytes);
        }
    }
}

/// Catches byte loss/hex order errors and Unicode/escape loss in new body values.
#[test]
fn generated_tunnel_health_and_control_values_round_trip() {
    for seed in [0, 1, u64::MAX, 0x7f60_119a_c93e_2408] {
        let mut generator = Gen(seed);
        for _ in 0..CASES {
            let bytes = generator.list(1024, |g| g.next() as u8);
            let text = generator.text();
            let repetitions = generator.list(8, |g| g.u32().max(1));
            let complete = generator.flag();
            let code = generator.next() as u8;
            let tunnel = d::TunnelAddress::parse("tunnel:EXAMPLE0001").unwrap();
            let body = d::TunnelWrite { tunnel, bytes };
            assert_eq!(
                d::TunnelWrite::decode(&body.encode().unwrap())
                    .unwrap()
                    .value,
                body
            );
            let body = d::HealthDone {
                status: Known::Unrecognized(format!("example_{text}")),
                detail: Some(text.clone()),
            };
            assert_eq!(
                d::HealthDone::decode(&body.encode().unwrap())
                    .unwrap()
                    .value,
                body
            );
            let body = c::Progress {
                target: Known::Known(c::Target::Simulated),
                run: text.clone(),
                frames: vec![c::Frame {
                    kind: Known::Known(c::FrameKind::Step),
                    title: text.clone(),
                    step: StepRef {
                        input: hbs_schema::fixtures::digest('a'),
                        line: generator.u32(),
                        path: vec![ScopeSeg::File],
                    },
                    iteration: repetitions,
                }],
            };
            assert_eq!(
                c::Progress::decode(&body.encode().unwrap()).unwrap().value,
                body
            );
            let body = c::Finished {
                target: Known::Known(c::Target::Simulated),
                run: text.clone(),
                exit_code: code,
                complete,
                directory: text,
            };
            assert_eq!(
                c::Finished::decode(&body.encode().unwrap()).unwrap().value,
                body
            );
        }
    }
}
