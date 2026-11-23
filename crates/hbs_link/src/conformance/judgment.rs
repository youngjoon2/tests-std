use super::{
    Capability, CapabilityLevel, CapabilityVerification, ConformanceKey, ConformanceReport,
    StepFailure, TypeCase, Vector, VectorResult, VectorStep, Verdict, builtin_vectors,
};
use crate::{LinkError, LinkErrorKind};
use hbs_schema::{Detail, Name, TypeName};

fn bad(detail: impl Into<String>) -> LinkError {
    LinkError {
        kind: LinkErrorKind::InvalidVector,
        loss: None,
        detail: detail.into(),
    }
}

fn same_id(left: &Vector, right: &Vector) -> bool {
    left.id == right.id && left.kind == right.kind && left.capability == right.capability
}

pub fn required_vectors(types: &[TypeCase], driver: &TypeName) -> Result<Vec<Vector>, LinkError> {
    if types.is_empty() {
        return Err(bad("no declared type to test"));
    }
    let mut required = Vec::new();
    for (index, kind) in types.iter().enumerate() {
        if types[..index].iter().any(|prior| prior.id == kind.id) {
            return Err(bad("duplicate declared type"));
        }
        let builtins = builtin_vectors(&kind.id)?;
        let declaration = builtins
            .iter()
            .find(|vector| vector.id.as_str() == "declared_base")
            .ok_or_else(|| bad("product declarations vector absent"))?
            .clone();
        required.extend(builtins.into_iter().filter(|vector| {
            vector
                .template
                .as_ref()
                .is_none_or(|template| template == driver)
        }));
        for (index, group) in kind.groups.iter().enumerate() {
            if kind.groups[..index].contains(group) {
                return Err(bad("duplicate provided group"));
            }
            let mut vector = declaration.clone();
            vector.id = Name::new("declared_group")
                .ok_or_else(|| bad("invalid product group vector id"))?;
            vector.capability = Capability::Group(group.clone());
            required.push(vector);
        }
    }
    if required.len() > super::MAX_VECTORS {
        return Err(bad("required vector bound"));
    }
    Ok(required)
}

pub(super) fn validate_required(key: &ConformanceKey, vectors: &[Vector]) -> Result<(), LinkError> {
    if vectors.is_empty() || vectors.len() > super::MAX_VECTORS {
        return Err(bad("empty or overlong required vector set"));
    }
    for (index, vector) in vectors.iter().enumerate() {
        if vector.steps.is_empty()
            || vector.steps.len() > super::MAX_VECTOR_STEPS
            || vectors[..index].iter().any(|prior| same_id(prior, vector))
        {
            return Err(bad("empty, overlong or duplicate required vector"));
        }
        if vector
            .template
            .as_ref()
            .is_some_and(|template| template != &key.driver)
        {
            return Err(bad("inapplicable template in required set"));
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
                return Err(bad(format!(
                    "missing or changed required vector {} for {}",
                    required.id.as_str(),
                    required.kind
                )));
            }
        }
        if matches!(vector.capability, Capability::Group(_))
            && !vector.steps.contains(&VectorStep::Declarations)
        {
            return Err(bad("group vector omits its declarations"));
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
            return Err(bad(
                "unknown, changed, duplicated or impossible execution result",
            ));
        }
        if result.failure.as_ref().is_some_and(|failure| {
            failure.vector != result.vector.id
                || failure.kind != result.vector.kind
                || failure.capability != result.vector.capability
                || failure.step >= result.vector.steps.len()
                || failure.step != result.completed_steps
        }) {
            return Err(bad("failure does not identify a step of its vector"));
        }
        if result.notes.iter().any(|note| {
            note.vector != result.vector.id
                || note.kind != result.vector.kind
                || note.step >= result.vector.steps.len()
        }) {
            return Err(bad("note does not identify a step of its vector"));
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
                    text: Some("required vector step has no completed observation".into()),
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
