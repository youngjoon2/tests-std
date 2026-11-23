//! Address-free development hosting. Not enabled by any product dependency (OD-86).
//! ```compile_fail
//! fn bypass(address: hbs_bench::TransportAddress) {
//!     let _ = hbs_link::fixtures::PracticeEndpoint::from_address(address);
//! }
//! ```

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use hbs_schema::{Digest, Name};

use crate::{EndpointHost, EndpointLaunch, EndpointRole, LinkError, LinkErrorKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimulationInputKind {
    Type,
    Units,
    Dut,
    Sim,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulationInput {
    pub kind: SimulationInputKind,
    pub digest: Digest,
    pub path: PathBuf,
}

/// Paths identify test inputs and programs, never a COM/TCP/HID/device address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PracticeEndpoint {
    Simulator {
        executable: PathBuf,
        inputs: Vec<SimulationInput>,
    },
    ScriptedPeer {
        executable: PathBuf,
        script: PathBuf,
        journal: PathBuf,
    },
    Memory,
    Tunnel {
        executable: PathBuf,
        pack_dir: PathBuf,
        descriptor: PathBuf,
        manifest: PathBuf,
    },
}

pub fn practice(
    endpoints: Vec<(Name, PracticeEndpoint, EndpointRole)>,
) -> Result<EndpointHost, LinkError> {
    // Validate the whole set before launching the first process.
    if endpoints.len() > crate::ENDPOINTS_MAX {
        return Err(crate::host::failure(
            LinkErrorKind::EndpointLimit,
            "at most 16 practice endpoints",
        ));
    }
    for (index, (name, _, role)) in endpoints.iter().enumerate() {
        crate::host::admit(role)?;
        if endpoints[..index]
            .iter()
            .any(|(earlier, _, _)| earlier == name)
        {
            return Err(crate::host::failure(
                LinkErrorKind::DuplicateEndpoint,
                name.as_str(),
            ));
        }
    }
    let mut host = EndpointHost::new();
    for (name, endpoint, role) in endpoints {
        let tunnel = matches!(&endpoint, PracticeEndpoint::Tunnel { .. });
        let (executable, pack_dir, args) = match endpoint {
            PracticeEndpoint::Memory => {
                host.memory(name, role)?;
                continue;
            }
            PracticeEndpoint::Simulator { executable, inputs } => {
                let mut args = Vec::new();
                for input in inputs {
                    let kind = match input.kind {
                        SimulationInputKind::Type => "type",
                        SimulationInputKind::Units => "units",
                        SimulationInputKind::Dut => "dut",
                        SimulationInputKind::Sim => "sim",
                    };
                    args.extend([
                        OsString::from("--input"),
                        OsString::from(kind),
                        OsString::from(input.digest.as_str()),
                        input.path.into_os_string(),
                    ]);
                }
                let folder = parent(&executable)?;
                (executable, folder, args)
            }
            PracticeEndpoint::ScriptedPeer {
                executable,
                script,
                journal,
            } => {
                let mut script_name = executable.as_os_str().to_owned();
                script_name.push(".script");
                let mut journal_name = executable.as_os_str().to_owned();
                journal_name.push(".journal");
                if script.as_os_str() != script_name || journal.as_os_str() != journal_name {
                    return Err(crate::host::failure(
                        LinkErrorKind::Protocol,
                        "peer script/journal must be beside its executable",
                    ));
                }
                let folder = parent(&executable)?;
                (executable, folder, Vec::new())
            }
            PracticeEndpoint::Tunnel {
                executable,
                pack_dir,
                descriptor,
                manifest,
            } => (
                executable,
                pack_dir,
                vec![
                    OsString::from("--descriptor"),
                    descriptor.into_os_string(),
                    OsString::from("--manifest"),
                    manifest.into_os_string(),
                ],
            ),
        };
        host.launch(EndpointLaunch {
            name: name.clone(),
            executable,
            pack_dir,
            args,
            environment: Vec::new(),
            role,
        })?;
        if tunnel {
            host.tunnel_only(&name)?;
        }
    }
    Ok(host)
}

fn parent(path: &Path) -> Result<PathBuf, LinkError> {
    path.parent().map(Path::to_path_buf).ok_or_else(|| {
        crate::host::failure(
            LinkErrorKind::Launch,
            "practice executable has no directory",
        )
    })
}
