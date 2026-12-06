use gpui::SharedString;
use hbs_station::{BenchChannel, BenchDevice, BenchObservation, EvidenceKind as K, status_text_in};
use hbs_ui::{
    icons::Icon,
    tree::{TreeRow, TreeSource},
};
use std::collections::{HashMap, HashSet};

use super::ledger::names;

#[derive(Default)]
pub(super) struct Rows {
    lang: hbs_ui::UiLanguage,
    items: Vec<(TreeRow, Option<usize>)>,
    tips: HashMap<usize, SharedString>,
    positions: HashMap<SharedString, usize>,
    /// For the rows of an observation, what each one is and the name it points at.
    observed: Vec<(usize, ObservedRowKind, String)>,
}

/// What a row of the bench panel made of an observation is (package AIC-F fix round 1, G5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservedRowKind {
    /// An endpoint the devices are reached by.
    Connection,
    Device,
    Channel,
}

impl ObservedRowKind {
    /// The spelling of the kind: `connection`, `device`, `channel`.
    pub fn as_str(self) -> &'static str {
        match self {
            ObservedRowKind::Connection => "connection",
            ObservedRowKind::Device => "device",
            ObservedRowKind::Channel => "channel",
        }
    }
}

/// One row of the bench panel made of an observation: its kind, the name it points at (the
/// connection, the device, or `device · endpoint · channel`), its label and detail as drawn in
/// the language asked for, and its icon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedRow {
    pub kind: ObservedRowKind,
    pub subject: String,
    pub label: SharedString,
    pub detail: SharedString,
    pub icon: Icon,
}

/// The rows the bench panel shows of `observation` in `lang`, in the panel's order, every node
/// open: the same rows its tree draws (`Rows::prepare`), without the rows of the discovery, the
/// recovery or the energization ledger (package AIC-F fix round 1, G5: the problems of
/// `bench_preflight` are the ones of these with a warning or an error icon).
pub fn observed_rows(lang: hbs_ui::UiLanguage, observation: &BenchObservation) -> Vec<ObservedRow> {
    let rows = Rows::prepare(lang, Some(observation), &HashSet::new());
    rows.observed
        .iter()
        .filter_map(|(index, kind, subject)| {
            let (row, _) = rows.items.get(*index)?;
            Some(ObservedRow {
                kind: *kind,
                subject: subject.clone(),
                label: row.label.clone(),
                detail: row.detail.clone().unwrap_or_default(),
                icon: row.icon?,
            })
        })
        .collect()
}

/// The row id of a ledger channel's `통전 가능성 남음` row.
pub(super) fn energize_id(key: &hbs_station::LedgerChannel) -> SharedString {
    let [bench, device, endpoint, channel, role] = names(key);
    id(&["energize", bench, device, endpoint, channel, role])
}

fn id(parts: &[&str]) -> SharedString {
    use std::fmt::Write;
    let mut path = String::new();
    for part in parts {
        let _ = write!(path, "{}:{part}", part.len());
    }
    path.into()
}

