//! The GUI pins the bench bytes and every layer of the DUT before any equipment is opened.
use super::{BenchDriver, error};
use crate::{CliError, Install, loader::Registered};
use hbs_bench::{Bench, DutProfile};
use hbs_machine_store::read::StoreRoot;
use hbs_schema::Digest;
use hbs_wire::control as c;
use std::{io::Write, path::Path};

pub(super) struct Selection {
    /// The bench both layers make (ADR 0057).
    pub bench: Bench,
    /// The layer of each device's values, in the order of `bench.devices`.
    pub layers: Vec<hbs_bench::local::DeviceLayers>,
    /// The exact bytes of the two layers `bench` and `layers` were made of: a record whose header
    /// says the layers holds these bytes as its inputs (record version 5, judgment J131).
    pub shared: hbs_files::InputFile,
    pub local: Option<hbs_files::InputFile>,
    pub dut: DutProfile,
    pub registry: Registered,
    pub chain: hbs_files::ProfileChain,
    pub files: c::BenchFiles,
}

/// The bench files a session's run or manual request reads now are the bytes its connection
/// pinned (judgment J131): the shared layer by its digest, the local layer by its presence and
/// digest. A layer made, removed or changed since the connection refuses the request: the header's
/// layers come from the connection and its inputs from these bytes, so they must be the same.
pub(super) fn same_bench(connected: &c::BenchFiles, now: &c::BenchFiles) -> Result<(), CliError> {
    if connected.bench == now.bench && connected.bench_local == now.bench_local {
        return Ok(());
    }
    Err(super::invalid(
        "inputs_changed",
        hbs_schema::human_text!(
            "The bench files of the connection changed; connect the bench again",
            "연결한 벤치 파일이 바뀌어 벤치 재연결 필요"
        ),
    ))
}

pub(crate) fn digest(file: &c::InputFile) -> Result<Digest, CliError> {
    if !Path::new(&file.path).is_absolute() {
        return Err(error(hbs_schema::human_text!(
            "Saved input requires an absolute path: {}",
            "저장한 입력의 절대 경로가 필요함: {}",
            file.path
        )));
    }
    Digest::new(&format!("sha256:{}", file.sha256)).ok_or_else(|| {
        error(hbs_schema::human_text!(
            "Input digest: {}",
            "입력 다이제스트: {}",
            file.sha256
        ))
    })
}
pub(crate) fn pin(file: &c::InputFile, actual: &hbs_files::InputFile) -> Result<(), CliError> {
    let expected = digest(file)?;
    if Path::new(&file.path) != actual.path {
        return Err(CliError::ExpectedChain {
            detail: hbs_schema::human_text!(
                "expected {}, read {}",
                "기대 {}, 읽은 {}",
                file.path,
                actual.path.display()
            ),
        });
    }
    if actual.digest != expected {
        return Err(CliError::Input(hbs_files::InputError::DigestMismatch {
            path: actual.path.clone(),
            expected,
            actual: actual.digest.clone(),
        }));
    }
    Ok(())
}

impl Selection {
    pub(super) fn manual_role(&self, role: &hbs_schema::Name) -> bool {
        self.files
            .manual
            .as_ref()
            .is_some_and(|m| m.role == role.as_str())
    }
    pub(super) fn manual_limit(&self, key: &str) -> bool {
        self.dut
            .roles
            .iter()
            .find(|r| self.manual_role(&r.name))
            .is_some_and(|r| r.limits.iter().any(|l| l.limit.as_str() == key))
    }
    /// The inputs of a preflight or a connection, held against what the client read: the
    /// bench's shared layer by its digest, its local layer by its presence, place and digest
    /// (`bench_local_mismatch`, ADR 0057), and the profile chain file by file.
    pub(super) fn read(
        files: &c::BenchFiles,
        install: &Install,
        root: &StoreRoot,
        err: &mut dyn Write,
    ) -> Result<Self, CliError> {
        let expected = digest(&files.bench)?;
        let local =
            super::layers::client_saw(Path::new(&files.bench.path), files.bench_local.as_ref())?;
        let opened = Self::load(files, Some(&expected), &local, install, root, err)?;
        if files.profile_chain.len() != opened.chain.files.len() {
            return Err(error(hbs_schema::human_text!(
                "Expected and observed DUT chains differ in length",
                "기대 DUT 사슬과 읽은 사슬의 길이가 다름"
            )));
        }
        for (given, actual) in files.profile_chain.iter().zip(&opened.chain.files) {
            pin(given, actual)?;
        }
        Ok(opened)
    }

