//! Stored safety plans after either stdin EOF or any transport failure (29.1).
//!
//! The words of a line are the contract's (29.2) and stay as they are; only the reason text in
//! it is a pair, whose English half the line carries ([`text::on_console`]).

use super::{Session, Target};
use crate::safety::{self, Journal};
use crate::text;
use hbs_schema::language::LocalizedText;
use hbs_schema::{Name, human_text};
use hbs_sim::{SimError, TwinReply};
use hbs_wire::device::SafeReasonKind;

impl Session {
    pub fn eof_safe(&mut self, journal: &mut Journal) {
        self.streams.discard_pending();
        let mut devices: Vec<_> = self.devices.iter().collect();
        devices.sort_by_key(|(_, device)| device.ordinal);
        let mut entries = Vec::new();
        for (id, device) in devices {
            match &device.plan {
                None => journal.safe_line(&format!("eof-safe {id} no plan")),
                Some(plan) if plan.entries.is_empty() => {
                    journal.safe_line(&format!("eof-safe {id} empty plan"))
                }
                Some(plan) => {
                    for (index, entry) in plan.entries.iter().enumerate() {
                        entries.push((
                            entry.delay_ms,
                            device.ordinal,
                            index,
                            id.clone(),
                            device.role,
                            entry.target.clone(),
                        ));
                    }
                }
            }
        }
        entries.sort_by_key(|(delay, ordinal, index, ..)| (*delay, *ordinal, *index));
        for (_, _, index, id, role, target) in entries {
            let target = match target {
                Target::Verb(target) => target,
                Target::Session(session) => {
                    let stop = self.safe_stop(&id, &session);
                    let result = match &stop.reason {
                        Some((kind, detail)) => not_commanded(*kind, detail),
                        None if stop.commanded => "stopped".to_owned(),
                        None => format!("not live {}", stop.state.as_str()),
                    };
                    let place = index + 1;
                    journal.safe_line(&format!("eof-safe {id} {place} session {session} {result}"));
                    continue;
                }
            };
            let role_name = self.roles[role].name.clone();
            let confirmation = self.roles[role]
                .device_type
                .verb(&target)
                .and_then(|verb| verb.confirmed_by.clone());
            let reply = self.eof_invoke(&role_name, &target);
            let result = match safety::reason(&reply) {
                Some((kind, detail)) => not_commanded(kind, &detail),
                None => {
                    let mut result = "commanded".to_owned();
                    if let Some(reading) = confirmation {
                        let reply = self.eof_invoke(&role_name, &reading);
                        let read = read_text(reply).unwrap_or_else(|detail| {
                            format!("not read ({})", text::on_console(&detail))
                        });
                        result.push_str(&format!("; {}: {read}", reading.as_str()));
                    }
                    result
                }
            };
            journal.safe_line(&format!(
                "eof-safe {id} {} {} {result}",
                index + 1,
                target.as_str()
            ));
        }
        journal.safe_line("eof-safe end");
    }

    fn eof_invoke(&mut self, role: &Name, member: &Name) -> Result<TwinReply, SimError> {
        // Host faults are deliberately ignored here: these calls have no protocol reply.
        let reply = self.world.invoke(role, member, &[]);
        let _ = self.world.take_events(self.world.pending_events());
        reply
    }
}

fn not_commanded(kind: SafeReasonKind, detail: &LocalizedText) -> String {
    format!(
        "not commanded ({}): {}",
        kind.as_str(),
        text::on_console(detail)
    )
}

fn read_text(reply: Result<TwinReply, SimError>) -> Result<String, LocalizedText> {
    match reply {
        Ok(TwinReply::Done { values }) => values
            .iter()
            .map(|item| {
                safety::value(&item.value).map(|value| format!("{}={value}", item.name.as_str()))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|fields| fields.join(", ")),
        other => match safety::reason(&other) {
            Some((_, detail)) => Err(detail),
            None => Err(human_text!("the read has no answer", "읽기에 답이 없음")),
        },
    }
}
