//! Operator-entered scope held against the registry and normal opening, arming and guard rules.
use super::{BenchDriver, error};
use crate::{CliError, Install, loader::Registered};
use hbs_bench::{Bench, DutProfile, Limit, Role, RoleLimit, Wire, WireTarget};
use hbs_schema::{Name, Quantity, Spanned, TypeId, UnitTable, Value, ValueType};
use hbs_wire::{
    control as c,
    device::{ArgValue, Body},
};
use std::cmp::Ordering;

fn name(s: &str) -> Result<Name, CliError> {
    Name::new(s).ok_or_else(|| error(format!("수동 세션 식별자 오류 · {s}")))
}
fn quantity(raw: &ArgValue, units: &UnitTable) -> Result<Quantity, CliError> {
    let unit = raw
        .unit
        .as_deref()
        .and_then(|s| units.lookup(s))
        .ok_or_else(|| error("수동 세션 한계의 단위가 등록되지 않음"))?;
    let v =
        hbs_wire::device::arg_from_wire(raw, &ValueType::Quantity(unit.dimension.clone()), units)
            .map_err(|e| error(format!("수동 세션 한계 수량 오류 · {e:?}")))?;
    match v {
        Value::Quantity(q) => Ok(q),
        _ => Err(error("수동 세션 한계 수량 필요")),
    }
}
pub(super) fn bind(
    manual: &c::ManualBinding,
    bench: &mut Bench,
    dut: &mut DutProfile,
    registered: &Registered,
    install: &Install,
) -> Result<(), CliError> {
    let c::ManualTarget::Endpoint {
        device,
        endpoint,
        channel,
        limits,
    } = &manual.target
    else {
        return Err(error("수동 세션의 직접 선택 끝점 없음"));
    };
    let role = name(&manual.role)?;
    let endpoint = name(endpoint)?;
    let registry = &registered.snapshot.registry;
    let id = TypeId::parse(&manual.type_id).ok_or_else(|| error("수동 세션 타입 판 오류"))?;
    let kind = registry
        .type_by_id(&id)
        .ok_or_else(|| error("수동 세션 타입이 등록되지 않음"))?;
    if !matches!(registry.lookup(&id.name),hbs_catalog::TypeLookup::Found(selected) if selected.id==id)
    {
        return Err(error("선택한 타입 판과 현재 레지스트리가 다름"));
    }
    let device = bench
        .devices
        .iter()
        .find(|d| d.name.as_str() == device)
        .ok_or_else(|| error("직접 고른 장비가 벤치 파일에 없음"))?;
    let driver = BenchDriver::select(
        device,
        &registered.drivers,
        &registered.packs,
        registry,
        install,
    )?;
    if driver.declaration.id != id || !driver.driver.implements.contains(&id) {
        return Err(error("장비 드라이버가 선택한 타입 판을 제공하지 않음"));
    }
    if !kind.per_channel && endpoint.as_str() != channel {
        return Err(error("채널 없는 타입은 선택한 끝점 자체가 채널이어야 함"));
    }
    let wires = hbs_bench::wires_for(bench, &dut.name);
    if dut.roles.iter().any(|r| r.name == role) || wires.iter().any(|w| w.role == role) {
        return Err(error("수동 세션 역할이 기존 역할·배선과 겹침"));
    }
    if wires.iter().any(|w| {
        w.target.value.device == device.name
            && match w.target.value.rest.as_slice() {
                [] => true,
                [s] => s == endpoint.as_str() || s == channel,
                [e, c] => e == endpoint.as_str() && c == channel,
                _ => true,
            }
    }) {
        return Err(error("기존 배선의 끝점에 별도 한계를 적용할 수 없음"));
    }
    let raw = manual
        .encode()
        .map_err(|e| error(format!("수동 세션 입력 오류 · {e:?}")))?;
    let range = hbs_text::ByteRange {
        start: 0,
        end: raw.get().len(),
    };
    let mut bindings = Vec::new();
    for l in limits {
        let key = name(&l.kind)?;
        if !kind.limit_kinds.contains(&key) || bindings.iter().any(|b: &RoleLimit| b.kind == key) {
            return Err(error(format!(
                "타입에 없거나 중복된 한계 종류 · {}",
                l.kind
            )));
        }
        let limit = name(&format!("{}_{}", role.as_str(), key.as_str()))?;
        if dut.limits.iter().any(|l| l.name == limit) {
            return Err(error("수동 세션 한계 이름이 DUT 한계와 겹침"));
        }
        let max = quantity(&l.max, registry.units())?;
        let min = l
            .min
            .as_ref()
            .map(|v| quantity(v, registry.units()))
            .transpose()?;
        if min
            .as_ref()
            .is_some_and(|m| !matches!(m.compare(&max), Ok(Ordering::Less | Ordering::Equal)))
        {
            return Err(error("수동 세션 한계의 최소값과 최대값을 확인할 수 없음"));
        }
        let constrained = kind
            .verbs
            .iter()
            .flat_map(|v| &v.params)
            .chain(kind.readings.iter().flat_map(|r| &r.params))
            .filter(|p| p.limit.as_ref() == Some(&key));
        if constrained
            .into_iter()
            .any(|p| p.value_type != ValueType::Quantity(max.unit.dimension.clone()))
        {
            return Err(error("수동 세션 한계의 차원이 타입 선언과 다름"));
        }
        dut.limits.push(Limit {
            name: limit.clone(),
            min,
            max,
        });
        bindings.push(RoleLimit { kind: key, limit });
    }
    if !kind
        .limit_kinds
        .iter()
        .all(|key| bindings.iter().any(|b| &b.kind == key))
    {
        return Err(error("타입이 선언한 수동 세션 한계를 모두 입력해야 함"));
    }
    let safe = manual
        .safe_position
        .as_deref()
        .map(name)
        .transpose()?
        .map(|value| Spanned { value, range });
    dut.roles.push(Role {
        name: role.clone(),
        type_name: id.name,
        needs: Vec::new(),
        feeds: None,
        switches: None,
        limits: bindings,
        safe,
        flash_regions: Vec::new(),
        target: None,
    });
    let mut rest = vec![endpoint.as_str().to_owned()];
    if kind.per_channel {
        rest.push(channel.clone());
    }
    bench.wiring.push(Wire {
        role,
        target: Spanned {
            value: WireTarget {
                device: device.name.clone(),
                rest,
            },
            range,
        },
    });
    Ok(())
}
pub(super) fn scope_file(scope: &c::ManualBinding) -> Result<hbs_files::InputFile, CliError> {
    let bytes = scope
        .encode()
        .map_err(|e| error(format!("수동 세션 입력을 기록할 수 없음 · {e:?}")))?
        .get()
        .as_bytes()
        .to_vec();
    let digest = hbs_files::digest(&bytes);
    Ok(hbs_files::InputFile {
        path: "manual-session.json".into(),
        bytes,
        digest,
    })
}
