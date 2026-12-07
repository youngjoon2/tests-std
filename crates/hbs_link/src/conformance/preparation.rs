use super::{
    ConformanceRequest, RspTarget, TestPeer, TwinInputKind, TypeCase, peer::Peer, required_vectors,
    select_parameters,
};
use crate::conformance::Said;
use crate::{LinkError, LinkErrorKind};

/// The RSP virtual target answers `debugger@1` alone (`conformance.md`).
const DEBUGGER: &str = "debugger@1";

/// The host's binding rules of an RSP virtual target checked again before anything runs
/// (`hbs_bench.md` 36.3, `hbs_link.md`): one `debugger@1` type case, an order of its provided
/// verbs that names each of them, a prime for each safe position with a verb and no other,
/// given open inputs of declared keys. A refusal of the run's preparation, not of a vector.
fn rsp(target: &RspTarget, request: &ConformanceRequest) -> Result<(), Said> {
    let [kind] = request.declarations.types.as_slice() else {
        return Err(human!(
            "an RSP virtual target answers one debugger@1 type case",
            "RSP 가상 타깃은 debugger@1 타입 사례 하나에 답한다"
        ));
    };
    if kind.id.to_string() != DEBUGGER || kind.per_channel {
        return Err(human!(
            "an RSP virtual target answers debugger@1 alone, not {}",
            "RSP 가상 타깃은 debugger@1에만 답한다. {}가 아니다",
            kind.id
        ));
    }
    let provided = |kind: &TypeCase| {
        kind.verbs
            .iter()
            .filter(|verb| {
                verb.group
                    .as_ref()
                    .is_none_or(|group| kind.groups.contains(group))
            })
            .map(|verb| verb.name.clone())
            .collect::<Vec<_>>()
    };
    let verbs = provided(kind);
    let order = &target.peer.order;
    let names = order
        .declarations
        .iter()
        .chain(order.prime.iter().flat_map(|(_, names)| names));
    for name in names {
        if !verbs.contains(&name.value) {
            return Err(human!(
                "the RSP order names {}, which is not a provided verb",
                "RSP 차례가 제공 동작이 아닌 {}를 부른다",
                name.value.as_str()
            ));
        }
    }
    if let Some(verb) = verbs
        .iter()
        .find(|verb| !order.declarations.iter().any(|name| &name.value == *verb))
    {
        return Err(human!(
            "the RSP order leaves out the provided verb {}",
            "RSP 차례에 제공 동작 {}가 빠졌다",
            verb.as_str()
        ));
    }
    let positions = kind
        .safe
        .iter()
        .filter(|safe| safe.verb.is_some())
        .map(|safe| safe.position.clone())
        .collect::<Vec<_>>();
    if positions.len() != order.prime.len()
        || positions.iter().any(|position| {
            !order
                .prime
                .iter()
                .any(|(key, _)| Some(&key.value) == position.as_ref())
        })
    {
        return Err(human!(
            "the RSP prime does not name each safe position with a verb exactly",
            "RSP prime이 동작 있는 안전 위치를 정확히 하나씩 부르지 않는다"
        ));
    }
    for (name, params) in target
        .settings
        .iter()
        .map(|(name, _)| (name, &request.declarations.settings))
        .chain(
            target
                .target
                .iter()
                .map(|(name, _)| (name, &request.declarations.target)),
        )
    {
        if !params.iter().any(|param| &param.name == name) {
            return Err(human!(
                "the given open input {} is not declared",
                "적합성 열기 입력 {}가 선언되지 않았다",
                name.as_str()
            ));
        }
    }
    Ok(())
}

