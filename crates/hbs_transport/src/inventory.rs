//! Enumerating interface metadata never opens a device. Selection must identify exactly one
//! present interface before the platform opener receives its opaque path.
use crate::{TransportError, TransportErrorKind, check_deadline};
use hbs_bench::{TransportAddress, UsbSelection, UsbTransport};
use std::{path::PathBuf, time::Instant};

#[cfg(windows)]
mod windows;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub address: TransportAddress,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub location: Option<String>,
}
struct Interface {
    candidate: Candidate,
    path: PathBuf,
}
const MAX_INTERFACES: usize = 4096;

fn list(transport: UsbTransport, deadline: Instant) -> Result<Vec<Interface>, TransportError> {
    check_deadline(deadline, "discover")?;
    #[cfg(windows)]
    {
        windows::present(transport, deadline)
    }
    #[cfg(not(windows))]
    {
        let _ = transport;
        Err(TransportError::new(
            TransportErrorKind::Unsupported,
            "discover",
        ))
    }
}
pub fn discover(
    transport: UsbTransport,
    deadline: Instant,
) -> Result<Vec<Candidate>, TransportError> {
    Ok(list(transport, deadline)?
        .into_iter()
        .map(|row| row.candidate)
        .collect())
}
fn reported_selection(
    ids: Option<(u16, u16)>,
    serial: Option<&str>,
    location: Option<&str>,
) -> Result<UsbSelection, TransportError> {
    let token =
        |text: &str| !text.is_empty() && text.len() <= 1024 && !text.chars().any(char::is_control);
    if let Some(((vendor, product), serial)) = ids.zip(serial.filter(|s| token(s))) {
        return Ok(UsbSelection::Identity {
            vendor,
            product,
            serial: serial.to_owned(),
        });
    }
    location
        .filter(|s| token(s))
        .map(|s| UsbSelection::Location(s.to_owned()))
        .ok_or_else(|| {
            TransportError::new(
                TransportErrorKind::AddressUnavailable {
                    code: None,
                    detail: "interface has no representable identity or location".into(),
                },
                "discover",
            )
        })
}
fn select(
    rows: Vec<Interface>,
    transport: UsbTransport,
    selection: &UsbSelection,
) -> Result<PathBuf, TransportError> {
    let mut matches = rows.into_iter().filter(|row| {
        let TransportAddress::Usb {transport: candidate_transport, selection: canonical} = &row.candidate.address else { return false; };
        *candidate_transport == transport && (canonical == selection || matches!(selection, UsbSelection::Location(wanted) if row.candidate.location.as_ref() == Some(wanted)))
    });
    let first = matches.next().ok_or_else(|| {
        TransportError::new(
            TransportErrorKind::AddressUnavailable {
                code: None,
                detail: "no present interface has the selected identity or location".into(),
            },
            "resolve USB address",
        )
    })?;
    let more = matches.count();
    if more > 0 {
        return Err(TransportError::new(
            TransportErrorKind::AmbiguousAddress { matches: 1 + more },
            "resolve USB address",
        ));
    }
    Ok(first.path)
}
#[cfg(windows)]
pub(crate) fn resolve(
    transport: UsbTransport,
    selection: &UsbSelection,
    deadline: Instant,
) -> Result<PathBuf, TransportError> {
    select(list(transport, deadline)?, transport, selection)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(transport: UsbTransport, location: &str, path: &str) -> Interface {
        Interface {
            candidate: Candidate {
                address: TransportAddress::Usb {
                    transport,
                    selection: UsbSelection::Location(location.into()),
                },
                vendor: None,
                model: None,
                serial: None,
                location: Some(location.into()),
            },
            path: path.into(),
        }
    }
    #[test]
    fn explicit_usb_properties_are_required_and_location_selects_the_same_interface() {
        let serial = "EXAMPLE0001";
        let location = "EXAMPLE-PORT";
        let identity = UsbSelection::Identity {
            vendor: 0xffff,
            product: 1,
            serial: serial.into(),
        };
        assert_eq!(
            reported_selection(Some((0xffff, 1)), Some(serial), Some(location)).unwrap(),
            identity
        );
        assert_eq!(
            reported_selection(None, Some(serial), Some(location)).unwrap(),
            UsbSelection::Location(location.into())
        );
        assert!(reported_selection(Some((0xffff, 1)), None, None).is_err());
        for selection in [identity.clone(), UsbSelection::Location(location.into())] {
            let mut interface = row(UsbTransport::Hid, location, "EXAMPLE-A");
            interface.candidate.address = TransportAddress::Usb {
                transport: UsbTransport::Hid,
                selection: identity.clone(),
            };
            assert_eq!(
                select(vec![interface], UsbTransport::Hid, &selection).unwrap(),
                PathBuf::from("EXAMPLE-A")
            );
        }
    }
    #[test]
    fn exactly_one_matching_transport_and_location_is_required_before_open() {
        let location = UsbSelection::Location("EXAMPLE-PORT".into());
        let rows = vec![
            row(UsbTransport::Serial, "EXAMPLE-PORT", "EXAMPLE-A"),
            row(UsbTransport::Hid, "EXAMPLE-PORT", "EXAMPLE-B"),
        ];
        assert_eq!(
            select(rows, UsbTransport::Hid, &location).unwrap(),
            PathBuf::from("EXAMPLE-B")
        );
        assert!(matches!(
            select(Vec::new(), UsbTransport::Hid, &location)
                .unwrap_err()
                .kind,
            TransportErrorKind::AddressUnavailable { .. }
        ));
        assert_eq!(
            select(
                vec![
                    row(UsbTransport::Hid, "EXAMPLE-PORT", "EXAMPLE-A"),
                    row(UsbTransport::Hid, "EXAMPLE-PORT", "EXAMPLE-B")
                ],
                UsbTransport::Hid,
                &location
            )
            .unwrap_err()
            .kind,
            TransportErrorKind::AmbiguousAddress { matches: 2 }
        );
    }
}