    /// Read a coherent set of inputs from the selected paths, both bench layers as they are now
    /// (a changed local layer then shows as a changed fingerprint or opening, as a changed shared
    /// layer does). Admission at connect also compares the supplied byte pins ([`Self::read`]).
    /// A resident session checks the live safety binding.
    pub(super) fn current(
        files: &c::BenchFiles,
        install: &Install,
        root: &StoreRoot,
        err: &mut dyn Write,
    ) -> Result<Self, CliError> {
        digest(&files.bench)?;
        Self::load(
            files,
            None,
            &hbs_files::bench_layers::LocalExpect::Unchecked,
            install,
            root,
            err,
        )
    }

    fn load(
        files: &c::BenchFiles,
        expected_bench: Option<&Digest>,
        expected_local: &hbs_files::bench_layers::LocalExpect,
        install: &Install,
        root: &StoreRoot,
        err: &mut dyn Write,
    ) -> Result<Self, CliError> {
        let leaf = files.profile_chain.first().ok_or_else(|| {
            error(hbs_schema::human_text!(
                "Empty profile chain",
                "프로필 사슬이 비어 있음"
            ))
        })?;
        digest(leaf)?;
        if files.profile_chain.len() > hbs_files::PROFILE_CHAIN_MAX {
            return Err(error(hbs_schema::human_text!(
                "Profile chain exceeds its length limit",
                "프로필 사슬 길이 초과"
            )));
        }
        let loaded = super::layers::load(
            Path::new(&files.bench.path),
            expected_bench,
            expected_local,
            super::layers::Said::Quiet,
        )?;
        let file = loaded.shared.clone();
        let mut bench = loaded.bench;
        let chain =
            hbs_files::read_profile_chain(Path::new(&leaf.path), &[]).map_err(CliError::Chain)?;
        let registry = crate::loader::equipment_registry(&file.path, install, root, err)?;
        let decoded = hbs_files::decode_profile_chain(&chain, registry.snapshot.registry.units())
            .map_err(|e| match e {
            hbs_files::ProfileDecodeError::File(chain) => CliError::Chain(chain),
            hbs_files::ProfileDecodeError::EmptyChain => error(hbs_schema::human_text!(
                "Empty profile chain",
                "프로필 사슬이 비어 있음"
            )),
        })?;
        // A refused chain: each finding of each layer, its file and its words (FR-FNB-16: no
        // `Debug` form).
        let layers = &decoded.layers;
        let mut dut = decoded.profile.ok_or_else(|| {
            error(hbs_schema::language::LocalizedText::render(|lang| {
                let found: Vec<String> = layers
                    .iter()
                    .flat_map(|layer| {
                        layer.diagnostics.iter().map(move |finding| {
                            format!(
                                "{}: {}[{}] {}",
                                layer.path.display(),
                                finding.severity.as_str(),
                                finding.kind.0,
                                finding.message_in(lang)
                            )
                        })
                    })
                    .collect();
                hbs_schema::human_format!(
                    lang,
                    "DUT profile: {}",
                    "DUT 프로필: {}",
                    found.join(" · ")
                )
            }))
        })?;
        if let Some(manual) = files.manual.as_deref() {
            super::manual_scope::bind(manual, &mut bench, &mut dut, &registry, install)?;
        }
        let pin = |input: &hbs_files::InputFile| -> Result<c::InputFile, CliError> {
            Ok(c::InputFile {
                path: input
                    .path
                    .to_str()
                    .ok_or_else(|| {
                        error(hbs_schema::human_text!(
                            "Cannot display the input path",
                            "입력 경로를 표시할 수 없음"
                        ))
                    })?
                    .to_owned(),
                sha256: input.digest.hex().into(),
            })
        };
        let files = c::BenchFiles {
            manual: files.manual.clone(),
            bench: pin(&file)?,
            bench_local: loaded.local.as_ref().map(pin).transpose()?,
            profile_chain: chain.files.iter().map(pin).collect::<Result<_, _>>()?,
        };
        Ok(Self {
            bench,
            layers: loaded.layers,
            shared: loaded.shared,
            local: loaded.local,
            dut,
            registry,
            chain,
            files,
        })
    }
    pub(super) fn declarations<'a>(
        &'a self,
        install: &'a Install,
    ) -> super::execute::Declarations<'a> {
        super::execute::Declarations {
            bench: &self.bench,
            layers: &self.layers,
            profile: &self.dut,
            registry: &self.registry.snapshot.registry,
            drivers: &self.registry.drivers,
            packs: &self.registry.packs,
            install,
        }
    }
    pub(super) fn validate(&self, install: &Install) -> Result<(), CliError> {
        let wires = hbs_bench::wires_for(&self.bench, &self.dut.name);
        for role in &self.dut.roles {
            let mut entries = wires.iter().filter(|w| w.role == role.name);
            let entry = entries.next().ok_or_else(|| {
                super::invalid(
                    "wiring_missing",
                    hbs_schema::human_text!(
                        "Role {} has no wiring",
                        "역할 {} 배선 없음",
                        role.name.as_str()
                    ),
                )
            })?;
            if entries.next().is_some() {
                return Err(super::invalid(
                    "wiring_duplicate",
                    hbs_schema::human_text!(
                        "Role {} is wired twice",
                        "역할 {} 중복 배선",
                        role.name.as_str()
                    ),
                ));
            }
            if !self
                .bench
                .devices
                .iter()
                .any(|d| d.name == entry.target.value.device)
            {
                return Err(super::invalid(
                    "wired_device_missing",
                    hbs_schema::human_text!(
                        "Role {}: the wired device {} is not in the bench",
                        "역할 {}의 배선에 장비 {} 없음",
                        role.name.as_str(),
                        entry.target.value.device.as_str()
                    ),
                ));
            }
        }
        let selected = self.bench.devices.iter().filter(|device| {
            wires.iter().any(|w| {
                w.target.value.device == device.name
                    && self.dut.roles.iter().any(|r| r.name == w.role)
            })
        });
        if self.dut.roles.is_empty() {
            return Err(error(hbs_schema::human_text!(
                "No open role in the DUT profile",
                "DUT에 열린 역할이 없음"
            )));
        }
        let registry = &self.registry.snapshot.registry;
        for device in selected {
            let driver = BenchDriver::select(
                device,
                &self.registry.drivers,
                &self.registry.packs,
                registry,
                install,
            )?;
            let roles = self
                .dut
                .roles
                .iter()
                .filter(|r| {
                    wires
                        .iter()
                        .any(|w| w.role == r.name && w.target.value.device == device.name)
                })
                .collect::<Vec<_>>();
            for role in &roles {
                let hbs_catalog::TypeLookup::Found(kind) = registry.lookup(&role.type_name) else {
                    return Err(error(hbs_schema::human_text!(
                        "Cannot resolve the type of role {}",
                        "역할 {}의 타입을 풀 수 없음",
                        role.name.as_str()
                    )));
                };
                if !driver.driver.implements.contains(&kind.id)
                    || !role.needs.iter().all(|g| driver.driver.groups.contains(g))
                {
                    return Err(error(hbs_schema::human_text!(
                        "The driver does not declare the type or groups of role {}",
                        "역할 {}의 타입·그룹을 드라이버가 선언하지 않음",
                        role.name.as_str()
                    )));
                }
            }
        }
        // The opening of every role whose device has an address; a device without one is shown
        // `unavailable` `no_address` in the observation and refuses the connection and the run
        // (ADR 0057), not the preflight.
        let names = self
            .dut
            .roles
            .iter()
            .filter(|r| {
                wires.iter().filter(|w| w.role == r.name).all(|w| {
                    self.bench
                        .devices
                        .iter()
                        .find(|d| d.name == w.target.value.device)
                        .is_some_and(|d| d.address.is_some())
                })
            })
            .map(|r| r.name.clone())
            .collect::<Vec<_>>();
        self.declarations(install).prepare(&names)?;
        let routing = self
            .dut
            .roles
            .iter()
            .filter_map(|r| wires.iter().find(|w| w.role == r.name))
            .map(|w| hbs_engine::SafeOrderBinding {
                role: w.role.clone(),
                connection: w.target.value.device.as_str().into(),
                device: w.target.value.device.as_str().into(),
            })
            .collect::<Vec<_>>();
        crate::session::check_safe_order(self.dut.safe_order.as_deref().unwrap_or(&[]), &routing)
            .map_err(CliError::Engine)
    }
}
