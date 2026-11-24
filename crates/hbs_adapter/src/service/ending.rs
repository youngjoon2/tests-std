use super::*;

impl Session {
    pub(super) fn begin_end(
        &mut self,
        at: Instant,
        origin: Instant,
        exit: AdapterExit,
        shutdown: Option<Id>,
    ) {
        let Some(deadline) = at.checked_add(Duration::from_millis(self.limits.eof_deadline_ms))
        else {
            self.dispatch
                .lose(AdapterExit::Deadline, "EOF deadline overflow", at);
            return;
        };
        let report = shutdown.is_none();
        let traces = match &self.active {
            Some(Active {
                kind: ActiveKind::Safe { run, traces, .. },
                ..
            }) => {
                run.shorten(deadline);
                traces.clone()
            }
            _ => Vec::new(),
        };
        self.ending = Some(Ending {
            deadline,
            origin,
            exit,
            shutdown,
            phase: Phase::Safety,
            excluded: Vec::new(),
            named: Vec::new(),
            causes: Vec::new(),
            report,
            traces,
            safety_done: false,
        });
        self.safe.clear();
        if report {
            self.headers();
            self.report_prior_traces();
        }
    }
    fn report_prior_traces(&mut self) {
        let lines: Vec<_> = self
            .ending
            .as_ref()
            .map(|ending| ending.traces.iter().map(crate::safety::line).collect())
            .unwrap_or_default();
        for line in lines {
            self.diagnostic(line);
        }
    }
    pub(super) fn loss(&mut self, loss: Loss) {
        if self.ending.is_none() {
            self.begin_end(loss.at, loss.round, loss.exit, None);
        }
        let mut newly_reporting = false;
        let mut details = Vec::new();
        if let Some(ending) = &mut self.ending {
            ending.exit = merge_exit(ending.exit, loss.exit);
            if let Some(deadline) = loss
                .at
                .checked_add(Duration::from_millis(self.limits.eof_deadline_ms))
            {
                ending.deadline = ending.deadline.min(deadline);
            }
            if !ending.report {
                ending.report = true;
                ending.named.clear();
                newly_reporting = true;
            }
            for detail in loss.details {
                if !ending.causes.contains(&detail) {
                    ending.causes.push(detail.clone());
                    details.push(detail);
                }
            }
            if let Some(Active {
                kind: ActiveKind::Safe { run, .. },
                ..
            }) = &self.active
            {
                run.shorten(ending.deadline);
            }
        }
        if newly_reporting {
            self.headers();
            self.report_prior_traces();
            if self
                .ending
                .as_ref()
                .is_some_and(|ending| ending.safety_done)
            {
                self.diagnostic("hbs-adapter: eof-safe end".into());
            }
        }
        for detail in details {
            self.diagnostic(format!("hbs-adapter: {}", codec::clean(&detail)));
        }
        if loss.omitted != 0 {
            self.diagnostic(format!(
                "hbs-adapter: additional failure causes omitted (at least {})",
                loss.omitted
            ));
        }
    }
    fn headers(&mut self) {
        let Some(ending) = &mut self.ending else {
            return;
        };
        let mut lines = Vec::new();
        for device in &self.plans.devices {
            if ending.named.contains(&device.opened.device) {
                continue;
            }
            ending.named.push(device.opened.device.clone());
            let label = match &device.plan {
                None => {
                    ending.exit = merge_exit(ending.exit, AdapterExit::NoSafePlan);
                    Some("no plan")
                }
                Some(plan) if plan.plan.is_empty() => Some("empty plan"),
                _ => None,
            };
            if ending.report
                && let Some(label) = label
            {
                lines.push(format!(
                    "hbs-adapter: eof-safe {} {label}",
                    codec::clean(&device.opened.device)
                ));
            }
        }
        for line in lines {
            self.diagnostic(line);
        }
    }
    fn cancel_at(&self) -> Option<Instant> {
        let active = self.active.as_ref()?;
        let ActiveKind::Invoke(call) = &active.kind else {
            return None;
        };
        if active.cancel_sent {
            return None;
        }
        let origin = if let Some(ending) = &self.ending {
            ending.origin
        } else {
            let pending = self.safe.front()?;
            if pending.device != call.device {
                return None;
            }
            pending.origin
        };
        let grace = self
            .plans
            .devices
            .iter()
            .find(|entry| entry.opened.device == call.device)
            .and_then(|entry| entry.plan.as_ref())
            .map(|plan| {
                crate::plans::grace_for(&plan.plan, &call.endpoint, call.channel.as_deref())
            })
            .unwrap_or(0);
        origin.checked_add(Duration::from_millis(grace))
    }
    pub(super) fn next_deadline(&self) -> Option<Instant> {
        self.ending
            .as_ref()
            .map(|ending| ending.deadline)
            .into_iter()
            .chain(
                self.active
                    .as_ref()
                    .filter(|active| !active.replied && active.id.is_some())
                    .map(|active| active.deadline),
            )
            .chain(self.safe.iter().map(|safe| safe.deadline))
            .chain(self.cancel_at())
            .min()
    }
    pub(super) fn expire(&mut self, now: Instant) {
        if self.cancel_at().is_some_and(|due| now >= due) {
            let call = if let Some(active) = &mut self.active
                && let ActiveKind::Invoke(call) = &active.kind
            {
                active.cancel_sent = true;
                Some(call.call.clone())
            } else {
                None
            };
            if let Some(call) = call {
                self.control(Control::Cancel(call));
            }
        }
        let mut expired = Vec::new();
        self.safe.retain(|safe| {
            if now >= safe.deadline {
                expired.push(safe.id.clone());
                false
            } else {
                true
            }
        });
        for id in expired {
            self.reply(
                &id,
                Err(codec::error(
                    ErrorKind::NotSent,
                    "safety deadline before IO became available",
                )),
            );
        }
        let expired = if let Some(active) = &mut self.active
            && active.id.is_some()
            && !active.replied
            && now >= active.deadline
        {
            active.replied = true;
            active.id.clone()
        } else {
            None
        };
        if let Some(id) = expired {
            self.reply(
                &id,
                Err(codec::error(
                    ErrorKind::OutcomeUnknown,
                    "device callback has not completed before its deadline",
                )),
            );
        }
    }
    pub(super) fn advance(&mut self) {
        if self.active.is_some() {
            return;
        }
        if self.ending.is_some() {
            self.headers();
            let Some(ending) = &mut self.ending else {
                return;
            };
            match ending.phase {
                Phase::Safety => {
                    let deadline = ending.deadline;
                    let run = SafetyRun::new(deadline);
                    let operation = Operation::Safe {
                        scope: SafeScope::AllOpened,
                        exclude: ending.excluded.clone(),
                        origin: ending.origin,
                        run: run.clone(),
                    };
                    ending.phase = Phase::Close;
                    self.start(
                        Active {
                            id: None,
                            kind: ActiveKind::Safe {
                                device: None,
                                run,
                                traces: Vec::new(),
                            },
                            deadline,
                            replied: false,
                            cancel_sent: false,
                        },
                        operation,
                    );
                }
                Phase::Close => {
                    let deadline = ending.deadline;
                    ending.phase = Phase::Drain;
                    self.start(
                        Active {
                            id: None,
                            kind: ActiveKind::CloseAll,
                            deadline,
                            replied: false,
                            cancel_sent: false,
                        },
                        Operation::CloseAll,
                    );
                }
                Phase::Drain => {}
            }
        } else if let Some(pending) = self.safe.pop_front() {
            let run = SafetyRun::new(pending.deadline);
            let operation = Operation::Safe {
                scope: SafeScope::Device(pending.device.clone()),
                exclude: Vec::new(),
                origin: pending.origin,
                run: run.clone(),
            };
            self.start(
                Active {
                    id: Some(pending.id),
                    kind: ActiveKind::Safe {
                        device: Some(pending.device),
                        run,
                        traces: Vec::new(),
                    },
                    deadline: pending.deadline,
                    replied: false,
                    cancel_sent: false,
                },
                operation,
            );
        }
    }
    pub(super) fn complete(&mut self, completion: Completion) {
        match completion {
            Completion::Written => self.writes = self.writes.saturating_sub(1),
            Completion::Diagnostic(result) => {
                self.diagnostic_writes = self.diagnostic_writes.saturating_sub(1);
                if let Err(error) = result
                    && !self.diagnostic_failed
                {
                    self.diagnostic_failed = true;
                    self.dispatch.lose(
                        AdapterExit::Io,
                        format!("stderr write failed: {error}"),
                        Instant::now(),
                    );
                }
            }
            Completion::Malformed(detail) => {
                self.reply(&Id::Null, Err(codec::error(ErrorKind::Rejected, detail)))
            }
            Completion::Notice(detail) => {
                self.lossy_diagnostic(format!("hbs-adapter: {}", codec::clean(&detail)))
            }
            Completion::Control { id, result } => {
                if let Some(id) = id {
                    self.reply(&id, result);
                }
            }
            Completion::Trace(trace) => {
                if let Some(Active {
                    kind: ActiveKind::Safe { traces, .. },
                    ..
                }) = &mut self.active
                {
                    traces.push(trace.clone());
                }
                if let Some(ending) = &mut self.ending {
                    ending.traces.push(trace.clone());
                    if ending.report {
                        self.diagnostic(crate::safety::line(&trace));
                    }
                }
            }
            Completion::Io(done) => {
                // Successful output handoffs precede the IO completion. Publish them
                // before its reply, including commands that do not wait for a reply.
                for output in self.dispatch.mark_outputs() {
                    self.output(output);
                }
                self.io_done(done);
            }
        }
    }
    fn io_done(&mut self, mut done: workers::IoDone) {
        let Some(active) = self.active.take() else {
            self.fault(codec::error(
                ErrorKind::Io,
                "IO completion without active work",
            ));
            return;
        };
        self.plans = done.plans;
        match active.kind {
            ActiveKind::Open(mode) => {
                if let Some(device) = done.opened {
                    self.modes.push((device, mode));
                }
            }
            ActiveKind::Close(device) => {
                if done.result.is_ok() {
                    self.modes.retain(|(id, _)| *id != device);
                    self.streams.close(&device);
                }
            }
            ActiveKind::Subscribe(subscription) => {
                if let Err(error) = self.streams.subscribed(&subscription, done.result.is_ok()) {
                    self.fault(error);
                }
            }
            ActiveKind::Safe { device, .. } => {
                let complete = done.safe.as_ref().is_some_and(|devices| {
                    devices.iter().all(|(_, reply)| {
                        reply.channels.iter().all(|channel| {
                            // Plans::run produces these channels locally. An unissued item
                            // has a reason unless a fresh read established its target.
                            channel.commanded || channel.reason.is_none()
                        })
                    })
                });
                if let Some(ending) = &mut self.ending {
                    if !complete {
                        ending.exit = merge_exit(ending.exit, AdapterExit::SafetyIncomplete);
                    }
                    if let Some(device) = &device {
                        ending.excluded.push(device.clone());
                    }
                }
                if let Some(device) = device {
                    if let Some(replies) = done.safe {
                        done.result = replies
                            .into_iter()
                            .find(|(id, _)| *id == device)
                            .ok_or_else(|| {
                                codec::error(ErrorKind::Io, "safety completion omitted its device")
                            })
                            .and_then(|(_, reply)| codec::encode(&reply));
                    }
                } else if done.result.is_ok() && Instant::now() < active.deadline {
                    // A returned executor accounted for every item, including refusals.
                    // A blocked/expired executor never reaches this line.
                    if let Some(ending) = &mut self.ending {
                        ending.safety_done = true;
                    }
                    if self.ending.as_ref().is_some_and(|ending| ending.report) {
                        self.diagnostic("hbs-adapter: eof-safe end".into());
                    }
                }
            }
            ActiveKind::CloseAll => {
                if let Some(ending) = &mut self.ending
                    && done.result.is_err()
                {
                    ending.exit = merge_exit(ending.exit, AdapterExit::Io);
                }
                if let Err(error) = &done.result {
                    self.diagnostic(format!(
                        "hbs-adapter: close failed: {}",
                        codec::clean(&format!("{error:?}"))
                    ));
                }
                if let Some(id) = self
                    .ending
                    .as_mut()
                    .and_then(|ending| ending.shutdown.take())
                {
                    self.reply(&id, done.result.clone());
                }
                let dropped = self
                    .dispatch
                    .dropped_logs()
                    .saturating_add(self.dropped_logs);
                if dropped != 0 {
                    self.diagnostic(format!(
                        "hbs-adapter: lossy messages dropped (at least {dropped})"
                    ));
                }
            }
            ActiveKind::Discover | ActiveKind::Invoke(_) | ActiveKind::Store => {}
        }
        if !active.replied
            && let Some(id) = active.id
        {
            if Instant::now() >= active.deadline && done.result.is_ok() {
                done.result = Err(codec::error(
                    ErrorKind::OutcomeUnknown,
                    "result arrived after the request deadline",
                ));
            }
            self.reply(&id, done.result);
        }
    }
}