impl Rows {
    /// The last discovery: a row naming its driver and transport with its state, and under it
    /// one row per address found with the clue the system gave (FX-WIZ). Nothing is opened.
    pub(super) fn add_discovery(
        &mut self,
        seen: &super::found::Seen,
        collapsed: &HashSet<SharedString>,
    ) {
        let lang = self.lang;
        let (Some(query), Some(label), Some((state, icon, _))) =
            (seen.query(), seen.label(lang), seen.state(lang))
        else {
            return;
        };
        let key = id(&["discovery", &query.driver, &query.transport]);
        let found = seen.candidates();
        let open = !collapsed.contains(&key);
        let root = self.push(
            None,
            key,
            &label,
            state,
            (!found.is_empty()).then_some(open),
            icon,
        );
        if !open {
            return;
        }
        for c in found {
            self.push(
                Some(root),
                id(&["discovered", &query.driver, &query.transport, &c.address]),
                &c.address,
                super::found::clue(lang, c),
                None,
                Icon::Link,
            );
        }
    }
    pub(super) fn add_energize_channels(&mut self, channels: &[hbs_station::LedgerChannel]) {
        let lang = self.lang;
        for key in channels {
            self.push(
                None,
                energize_id(key),
                hbs_schema::language::StatusWord::MayStillBeEnergized.label_with(lang.labels()),
                super::ledger::channel_names(lang, names(key)),
                None,
                Icon::Warning,
            );
        }
    }
    /// The last recovery without a connection (FX-SAFE): a row with its bench file and state,
    /// and under it a row per channel, bus and fault of the engine's answer, or per channel
    /// asked for when the answer was lost.
    pub(super) fn add_recovery(
        &mut self,
        recovery: &hbs_station::LedgerRecovery,
        collapsed: &HashSet<SharedString>,
    ) {
        let lang = self.lang;
        let number = recovery.number.to_string();
        let key = id(&["recovery", &number]);
        let (state, severity) = super::ledger::recovery_state(lang, recovery);
        let lines = super::ledger::recovery_lines(lang, recovery);
        let open = !collapsed.contains(&key);
        let label = lang.label("Make safe without a connection", "연결 없이 안전 상태로");
        let root = self.push(
            None,
            key,
            label,
            state,
            (!lines.is_empty()).then_some(open),
            super::severity_style(severity).0,
        );
        if !open {
            return;
        }
        for (index, (word, detail, severity)) in lines.into_iter().enumerate() {
            self.push(
                Some(root),
                id(&["recovered", &number, &index.to_string()]),
                &word,
                detail,
                None,
                super::severity_style(severity).0,
            );
        }
    }
    pub(super) fn add_declaration(
        &mut self,
        declaration: &Result<hbs_workspace::LayeredBench, hbs_schema::language::LocalizedText>,
        roles: Option<
            &Result<hbs_workspace::BenchRolesProfile, hbs_schema::language::LocalizedText>,
        >,
    ) {
        let lang = self.lang;
        let (bench, layers) = match declaration {
            Ok(layered) => (&layered.bench, &layered.layers),
            Err(reason) => {
                self.push(
                    None,
                    "declaration-error".into(),
                    lang.label("Bench file", "벤치 파일"),
                    lang.select(&reason.english, &reason.korean).clone(),
                    None,
                    Icon::Warning,
                );
                return;
            }
        };
        let info = self.push(
            None,
            "declaration-origin".into(),
            lang.label("Devices in bench file", "벤치 파일의 장치"),
            String::new(),
            None,
            Icon::Info,
        );
        self.tips.insert(
            info,
            lang.label(
                "Device declarations and wiring from the saved bench file.",
                "저장된 벤치 파일의 장치와 배선이다.",
            )
            .into(),
        );
        if let Some(Err(reason)) = roles {
            self.push(
                None,
                "declaration-profile-error".into(),
                lang.label("DUT profile", "DUT 프로필"),
                lang.select(&reason.english, &reason.korean).clone(),
                None,
                Icon::Warning,
            );
        }
        let profile = roles.and_then(|r| r.as_ref().ok());
        let mut wires = HashMap::<_, Vec<_>>::new();
        for (profile, wire) in bench.wiring.iter().map(|wire| (None, wire)).chain(
            bench
                .dut_wiring
                .iter()
                .flat_map(|dut| dut.wires.iter().map(move |wire| (Some(&dut.dut), wire))),
        ) {
            wires
                .entry(&wire.target.value.device)
                .or_default()
                .push((profile, wire));
        }
        for (device, layers) in bench.devices.iter().zip(layers) {
            let key = id(&["declared-device", device.name.as_str()]);
            let children = wires.remove(&device.name).unwrap_or_default();
            let mut links = Vec::new();
            let mut tip = vec![format!(
                "{} · {}",
                lang.label("Driver", "드라이버"),
                device.driver.value.as_str()
            )];
            // The values this PC's local layer may write, each with the layer that wrote it
            // (ADR 0057).
            tip.extend(declared_values(lang, device, layers));
            for (dut, wire) in &children {
                let target = std::iter::once(device.name.as_str())
                    .chain(wire.target.value.rest.iter().map(String::as_str))
                    .collect::<Vec<_>>()
                    .join(".");
                let scope = dut.map_or(String::new(), |d| format!("{} · ", d.as_str()));
                tip.push(format!("{scope}{} → {target}", wire.role.as_str()));
                let kind = profile
                    .filter(|p| dut.is_none_or(|d| &p.name == d))
                    .and_then(|p| p.roles.iter().find(|r| r.name == wire.role))
                    .map(|r| r.type_name.as_str());
                if let (Some(ty), Some(p)) = (kind, profile) {
                    tip.push(hbs_ui::ui_format!(
                        lang,
                        "DUT profile {} · role {} ({ty})",
                        "DUT 프로필 {} · 역할 {} ({ty})",
                        p.name.as_str(),
                        wire.role.as_str()
                    ));
                }
                let link = (wire.role.as_str(), kind);
                if !links.contains(&link) {
                    links.push(link);
                }
            }
            let unknown = lang.label("Unknown", "알 수 없음");
            let mut detail = links
                .iter()
                .filter(|(role, ty)| {
                    ty.is_some() || !links.iter().any(|(r, k)| r == role && k.is_some())
                })
                .map(|(role, ty)| format!("→ {role} ({})", ty.unwrap_or(unknown)))
                .collect::<Vec<_>>()
                .join(", ");
            // Neither layer gives an address: the device cannot be opened (ADR 0057).
            let no_address = device.address.is_none();
            if no_address {
                let words = super::evidence::no_address_words(lang);
                detail = if detail.is_empty() {
                    words.to_owned()
                } else {
                    format!("{detail} · {words}")
                };
            }
            let icon = if no_address {
                Icon::Warning
            } else {
                Icon::Device
            };
            let parent = self.push(None, key, device.name.as_str(), detail, None, icon);
            self.tips.insert(parent, tip.join("\n").into());
        }
        // A syntactically valid wire may refer to a device the file never declared.
        for (profile, wire) in bench
            .wiring
            .iter()
            .map(|w| (None, w))
            .chain(
                bench
                    .dut_wiring
                    .iter()
                    .flat_map(|d| d.wires.iter().map(move |w| (Some(&d.dut), w))),
            )
            .filter(|(_, w)| wires.contains_key(&w.target.value.device))
        {
            let target = &wire.target.value;
            let path = std::iter::once(target.device.as_str())
                .chain(target.rest.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(".");
            let scope = profile.map_or("", |p| p.as_str());
            self.push(
                None,
                id(&["unmatched-wire", scope, wire.role.as_str()]),
                wire.role.as_str(),
                format!(
                    "{} · {scope} {path}",
                    lang.label("Undeclared device", "선언되지 않은 장비")
                ),
                None,
                Icon::Warning,
            );
        }
    }
    fn push(
        &mut self,
        parent: Option<usize>,
        id: SharedString,
        label: &str,
        detail: String,
        expanded: Option<bool>,
        icon: Icon,
    ) -> usize {
        let index = self.items.len();
        let depth = parent.map_or(0, |i| self.items[i].0.depth + 1);
        self.positions.insert(id.clone(), index);
        self.items.push((
            TreeRow {
                id,
                depth,
                label: label.to_owned().into(),
                detail: Some(detail.into()),
                expanded,
                icon: Some(icon),
            },
            parent,
        ));
        index
    }
    fn channel(&mut self, parent: Option<usize>, device: Option<&BenchDevice>, c: &BenchChannel) {
        let lang = self.lang;
        let connection = device.map_or("", |d| d.connection.as_str());
        let mut detail = format!(
            "{} · {}",
            c.role
                .as_deref()
                .unwrap_or(lang.label("No wiring", "배선 없음")),
            c.outcome.as_ref().map_or_else(
                || hbs_schema::language::StatusWord::Unknown
                    .label_with(lang.labels())
                    .into(),
                |o| status_text_in(crate::bench_labels(lang), o)
            )
        );
        if let Some(reason) = &c.detail {
            detail.push_str(" · ");
            detail.push_str(&hbs_station::bench_reason_in(
                crate::bench_labels(lang),
                reason,
            ));
        }
        detail.push_str(" · ");
        detail.push_str(&super::evidence::provenance(
            lang,
            device,
            K::ChannelFact,
            Some(&c.endpoint),
            Some(&c.channel),
        ));
        detail.push_str(lang.label(" · Age unknown", " · 나이 알 수 없음"));
        let subject = format!("{} · {} · {}", c.device, c.endpoint, c.channel);
        let label = if parent.is_none() {
            subject.clone()
        } else {
            format!("{} · {}", c.endpoint, c.channel)
        };
        // The row's icon is its end state's (FR-UXB-10): the words in the detail are not the
        // only sign of a channel that is not confirmed safe. A channel no device row holds is
        // at least a warning.
        let severity = match &c.outcome {
            Some(hbs_station::Known::Known(outcome)) => hbs_station::channel_severity(outcome),
            Some(hbs_station::Known::Unrecognized(_)) | None => hbs_station::Severity::Warning,
        };
        let severity = match (parent, severity) {
            (None, hbs_station::Severity::Info | hbs_station::Severity::Success) => {
                hbs_station::Severity::Warning
            }
            (_, severity) => severity,
        };
        let index = self.push(
            parent,
            id(&["channel", connection, &c.device, &c.endpoint, &c.channel]),
            &label,
            detail,
            None,
            super::severity_style(severity).0,
        );
        self.observed
            .push((index, ObservedRowKind::Channel, subject));
    }
    pub(super) fn prepare(
        lang: hbs_ui::UiLanguage,
        observation: Option<&BenchObservation>,
        collapsed: &HashSet<SharedString>,
    ) -> Self {
        let mut rows = Self {
            lang,
            ..Self::default()
        };
        let Some(report) = observation else {
            return rows;
        };
        let mut connections = Vec::new();
        let mut devices: HashMap<&str, Vec<&BenchDevice>> = HashMap::new();
        let mut known = HashSet::new();
        for device in &report.devices {
            known.insert(device.device.as_str());
            devices
                .entry(&device.connection)
                .or_insert_with(|| {
                    connections.push(device.connection.as_str());
                    Vec::new()
                })
                .push(device);
        }
        let mut channels: HashMap<&str, Vec<&BenchChannel>> = HashMap::new();
        for channel in &report.channels {
            channels.entry(&channel.device).or_default().push(channel);
        }
        for connection in connections {
            let key = id(&["connection", connection]);
            let open = !collapsed.contains(&key);
            let root = rows.push(
                None,
                key,
                connection,
                hbs_ui::ui_format!(
                    lang,
                    "Connection point · {} · Age unknown",
                    "접속점 · {} · 나이 알 수 없음",
                    super::evidence::provenance(
                        lang,
                        devices[connection].first().copied(),
                        K::ConnectionFact,
                        None,
                        None
                    )
                ),
                Some(open),
                Icon::Link,
            );
            rows.observed
                .push((root, ObservedRowKind::Connection, connection.to_owned()));
            if !open {
                continue;
            }
            for device in &devices[connection] {
                let key = id(&["device", connection, &device.device]);
                let open = !collapsed.contains(&key);
                let children = channels.get(device.device.as_str());
                // The address and identity the engine names, each with the layer that wrote it;
                // a device without an address warns (ADR 0057).
                let (values, no_address) = super::evidence::value_lines(lang, device);
                let mut detail = hbs_ui::ui_format!(
                    lang,
                    "{} · {} · {} · Age unknown",
                    "{} · {} · {} · 나이 알 수 없음",
                    status_text_in(crate::bench_labels(lang), &device.state),
                    status_text_in(crate::bench_labels(lang), &device.identity),
                    super::evidence::provenance(lang, Some(device), K::DeviceFact, None, None)
                );
                if no_address {
                    detail = format!("{detail} · {}", super::evidence::no_address_words(lang));
                }
                let node = rows.push(
                    Some(root),
                    key,
                    &device.device,
                    detail,
                    children.map(|_| open),
                    if no_address {
                        Icon::Warning
                    } else {
                        Icon::Info
                    },
                );
                if !values.is_empty() {
                    rows.tips.insert(node, values.join("\n").into());
                }
                rows.observed
                    .push((node, ObservedRowKind::Device, device.device.clone()));
                if open && let Some(children) = children {
                    for c in children {
                        rows.channel(Some(node), Some(device), c);
                    }
                }
            }
        }
        for c in &report.channels {
            if !known.contains(c.device.as_str()) {
                rows.channel(None, None, c);
            }
        }
        rows
    }
}
/// The tooltip lines of a declared device's values this PC's local layer may write (ADR 0057;
/// `hbs_view_bench.md` "P2-C"): the address and the expected identity always, the unit and the
/// settings when either layer writes them, each line ending with the layer that wrote the value
/// (` · 벤치 파일` / ` · 벤치 로컬 층`). An address neither layer writes is `쓸 수 없음(주소
/// 없음)`, an identity neither declares `선언 없음`.
fn declared_values(
    lang: hbs_ui::UiLanguage,
    device: &hbs_workspace::DeclaredDevice,
    layers: &hbs_workspace::BenchDeviceLayers,
) -> Vec<String> {
    use hbs_schema::{BenchLayer, language::StatusWord};
    let line = |key: &str, value: &str, layer: Option<BenchLayer>| {
        let layer = layer.map_or("", |layer| match layer {
            BenchLayer::Shared => StatusWord::BenchFile.label_with(lang.labels()),
            BenchLayer::Local => StatusWord::BenchLocalLayer.label_with(lang.labels()),
        });
        if layer.is_empty() {
            format!("{key} · {value}")
        } else {
            format!("{key} · {value} · {layer}")
        }
    };
    let mut lines = vec![match &device.address {
        Some(address) => line(
            lang.label("Address", "주소"),
            &format!(
                "{}:{}",
                address.value.transport.as_str(),
                address.value.rest
            ),
            layers.address,
        ),
        None => format!(
            "{} · {}",
            lang.label("Address", "주소"),
            super::evidence::no_address_words(lang)
        ),
    }];
    if let Some(unit) = device.unit {
        lines.push(line("unit", &unit.to_string(), layers.unit));
    }
    let identity = lang.label("Expected identity", "기대 신원");
    lines.push(match layers.expect {
        Some(_) if device.expect.is_empty() => {
            line(identity, lang.label("None", "없음"), layers.expect)
        }
        Some(_) => line(
            identity,
            &device
                .expect
                .iter()
                .map(|(key, value)| format!("{}={value}", key.as_str()))
                .collect::<Vec<_>>()
                .join(", "),
            layers.expect,
        ),
        None => format!(
            "{identity} · {}",
            StatusWord::NoDeclaration.label_with(lang.labels())
        ),
    });
    if let Some(settings) = &device.settings {
        let keys: Vec<&str> = settings.entries.iter().map(|e| e.key.as_str()).collect();
        lines.push(line(
            lang.label("Settings", "설정"),
            &keys.join(", "),
            layers.settings,
        ));
    }
    lines
}

impl TreeSource for Rows {
    fn len(&self) -> usize {
        self.items.len()
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        self.items.get(index).map(|r| r.0.clone())
    }
    fn row_icon_color(&self, index: usize) -> Option<hbs_ui::theme::Token> {
        self.items
            .get(index)
            .filter(|(r, _)| r.icon == Some(Icon::Device))
            .map(|_| hbs_ui::theme::Token::TextAccent)
    }
    fn has_variable_row_heights(&self) -> bool {
        self.positions.contains_key("declaration-origin")
    }
    fn row_label_style(&self, index: usize) -> hbs_ui::tree::TreeLabelStyle {
        if self
            .items
            .get(index)
            .is_some_and(|(row, _)| row.id.as_ref() == "declaration-origin")
        {
            hbs_ui::tree::TreeLabelStyle::Description
        } else {
            hbs_ui::tree::TreeLabelStyle::Default
        }
    }
    fn row_tooltip(&self, index: usize) -> Option<SharedString> {
        self.tips.get(&index).cloned()
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.positions.get(id).copied()
    }
    fn parent(&self, index: usize) -> Option<usize> {
        self.items.get(index).and_then(|r| r.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_station::{BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase, Known};
    #[test]
    fn unwired_and_unmatched_channels_survive_and_collapsed_ids_do_not_depend_on_position() {
        let device = BenchDevice {
            device: "bridge".into(),
            connection: "bus".into(),
            state: Known::Known(DevicePhase::Connected),
            identity: Known::Known(DeviceIdentity::Undeclared),
            unreadable_protection: None,
            unverified_safety: None,
            evidence: vec![],
        };
        let first = BenchChannel {
            device: "bridge".into(),
            endpoint: "port".into(),
            channel: "1".into(),
            role: Some("main".into()),
            outcome: Some(Known::Known(ChannelOutcome::Confirmed)),
            detail: None,
        };
        let second = BenchChannel {
            channel: "2".into(),
            role: None,
            outcome: Some(Known::Known(ChannelOutcome::Unknown)),
            detail: Some("deadline".into()),
            ..first.clone()
        };
        let orphan = BenchChannel {
            device: "spare".into(),
            endpoint: "aux".into(),
            channel: "3".into(),
            role: None,
            outcome: None,
            detail: None,
        };
        let mut report = BenchObservation {
            idle_time: None,
            session: 8,
            revision: None,
            closed: false,
            state: Known::Known(BenchPhase::Disarmed),
            fingerprint: None,
            channels: vec![first, second, orphan],
            devices: vec![device.clone()],
            permit: None,
            evidence: vec![],
            detail: None,
        };
        let rows = Rows::prepare(hbs_ui::UiLanguage::Korean, Some(&report), &HashSet::new());
        let mut reference = include_str!("../../../fixtures/s4/bench/channel-rows.txt").lines();
        assert_eq!(reference.next(), Some("hbs-channel-rows 3"));
        let actual: Vec<_> = rows
            .items
            .iter()
            .map(|(r, _)| format!("{}|{}|{}", r.depth, r.label, r.detail.as_deref().unwrap()))
            .collect();
        assert_eq!(actual, reference.collect::<Vec<_>>());
        assert_eq!(rows.parent(3), Some(1));
        assert_eq!(rows.parent(4), None);
        let key = rows.row(1).unwrap().id;
        report.devices.insert(
            0,
            BenchDevice {
                connection: "other".into(),
                device: "first".into(),
                ..device
            },
        );
        let folded = Rows::prepare(
            hbs_ui::UiLanguage::Korean,
            Some(&report),
            &HashSet::from([key.clone()]),
        );
        assert_eq!(folded.position(&key), Some(3));
        assert_eq!(folded.row(3).unwrap().expanded, Some(false));
        assert_eq!(folded.row(4).unwrap().label.as_ref(), "spare · aux · 3");
        assert_eq!(folded.len(), 5);
    }

    /// Catches a channel row whose icon says nothing of its end state (FR-UXB-10: a `Link`
    /// icon on `안전 미확인` and `확인됨` alike).
    #[test]
    fn a_channel_row_has_the_icon_of_its_end_state() {
        let device = BenchDevice {
            device: "bridge".into(),
            connection: "bus".into(),
            state: Known::Known(DevicePhase::Connected),
            identity: Known::Known(DeviceIdentity::Matched),
            unreadable_protection: None,
            unverified_safety: None,
            evidence: vec![],
        };
        let channel = |n: &str, outcome| BenchChannel {
            device: "bridge".into(),
            endpoint: "port".into(),
            channel: n.into(),
            role: None,
            outcome,
            detail: None,
        };
        let report = BenchObservation {
            idle_time: None,
            session: 8,
            revision: None,
            closed: false,
            state: Known::Known(BenchPhase::Disarmed),
            fingerprint: None,
            channels: vec![
                channel("1", Some(Known::Known(ChannelOutcome::Confirmed))),
                channel("2", Some(Known::Known(ChannelOutcome::Commanded))),
                channel("3", Some(Known::Known(ChannelOutcome::Failed))),
                channel("4", Some(Known::Known(ChannelOutcome::Unknown))),
                channel("5", None),
                channel("6", Some(Known::Unrecognized("future".into()))),
            ],
            devices: vec![device],
            permit: None,
            evidence: vec![],
            detail: None,
        };
        let rows = Rows::prepare(hbs_ui::UiLanguage::Korean, Some(&report), &HashSet::new());
        let icons: Vec<_> = rows.items[2..].iter().map(|(r, _)| r.icon).collect();
        assert_eq!(
            icons,
            [
                Icon::Success,
                Icon::Warning,
                Icon::Error,
                Icon::Warning,
                Icon::Warning,
                Icon::Warning
            ]
            .map(Some)
        );
    }

    /// Package AIC-F fix round 1, G5: the rows `observed_rows` gives are the tree's rows of the
    /// observation, each with its kind and the name it points at (a channel under its device by
    /// `device · endpoint · channel`), in the tree's order and with its label, detail and icon.
    /// Catches a row of the tree left out, a kind or a subject of another row, and a label or an
    /// icon that is not the tree's.
    #[test]
    fn the_observed_rows_are_the_trees_rows_with_their_kind_and_subject() {
        let device = BenchDevice {
            device: "bridge".into(),
            connection: "bus".into(),
            state: Known::Known(DevicePhase::Connected),
            identity: Known::Known(DeviceIdentity::Matched),
            unreadable_protection: None,
            unverified_safety: None,
            evidence: vec![],
        };
        let channel = |device: &str, n: &str, outcome| BenchChannel {
            device: device.into(),
            endpoint: "port".into(),
            channel: n.into(),
            role: None,
            outcome,
            detail: None,
        };
        let report = BenchObservation {
            idle_time: None,
            session: 8,
            revision: None,
            closed: false,
            state: Known::Known(BenchPhase::Disarmed),
            fingerprint: None,
            channels: vec![
                channel("bridge", "1", Some(Known::Known(ChannelOutcome::Confirmed))),
                channel("bridge", "2", Some(Known::Known(ChannelOutcome::Failed))),
                channel("spare", "3", None),
            ],
            devices: vec![device],
            permit: None,
            evidence: vec![],
            detail: None,
        };
        let lang = hbs_ui::UiLanguage::Korean;
        let tree = Rows::prepare(lang, Some(&report), &HashSet::new());
        let observed = observed_rows(lang, &report);
        let kinds: Vec<_> = observed
            .iter()
            .map(|r| (r.kind, r.subject.as_str()))
            .collect();
        assert_eq!(
            kinds,
            [
                (ObservedRowKind::Connection, "bus"),
                (ObservedRowKind::Device, "bridge"),
                (ObservedRowKind::Channel, "bridge · port · 1"),
                (ObservedRowKind::Channel, "bridge · port · 2"),
                (ObservedRowKind::Channel, "spare · port · 3"),
            ]
        );
        assert_eq!(observed.len(), tree.len());
        for (index, row) in observed.iter().enumerate() {
            let drawn = tree.row(index).unwrap();
            assert_eq!(row.label, drawn.label, "{index}");
            assert_eq!(Some(row.detail.clone()), drawn.detail, "{index}");
            assert_eq!(Some(row.icon), drawn.icon, "{index}");
        }
        assert_eq!(ObservedRowKind::Channel.as_str(), "channel");
    }
}
