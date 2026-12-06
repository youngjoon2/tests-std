//! What a discovery found and what an observation says of each device's identity, in the words
//! the bench panel, the bench page and the setup wizard share (FX-WIZ). The words are made when
//! a view's rows or lines are made, never in render.
use hbs_station::{
    BenchFault, BenchObservation, BenchOperation, BenchSnapshot, DiscoveryCandidate,
    DiscoveryIssue, DiscoveryQuery, Known,
};
use hbs_ui::{StatusTone, UiLanguage, icons::Icon};
use std::sync::Arc;

/// The language of the model's and the station's texts for the window's language.
fn model(lang: UiLanguage) -> hbs_workspace::Language {
    crate::model_language(lang)
}

/// The clue the operating system gave of a discovered address, for a person to tell the device:
/// what it did not give is `알 수 없음`, not absent (FR-UXB-22). A USB address says that its
/// form is not verified on hardware.
pub(crate) fn clue(lang: UiLanguage, c: &DiscoveryCandidate) -> String {
    let usb_limit = if c.address.starts_with("serial:usb=") || c.address.starts_with("hid:usb=") {
        lang.label(
            " · USB serial address · Unverified on hardware",
            " · USB 시리얼 주소 · 실장비 미검증",
        )
    } else {
        ""
    };
    let unknown = hbs_schema::language::StatusWord::Unknown.label_with(lang.labels());
    hbs_ui::ui_format!(
        lang,
        "Discovery clue · Manufacturer {} · Model {} · Serial {} · Location {}{usb_limit}",
        "탐색 단서 · 제조사 {} · 모델 {} · 시리얼 {} · 위치 {}{usb_limit}",
        c.hint.vendor.as_deref().unwrap_or(unknown),
        c.hint.model.as_deref().unwrap_or(unknown),
        c.hint.serial.as_deref().unwrap_or(unknown),
        c.hint.location.as_deref().unwrap_or(unknown)
    )
}

/// One interface or candidate the discovery could not take, with what the system said of it.
pub(crate) fn issue(lang: UiLanguage, issue: &DiscoveryIssue) -> String {
    use hbs_station::DiscoveryIssueKind as K;
    use hbs_workspace::AddressProblem as P;
    let label = match &issue.kind {
        Known::Unrecognized(raw) => format!(
            "{} {raw}",
            hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
        ),
        Known::Known(k) => match k {
            K::TransportMissing => lang.label("No transport kind", "전송 종류 없음"),
            K::TransportMismatch => lang.label("Transport mismatch", "전송 불일치"),
            K::TransportUnknown => P::TransportUnknown.description_in(model(lang)),
            K::UsbIdentity => P::UsbIdentity.description_in(model(lang)),
            K::SerialForm => P::SerialForm.description_in(model(lang)),
            K::ComNumberRange => P::ComNumberRange.description_in(model(lang)),
            K::TcpForm => P::TcpForm.description_in(model(lang)),
            K::HostName => P::HostName.description_in(model(lang)),
            K::Ipv6Host => P::Ipv6Host.description_in(model(lang)),
            K::HostForm => P::HostForm.description_in(model(lang)),
            K::Ipv4Form => P::Ipv4Form.description_in(model(lang)),
            K::PortForm => P::PortForm.description_in(model(lang)),
            K::PortRange => P::PortRange.description_in(model(lang)),
            K::InterfaceOsError => lang.label("I/O error", "입출력 오류"),
            K::InterfaceProperty => {
                lang.label("Cannot verify device properties", "장비 속성 확인 불가")
            }
            K::InterfaceUnavailable => lang.label("Cannot verify address", "주소 확인 불가"),
        }
        .to_owned(),
    };
    let mut parts = vec![label];
    if let Some(index) = issue.index {
        parts.push(hbs_ui::ui_format!(
            lang,
            "Interface {index}",
            "인터페이스 {index}"
        ));
    }
    if let Some(code) = issue.code {
        parts.push(hbs_ui::ui_format!(lang, "Code {code}", "코드 {code}"));
    }
    parts.extend(
        [
            &issue.transport,
            &issue.address,
            &issue.operation,
            &issue.detail,
        ]
        .into_iter()
        .flatten()
        .cloned(),
    );
    parts.join(" · ")
}

/// The observation whose devices the bench views show: the open connection's, else the last
/// preflight's, else the last one; and whether it is the preflight's (the stage `사전 점검`,
/// before any device is opened).
pub(crate) fn shown(bench: &BenchSnapshot) -> Option<(&Arc<BenchObservation>, bool)> {
    if let Some(open) = bench.observation.as_ref().filter(|r| !r.closed) {
        return Some((open, false));
    }
    if let Some(preflight) = &bench.preflight {
        return Some((preflight, true));
    }
    bench.observation.as_ref().map(|r| (r, false))
}

