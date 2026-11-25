//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_view_bench.md` "연결 없이 안전 상태로"): the words of
//! a recovery of the ledger's channels without a connection, one place for the bench panel's
//! rows and the assembly's notice. Only the engine's answer gives a channel an end state; a
//! channel the engine did not reach, or whose answer was lost, is `알 수 없음`.
use hbs_schema::language::{LocalizedText, StatusWord as W};
use hbs_station::{
    ChannelOutcome, ClientError, Known, LedgerChannel, LedgerReading, LedgerRecovery, RecoveredBus,
    RecoveredChannel, RecoveryAnswer, Severity,
};
use hbs_ui::UiLanguage;
use std::sync::Arc;

/// What a read of this PC's energization ledger gives the station (FX-SAFE fix F2): the
/// channels with an energize intent by their recorded names, or the store's words in both
/// languages. The bench panel and the assembly read it the same way.
pub fn reading(
    result: &Result<Vec<hbs_workspace::ChannelKey>, hbs_workspace::StoreError>,
) -> LedgerReading {
    match result {
        Ok(channels) => LedgerReading::Read(
            channels
                .iter()
                .map(|key| LedgerChannel {
                    bench: key.bench.as_str().into(),
                    device: key.device.as_str().into(),
                    endpoint: key.endpoint.as_str().into(),
                    channel: key.channel.clone(),
                    role: key.role.as_str().into(),
                })
                .collect(),
        ),
        Err(error) => LedgerReading::Failed(Arc::new(LocalizedText::render(|lang| {
            error.message_in(lang)
        }))),
    }
}

/// The five names of a ledger channel, in the ledger's order.
pub fn names(channel: &LedgerChannel) -> [&str; 5] {
    [
        &channel.bench,
        &channel.device,
        &channel.endpoint,
        &channel.channel,
        &channel.role,
    ]
}

/// `Bench … · Device … · Endpoint … · Channel … · Role …`: the names a ledger channel recorded,
/// as the ledger's rows say them.
pub fn channel_names(
    lang: UiLanguage,
    [bench, device, endpoint, channel, role]: [&str; 5],
) -> String {
    hbs_ui::ui_format!(
        lang,
        "Bench {bench} · Device {device} · Endpoint {endpoint} · Channel {channel} · Role {role}",
        "벤치 {bench} · 장비 {device} · 끝점 {endpoint} · 채널 {channel} · 역할 {role}"
    )
}

fn outcome_word(lang: UiLanguage, outcome: Option<&Known<ChannelOutcome>>) -> String {
    match outcome {
        Some(state) => hbs_station::status_text_in(crate::bench_labels(lang), state).into_owned(),
        None => W::Unknown.label_with(lang.labels()).to_owned(),
    }
}

fn severity(outcome: Option<&Known<ChannelOutcome>>) -> Severity {
    match outcome {
        Some(Known::Known(state)) => hbs_station::channel_severity(state),
        Some(Known::Unrecognized(_)) | None => Severity::Warning,
    }
}

fn lost(lang: UiLanguage, error: &ClientError) -> String {
    let detail = error.detail_in(crate::model_language(lang));
    hbs_ui::ui_format!(lang, "Reply lost: {detail}", "응답을 잃음: {detail}")
}

/// One channel of an answer: its end-state word, and the line after it (the recorded names,
/// whether the engine cleared its ledger entry, the adapter's words, the engine's reason).
/// A channel with no end state is `알 수 없음` with `쓸 수 없음(이유)`: no safety action went.
pub fn channel_result(lang: UiLanguage, channel: &RecoveredChannel) -> (String, String, Severity) {
    let mut detail = channel_names(
        lang,
        [
            &channel.bench,
            &channel.device,
            &channel.endpoint,
            &channel.channel,
            &channel.role,
        ],
    );
    if channel.settled {
        detail.push_str(lang.label(
            " · Ledger entry cleared by the engine",
            " · 엔진이 기록부 항목을 지움",
        ));
    }
    if let Some(said) = &channel.detail {
        detail.push_str(" · ");
        detail.push_str(said);
    }
    if let Some(reason) = &channel.reason {
        let reason = lang.select(&reason.english, &reason.korean);
        detail.push_str(" · ");
        if channel.outcome.is_none() {
            detail.push_str(&hbs_schema::language::unavailable(
                crate::model_language(lang),
                reason,
            ));
        } else {
            detail.push_str(reason);
        }
    }
    (
        outcome_word(lang, channel.outcome.as_ref()),
        detail,
        severity(channel.outcome.as_ref()),
    )
}

