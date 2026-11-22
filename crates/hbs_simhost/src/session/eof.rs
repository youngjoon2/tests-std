//! Stored safety plans after either stdin EOF or any transport failure (29.1).

use super::Session;
use crate::safety::{self, Journal};
use hbs_schema::Name;
use hbs_sim::{SimError, TwinReply};

impl Session {
    pub fn eof_safe(&mut self, journal: &mut Journal) {
        self.safe_round = true;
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
            let role_name = self.roles[role].name.clone();
            let confirmation = self.roles[role]
                .device_type
                .verb(&target)
                .and_then(|verb| verb.confirmed_by.clone());
            let reply = self.eof_invoke(&role_name, &target);
            let result = match safety::reason(&reply) {
                Some((kind, detail)) => format!("not commanded ({}): {detail}", kind.as_str()),
                None => {
                    let mut result = "commanded".to_owned();
                    if let Some(reading) = confirmation {
                        let reply = self.eof_invoke(&role_name, &reading);
                        let read = read_text(reply)
                            .unwrap_or_else(|detail| format!("not read ({detail})"));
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
        self.safe_round = false;
    }

    fn eof_invoke(&mut self, role: &Name, member: &Name) -> Result<TwinReply, SimError> {
        // Host faults are deliberately ignored here: these calls have no protocol reply.
        let reply = self.world.invoke(role, member, &[]);
        let _ = self.world.take_events(self.world.pending_events());
        reply
    }
}

fn read_text(reply: Result<TwinReply, SimError>) -> Result<String, String> {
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
            None => Err("the read has no answer".to_owned()),
        },
    }
}
