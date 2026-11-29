use super::{ConformanceRequest, TwinInputKind, peer::Peer, required_vectors, select_parameters};
use crate::{LinkError, LinkErrorKind};

pub(super) fn validate(request: &ConformanceRequest) -> Result<(), LinkError> {
    super::judgment::validate_required(&request.key, &request.vectors)?;
    let bad = |detail: String| LinkError {
        kind: LinkErrorKind::InvalidVector,
        loss: None,
        detail,
    };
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
    let settings = select_parameters(&request.declarations.settings, &request.declarations.units)
        .map_err(bad)?;
    let reports = super::reports::Layouts::read(&request.descriptor, &settings).map_err(bad)?;
    Peer::new(&request.descriptor, reports).map_err(bad)?;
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
    select_parameters(&request.declarations.settings, &request.declarations.units).map_err(bad)?;
    select_parameters(&request.declarations.target, &request.declarations.units).map_err(bad)?;
    let channels = request
        .descriptor
        .channels
        .as_ref()
        .map_or(1, |channels| channels.count.value as usize);
    for kind in &request.declarations.types {
        if kind.per_channel != request.descriptor.channels.is_some()
            || kind.twin_roles.len() != channels
        {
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
        for params in kind
            .verbs
            .iter()
            .filter(|member| {
                member
                    .group
                    .as_ref()
                    .is_none_or(|group| kind.groups.contains(group))
            })
            .map(|member| &member.params)
            .chain(
                kind.readings
                    .iter()
                    .filter(|member| {
                        member
                            .group
                            .as_ref()
                            .is_none_or(|group| kind.groups.contains(group))
                    })
                    .map(|member| &member.params),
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
                    .map(|member| &member.params),
            )
        {
            select_parameters(params, &request.declarations.units).map_err(bad)?;
        }
    }
    Ok(())
}
