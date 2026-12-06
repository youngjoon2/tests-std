//! `hbs pack digest` and `hbs pack install --expect` (ADR 0060). The digest of a folder is its
//! pack digest (the one the install pins); the digest of a `.zip` is the SHA-256 of its bytes.
//! The install runs the engine's own pack management in this process (`management::apply`):
//! inspection, then the install of exactly the inspected identity, both with the stated digest.
use super::{bad, line, management, report};
use crate::{
    CliError, Install, PackDigestCode, PackDigestRequest, PackInstallCode, PackInstallRequest,
};
use hbs_files::executable_pack::{Files, archive};
use hbs_machine_store::read::StoreRoot;
use hbs_schema::{
    Digest,
    language::{LocalizedText, StatusWord},
};
use hbs_wire::{
    Known,
    control::{PackAction, PackOperation as Op, PackPin, ReportState},
};
use std::{io::Write, path::Path};

/// The value `hbs pack digest` prints and `--expect` is held against.
fn digest_of(source: &Path) -> Result<Digest, CliError> {
    if archive::is_archive(source) {
        archive::archive_digest(source)
            .map_err(|e| bad(source, LocalizedText::render(|lang| e.message_in(lang))))
    } else {
        Files::for_install_paired(source)
            .map(|files| files.digest.clone())
            .map_err(|why| bad(source, why))
    }
}

pub(crate) fn digest(
    request: &PackDigestRequest,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackDigestCode, CliError> {
    let result = super::absolute(&request.source)
        .and_then(|source| digest_of(&source))
        .and_then(|digest| line(out, digest.as_str()))
        .map(|()| PackDigestCode::Printed);
    if let Err(error) = &result {
        report(error, err);
    }
    result
}

pub(crate) fn install(
    request: &PackInstallRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackInstallCode, CliError> {
    let result = install_inner(request, install, root, out, err);
    if let Err(error) = &result {
        report(error, err);
    }
    result
}

/// The meaning of a matched digest, beside it wherever it is shown (`ux.md` 3).
pub(crate) fn digest_meaning() -> &'static str {
    crate::presentation::label(
        "The bytes received are the bytes of this value. It does not say who made them. It is not a signature.",
        "받은 바이트가 이 값의 바이트라는 뜻이다. 누가 만들었는지는 말하지 않는다. 서명이 아니다.",
    )
}

fn install_inner(
    request: &PackInstallRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackInstallCode, CliError> {
    let source = super::absolute(&request.source)?;
    let actual = digest_of(&source)?;
    if actual != request.expected {
        report(
            &management::mismatch(&source, &request.expected, &actual),
            err,
        );
        return Ok(PackInstallCode::DigestMismatch);
    }
    let folder = source
        .to_str()
        .ok_or_else(|| {
            bad(
                &source,
                hbs_schema::human_text!("UTF-8 path required", "UTF-8 경로 필요"),
            )
        })?
        .to_owned();
    let ask = |operation: Op, expected: Option<PackPin>| PackAction {
        operation: Known::Known(operation),
        folder: folder.clone(),
        project: None,
        interpreter: None,
        expected,
        confirmation: None,
        revoke: None,
        expected_digest: Some(request.expected.as_str().into()),
    };
    let seen = management::apply(&ask(Op::Inspect, None), install, root)?;
    let installed = management::apply(&ask(Op::Install, Some(seen.pin.clone())), install, root)?;
    line(
        out,
        crate::console_format!(
            "Pack {} {}",
            "팩 {} {}",
            installed.pin.id,
            installed.pin.version
        ),
    )?;
    line(
        out,
        format!(
            "{}: {}",
            StatusWord::DigestMatches.text(crate::presentation::language()),
            request.expected.as_str()
        ),
    )?;
    line(out, digest_meaning())?;
    line(
        out,
        crate::console_format!("Installed: {}", "설치함: {}", installed.folder),
    )?;
    let lang = crate::presentation::language();
    let word = |word: StatusWord| word.text(lang).to_owned();
    let state = match &installed.state {
        Known::Known(ReportState::Product) => word(StatusWord::ProductLocationVerified),
        Known::Known(ReportState::ProductUnverified) => word(StatusWord::ProductLocationUnverified),
        Known::Known(ReportState::Enabled) => word(StatusWord::ExplicitlyPermitted),
        Known::Known(ReportState::NotEnabled) => word(StatusWord::NotPermitted),
        Known::Known(ReportState::Changed) => word(StatusWord::ChangedSinceApproval),
        Known::Known(ReportState::Development) => word(StatusWord::InDevelopment),
        Known::Known(ReportState::Unavailable) => hbs_schema::language::unavailable(
            lang,
            crate::presentation::label("cannot read pack files", "팩 파일을 읽을 수 없음"),
        ),
        Known::Unrecognized(raw) => {
            format!("{} {raw}", word(StatusWord::ValueUnknownToThisVersion))
        }
    };
    line(
        out,
        crate::console_format!(
            "State: {state} (installing is not permitting: hbs pack enable {})",
            "상태: {state} (설치는 허용이 아니다: hbs pack enable {})",
            installed.folder
        ),
    )?;
    Ok(PackInstallCode::Installed)
}
