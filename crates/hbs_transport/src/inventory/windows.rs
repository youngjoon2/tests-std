//! SetupAPI supplies the opaque interface path and devnode properties. No collection or
//! serial port is opened here. https://learn.microsoft.com/windows-hardware/drivers/install/enumerating-installed-device-interface-classes
use super::*;
use ::windows::Win32::{
    Devices::{
        DeviceAndDriverInstallation::*,
        FunctionDiscovery::PKEY_Hardware_SerialNumber,
        HumanInterfaceDevice::{
            DEVPKEY_DeviceInterface_HID_ProductId, DEVPKEY_DeviceInterface_HID_VendorId,
            HidD_GetHidGuid,
        },
        Properties::*,
        SerialCommunication::{
            DEVPKEY_DeviceInterface_Serial_UsbProductId, DEVPKEY_DeviceInterface_Serial_UsbVendorId,
        },
    },
    Foundation::{DEVPROPKEY, ERROR_INSUFFICIENT_BUFFER, ERROR_NO_MORE_ITEMS, ERROR_NOT_FOUND},
    System::Ioctl::GUID_DEVINTERFACE_COMPORT,
};
use ::windows::core::{Error as WinError, PCWSTR};
use std::{
    ffi::OsString,
    mem::{offset_of, size_of},
    os::windows::ffi::OsStringExt,
    path::PathBuf,
};

const MAX_PROPERTY_BYTES: usize = 64 * 1024;
struct InfoSet(HDEVINFO);
impl Drop for InfoSet {
    fn drop(&mut self) {
        // SAFETY: the set was returned by SetupDiGetClassDevsW and is owned exactly once.
        let _ = unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}
fn error(e: WinError, at: &'static str) -> TransportError {
    TransportError::new(
        TransportErrorKind::Io {
            code: Some(e.code().0 & 0xffff),
            detail: e.to_string(),
        },
        at,
    )
}
fn invalid(why: &str) -> TransportError {
    TransportError::new(
        TransportErrorKind::Io {
            code: None,
            detail: why.to_owned(),
        },
        "discover interface properties",
    )
}
fn texts(
    set: HDEVINFO,
    node: &SP_DEVINFO_DATA,
    key: &DEVPROPKEY,
    expected: DEVPROPTYPE,
) -> Result<Vec<String>, TransportError> {
    let mut kind = DEVPROPTYPE::default();
    let mut size = 0u32;
    // SAFETY: first query has a null data buffer, and the metadata outputs live through the call.
    match unsafe { SetupDiGetDevicePropertyW(set, node, key, &mut kind, None, Some(&mut size), 0) }
    {
        Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => return Ok(Vec::new()),
        Err(e) if e.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => {}
        Err(e) => return Err(error(e, "read property size")),
        Ok(()) if size == 0 => return Ok(Vec::new()),
        Ok(()) => {}
    }
    if size as usize > MAX_PROPERTY_BYTES {
        return Err(invalid("property exceeds byte limit"));
    }
    let mut bytes = vec![0; size as usize];
    // SAFETY: the slice is exactly the size the first query reported.
    unsafe {
        SetupDiGetDevicePropertyW(
            set,
            node,
            key,
            &mut kind,
            Some(&mut bytes),
            Some(&mut size),
            0,
        )
    }
    .map_err(|e| error(e, "read interface property"))?;
    if kind != expected || size as usize > bytes.len() || !size.is_multiple_of(2) {
        return Err(invalid("unexpected property type or length"));
    }
    let wide: Vec<_> = bytes[..size as usize]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|v| u16::from_le_bytes(*v))
        .collect();
    let content = wide
        .strip_suffix(&[0])
        .ok_or_else(|| invalid("unterminated property"))?;
    let fields = if expected == DEVPROP_TYPE_STRING_LIST && !content.is_empty() {
        content
            .strip_suffix(&[0])
            .ok_or_else(|| invalid("unterminated property list"))?
    } else {
        content
    };
    if fields.is_empty() {
        return Ok(Vec::new());
    }
    if expected == DEVPROP_TYPE_STRING && fields.contains(&0) {
        return Err(invalid("multiple values in a string property"));
    }
    fields
        .split(|v| *v == 0)
        .map(|field| {
            if field.is_empty() {
                return Err(invalid("empty interior property"));
            }
            String::from_utf16(field).map_err(|_| invalid("invalid UTF-16 property"))
        })
        .collect()
}

