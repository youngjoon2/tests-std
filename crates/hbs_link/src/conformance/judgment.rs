use super::{
    Capability, CapabilityLevel, CapabilityVerification, ConformanceKey, ConformanceReport,
    StepFailure, TypeCase, Vector, VectorResult, VectorStep, Verdict, builtin_vectors,
};
use crate::{LinkError, LinkErrorKind};
use hbs_schema::{Detail, Name, TypeName};

fn bad(detail: String) -> LinkError {
    LinkError {
        kind: LinkErrorKind::InvalidVector,
        loss: None,
        detail,
    }
}

fn same_id(left: &Vector, right: &Vector) -> bool {
    left.id == right.id && left.kind == right.kind && left.capability == right.capability
}

pub fn required_vectors(types: &[TypeCase], driver: &TypeName) -> Result<Vec<Vector>, LinkError> {
    if types.is_empty() {
        return Err(bad(human!(
            "no declared type to test",
            "시험할 선언 타입이 없다"
        )));
    }
    let mut required = Vec::new();
    for (index, kind) in types.iter().enumerate() {
        if types[..index].iter().any(|prior| prior.id == kind.id) {
            return Err(bad(human!("duplicate declared type", "선언 타입이 겹쳤다")));
        }
        let builtins = builtin_vectors(&kind.id)?;
        let declaration = builtins
            .iter()
            .find(|vector| vector.id.as_str() == "declared_base")
            .ok_or_else(|| {
                bad(human!(
                    "product declarations vector absent",
                    "제품의 선언 벡터가 없다"
                ))
            })?
            .clone();
        required.extend(builtins.into_iter().filter(|vector| {
            vector
                .template
                .as_ref()
                .is_none_or(|template| template == driver)
        }));
        for (index, group) in kind.groups.iter().enumerate() {
            if kind.groups[..index].contains(group) {
                return Err(bad(human!(
                    "duplicate provided group",
                    "제공하는 그룹이 겹쳤다"
                )));
            }
            let mut vector = declaration.clone();
            vector.id = Name::new("declared_group").ok_or_else(|| {
                bad(human!(
                    "invalid product group vector id",
                    "제품의 그룹 벡터 id가 올바르지 않다"
                ))
            })?;
            vector.capability = Capability::Group(group.clone());
            required.push(vector);
        }
    }
    if required.len() > super::MAX_VECTORS {
        return Err(bad(human!(
            "required vector bound",
            "필수 벡터가 상한을 넘었다"
        )));
    }
    Ok(required)
}

pub(super) fn validate_required(key: &ConformanceKey, vectors: &[Vector]) -> Result<(), LinkError> {
    if vectors.is_empty() || vectors.len() > super::MAX_VECTORS {
        return Err(bad(human!(
            "empty or overlong required vector set",
            "필수 벡터 묶음이 비었거나 너무 길다"
        )));
    }
    for (index, vector) in vectors.iter().enumerate() {
        if vector.steps.is_empty()
            || vector.steps.len() > super::MAX_VECTOR_STEPS
            || vectors[..index].iter().any(|prior| same_id(prior, vector))
        {
            return Err(bad(human!(
                "empty, overlong or duplicate required vector",
                "필수 벡터가 비었거나 너무 길거나 겹쳤다"
            )));
        }
        if vector
            .template
            .as_ref()
            .is_some_and(|template| template != &key.driver)
        {
            return Err(bad(human!(
                "inapplicable template in required set",
                "필수 묶음에 이 드라이버에 맞지 않는 템플릿이 있다"
            )));
        }
        for required in builtin_vectors(&vector.kind)?
            .into_iter()
            .filter(|required| {
                required
                    .template
                    .as_ref()
                    .is_none_or(|template| template == &key.driver)
            })
        {
            if !vectors.contains(&required) {
                return Err(bad(human!(
                    "missing or changed required vector {} for {}",
                    "{1}의 필수 벡터 {0}가 없거나 바뀌었다",
                    required.id.as_str(),
                    required.kind
                )));
            }
        }
        if matches!(vector.capability, Capability::Group(_))
            && !vector.steps.contains(&VectorStep::Declarations)
        {
            return Err(bad(human!(
                "group vector omits its declarations",
                "그룹 벡터에 그 선언 단계가 없다"
            )));
        }
    }
    Ok(())
}

pub fn judge(
    key: ConformanceKey,
    vectors: &[Vector],
    results: Vec<VectorResult>,
) -> Result<ConformanceReport, LinkError> {
    validate_required(&key, vectors)?;
    for (index, result) in results.iter().enumerate() {
        if !vectors.contains(&result.vector)
            || results[..index]
                .iter()
                .any(|prior| same_id(&prior.vector, &result.vector))
            || result.completed_steps > result.vector.steps.len()
        {
            return Err(bad(human!(
                "unknown, changed, duplicated or impossible execution result",
                "모르거나 바뀌었거나 겹쳤거나 있을 수 없는 실행 결과다"
            )));
        }
        if result.failure.as_ref().is_some_and(|failure| {
            failure.vector != result.vector.id
                || failure.kind != result.vector.kind
                || failure.capability != result.vector.capability
                || failure.step >= result.vector.steps.len()
                || failure.step != result.completed_steps
        }) {
            return Err(bad(human!(
                "failure does not identify a step of its vector",
                "실패가 그 벡터의 단계를 가리키지 않는다"
            )));
        }
        if result.notes.iter().any(|note| {
            note.vector != result.vector.id
                || note.kind != result.vector.kind
                || note.step >= result.vector.steps.len()
        }) {
            return Err(bad(human!(
                "note does not identify a step of its vector",
                "노트가 그 벡터의 단계를 가리키지 않는다"
            )));
        }
    }
    let mut failures = Vec::new();
    let mut capabilities: Vec<CapabilityVerification> = Vec::new();
    for vector in vectors {
        let result = results
            .iter()
            .find(|result| same_id(&result.vector, vector));
        let failure = match result {
            Some(result) if result.failure.is_some() => result.failure.clone(),
            Some(result) if result.completed_steps == vector.steps.len() => None,
            partial => Some(StepFailure {
                vector: vector.id.clone(),
                kind: vector.kind.clone(),
                capability: vector.capability.clone(),
                step: partial.map_or(0, |result| result.completed_steps),
                detail: Detail {
                    kind: "not_executed".into(),
                    text: Some(human!(
                        "required vector step has no completed observation",
                        "필수 벡터의 단계에 끝난 관찰이 없다"
                    )),
                },
                sent: Vec::new(),
                received: Vec::new(),
            }),
        };
        let passed = failure.is_none();
        if let Some(failure) = failure {
            failures.push(failure);
        }
        if let Some(capability) = capabilities
            .iter_mut()
            .find(|entry| entry.capability == vector.capability)
        {
            if !passed {
                capability.level = CapabilityLevel::Declared;
            }
        } else {
            capabilities.push(CapabilityVerification {
                capability: vector.capability.clone(),
                level: if passed {
                    CapabilityLevel::SelfSimulated
                } else {
                    CapabilityLevel::Declared
                },
            });
        }
    }
    Ok(ConformanceReport {
        key,
        verdict: if failures.is_empty() {
            Verdict::Passed
        } else {
            Verdict::Failed
        },
        capabilities,
        failures,
        notes: results
            .into_iter()
            .flat_map(|result| result.notes)
            .collect(),
    })
}
