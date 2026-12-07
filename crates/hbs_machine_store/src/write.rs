//! Host-only storage surface. The app cannot name this module (the lead narrows the API
//! policy to allow only `read` and fixture use after this contract row).

use hbs_bench::Version;
use hbs_catalog::PackPlace;
use hbs_schema::{Name, TypeName, language::Phrase};

use crate::codec::Data;
use crate::format::FileKind;
use crate::read::{StoreError, StoreRoot, TrustEntry};
pub use crate::records::{
    AdapterOwner, BusOpenIntent, CapabilityLevel, ChannelKey, ConformanceKey, ConformanceLevel,
    ConformanceRead, ConformanceResult, DeviceKey, DeviceLock, IntentKind, Owner, Permit,
    PermitBinding, PermitIdentity, ProcessIdentity, ProcessLife, ProcessObservation,
    RecoveryAction, RecoveryPlan, Settled, Survivor,
};
use crate::storage::{conflict, load, transaction, wrong_kind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockError {
    Busy {
        owner: Owner,
    },
    /// Missing or unknown process observations cannot prove that a lock's owner is gone.
    LifeUnknown {
        owner: Owner,
        observations: Vec<ProcessObservation>,
    },
    OwnerChanged {
        current: Option<Owner>,
    },
    Store(StoreError),
}

impl From<StoreError> for LockError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

/// Every permit of the permit file, in the file's order (`hbs permit list`, FR-GAP-1). Host-only
/// like the writer, but it reads that one file alone: it makes no folder or file, takes no write
/// turn and does not read the other four files, so a listing is not refused for a fault of
/// another kind. No file is no permit; a file that cannot be read, is too large, does not decode
/// or has an unknown revision is its error, never an empty list. Whether a permit has expired is
/// not judged here (the engine's rule, section 6).
pub fn read_permits(root: &StoreRoot) -> Result<Vec<Permit>, StoreError> {
    let Data::Permits(entries) = load(root, FileKind::Permits)? else {
        return Err(wrong_kind(root, FileKind::Permits));
    };
    Ok(entries)
}

/// Removes the one permit `id` from the permit file (`permit.manage` `revoke`, decision 1 of ADR
/// 0072) and gives the permits left, in the file's order. Host-only like `read_permits`, and like it
/// it touches the permit file alone: the other four files are neither read nor written, so a
/// revoke is not refused for a fault of another kind. Every other permit stays as it was, an
/// expired one too (no pruning here, unlike `issue_permit`). `Ok(None)` is an id the file does
/// not hold: it is found by a read first, so then nothing is made or written (no folder, no
/// lock file, no save). An id that leaves the file between that read and the write turn is a
/// conflict, never a save of the file unchanged. An expired permit is revoked like any other.
pub fn revoke_permit(root: &StoreRoot, id: &Name) -> Result<Option<Vec<Permit>>, StoreError> {
    if !read_permits(root)?.iter().any(|permit| permit.id == *id) {
        return Ok(None);
    }
    transaction(root, FileKind::Permits, |data| {
        let Data::Permits(entries) = data else {
            return Err(wrong_kind(root, FileKind::Permits));
        };
        let Some(at) = entries.iter().position(|permit| permit.id == *id) else {
            return Err(conflict(
                root,
                FileKind::Permits,
                Phrase::new(
                    "the permit left the file before it was revoked",
                    "거두기 전에 허가가 파일에서 없어졌다",
                ),
            ));
        };
        entries.remove(at);
        Ok(Some(entries.clone()))
    })
}

pub struct MachineStore {
    pub(crate) root: StoreRoot,
}

impl MachineStore {
    pub fn open_writer(root: StoreRoot) -> Result<Self, StoreError> {
        for kind in FileKind::ALL {
            load(&root, kind)?;
        }
        Ok(Self { root })
    }

    pub fn enable_pack(&self, entry: TrustEntry) -> Result<(), StoreError> {
        transaction(&self.root, FileKind::Trust, |data| {
            let Data::Trust(record) = data else {
                return Err(wrong_kind(&self.root, FileKind::Trust));
            };
            if let Some(existing) = record.entries.iter_mut().find(|existing| {
                existing.pack == entry.pack
                    && existing.version == entry.version
                    && existing.place == entry.place
                    && existing.development_folder == entry.development_folder
            }) {
                *existing = entry;
            } else {
                record.entries.push(entry);
            }
            Ok(())
        })
    }

    /// Revoke exactly the admission inspected by an interactive caller.
    pub fn disable_current_pack(&self, expected: &TrustEntry) -> Result<(), StoreError> {
        transaction(&self.root, FileKind::Trust, |data| {
            let Data::Trust(record) = data else {
                return Err(wrong_kind(&self.root, FileKind::Trust));
            };
            let Some(i) = record.entries.iter().position(|e| e == expected) else {
                return Err(conflict(
                    &self.root,
                    FileKind::Trust,
                    Phrase::new("pack admission changed", "팩 허용이 바뀌었다"),
                ));
            };
            record.entries.remove(i);
            Ok(())
        })
    }
    pub fn disable_pack(
        &self,
        pack: &TypeName,
        version: Version,
        place: PackPlace,
    ) -> Result<(), StoreError> {
        transaction(&self.root, FileKind::Trust, |data| {
            let Data::Trust(record) = data else {
                return Err(wrong_kind(&self.root, FileKind::Trust));
            };
            record.entries.retain(|entry| {
                entry.pack != *pack
                    || entry.version != version
                    || entry.place != place
                    || entry.development_folder.is_some()
            });
            Ok(())
        })
    }

    /// Revoke every permission of the pack `pack` on this PC (`hbs pack disable <id>`, ADR
    /// 0060): each ordinary grant of any version and place and each development grant of any
    /// folder. The answer is the entries removed, in the order they were recorded; none is an
    /// empty answer and writes nothing.
    pub fn disable_pack_everywhere(&self, pack: &TypeName) -> Result<Vec<TrustEntry>, StoreError> {
        let Data::Trust(record) = load(&self.root, FileKind::Trust)? else {
            return Err(wrong_kind(&self.root, FileKind::Trust));
        };
        if !record.entries.iter().any(|entry| entry.pack == *pack) {
            return Ok(Vec::new());
        }
        transaction(&self.root, FileKind::Trust, |data| {
            let Data::Trust(record) = data else {
                return Err(wrong_kind(&self.root, FileKind::Trust));
            };
            let (removed, kept): (Vec<TrustEntry>, Vec<TrustEntry>) =
                std::mem::take(&mut record.entries)
                    .into_iter()
                    .partition(|entry| entry.pack == *pack);
            record.entries = kept;
            Ok(removed)
        })
    }

    pub fn read_conformance(
        &self,
        current: &ConformanceKey,
    ) -> Result<Option<ConformanceRead>, StoreError> {
        let Data::Conformance(entries) = load(&self.root, FileKind::Conformance)? else {
            return Err(wrong_kind(&self.root, FileKind::Conformance));
        };
        Ok(entries
            .into_iter()
            .find(|entry| same_conformance(&entry.key, current))
            .map(|saved| {
                let mut effective = saved.capabilities.clone();
                if saved.key.pack_digest != current.pack_digest {
                    for ability in &mut effective {
                        ability.level = ConformanceLevel::Declared;
                    }
                }
                ConformanceRead { saved, effective }
            }))
    }

    pub fn record_conformance(&self, result: ConformanceResult) -> Result<(), StoreError> {
        transaction(&self.root, FileKind::Conformance, |data| {
            let Data::Conformance(entries) = data else {
                return Err(wrong_kind(&self.root, FileKind::Conformance));
            };
            if let Some(existing) = entries
                .iter_mut()
                .find(|entry| same_conformance(&entry.key, &result.key))
            {
                *existing = result;
            } else {
                entries.push(result);
            }
            Ok(())
        })
    }

    /// Insert a newly issued permit. A repeated name cannot overwrite an earlier grant. The
    /// grants that expired at `now_utc` (Unix seconds on the UTC clock of the issuing host: a
    /// grant is expired when `now_utc >= expires_utc`, the engine's rule) leave the file in the
    /// same transaction, so that the file does not grow with grants nobody can use (FR-FNB-28).
    pub fn issue_permit(&self, permit: Permit, now_utc: i64) -> Result<(), StoreError> {
        transaction(&self.root, FileKind::Permits, |data| {
            let Data::Permits(entries) = data else {
                return Err(wrong_kind(&self.root, FileKind::Permits));
            };
            entries.retain(|p| p.expires_utc > now_utc);
            if entries.iter().any(|p| p.id == permit.id) {
                return Err(conflict(
                    &self.root,
                    FileKind::Permits,
                    Phrase::new("permit id already exists", "같은 id의 허가가 이미 있다"),
                ));
            }
            entries.push(permit);
            Ok(())
        })
    }
    pub fn read_permit(&self, id: &Name) -> Result<Option<Permit>, StoreError> {
        let Data::Permits(entries) = load(&self.root, FileKind::Permits)? else {
            return Err(wrong_kind(&self.root, FileKind::Permits));
        };
        Ok(entries.into_iter().find(|entry| entry.id == *id))
    }

    pub fn device_locks(&self) -> Result<Vec<DeviceLock>, StoreError> {
        let Data::Locks(entries) = load(&self.root, FileKind::Locks)? else {
            return Err(wrong_kind(&self.root, FileKind::Locks));
        };
        Ok(entries)
    }

    pub fn acquire_device(
        &self,
        key: DeviceKey,
        owner: Owner,
        observations: &[ProcessObservation],
    ) -> Result<DeviceLock, LockError> {
        transaction(&self.root, FileKind::Locks, |data| {
            let Data::Locks(entries) = data else {
                return Err(wrong_kind(&self.root, FileKind::Locks).into());
            };
            let requested = DeviceLock { key, owner };
            if let Some(existing) = entries.iter_mut().find(|entry| entry.key == requested.key) {
                owner_gone(&existing.owner, &requested.owner, observations)?;
                *existing = requested.clone();
            } else {
                entries.push(requested.clone());
            }
            Ok(requested)
        })
    }

    pub fn release_device(&self, lock: &DeviceLock) -> Result<(), LockError> {
        transaction(&self.root, FileKind::Locks, |data| {
            let Data::Locks(entries) = data else {
                return Err(wrong_kind(&self.root, FileKind::Locks).into());
            };
            let current = entries.iter().find(|entry| entry.key == lock.key);
            if current.is_none_or(|entry| entry.owner != lock.owner) {
                return Err(LockError::OwnerChanged {
                    current: current.map(|entry| entry.owner.clone()),
                });
            }
            entries.retain(|entry| entry.key != lock.key);
            Ok(())
        })
    }

    pub fn bus_opens(&self) -> Result<Vec<BusOpenIntent>, StoreError> {
        let Data::Energize(_, opens) = load(&self.root, FileKind::Energize)? else {
            return Err(wrong_kind(&self.root, FileKind::Energize));
        };
        Ok(opens)
    }
    pub fn intend_bus_open(&self, intent: BusOpenIntent) -> Result<(), StoreError> {
        transaction(&self.root, FileKind::Energize, |data| {
            let Data::Energize(_, opens) = data else {
                return Err(wrong_kind(&self.root, FileKind::Energize));
            };
            if opens
                .iter()
                .any(|old| old.address == intent.address && old.unit == intent.unit)
            {
                return Err(conflict(
                    &self.root,
                    FileKind::Energize,
                    Phrase::new(
                        "unconfirmed bus open at this address",
                        "이 주소에 확인되지 않은 버스 열기가 있다",
                    ),
                ));
            }
            opens.push(intent);
            Ok(())
        })
    }
    /// Requires independent readback of the declared safe state while the same address is locked.
    pub fn settle_bus_open(&self, intent: &BusOpenIntent) -> Result<(), StoreError> {
        transaction(&self.root, FileKind::Energize, |data| {
            let Data::Energize(_, opens) = data else {
                return Err(wrong_kind(&self.root, FileKind::Energize));
            };
            let index = opens.iter().position(|old| old == intent).ok_or_else(|| {
                conflict(
                    &self.root,
                    FileKind::Energize,
                    Phrase::new(
                        "unconfirmed bus open changed before settlement",
                        "확인되지 않은 버스 열기가 정리 전에 바뀌었다",
                    ),
                )
            })?;
            opens.remove(index);
            Ok(())
        })
    }
    /// This must succeed before the host sends a command that can energize or change an image.
    pub fn record_intent(
        &self,
        channel: ChannelKey,
        owner: &Owner,
        intent: IntentKind,
        recovery: Option<RecoveryPlan>,
    ) -> Result<(), StoreError> {
        if (intent == IntentKind::Energize) != recovery.is_some() {
            return Err(conflict(
                &self.root,
                FileKind::Energize,
                Phrase::new(
                    "an energize intention requires its current safety plan",
                    "통전 의도에는 지금의 안전 계획이 필요하다",
                ),
            ));
        }
        transaction(&self.root, FileKind::Energize, |data| {
            let Data::Energize(entries, _) = data else {
                return Err(wrong_kind(&self.root, FileKind::Energize));
            };
            if let Some(existing) = entries
                .iter_mut()
                .find(|entry| entry.channel == channel && entry.intent == intent)
            {
                if existing.owner != *owner {
                    return Err(conflict(
                        &self.root,
                        FileKind::Energize,
                        Phrase::new(
                            "another owner has an unresolved intention",
                            "다른 소유자에게 풀리지 않은 의도가 있다",
                        ),
                    ));
                }
                if let (Some(previous), Some(next)) = (&existing.recovery, &recovery)
                    && (next.address != previous.address
                        || next.unit != previous.unit
                        || next.type_id != previous.type_id
                        || next.position != previous.position
                        || next.open_target != previous.open_target
                        || next.driver != previous.driver
                        || next.profile != previous.profile
                        || next.expected != previous.expected
                        || next.revision < previous.revision
                        || (next.revision == previous.revision && next != previous))
                {
                    return Err(conflict(
                        &self.root,
                        FileKind::Energize,
                        Phrase::new(
                            "conflicting safety plan for an unresolved channel",
                            "풀리지 않은 채널의 안전 계획이 서로 다르다",
                        ),
                    ));
                }
                existing.recovery = recovery;
            } else {
                entries.push(Survivor {
                    channel,
                    owner: owner.clone(),
                    intent,
                    recovery,
                });
            }
            Ok(())
        })
    }

    /// Clears only an energize intent at the best available safety evidence. It never clears
    /// an interrupted image operation's unknown image state.
    pub fn settle_channel(
        &self,
        channel: &ChannelKey,
        owner: &Owner,
        _level: Settled,
    ) -> Result<(), StoreError> {
        self.clear_intent(channel, owner, IntentKind::Energize)
    }

    /// Only the host's successful completion of that image operation clears its intent.
    pub fn finish_image(&self, channel: &ChannelKey, owner: &Owner) -> Result<(), StoreError> {
        self.clear_intent(channel, owner, IntentKind::ImageChange)
    }

    pub fn survivors(&self) -> Result<Vec<Survivor>, StoreError> {
        let Data::Energize(entries, _) = load(&self.root, FileKind::Energize)? else {
            return Err(wrong_kind(&self.root, FileKind::Energize));
        };
        Ok(entries)
    }

    fn clear_intent(
        &self,
        channel: &ChannelKey,
        owner: &Owner,
        intent: IntentKind,
    ) -> Result<(), StoreError> {
        transaction(&self.root, FileKind::Energize, |data| {
            let Data::Energize(entries, _) = data else {
                return Err(wrong_kind(&self.root, FileKind::Energize));
            };
            if entries.iter().any(|entry| {
                entry.channel == *channel && entry.intent == intent && entry.owner != *owner
            }) {
                return Err(conflict(
                    &self.root,
                    FileKind::Energize,
                    Phrase::new(
                        "settlement does not match the intention owner",
                        "정리가 의도의 소유자와 맞지 않는다",
                    ),
                ));
            }
            entries.retain(|entry| entry.channel != *channel || entry.intent != intent);
            Ok(())
        })
    }
}

fn same_conformance(left: &ConformanceKey, right: &ConformanceKey) -> bool {
    left.pack == right.pack && left.version == right.version && left.driver == right.driver
}

/// Whether the recorded owner of a lock is gone for `requester`. Every recorded process must be
/// observed exactly once and gone. The engine that asks is alive by asking: a lock that the
/// same engine (same PID and creation stamp) recorded for one or more adapters that are all
/// gone is its own lock of an earlier session whose adapter end it could not confirm then
/// (FR-FNB-10), not another session's.
fn owner_gone(
    owner: &Owner,
    requester: &Owner,
    observations: &[ProcessObservation],
) -> Result<(), LockError> {
    // Only a lock with recorded adapters can show that its session ended; one without any
    // stays the engine's live lock.
    let own = owner.engine == requester.engine && !owner.adapters.is_empty();
    let engine = (!own).then_some(owner.engine);
    let required = engine
        .into_iter()
        .chain(owner.adapters.iter().map(|adapter| adapter.process));
    let mut alive = false;
    let mut unknown = false;
    for process in required {
        let mut matching = observations.iter().filter(|entry| entry.process == process);
        let first = matching.next();
        if matching.next().is_some() {
            return Err(LockError::LifeUnknown {
                owner: owner.clone(),
                observations: observations.to_vec(),
            });
        }
        match first.map(|entry| &entry.life) {
            Some(ProcessLife::Alive) => alive = true,
            Some(ProcessLife::Gone) => {}
            Some(ProcessLife::Unknown { .. }) | None => unknown = true,
        }
    }
    if alive {
        Err(LockError::Busy {
            owner: owner.clone(),
        })
    } else if unknown {
        Err(LockError::LifeUnknown {
            owner: owner.clone(),
            observations: observations.to_vec(),
        })
    } else {
        Ok(())
    }
}