pub(super) fn validate(request: &ConformanceRequest) -> Result<(), LinkError> {
    super::judgment::validate_required(&request.key, &request.vectors)?;
    let refused = |kind, detail: Said| LinkError {
        kind,
        loss: None,
        detail: detail.text(crate::text::language()).to_owned(),
    };
    let bad = |detail| refused(LinkErrorKind::InvalidVector, detail);
    let expected = required_vectors(&request.declarations.types, &request.key.driver)?;
    if expected
        .iter()
        .any(|vector| !request.vectors.contains(vector))
        || request.vectors.len() > super::MAX_VECTORS
        || request.vectors.iter().any(|vector| {
            !request.declarations.types.iter().any(|kind| {
                kind.id == vector.kind
                    && match &vector.capability {
                        super::Capability::Group(group) => kind.groups.contains(group),
                        _ => true,
                    }
            })
        })
    {
        return Err(bad(human!(
            "request must contain every exact required vector for its declared types and groups",
            "요청에는 선언한 타입과 그룹의 필수 벡터가 모두 그대로 있어야 한다"
        )));
    }
    if !request.executable.is_absolute()
        || !request.pack_dir.is_absolute()
        || !request.declarations.twin.executable.is_absolute()
    {
        return Err(bad(human!(
            "conformance programs and pack directory must be explicit absolute paths",
            "적합성의 프로그램과 팩 폴더는 명시한 절대 경로여야 한다"
        )));
    }
    if let super::DriverProgram::Descriptor(file) = &request.program
        && (file.is_empty()
            || file.contains([char::from(92), ':'])
            || file.split('/').any(|part| matches!(part, "" | "." | "..")))
    {
        return Err(bad(human!(
            "descriptor file must be manifest-relative",
            "기술 파일은 매니페스트에서 본 상대 경로여야 한다"
        )));
    }
    let channels = match &request.peer {
        TestPeer::Descriptor(descriptor) => {
            let settings =
                select_parameters(&request.declarations.settings, &request.declarations.units)
                    .map_err(bad)?;
            let reports = super::reports::Layouts::read(descriptor, &settings).map_err(bad)?;
            Peer::new(descriptor, reports).map_err(bad)?;
            descriptor.channels.as_ref()
        }
        TestPeer::Rsp(target) => {
            rsp(target, request).map_err(|detail| refused(LinkErrorKind::NotAllowed, detail))?;
            None
        }
    };
    let inputs = &request.declarations.twin.inputs;
    if inputs.is_empty()
        || !inputs.iter().any(|input| input.kind == TwinInputKind::Type)
        || !inputs.iter().any(|input| input.kind == TwinInputKind::Dut)
        || inputs.iter().any(|input| !input.path.is_absolute())
    {
        return Err(bad(human!(
            "independent twin needs explicit hashed type/profile inputs",
            "독립 쌍둥이에는 해시를 붙여 명시한 타입·프로필 입력이 필요하다"
        )));
    }
    let given = match &request.peer {
        TestPeer::Rsp(target) => Some(target),
        TestPeer::Descriptor(_) => None,
    };
    // The RSP virtual target's given values come first; the runner checks them at the open
    // (`runner::rsp::given_first`) and selects the rest.
    if given.is_none() {
        select_parameters(&request.declarations.settings, &request.declarations.units)
            .map_err(bad)?;
        select_parameters(&request.declarations.target, &request.declarations.units)
            .map_err(bad)?;
    }
    let declared_channels = channels.is_some();
    let channels = channels.map_or(1, |channels| channels.count.value as usize);
    for kind in &request.declarations.types {
        if kind.per_channel != declared_channels || kind.twin_roles.len() != channels {
            return Err(bad(human!(
                "{}: channel declarations or independent twin roles differ",
                "{}: 채널 선언이나 독립 쌍둥이의 역할이 다르다",
                kind.id
            )));
        }
        for (index, role) in kind.twin_roles.iter().enumerate() {
            if kind.twin_roles[..index].contains(role) {
                return Err(bad(human!(
                    "duplicate independent twin role",
                    "독립 쌍둥이의 역할이 겹쳤다"
                )));
            }
        }
        for safe in &kind.safe {
            let Some(safe_verb) = &safe.verb else {
                continue;
            };
            if !kind.verbs.iter().any(|verb| {
                &verb.name == safe_verb
                    && verb
                        .group
                        .as_ref()
                        .is_none_or(|group| kind.groups.contains(group))
            }) {
                return Err(bad(human!(
                    "safe position has no provided declared verb",
                    "안전 위치에 제공하는 선언 동작이 없다"
                )));
            }
        }
        for (member, params) in kind
            .verbs
            .iter()
            .filter(|member| {
                member
                    .group
                    .as_ref()
                    .is_none_or(|group| kind.groups.contains(group))
            })
            .map(|member| (&member.name, &member.params))
            .chain(
                kind.readings
                    .iter()
                    .filter(|member| {
                        member
                            .group
                            .as_ref()
                            .is_none_or(|group| kind.groups.contains(group))
                    })
                    .map(|member| (&member.name, &member.params)),
            )
            .chain(
                kind.streams
                    .iter()
                    .filter(|member| {
                        member
                            .group
                            .as_ref()
                            .is_none_or(|group| kind.groups.contains(group))
                    })
                    .map(|member| (&member.name, &member.params)),
            )
        {
            // A parameter the RSP virtual target gives needs no selection.
            let left = params
                .iter()
                .filter(|param| {
                    given.is_none_or(|target| {
                        !target
                            .inputs
                            .iter()
                            .any(|input| &input.member == member && input.parameter == param.name)
                    })
                })
                .cloned()
                .collect::<Vec<_>>();
            select_parameters(&left, &request.declarations.units).map_err(bad)?;
        }
    }
    Ok(())
}