/// What the bench views show of the last discovery and of the devices' identity, taken from one
/// bench snapshot: shared lists and a few flags, cheap to take and to compare on the foreground.
/// Their words are made with the rows, on the background.
#[derive(Clone, Debug, Default)]
pub(crate) struct Seen {
    discovery: Option<DiscoveryQuery>,
    searching: bool,
    candidates: Option<Arc<[DiscoveryCandidate]>>,
    issues: Arc<[DiscoveryIssue]>,
    /// The fault that left the discovery unanswered.
    fault: Option<Arc<BenchFault>>,
    /// The observation whose devices are shown, whether it is the preflight's, and whether it
    /// is stale.
    shown: Option<(Arc<BenchObservation>, bool, bool)>,
}
fn same<T: ?Sized>(a: &Option<Arc<T>>, b: &Option<Arc<T>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (a, b) => a.is_none() && b.is_none(),
    }
}
impl PartialEq for Seen {
    fn eq(&self, other: &Self) -> bool {
        let shown = match (&self.shown, &other.shown) {
            (Some((a, ap, astale)), Some((b, bp, bstale))) => {
                Arc::ptr_eq(a, b) && ap == bp && astale == bstale
            }
            (a, b) => a.is_none() && b.is_none(),
        };
        self.discovery == other.discovery
            && self.searching == other.searching
            && same(&self.candidates, &other.candidates)
            && Arc::ptr_eq(&self.issues, &other.issues)
            && same(&self.fault, &other.fault)
            && shown
    }
}
impl Seen {
    pub(crate) fn of(bench: &BenchSnapshot) -> Self {
        let searching = bench.pending == Some(BenchOperation::Discover);
        Self {
            discovery: bench.discovery.clone(),
            searching,
            candidates: bench.candidates.clone(),
            issues: bench.discovery_issues.clone(),
            fault: bench
                .error
                .clone()
                .filter(|_| bench.discovery.is_some() && !searching && bench.candidates.is_none()),
            shown: shown(bench).map(|(report, preflight)| {
                let stale = if preflight {
                    bench.preflight_stale
                } else {
                    bench.stale || bench.selection_changed
                };
                (report.clone(), preflight, stale)
            }),
        }
    }
    /// The query of the last discovery; `None` before any of this engine session.
    pub(crate) fn query(&self) -> Option<&DiscoveryQuery> {
        self.discovery.as_ref()
    }
    /// The addresses the last discovery found; none while it is not answered.
    pub(crate) fn candidates(&self) -> &[DiscoveryCandidate] {
        self.candidates.as_deref().unwrap_or_default()
    }
    /// The last discovery's answer in words: still searching, the count of the addresses found
    /// with the issues, `쓸 수 없음(<fault>)` for the fault that ended it, or `알 수 없음` when
    /// it ended without an answer and without a fault (one of another request replaced it).
    /// `None` before any discovery.
    pub(crate) fn state(&self, lang: UiLanguage) -> Option<(String, Icon, StatusTone)> {
        self.discovery.as_ref()?;
        if self.searching {
            return Some((
                lang.label("Searching", "찾는 중").to_owned(),
                Icon::Search,
                StatusTone::Info,
            ));
        }
        let Some(found) = &self.candidates else {
            let words = match &self.fault {
                Some(fault) => hbs_schema::language::unavailable(
                    model(lang),
                    &fault.description_in(model(lang)),
                ),
                None => hbs_schema::language::StatusWord::Unknown
                    .label_with(lang.labels())
                    .to_owned(),
            };
            return Some((words, Icon::Warning, StatusTone::Warning));
        };
        let mut text = if found.is_empty() {
            lang.label("No discovered addresses", "탐색된 주소 없음")
                .to_owned()
        } else {
            let count = found.len();
            let noun = hbs_ui::english_noun(count, "address", "addresses");
            hbs_ui::ui_format!(lang, "{count} {noun} discovered", "탐색된 주소 {count}개")
        };
        for i in self.issues.iter() {
            text.push_str(" · ");
            text.push_str(&issue(lang, i));
        }
        let (icon, tone) = if self.issues.is_empty() {
            (Icon::Info, StatusTone::Info)
        } else {
            (Icon::Warning, StatusTone::Warning)
        };
        Some((text, icon, tone))
    }
    /// The label of the discovery's row: `탐색 · {driver} · {transport}`.
    pub(crate) fn label(&self, lang: UiLanguage) -> Option<String> {
        let query = self.discovery.as_ref()?;
        Some(hbs_ui::ui_format!(
            lang,
            "Discovery · {} · {}",
            "탐색 · {} · {}",
            query.driver,
            query.transport
        ))
    }
    /// The discovery's line: `탐색 · {driver} · {transport} · {state}`.
    pub(crate) fn line(&self, lang: UiLanguage) -> Option<(String, Icon, StatusTone)> {
        let label = self.label(lang)?;
        let (state, icon, tone) = self.state(lang)?;
        Some((format!("{label} · {state}"), icon, tone))
    }
    /// One line per device of the shown observation: `{device} · Identity` and `{device state}
    /// · {device identity}`, with ` · 사전 점검` when it is the preflight's: there the identity is
    /// the declaration's (`선언 없음` or `확인할 수 없음`), not one read from the device (ux.md 2.1,
    /// the identity's two steps), and ` · 낡음` when it is stale.
    pub(crate) fn identities(&self, lang: UiLanguage) -> Vec<(String, String)> {
        let Some((report, preflight, stale)) = &self.shown else {
            return Vec::new();
        };
        let labels = crate::bench_labels(lang);
        let words = |word: hbs_schema::language::StatusWord| word.label_with(lang.labels());
        report
            .devices
            .iter()
            .map(|d| {
                let mut detail = format!(
                    "{} · {}",
                    hbs_station::status_text_in(labels, &d.state),
                    hbs_station::status_text_in(labels, &d.identity)
                );
                if *preflight {
                    detail.push_str(" · ");
                    detail.push_str(words(hbs_schema::language::StatusWord::Preflight));
                }
                if *stale {
                    detail.push_str(" · ");
                    detail.push_str(words(hbs_schema::language::StatusWord::Stale));
                }
                (
                    hbs_ui::ui_format!(lang, "{} · Identity", "{} · 신원", d.device),
                    detail,
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_station::{BenchDevice, BenchPhase, DeviceIdentity, DevicePhase};

    fn observation(identity: DeviceIdentity, state: DevicePhase) -> Arc<BenchObservation> {
        Arc::new(BenchObservation {
            idle_time: None,
            session: 3,
            revision: Some(1),
            closed: false,
            state: Known::Known(BenchPhase::Disarmed),
            fingerprint: None,
            devices: vec![BenchDevice {
                device: "fan".into(),
                connection: "fan".into(),
                state: Known::Known(state),
                identity: Known::Known(identity),
                unreadable_protection: None,
                unverified_safety: None,
                evidence: vec![],
            }],
            channels: vec![],
            permit: None,
            evidence: vec![],
            detail: None,
        })
    }

    /// Catches a preflight's identity shown as if read from the device (no stage word), and the
    /// open connection's identity not preferred over the preflight's.
    #[test]
    fn a_preflight_identity_says_its_stage_and_the_connection_wins() {
        let mut bench = BenchSnapshot::default();
        bench.preflight = Some(observation(
            DeviceIdentity::Unverifiable,
            DevicePhase::Disconnected,
        ));
        assert_eq!(
            Seen::of(&bench).identities(UiLanguage::Korean),
            [(
                "fan · 신원".to_owned(),
                "연결 안 됨 · 확인할 수 없음 · 사전 점검".to_owned()
            )]
        );
        bench.preflight_stale = true;
        assert_eq!(
            Seen::of(&bench).identities(UiLanguage::English)[0].1,
            "Disconnected · Cannot verify · Preflight · Stale"
        );
        bench.connection = Some(3);
        bench.observation = Some(observation(DeviceIdentity::Matched, DevicePhase::Connected));
        assert_eq!(
            Seen::of(&bench).identities(UiLanguage::Korean),
            [("fan · 신원".to_owned(), "연결됨 · 일치".to_owned())]
        );
    }

    /// Catches an unanswered discovery drawn as an empty list (`탐색된 주소 없음`), a count drawn
    /// without the query it answers, and a fault of the discovery not said.
    #[test]
    fn a_discovery_line_names_its_query_and_tells_no_answer_from_none_found() {
        let line = |bench: &BenchSnapshot, lang| Seen::of(bench).line(lang);
        let mut bench = BenchSnapshot::default();
        assert!(line(&bench, UiLanguage::Korean).is_none());
        bench.discovery = Some(DiscoveryQuery {
            driver: "demo.fan_ascii".into(),
            transport: "serial".into(),
        });
        bench.pending = Some(BenchOperation::Discover);
        assert_eq!(
            line(&bench, UiLanguage::Korean).map(|l| l.0).as_deref(),
            Some("탐색 · demo.fan_ascii · serial · 찾는 중")
        );
        bench.pending = None;
        assert_eq!(
            line(&bench, UiLanguage::Korean).map(|l| (l.0, l.1)),
            Some((
                "탐색 · demo.fan_ascii · serial · 알 수 없음".to_owned(),
                Icon::Warning
            ))
        );
        bench.error = Some(Arc::new(BenchFault::ReplySession {
            expected: None,
            reported: 2,
        }));
        assert_eq!(
            line(&bench, UiLanguage::Korean).map(|l| l.0).as_deref(),
            Some("탐색 · demo.fan_ascii · serial · 쓸 수 없음(응답의 연결 세대 불일치 · 없음 · 2)")
        );
        bench.error = None;
        bench.candidates = Some(Arc::from([]));
        assert_eq!(
            line(&bench, UiLanguage::English).map(|l| l.0).as_deref(),
            Some("Discovery · demo.fan_ascii · serial · No discovered addresses")
        );
    }
}