fn interface_id(
    set: HDEVINFO,
    item: &SP_DEVICE_INTERFACE_DATA,
    key: &DEVPROPKEY,
) -> Result<Option<u16>, TransportError> {
    let mut kind = DEVPROPTYPE::default();
    let mut count = 0;
    let mut bytes = [0u8; 2];
    // SAFETY: the expected DEVPROP_TYPE_UINT16 fits the supplied slice. The metadata and
    // interface are valid for the duration of this call; no device handle is opened.
    match unsafe {
        SetupDiGetDeviceInterfacePropertyW(
            set,
            item,
            key,
            &mut kind,
            Some(&mut bytes),
            Some(&mut count),
            0,
        )
    } {
        Ok(()) if kind == DEVPROP_TYPE_UINT16 && count == 2 => Ok(Some(u16::from_le_bytes(bytes))),
        Ok(()) => Err(invalid("unexpected USB identifier type or length")),
        Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => Ok(None),
        Err(e) => Err(error(e, "read USB interface identifier")),
    }
}

fn details(
    set: HDEVINFO,
    item: &SP_DEVICE_INTERFACE_DATA,
) -> Result<(PathBuf, SP_DEVINFO_DATA), TransportError> {
    let mut needed = 0u32;
    // SAFETY: null output requests the required byte count and does not access any storage.
    match unsafe { SetupDiGetDeviceInterfaceDetailW(set, item, None, 0, Some(&mut needed), None) } {
        Err(e) if e.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => {}
        Err(e) => return Err(error(e, "read interface detail size")),
        Ok(()) => {}
    }
    let count = needed as usize;
    if !(size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>()..=MAX_PROPERTY_BYTES).contains(&count) {
        return Err(invalid("interface detail length outside bounds"));
    }
    let mut aligned = vec![0usize; count.div_ceil(size_of::<usize>())];
    let detail = aligned
        .as_mut_ptr()
        .cast::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
    let mut node = SP_DEVINFO_DATA {
        cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
        ..Default::default()
    };
    // SAFETY: the allocation is aligned and large enough for the detail and trailing UTF-16.
    // Both pointers stay live until the call returns. The path is copied before the allocation drops.
    unsafe {
        (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
        SetupDiGetDeviceInterfaceDetailW(
            set,
            item,
            Some(detail),
            needed,
            Some(&mut needed),
            Some(&mut node),
        )
        .map_err(|e| error(e, "read interface detail"))?;
        let offset = offset_of!(SP_DEVICE_INTERFACE_DETAIL_DATA_W, DevicePath);
        let used = needed as usize;
        if used > count || used <= offset || !(used - offset).is_multiple_of(2) {
            return Err(invalid("invalid returned path length"));
        }
        let path = std::slice::from_raw_parts(
            std::ptr::addr_of!((*detail).DevicePath).cast::<u16>(),
            (used - offset) / 2,
        );
        let end = path
            .iter()
            .position(|v| *v == 0)
            .ok_or_else(|| invalid("unterminated interface path"))?;
        if end == 0 {
            return Err(invalid("empty interface path"));
        }
        Ok((PathBuf::from(OsString::from_wide(&path[..end])), node))
    }
}
pub(super) fn present(
    transport: UsbTransport,
    deadline: Instant,
) -> Result<Inventory, TransportError> {
    // SAFETY: HidD_GetHidGuid returns a class GUID and does not access a device.
    let guid = match transport {
        UsbTransport::Hid => unsafe { HidD_GetHidGuid() },
        UsbTransport::Serial => GUID_DEVINTERFACE_COMPORT,
    };
    // SAFETY: only a present-interface information set is requested. The set guard owns it.
    let set = InfoSet(
        unsafe {
            SetupDiGetClassDevsW(
                Some(&guid),
                PCWSTR::null(),
                None,
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            )
        }
        .map_err(|e| error(e, "enumerate interfaces"))?,
    );
    let mut rows = Inventory::default();
    for index in 0..=MAX_INTERFACES {
        check_deadline(deadline, "enumerate interfaces")?;
        let mut item = SP_DEVICE_INTERFACE_DATA {
            cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
            ..Default::default()
        };
        // SAFETY: the set, class GUID and sized output structure are live and initialized.
        match unsafe { SetupDiEnumDeviceInterfaces(set.0, None, &guid, index as u32, &mut item) } {
            Err(e) if e.code() == ERROR_NO_MORE_ITEMS.to_hresult() => break,
            Err(e) => return Err(error(e, "enumerate interface")),
            Ok(()) => {}
        }
        if index == MAX_INTERFACES {
            return Err(TransportError::new(
                TransportErrorKind::Limit {
                    limit: MAX_INTERFACES,
                },
                "enumerate interfaces",
            ));
        }
        let mut issues = Vec::new();
        let result = read_interface(set.0, &item, transport, &mut issues);
        rows.collect(index, result, issues);
    }
    check_deadline(deadline, "enumerate interfaces")?;
    Ok(rows)
}

fn read_interface(
    set: HDEVINFO,
    item: &SP_DEVICE_INTERFACE_DATA,
    transport: UsbTransport,
    issues: &mut Vec<TransportError>,
) -> Result<Interface, TransportError> {
    fn property<T>(
        result: Result<T, TransportError>,
        issues: &mut Vec<TransportError>,
    ) -> Option<T> {
        match result {
            Ok(fact) => Some(fact),
            Err(error) => {
                issues.push(error);
                None
            }
        }
    }
    let (path, node) = details(set, item)?;
    let paths = property(
        texts(
            set,
            &node,
            &DEVPKEY_Device_LocationPaths,
            DEVPROP_TYPE_STRING_LIST,
        ),
        issues,
    );
    let location = paths.into_iter().flatten().min();
    let serial_key = DEVPROPKEY {
        fmtid: PKEY_Hardware_SerialNumber.fmtid,
        pid: PKEY_Hardware_SerialNumber.pid,
    };
    let serial = property(texts(set, &node, &serial_key, DEVPROP_TYPE_STRING), issues)
        .into_iter()
        .flatten()
        .next();
    let (vendor_key, product_key) = match transport {
        UsbTransport::Serial => (
            &DEVPKEY_DeviceInterface_Serial_UsbVendorId,
            &DEVPKEY_DeviceInterface_Serial_UsbProductId,
        ),
        UsbTransport::Hid => (
            &DEVPKEY_DeviceInterface_HID_VendorId,
            &DEVPKEY_DeviceInterface_HID_ProductId,
        ),
    };
    let ids = property(interface_id(set, item, vendor_key), issues)
        .flatten()
        .zip(property(interface_id(set, item, product_key), issues).flatten());
    let selection = reported_selection(ids, serial.as_deref(), location.as_deref())?;
    let vendor = property(
        texts(
            set,
            &node,
            &DEVPKEY_Device_Manufacturer,
            DEVPROP_TYPE_STRING,
        ),
        issues,
    )
    .into_iter()
    .flatten()
    .next();
    let model = property(
        texts(
            set,
            &node,
            &DEVPKEY_Device_BusReportedDeviceDesc,
            DEVPROP_TYPE_STRING,
        ),
        issues,
    )
    .into_iter()
    .flatten()
    .next();
    Ok(Interface {
        path,
        candidate: Candidate {
            address: TransportAddress::Usb {
                transport,
                selection,
            },
            vendor,
            model,
            serial,
            location,
        },
    })
}