/// One bus-open intent of an answer: its end-state word and `{장비} · bus_on`.
pub fn bus_result(lang: UiLanguage, bus: &RecoveredBus) -> (String, String, Severity) {
    let mut detail = format!("{} · bus_on", bus.device);
    if let Some(reason) = &bus.reason {
        detail.push_str(" · ");
        detail.push_str(&hbs_schema::language::unavailable(
            crate::model_language(lang),
            lang.select(&reason.english, &reason.korean),
        ));
    }
    (
        outcome_word(lang, bus.outcome.as_ref()),
        detail,
        severity(bus.outcome.as_ref()),
    )
}

/// `Bench file {경로} · {상태}`: the state of a recovery as a whole after its bench file:
/// requested and awaiting the engine, the bench words of the answer (`안전(확인됨)` only when
/// the engine confirmed all it matched and named every channel asked for,
/// [`LedgerRecovery::confirmed`]), `쓸 수 없음(이유)` for a refusal or a request not sent,
/// `알 수 없음` for a lost answer.
pub fn recovery_state(lang: UiLanguage, recovery: &LedgerRecovery) -> (String, Severity) {
    let labels = lang.labels();
    let model = crate::model_language(lang);
    let (state, severity) = match &recovery.answer {
        RecoveryAnswer::Pending => (
            format!(
                "{} · {}",
                W::Requested.label_with(labels),
                W::AwaitingEngineResponse.label_with(labels)
            ),
            Severity::Warning,
        ),
        RecoveryAnswer::Answered(_) if recovery.confirmed() => (
            W::SafeConfirmed.label_with(labels).to_owned(),
            Severity::Success,
        ),
        RecoveryAnswer::Answered(_) => (
            W::SafetyUnconfirmed.label_with(labels).to_owned(),
            Severity::Error,
        ),
        RecoveryAnswer::Refused(error) | RecoveryAnswer::NotSent(error) => (
            hbs_schema::language::unavailable(model, &error.detail_in(model)),
            Severity::Warning,
        ),
        RecoveryAnswer::Lost(error) => (
            format!("{} · {}", W::Unknown.label_with(labels), lost(lang, error)),
            Severity::Warning,
        ),
    };
    (
        hbs_ui::ui_format!(
            lang,
            "Bench file {} · {state}",
            "벤치 파일 {} · {state}",
            recovery.bench
        ),
        severity,
    )
}

/// One channel asked for that the engine's answer does not name: `알 수 없음` with
/// `쓸 수 없음(…)`, no safety action is known to have reached it.
fn unanswered(lang: UiLanguage, asked: &LedgerChannel) -> (String, String, Severity) {
    let why = hbs_schema::language::unavailable(
        crate::model_language(lang),
        lang.label(
            "the engine's answer has no result for this channel",
            "엔진의 답에 이 채널의 결과 없음",
        ),
    );
    (
        W::Unknown.label_with(lang.labels()).to_owned(),
        format!("{} · {why}", channel_names(lang, names(asked))),
        Severity::Warning,
    )
}

/// The channels' lines of a recovery: the engine's per channel, then each channel asked for
/// that the answer does not name, then its buses and faults, when it answered; each channel
/// asked for as `알 수 없음` when the answer was lost; none when the request was refused or not
/// sent (nothing was done, and the ledger's rows still say what is left).
pub fn recovery_lines(
    lang: UiLanguage,
    recovery: &LedgerRecovery,
) -> Vec<(String, String, Severity)> {
    match &recovery.answer {
        RecoveryAnswer::Answered(report) => report
            .channels
            .iter()
            .map(|channel| channel_result(lang, channel))
            .chain(recovery.unanswered().map(|asked| unanswered(lang, asked)))
            .chain(report.buses.iter().map(|bus| bus_result(lang, bus)))
            .chain(report.faults.iter().map(|fault| {
                (
                    fault.device.clone(),
                    hbs_schema::language::unavailable(
                        crate::model_language(lang),
                        lang.select(&fault.reason.english, &fault.reason.korean),
                    ),
                    Severity::Error,
                )
            }))
            .collect(),
        RecoveryAnswer::Lost(error) => recovery
            .asked
            .iter()
            .map(|c| {
                (
                    W::Unknown.label_with(lang.labels()).to_owned(),
                    format!("{} · {}", channel_names(lang, names(c)), lost(lang, error)),
                    Severity::Warning,
                )
            })
            .collect(),
        RecoveryAnswer::Pending | RecoveryAnswer::Refused(_) | RecoveryAnswer::NotSent(_) => {
            Vec::new()
        }
    }
}
