//! The safety fingerprint: the text whose digest an armed session is bound to (design 7,
//! "무장", `hbs_bench.md` 22).

use hbs_schema::{Name, Quantity};

use crate::profile::{DutProfile, Role};
use crate::wiring::ResolvedRole;

/// The first line of the text, with the version of its form.
const HEADER: &str = "hbs-safety 1";

/// What the text writes for a value that is not there, and for an empty list.
const ABSENT: &str = "-";

/// What a device said about its identity when it was opened, for the fingerprint: the state
/// word (match, none declared, cannot check, mismatch) and the reported text, as given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityNote {
    pub device: Name,
    pub state: String,
    pub reported: Option<String>,
}

/// Why no fingerprint text was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FingerprintError {
    /// A text a device gave (an identity note's state or report, a resolved role's channel)
    /// holds a control character, so it cannot stand on one line of the text. `item` names the
    /// note's device, or the role.
    ControlCharacter { item: String },
}

/// The fingerprint text of `profile` under `wiring` with `identities`: first line
/// `hbs-safety 1`, then one line per item of the list of `hbs_bench.md` 22, each ending in a
/// line feed, the item lines sorted by their bytes. `hbs_files::digest` of the text is the
/// fingerprint.
///
/// The items: every rail a role feeds or switches, every limit a role's `limits` binds, every
/// role, `safe_order`, `allow_unguarded`, `pause_limit`, `idle_limit`, every resolved wire and
/// every identity note. Nothing else of the profile is in the text (`var`, `image`,
/// `features`, `sim`, `procedures`, `identify`, a role's `target`, the name and `extends`).
/// A quantity is its number as written and its symbol, without a space (`16V`); a list is
/// joined with `,`; a value or a list that is not there is `-`.
pub fn safety_fingerprint_text(
    profile: &DutProfile,
    wiring: &[ResolvedRole],
    identities: &[IdentityNote],
) -> Result<String, FingerprintError> {
    let mut lines = Vec::new();
    let mut rails: Vec<&Name> = Vec::new();
    let mut limits: Vec<&Name> = Vec::new();
    for role in &profile.roles {
        for rail in role.feeds.iter().chain(&role.switches) {
            if !rails.contains(&rail) {
                rails.push(rail);
            }
        }
        for bound in &role.limits {
            if !limits.contains(&&bound.limit) {
                limits.push(&bound.limit);
            }
        }
        lines.push(role_line(role));
    }
    for rail in profile
        .rails
        .iter()
        .filter(|rail| rails.contains(&&rail.name))
    {
        lines.push(format!(
            "rail {} nominal={} min={} max={} max_current={}",
            rail.name.as_str(),
            amount(&rail.nominal),
            amount(&rail.min),
            amount(&rail.max),
            amount(&rail.max_current),
        ));
    }
    for limit in profile
        .limits
        .iter()
        .filter(|limit| limits.contains(&&limit.name))
    {
        lines.push(format!(
            "limit {} min={} max={}",
            limit.name.as_str(),
            limit.min.as_ref().map_or(ABSENT.to_owned(), amount),
            amount(&limit.max),
        ));
    }
    let order = profile
        .safe_order
        .as_ref()
        .map_or(ABSENT.to_owned(), |order| {
            list(order.iter().map(Name::as_str))
        });
    lines.push(format!("safe_order {order}"));
    let allowed = list(profile.allow_unguarded.iter().map(|allowed| {
        let mut text = allowed.role.as_str().to_owned();
        for piece in allowed.vendor.iter().chain([&allowed.verb]) {
            text.push('.');
            text.push_str(piece.as_str());
        }
        text
    }));
    lines.push(format!("allow_unguarded {allowed}"));
    for (key, limit) in [
        ("pause_limit", &profile.pause_limit),
        ("idle_limit", &profile.idle_limit),
    ] {
        let limit = limit.as_ref().map_or(ABSENT.to_owned(), amount);
        lines.push(format!("{key} {limit}"));
    }
    for resolved in wiring {
        let channel = match &resolved.channel {
            Some(channel) => one_line(channel, resolved.role.as_str())?,
            None => ABSENT,
        };
        lines.push(format!(
            "wire {} {} {} {channel}",
            resolved.role.as_str(),
            resolved.device.as_str(),
            resolved.endpoint.as_str(),
        ));
    }
    for note in identities {
        let device = note.device.as_str();
        let state = quoted(one_line(&note.state, device)?);
        let reported = match &note.reported {
            Some(reported) => quoted(one_line(reported, device)?),
            None => ABSENT.to_owned(),
        };
        lines.push(format!(
            "identity {device} state={state} reported={reported}"
        ));
    }
    lines.sort();
    let mut text = String::from(HEADER);
    text.push('\n');
    for line in lines {
        text.push_str(&line);
        text.push('\n');
    }
    Ok(text)
}

/// `role <r> type=.. needs=.. feeds=.. switches=.. safe=.. limits=.. flash_regions=..`.
fn role_line(role: &Role) -> String {
    let name = |name: &Option<Name>| name.as_ref().map_or(ABSENT, Name::as_str).to_owned();
    format!(
        "role {} type={} needs={} feeds={} switches={} safe={} limits={} flash_regions={}",
        role.name.as_str(),
        role.type_name.as_str(),
        list(role.needs.iter().map(Name::as_str)),
        name(&role.feeds),
        name(&role.switches),
        role.safe
            .as_ref()
            .map_or(ABSENT, |safe| safe.value.as_str()),
        list(role.limits.iter().map(|bound| format!(
            "{}:{}",
            bound.kind.as_str(),
            bound.limit.as_str()
        ))),
        list(
            role.flash_regions
                .iter()
                .map(|region| format!("0x{:016X}..0x{:016X}", region.first, region.last))
        ),
    )
}

/// The items joined with `,`, or `-` when there is none.
fn list<T: AsRef<str>>(items: impl Iterator<Item = T>) -> String {
    let items: Vec<T> = items.collect();
    if items.is_empty() {
        return ABSENT.to_owned();
    }
    items
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<&str>>()
        .join(",")
}

/// A quantity as its number as written and its symbol, without a space (`16V`, `250mA`).
fn amount(quantity: &Quantity) -> String {
    format!("{}{}", quantity.value, quantity.unit.symbol)
}

/// A text a device gave, when it holds no control character; it stands on one line.
fn one_line<'t>(text: &'t str, item: &str) -> Result<&'t str, FingerprintError> {
    if text.chars().any(char::is_control) {
        return Err(FingerprintError::ControlCharacter {
            item: item.to_owned(),
        });
    }
    Ok(text)
}

/// A text between double quotes, `"` and `\` with a `\` before them.
fn quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for letter in text.chars() {
        if matches!(letter, '"' | '\\') {
            quoted.push('\\');
        }
        quoted.push(letter);
    }
    quoted.push('"');
    quoted
}
