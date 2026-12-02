//! Stage-three command grammar; no filesystem access or equipment selection here.
use super::{Command, OsString, PathBuf, UsageError, text, value};

pub(super) fn image(argument: OsString) -> Result<crate::ImageOverride, UsageError> {
    let invalid = || UsageError::InvalidValue {
        option: "--image",
        argument: argument.clone(),
    };
    let (name, path) = text(&argument)?.split_once('=').ok_or_else(invalid)?;
    if path.is_empty() {
        return Err(invalid());
    }
    let name = hbs_schema::Name::new(name).ok_or_else(|| UsageError::NotAName {
        option: "--image",
        argument: argument.clone(),
    })?;
    Ok(crate::ImageOverride {
        name,
        path: PathBuf::from(path),
    })
}

/// `pack test | enable | dev | list | digest | install | disable` (`hbs_cli.md` 22.2, ADR 0060):
/// one positional (a folder, an archive for `digest` and `install`, a pack id for `disable`);
/// `--interpreter` for `enable` and `dev`, `--expect` (required) for `install`.
pub(super) fn pack(mut rest: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let subcommand = value("<pack-command>", false, rest.next())?;
    let word = text(&subcommand)?;
    if !matches!(
        word,
        "test" | "enable" | "dev" | "list" | "digest" | "install" | "disable"
    ) {
        return Err(UsageError::Unknown {
            argument: subcommand,
        });
    }
    let positional = if word == "disable" {
        "<id>"
    } else {
        "<folder>"
    };
    let mut given = None;
    let mut interpreter = None;
    let mut expected = None;
    while let Some(argument) = rest.next() {
        let current = text(argument)?;
        if current == "--interpreter" && matches!(word, "enable" | "dev") {
            let given = value("--interpreter", interpreter.is_some(), rest.next())?;
            let path = PathBuf::from(&given);
            if !path.is_absolute() {
                return Err(UsageError::InvalidValue {
                    option: "--interpreter",
                    argument: given,
                });
            }
            interpreter = Some(path);
        } else if current == "--expect" && word == "install" {
            let digest = value("--expect", expected.is_some(), rest.next())?;
            expected = Some(hbs_schema::Digest::new(text(&digest)?).ok_or(
                UsageError::InvalidValue {
                    option: "--expect",
                    argument: digest.clone(),
                },
            )?);
        } else if current.is_empty() || current.starts_with('-') {
            return Err(UsageError::Unknown {
                argument: argument.clone(),
            });
        } else if given.is_some() {
            return Err(UsageError::Repeated { option: positional });
        } else {
            given = Some(argument.clone());
        }
    }
    if word == "list" {
        return Ok(Command::PackList(crate::PackListRequest {
            project: given.map(PathBuf::from),
        }));
    }
    let given = given.ok_or(UsageError::Missing { option: positional })?;
    if word == "disable" {
        let id = hbs_schema::TypeName::new(text(&given)?).ok_or(UsageError::NotAName {
            option: "<id>",
            argument: given.clone(),
        })?;
        return Ok(Command::PackDisable(crate::PackDisableRequest { id }));
    }
    let folder = PathBuf::from(given);
    Ok(match word {
        "test" => Command::PackTest(crate::PackTestRequest { folder }),
        "digest" => Command::PackDigest(crate::PackDigestRequest { source: folder }),
        "install" => Command::PackInstall(crate::PackInstallRequest {
            source: folder,
            expected: expected.ok_or(UsageError::Missing { option: "--expect" })?,
        }),
        "dev" => Command::PackDevelop(crate::PackEnableRequest {
            folder,
            interpreter,
        }),
        _ => Command::PackEnable(crate::PackEnableRequest {
            folder,
            interpreter,
        }),
    })
}

/// `permit list [--format csv]` (FR-GAP-1): `list` is the one subcommand; `--format` once, its
/// value `csv` only; any other argument unknown. Without `--format` the list is for a person.
pub(super) fn permit(mut rest: std::slice::Iter<'_, OsString>) -> Result<Command, UsageError> {
    let subcommand = value("<permit-command>", false, rest.next())?;
    if text(&subcommand)? != "list" {
        return Err(UsageError::Unknown {
            argument: subcommand,
        });
    }
    let mut format = None;
    while let Some(argument) = rest.next() {
        if text(argument)? != "--format" {
            return Err(UsageError::Unknown {
                argument: argument.clone(),
            });
        }
        let given = value("--format", format.is_some(), rest.next())?;
        if text(&given)? != "csv" {
            return Err(UsageError::InvalidValue {
                option: "--format",
                argument: given,
            });
        }
        format = Some(crate::PermitListFormat::Csv);
    }
    Ok(Command::PermitList(crate::PermitListRequest {
        format: format.unwrap_or(crate::PermitListFormat::Text),
    }))
}

pub(super) fn bench_command(
    word: &str,
    mut rest: std::slice::Iter<'_, OsString>,
) -> Result<Command, UsageError> {
    let mut bench = None;
    let mut redacted = false;
    while let Some(argument) = rest.next() {
        if word == "probe" && text(argument)? == "--redacted" {
            if redacted {
                return Err(UsageError::Repeated {
                    option: "--redacted",
                });
            }
            redacted = true;
            continue;
        }
        if text(argument)? != "--bench" {
            return Err(UsageError::Unknown {
                argument: argument.clone(),
            });
        }
        bench = Some(PathBuf::from(value(
            "--bench",
            bench.is_some(),
            rest.next(),
        )?));
    }
    let bench = bench.ok_or(UsageError::Missing { option: "--bench" })?;
    Ok(if word == "probe" {
        Command::Probe(crate::ProbeRequest { bench, redacted })
    } else {
        Command::Safe(crate::SafeRequest { bench })
    })
}
