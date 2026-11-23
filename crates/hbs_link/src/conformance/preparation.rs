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
        return Err(bad(
            "request must contain every exact required vector for its declared types and groups"
                .into(),
        ));
    }
    if !request.executable.is_absolute()
        || !request.pack_dir.is_absolute()
        || !request.declarations.twin.executable.is_absolute()
    {
        return Err(bad(
            "conformance programs and pack directory must be explicit absolute paths".into(),
        ));
    }
    if request.descriptor_file.is_empty()
        || request.descriptor_file.contains(['\\', ':'])
        || request
            .descriptor_file
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(bad("descriptor file must be manifest-relative".into()));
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
        return Err(bad(
            "independent twin needs explicit hashed type/profile inputs".into(),
        ));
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
            return Err(bad(format!(
                "{}: channel declarations or independent twin roles differ",
                kind.id
            )));
        }
        for (index, role) in kind.twin_roles.iter().enumerate() {
            if kind.twin_roles[..index].contains(role) {
                return Err(bad("duplicate independent twin role".into()));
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
                return Err(bad("safe position has no provided declared verb".into()));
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
