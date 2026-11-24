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
/// Property errors are scoped to their enumerated interface, never another candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceIssue {
    pub index: usize,
    pub errors: Vec<TransportError>,
}
/// None means the OS query failed. Some(None) is a successful query reporting no value.
#[derive(Default)]
struct SelectionClues {
    vendor: Option<Option<u16>>,
    product: Option<Option<u16>>,
    serial: Option<Option<String>>,
    location: Option<Option<String>>,
}
impl SelectionClues {
    fn uncertain_match(&self, wanted: &UsbSelection) -> bool {
        fn consistent<T: PartialEq>(seen: Option<Option<&T>>, value: &T) -> bool {
            seen.is_none_or(|present| present == Some(value))
        }
        match wanted {
            UsbSelection::Identity {
                vendor,
                product,
                serial,
            } => {
                (self.vendor.is_none() || self.product.is_none() || self.serial.is_none())
                    && consistent(self.vendor.as_ref().map(Option::as_ref), vendor)
                    && consistent(self.product.as_ref().map(Option::as_ref), product)
                    && consistent(self.serial.as_ref().map(Option::as_ref), serial)
            }
            UsbSelection::Location(_) => self.location.is_none(),
        }
    }
}
#[derive(Default)]
struct Inventory {
    partial: Vec<SelectionClues>,
    rows: Vec<Interface>,
    issues: Vec<InterfaceIssue>,
}
impl Inventory {
    fn resolve(
        self,
        transport: UsbTransport,
        selection: &UsbSelection,
    ) -> Result<PathBuf, TransportError> {
        // Each list is for one interface class. An unreadable selection property can
        // prevent unique resolution even when another present row matches exactly.
        let uncertain = self
            .partial
            .iter()
            .filter(|r| r.uncertain_match(selection))
            .count();
        let found = select(self.rows, transport, selection);
        if uncertain == 0 {
            return found;
        }
        match found {
            Ok(_) => Err(TransportError::new(
                TransportErrorKind::AmbiguousAddress {
                    matches: 1 + uncertain,
                },
                "resolve USB address",
            )),
            Err(TransportError {
                kind: TransportErrorKind::AmbiguousAddress { matches },
                ..
            }) => Err(TransportError::new(
                TransportErrorKind::AmbiguousAddress {
                    matches: matches + uncertain,
                },
                "resolve USB address",
            )),
            Err(_) => Err(TransportError::new(
                TransportErrorKind::AddressUnavailable {
                    code: None,
                    detail: "interface_identity_unconfirmed".into(),
                },
                "resolve USB address",
            )),
        }
    }
    fn collect(
        &mut self,
        index: usize,
        result: Result<Interface, TransportError>,
        mut errors: Vec<TransportError>,
    ) {
        match result {
            Ok(row) => self.rows.push(row),
            Err(error) => errors.push(error),
        }
        if !errors.is_empty() {
            self.issues.push(InterfaceIssue { index, errors });
        }
    }
}
pub struct Discovery {
    pub candidates: Vec<Candidate>,
    pub issues: Vec<InterfaceIssue>,
}
const MAX_INTERFACES: usize = 4096;

fn list(transport: UsbTransport, deadline: Instant) -> Result<Inventory, TransportError> {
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
pub fn discover(transport: UsbTransport, deadline: Instant) -> Result<Discovery, TransportError> {
    let result = list(transport, deadline)?;
    Ok(Discovery {
        candidates: result.rows.into_iter().map(|row| row.candidate).collect(),
        issues: result.issues,
    })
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
                    detail: "interface_identity_unavailable".into(),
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
    list(transport, deadline)?.resolve(transport, selection)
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
    fn unrelated_unaddressable_and_malformed_interfaces_preserve_unique_and_ambiguous_matches() {
        let kind = UsbTransport::Hid;
        let selection = UsbSelection::Location("EXAMPLE-PORT".into());
        for count in 0..=2 {
            let mut result = Inventory::default();
            result.collect(
                0,
                Err(reported_selection(None, None, None).unwrap_err()),
                vec![],
            );
            let malformed = TransportError::new(
                TransportErrorKind::Io {
                    code: None,
                    detail: "invalid property length".into(),
                },
                "read property",
            );
            for i in 0..count {
                result.collect(
                    i + 1,
                    Ok(row(kind, "EXAMPLE-PORT", "EXAMPLE-A")),
                    vec![malformed.clone()],
                );
                assert_eq!(result.issues[i + 1].index, i + 1);
                assert_eq!(
                    result.issues[i + 1].errors.as_slice(),
                    std::slice::from_ref(&malformed)
                );
            }
            result.collect(count + 1, Err(malformed.clone()), vec![]);
            assert_eq!(result.issues.len(), count + 2);
            assert_eq!(
                result.issues[count + 1],
                InterfaceIssue {
                    index: count + 1,
                    errors: vec![malformed]
                }
            );
            let chosen = select(result.rows, kind, &selection);
            match count {
                0 => assert!(matches!(
                    chosen.unwrap_err().kind,
                    TransportErrorKind::AddressUnavailable { .. }
                )),
                1 => assert_eq!(chosen.unwrap(), PathBuf::from("EXAMPLE-A")),
                _ => assert_eq!(
                    chosen.unwrap_err().kind,
                    TransportErrorKind::AmbiguousAddress { matches: 2 }
                ),
            }
        }
    }
    #[test]
    fn an_unreadable_serial_can_block_identity_but_known_mismatches_and_absent_serials_cannot() {
        let wanted = UsbSelection::Identity {
            vendor: 0xffff,
            product: 1,
            serial: "EXAMPLE0001".into(),
        };
        let kind = UsbTransport::Serial;
        for (vendor, serial, ambiguous) in [
            (Some(Some(0xffff)), None, true),
            (None, None, true),
            (Some(Some(0xeeee)), None, false),
            (Some(Some(0xffff)), Some(None), false),
            (None, Some(Some("EXAMPLE0002".into())), false),
        ] {
            let mut first = row(kind, "EXAMPLE-A", "EXAMPLE-A");
            first.candidate.address = TransportAddress::Usb {
                transport: kind,
                selection: wanted.clone(),
            };
            let partial = SelectionClues {
                vendor,
                product: Some(Some(1)),
                serial,
                location: Some(Some("EXAMPLE-B".into())),
            };
            let inventory = Inventory {
                rows: vec![first, row(kind, "EXAMPLE-B", "EXAMPLE-B")],
                partial: vec![partial],
                issues: vec![],
            };
            let found = inventory.resolve(kind, &wanted);
            if ambiguous {
                assert_eq!(
                    found.unwrap_err().kind,
                    TransportErrorKind::AmbiguousAddress { matches: 2 }
                );
            } else {
                assert_eq!(found.unwrap(), PathBuf::from("EXAMPLE-A"));
            }
        }
        let partial = Inventory {
            partial: vec![SelectionClues::default()],
            ..Default::default()
        };
        assert!(matches!(
            partial.resolve(kind, &wanted).unwrap_err().kind,
            TransportErrorKind::AddressUnavailable { .. }
        ));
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
