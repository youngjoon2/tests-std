# 명령 지식 접점 제안 — hbs_catalog

- 상태: 기존 접점 5에 대한 T034 r1 추가 제안. 공급자가 해석한 대기 성격을 받는 항목을 더한다. 기존 조회·검색·분류·역할·증거 종류·원문·근거 ID의 계약은 유지한다. 이번 추가는 리뷰·병합 전에는 확정이 아니다.
- 범위: 호출자가 메모리로 넘긴 명령 지식의 불변 스냅샷, 이름·alias 조회와 검색. 일반 의존성 0개.
- 근거: 문서 01 §5 L60~L66, §7 L96~L99; 문서 02 §1 L18·L29; 문서 03 §3 L51, §5 L66~L68; 문서 04 §1 L18~L20; `interfaces.md` 4.5.

## 1. 보장과 구현 범위

`interfaces.md` 4.5의 모든 항목을 아래와 같이 제공한다. 실제 hilbench 조회·API·HW 검증은 하지 않았다.

| 보장 | 상태와 근거 |
|---|---|
| 불변 스냅샷, 실행기·catalog·KB 버전 식별 | **이번에 테스트로 보임.** `Catalog::new`가 입력을 소유하고 공유 참조만 반환한다. 버전 셋을 독립적으로 보존하고 없는 버전은 `NotProvided`다. `snapshot_owns_input_and_versions_without_inventing_compatibility`. |
| 대소문자를 무시하는 이름·alias 조회 | **이번에 테스트로 보임.** HC-188에 따라 ASCII만 무시한다. 모호/유일/없음과 원래 철자, 일치한 이름·alias를 반환한다. `lookup_preserves_original_name_alias_and_evidence`, `collisions_return_every_record_without_choosing_a_winner`, `ascii_policy_does_not_fold_non_ascii_or_normalize_unicode`. |
| 항목마다 알려짐 / 제공 안 됨 / 미검증 | **이번에 테스트로 보임.** `Knowledge<T>`와 `status()`로 값의 제공과 검증을 구분한다. 빈 목록도 값이다. lifecycle 세 항목도 독립적이다. `every_field_preserves_known_missing_and_unverified_separately`. |
| 공급자가 해석한 역할과 증거 종류 | **가짜 메모리 입력으로 테스트함.** `Command.roles`, `Command.evidence_kind`를 그대로 보존한다. `roles_and_evidence_preserve_each_status_in_name_alias_lookup_and_search`. 실제 응답에서 읽어 채우는 것은 **연동 미검증**이며 `hbs_hilbench`의 후속 작업이다. |
| 공급자가 해석한 대기 성격과 최대 대기 키 | **가짜 메모리 입력으로 테스트함.** `Command.wait_behavior`의 값·상태·근거를 정확 조회와 검색에서 보존한다. `wait_variants_preserve_status_and_evidence_in_name_alias_lookup_and_search`. HC-213의 공급 가정은 **연동 미검증**이며 현재 hilbench 응답에는 정보가 없어 실제 연결에서는 `NotProvided`다. |
| KB 원문·출처, 일부와 전체 구분 | **이번에 테스트로 보임.** 문자열을 그대로 보존하고 카드별 `coverage`를 노출한다. 완독 미확인도 표현한다. `kb_body_sources_and_completion_are_independent`. 실제 이어 읽기 호출은 **다음 작업**(`hbs_hilbench`). |
| 값 타입·단위·조건부 입력을 지어내지 않음 | **이번에 테스트로 보임.** 허용 키 목록과 KB 원문만 보존한다. 타입 schema를 제공하는 API가 없다. `no_semantic_inference_or_metadata_normalization` 및 공개 표면 검토. |
| 조회·검색에 IO·hilbench JSON 형식 없음 | **이번에 테스트로 보임.** 외부 의존 없이 메모리 입력만 사용한다. 공개 API 테스트·생성 입력 테스트, gate 의존 검사, 소스 검토. JSON 해석·조회 실패 처리는 **다음 작업**(`hbs_hilbench`와 모델 계층). |

CAT-2의 목적 검색, CAT-3의 필수 Params·형식 해석과 UI 표시, CAT-4의 관련 Expect 추출, CAT-6의 capabilities 기반 조작 활성화는 이번 범위가 아니다. 버전 간 호환 또는 일치의 의미도 문서가 정하지 않아 판정하지 않는다.

## 2. 공개 표면과 값의 상태

| 타입·함수 | 호출자 계약 |
|---|---|
| `Catalog::new(Versions, Vec<Command>)` | 이미 해석된 메모리 값을 소유한다. 원래 순서·철자·중복·빈 문자열을 보존한다. 필수 wire 필드 유효성 검사는 하지 않는다. |
| `versions()`, `commands()` | 공유 참조만 준다. 수정 API나 내부 가변 상태가 없다. 입력을 복제해 새 Catalog를 만들 수 있다. |
| `Versions` | `runner`, `catalog`, `kb` 각각 `Knowledge<String>`. 버전은 opaque 식별자다. |
| `Command::new(name, name_evidence)` | 이름과 그 검증 근거만 받는다. 나머지 필드는 모두 `NotProvided`. public 필드로 입력을 구성한 다음 Catalog에 넘긴다. |
| `Command` | 이름, 이름 근거, alias, 허용 Params 키, lifecycle, effect, 분류, 역할 목록, 증거 종류, 대기 성격, KB 카드 목록. Catalog 안에서는 읽기 전용이다. |
| `Lifecycle` | `role`, `family`, `context_param`이 각각 `Knowledge<String>`. 원문 값 집합을 정하지 않는다. |
| `CommandKind` | 호출자가 해석해 준 내부 의미 `Action / Expect / Wait / Other(String)`. hilbench enum을 정의한 것이 아니다. 모르는 원문 분류는 `Other`로 보존한다. |
| `Command.roles` | `Knowledge<Vec<CommandRole>>`. 공급한 역할 목록의 순서·중복을 보존한다. 목록 전체의 상태와 근거가 각 역할에 적용된다. 기본값 `NotProvided`. |
| `CommandRole` | `ResourceStart / ResourceStop / ContextDefinition / ContextReference / Other(String)`. 2.1절의 내부 의미이며 hilbench `role`의 wire 값 집합이 아니다. |
| `Command.evidence_kind` | `Knowledge<EvidenceKind>`. 기본값 `NotProvided`. 분류·역할·원문 문자열과 독립적으로 공급한다. |
| `EvidenceKind` | `ReceptionWindow / StateCapture / StoredResult / Other(String)`. 증거의 의미상 종류이며 검증 근거인 `Evidence`와 다르다. |
| `Command.wait_behavior` | `Knowledge<WaitBehavior>`. 기본값 `NotProvided`. 분류와 독립적으로 공급하며 값·상태·근거를 수정하지 않는다. |
| `WaitBehavior` | `Direct / Conditional { timeout_param: String } / Other(String)`. 조건 대기의 키 이름과 모르는 원문을 그대로 보존한다. 2.3절의 내부 의미이며 hilbench wire 값 집합이 아니다. |
| `KbCard` | `id`, 원문 `body`, 출처 목록 `sources`, `coverage`. id·출처·완독 상태도 제공 여부와 근거를 별도로 가진다. |
| `Knowledge<T>` | `NotProvided` 또는 `Provided { value, evidence }`. `value()`는 미검증 값도 반환하므로 검증 상태를 무시하면 안 된다. |
| `Knowledge::status()` | `Known / NotProvided / Unverified`. `Known`은 호출자가 확인 근거를 가진 값이다. 빈 값 여부가 아니다. |
| `Evidence` | `Confirmed` 또는 `Unverified(UnverifiedBasis)`. `UnverifiedBasis`는 첫 HC ID 하나와 추가 ID 목록을 받아 비어 있을 수 없다. `contracts()`로 모두 조회한다. |
| `ContractId::new(impl Into<String>)` | `Result<ContractId, InvalidContractId>`. 가정 대장의 어느 행이든 담을 수 있는 식별자. 형식만 검사하며 행의 존재·상태는 판정하지 않는다. wire key가 아니다. |
| `ContractId::as_str(&self)` | 공급한 ID를 그대로 빌려 준다. 타입은 `Clone`이며 `Copy`가 아니다. `UnverifiedBasis::contracts()`는 `&ContractId`를 입력 순서대로 반환한다. 중복도 보존한다. |
| `InvalidContractId::as_str(&self)` | 거절된 입력 원문. `Display`와 `std::error::Error`를 구현한다. 실패를 누락이나 확인됨으로 바꾸지 말고 공급자 오류로 처리한다. |

ID의 허용 문법은 문자열 전체가 `HC-` 다음에 **ASCII 숫자 3개 이상**인 경우다(`HC-[0-9]{3,}`). `HC-004`, `HC-188`, `HC-1000`, `HC-0004`, `HC-000`은 형식상 허용한다. 번호를 정수로 바꾸지 않으므로 숫자 자릿수·번호 상한은 없고 선행 0을 제거하지 않는다. `HC-004`와 `HC-0004`는 다른 식별자다. 이는 대장에 그 행이 있다는 뜻이 아니다. 소문자 접두사, 3자리 미만, 공백·개행·제어 문자, 부호, ASCII 밖의 숫자 등은 모두 오류다. trim, 대소문자 변환, 부분 수용, 조용한 폐기는 하지 않는다. 성공과 오류 모두 입력 글자를 그대로 조회할 수 있다. 실제로 사용한 행과 그 검증 상태를 선택하는 것은 공급자의 책임이며, 이 순수 모듈은 대장 파일을 읽지 않는다.

`Knowledge::known(value)`는 호출자의 명시적 주장이다. 이 모듈이 확인이나 승격을 수행하지 않는다. 실제 hilbench에서 얻은 값의 근거 중 하나라도 미확인이라면 `Knowledge::unverified(value, id)` 또는 여러 ID를 가진 `Provided`를 구성한다(`assumed-contract.md` 16·17절). 인계 문서에 명시된 계약도 실제 확인 전에는 미검증이다. fixture의 값은 모두 가짜다. 기존 `fixtures/catalog.rs`의 제공 값에는 미검증 근거가 붙는다. T016의 `fixtures/roles.rs`는 상태 구분을 시험하기 위해 `Known`도 공급하며, 실제 hilbench 확인을 주장하지 않는다.

여러 근거를 전달하는 예:

```rust
use hbs_catalog::{ContractId, Evidence, InvalidContractId, Knowledge, UnverifiedBasis};

fn supplied_empty_keys() -> Result<Knowledge<Vec<String>>, InvalidContractId> {
    Ok(Knowledge::Provided {
        value: Vec::new(),
        evidence: Evidence::Unverified(UnverifiedBasis::new(
            ContractId::new("HC-159")?,
            vec![ContractId::new("HC-160")?, ContractId::new("HC-009")?],
        )),
    })
}
```

분류의 `NotProvided`는 UI·실행 계획에서 **미확정**으로 표시해야 한다. 제공 안 됨은 부재 상태이고 미확정은 그 부재 때문에 의미를 결정할 수 없다는 뜻이다. `Other` 역시 Action/Expect/Wait 가운데 하나로 간주하면 안 된다. 이름·alias 접두사, lifecycle role, KB 본문에서 임의로 분류를 추출하지 않는다(문서 03 §3 L51, HC-059·HC-154).

KB 완독은 `coverage.value()`의 `Complete / Partial / None`으로 구분한다. `None`은 모름이다. `Partial`은 호출자가 이어 읽을 것이 남았음을 관찰했다는 뜻이며 이 모듈은 이어 읽기 토큰을 보관하거나 해석하지 않는다. 본문이 있어도 `Complete`가 아닐 수 있고, `Complete`라는 주장도 별도의 검증 근거를 가진다. `sources`는 원문 문자열 목록일 뿐 파일 경로나 열기 요청이 아니다(문서 01 §5 L62~L63, HC-012·HC-161).

### 2.1 역할과 증거 종류의 의미·근거

아래 갈래는 인계 문서에 있는 의미를 표현한다. 특정 명령에 어느 갈래를 줄지는 공급자가 정한다. 이 모듈은 명령 이름, alias, 허용 키, lifecycle의 `role`·`family`·`context_param`, effect, 분류, KB 본문을 검사해 새 항목을 채우거나 고쳐 쓰지 않는다. 원래 세 lifecycle 문자열은 새 필드와 함께 독립적으로 보존한다.

| 내부 갈래 | 의미와 근거 |
|---|---|
| `CommandRole::ResourceStart` | 지속 자원을 시작함. 문서 03 §2 L32·L37, §5 L68~L69. HC-068·HC-070. |
| `CommandRole::ResourceStop` | 지속 자원을 끝냄. 문서 03 §2 L37, §5 L68~L69. HC-068·HC-070. |
| `CommandRole::ContextDefinition` | context 값을 정의함. 문서 02 §3 L52·L60. 지속성은 같은 절 L59(HC-071)에 별도로 명시되어 있다. |
| `CommandRole::ContextReference` | context 값을 참조함. 문서 02 §3 L53·L60. 지속성은 같은 절 L59(HC-071)에 별도로 명시되어 있다. |
| `EvidenceKind::ReceptionWindow` | 슬롯 시작부터 윈도우 끝까지의 수신 프레임을 증거로 사용함. 문서 03 §4 L55~L56, §2 L36. HC-060·HC-061. |
| `EvidenceKind::StateCapture` | 끝 부근에 확보한 상태값을 증거로 사용함. 문서 03 §4 L57~L58, §2 L36. HC-062·HC-063. 정확한 확보 ms나 판정 완료 시각을 정하지 않는다. |
| `EvidenceKind::StoredResult` | 저장 출력·덤프를 검사함. 문서 03 §4 L59, §2 L36. HC-064. 수신 구간으로 바꾸지 않는다. |
| 두 타입의 `Other(String)` | 문서에 새로운 동작 갈래를 추가한 것이 아니라 뜻을 확정할 수 없는 공급 원문의 보관 통로다. 문서 03 §4 L60의 카드별 예외도 확인된 의미가 없으면 여기에 두거나 미제공으로 남긴다. 원문은 한글·BMP 밖 문자·공백·개행·빈 문자열까지 그대로다. |

문서 01~05는 한 명령의 역할이 배타적인지, 몇 개까지인지 정하지 않는다. 문서 03 §2 L37~L38와 문서 02 §3 L52~L60은 자원·context 동작을 설명하지만 배타 규칙을 주지 않는다. 따라서 **복수 역할을 막지 않고 목록으로 받는다**. 이는 실제 명령이 특정 조합을 갖는다는 확인이 아니다. 목록은 실행 순서나 완전한 역할 목록이라는 보장도 아니다. 제공한 순서·중복을 유지하며, 각 역할의 근거가 다르면 공급자는 사용한 모든 근거를 목록의 `UnverifiedBasis`에 함께 넣는다. 하나라도 미확인이면 목록 전체가 미검증이다. 확인되지 않은 일부 역할을 `Known` 목록으로 승격하지 않는다.

`NotProvided`는 역할·증거를 모른다는 뜻이다. 역할 목록 미제공을 "자원 명령이 아님"이나 "context를 안 씀"으로 읽지 않는다. 명시적으로 제공한 빈 역할 목록은 미제공과 구별하지만 공급 범위를 넘어 부재를 증명하지 않는다. 증거 종류는 공급자가 하나의 의미로 표현할 수 있을 때 받는다. 여러 의미가 섞여 어느 갈래인지 정할 수 없으면 하나를 임의로 고르지 않고 원문 `Other` 또는 `NotProvided`로 전달한다. `Other`와 검증 상태는 독립적이다. `Known(Other(...))`도 세부 의미가 알려진 갈래로 바뀌지 않는다.

### 2.2 공급과 조회 예

아래는 가짜 메모리 입력이다. HC-068·HC-070은 lifecycle·지속 자원, HC-071은 context의 TC 경계 지속성, HC-062는 상태 확보에 관한 근거다. context 정의·참조 자체는 문서 02 §3 L52~L53·L60을 근거로 하며, HC-071이 그 역할 매핑을 정의하는 것은 아니다. 이 ID들은 실제 응답에서 읽는 필드·값·매핑을 확인했다는 뜻이 아니다. 실제 공급자는 사용한 조회 경로와 새 매핑 가정의 근거도 함께 전달해야 한다(4·5절). 미검증 역할 목록과 증거 종류는 기존 `Knowledge`를 사용하므로 `UnverifiedBasis`의 필수 첫 ID를 빼고 만들 수 없다.

```rust
use hbs_catalog::{Command, CommandRole, ContractId, Evidence, EvidenceKind,
    InvalidContractId, Knowledge, UnverifiedBasis};

fn supplied_semantics() -> Result<Command, InvalidContractId> {
    let mut command = Command::new("FakeSemanticExample", Evidence::Confirmed);
    command.roles = Knowledge::Provided {
        value: vec![CommandRole::ResourceStart, CommandRole::ContextReference],
        evidence: Evidence::Unverified(UnverifiedBasis::new(
            ContractId::new("HC-068")?,
            vec![ContractId::new("HC-070")?, ContractId::new("HC-071")?],
        )),
    };
    command.evidence_kind = Knowledge::unverified(
        EvidenceKind::StateCapture, ContractId::new("HC-062")?,
    );
    Ok(command)
}
```

구성한 `Command`를 기존 `Catalog::new`에 넘긴다. 정확 조회와 검색 모두 `CommandMatch.command.roles`와 `.evidence_kind`에서 같은 값·상태·근거를 읽는다. `value()`만 읽고 `status()`·`evidence()`를 버리지 않는다. 값이 있어도 미검증일 수 있다. 실제 API/HW 결과나 start/stop의 확정 연결로 표시해서는 안 된다.

### 2.3 대기 성격의 의미·근거와 공급

대기 성격은 `CommandKind`와 **독립된 항목**이다(HC-213). 기존 `CommandKind::Wait`의 직접 대기 의미는 그대로다(`hbs_plan.md` 6절). 이 모듈은 이름, alias, 허용 키, lifecycle, effect, 분류, 역할, 증거 종류, KB 본문으로 대기 성격을 채우거나 고치지 않는다. 반대로 대기 성격으로 분류나 원문 항목을 고치지도 않는다. `CommandKind::Wait`와 조건 대기를 함께 받은 경우도 원래 값·상태·근거를 유지한다. 불일치의 판단과 시간 계산은 후속 실행 모델(T035)의 책임이다.

| 내부 갈래 | 의미와 근거 |
|---|---|
| `WaitBehavior::Direct` | 해당 행에서 직접 기다리는 의미. 문서 03 §3 L42~L48, HC-051~HC-056. 직접 대기값과 공유 cycle은 별개이며 이 항목은 시간값이나 합성 결과를 담지 않는다. |
| `WaitBehavior::Conditional { timeout_param }` | 최대 timeout과 실제 조건 충족 시점을 구분하는 조건 대기. 문서 03 §3 L49~L50, HC-057·HC-058. `timeout_param`은 공급자가 가리킨 최대 대기 시간이 실린 **행의 Params 키 이름**이다(HC-213의 가정). timeout 자체나 실제 대기 시간이 아니다. |
| `WaitBehavior::Other(String)` | 뜻을 확정할 수 없는 공급 원문의 보관 통로. 새 동작을 정의하지 않는다. 문서 03 §3 L51(HC-059)의 이름 추론 금지를 따른다. 원문을 가진 상태도 `Known` 또는 미검증일 수 있으며, 그 상태가 원문의 세부 뜻을 확정하지 않는다. |

`Conditional.timeout_param`과 `Other` 문자열은 빈 문자열·한글·BMP 밖 문자·공백·개행·제어 문자까지 그대로 보존한다. 키를 trim하거나 대소문자를 바꾸지 않으며 `allowed_params` 포함 여부로 거절·수정하지 않는다. 포함 여부를 판정하는 별도 API도 추가하지 않는다. 호출자는 원래 허용 키 목록과 그 상태·근거를 따로 조회할 수 있지만, 키 목록이 없거나 다르다고 대기 성격을 고쳐 쓰면 안 된다.

timeout 필수 여부, cycle 기여와 공유 창의 합성, Action 순서상 위치, timeout에 닿았을 때의 동작은 이 항목에 없다. 문서 03 §3 L50의 명령 하나에 대한 설명을 모든 조건 대기로 넓히지 않는다. 최대 대기 값의 단위·표기·범위도 이 통로의 계약이 아니다. ASCII 숫자로 된 양의 정수 ms라는 HC-214는 T035의 별도 **연동 미검증** 해석 가정이다(Q-54).

다음은 **가짜 메모리 입력**이다. HC-213은 기계 판독 공급의 가정이고 HC-057은 최대 timeout과 실제 충족 시점의 구분 근거다. 실제 hilbench에서 어느 필드를 읽었다는 예가 아니다.

```rust
use hbs_catalog::{Command, ContractId, Evidence, InvalidContractId, Knowledge,
    UnverifiedBasis, WaitBehavior};

fn supplied_wait() -> Result<Command, InvalidContractId> {
    let mut command = Command::new("FakeConditionalExample", Evidence::Confirmed);
    command.wait_behavior = Knowledge::Provided {
        value: WaitBehavior::Conditional { timeout_param: "FakeLimit".into() },
        evidence: Evidence::Unverified(UnverifiedBasis::new(
            ContractId::new("HC-213")?, vec![ContractId::new("HC-057")?],
        )),
    };
    Ok(command)
}
```

`Catalog::new`에 넘긴 뒤 정확 조회와 검색의 `CommandMatch.command.wait_behavior`에서 동일한 값·상태·근거를 읽는다. 기존 `Knowledge`를 그대로 사용하므로 미검증에는 최소 한 개의 HC ID가 있고 목록의 순서·중복도 유지된다. 공급하지 않으면 `NotProvided`이며 값과 근거가 모두 없다. 공급자가 의미를 정할 수 없는 원문은 `Other`, 공급 데이터 자체가 없으면 `NotProvided`로 둔다. 가정에 기댄 공급은 그 근거를 누락하거나 `Confirmed`로 승격하지 않는다.

## 3. 조회·검색과 정렬

- `lookup(&str) -> Lookup`: `Missing`, `Unique(CommandMatch)`, `Ambiguous(Vec<CommandMatch>)`. 두 개 이상 명령 레코드에 일치하면 전부 반환한다. 같은 명령의 이름·여러 alias가 일치한 것은 후보 하나 안의 여러 `NameMatch`다. 같은 내용의 명령 레코드가 둘 있어도 합치지 않는다.
- `search(&str) -> Vec<CommandMatch>`: 이름·alias의 부분 문자열만 검색한다. KB·키·lifecycle·effect·목적은 검색하지 않는다. 결과를 자르거나 점수로 정렬하지 않는다.
- `CommandMatch`는 원래 `Command`의 참조, 스냅샷 내 `command_index`, 일치한 `names`, 비교 정책의 `matching_evidence`를 가진다. `command_index`는 다른 스냅샷에서도 유지되는 ID가 아니다.
- `NameMatch`는 `NameSource::Name / Alias(원래 목록 index)`, 원래 `spelling`, 그 이름·alias의 `evidence`, 모든 일치 `locations`를 가진다. alias의 미검증 근거를 명령 이름의 근거로 바꾸지 않는다.
- `MatchLocation.characters`는 0부터 시작하는 Unicode scalar(`char`)의 반개구간이다. UTF-8 바이트, UTF-16 코드 단위, grapheme cluster 수가 아니다. 한글 음절과 BMP 밖 문자 각각 하나다. 결합 문자는 별개 scalar이고 Unicode 정규화는 하지 않는다.
- 비교는 ASCII A~Z만 소문자로 바꾼다. 그 밖은 문자 그대로다. HC-188은 `assumed-contract.md` 14.1절에 등록된 가정이다. 모든 검색 결과와 `Catalog::matching_evidence()`에서 HC-188을 조회할 수 있다. 결과 없음일 때도 비교 정책은 이 메서드로 확인한다.
- 순서는 입력 명령 순서 → 이름 → 입력 alias 순서 → 일치 시작 위치 오름차순이다. 겹친 부분 일치도 모두 반환한다. 예: 가짜 `Fake한글🧪AbAba`에서 `aba`는 문자 위치 `7..10`, `9..12`다.
- 빈 검색 질의는 빈 결과다. 정확 조회의 빈 질의는 명시적으로 공급된 빈 이름·alias가 있으면 일치한다. 공백 제거·대소문자 외 정규화·입력 유효성 판정은 없다.

`Missing`은 **이 스냅샷에 제공된 이름·alias 중 일치 없음**이다. 조회 실패, 미지원 기능, 대상 설치본에 명령이 없다는 증명이 아니다. 미제공 alias나 아직 도착하지 않은 catalog는 모델 계층이 상태와 함께 다뤄야 한다. 비어 있는 스냅샷에 fixture나 내장 목록을 대신 넣지 않는다(I6).

구현은 소유 레코드와 내부 색인을 둔다. 정확 조회는 ASCII 정규화 키의 `BTreeMap`, 검색은 정규화한 이름·alias의 문자 경계 순회다. 해시 순회에 순서가 좌우되지 않는다. 원래 문자열은 변경하지 않고 비교용 문자열만 별도로 저장한다. 내부 색인에서만 위치 접근을 하므로 외부 질의가 임의의 바이트 인덱스로 사용되지 않는다. 조회·검색은 어떤 질의 문자열에도 결과를 반환하며, wire 오류의 처리 책임은 해석 계층에 있다. 근거 ID 생성의 형식 오류는 2절의 별도 계약이다.

## 4. hbs_hilbench가 넘겨야 하는 것

이 모듈은 hilbench JSON의 key, envelope, tool, protocol 타입을 모른다. 아래는 **내부 모델의 항목**이지 wire key 목록이 아니다.

| 내부 항목 | 해석 계층의 책임과 근거 |
|---|---|
| 명령 레코드·이름·alias·허용 키·lifecycle·effect | HC-009·HC-159에 따라 받은 순서·글자를 보존한다. HC-159의 타입·값 집합·lifecycle 없는 명령의 표기는 미정이다. 누락 항목은 `NotProvided`. `role`·`family`·effect를 임의의 enum으로 바꾸지 않는다. |
| 버전 셋 | HC-007·HC-158. 각각 읽힌 문자열만 넘긴다. 읽지 못한 버전을 빈 문자열이나 기본 버전으로 만들지 않는다. 셋의 문자열이 같은지로 호환성을 판단하지 않는다. |
| 분류 | HC-154. 검증 가능한 매핑이 생겼을 때에만 내부 의미를 전달한다. 미확인 매핑은 HC-154를 붙이고, 데이터 자체가 없으면 `NotProvided`. 명령 이름으로 생성하지 않는다. |
| 역할 목록·증거 종류 | 문서 의미는 2.1절. 어떤 응답 필드와 값으로 읽는지는 미정(HC-159, Q-04·Q-27). 공급자가 의미를 확인할 수 없는 원문은 `Other`, 공급 데이터가 없으면 `NotProvided`. 미확인 매핑을 시도했다면 그 가정과 조회 경로의 모든 HC ID를 붙여 **연동 미검증**으로 전달한다. 현재 이 모듈에는 wire 매핑이 없다. |
| 대기 성격·최대 대기 Params 키 이름 | HC-213, Q-54. 문서 의미는 2.3절. 현재 응답(HC-196~HC-204)에는 이 정보가 없으므로 `Command::new`의 `NotProvided` 그대로 둔다. 이름·lifecycle·effect·분류·KB 글자로 대신 채우지 않는다. 향후 별도의 공급 계약이 정해져야 매핑할 수 있으며 미확인 가정과 조회 경로의 근거를 함께 전달해야 한다. |
| KB 카드 | HC-010·HC-011·HC-012·HC-161. 본문을 순서대로 이어 읽은 결과와 출처 식별자를 변형 없이 넘긴다. 읽다 중단했으면 부분임을 유지한다. 완독 여부를 모르면 `coverage: NotProvided`. 본문 구문을 추측하지 않는다. |
| KB id | 받은 id를 그대로 전달한다. 이 모듈은 명령 이름에 접두사를 붙여 id를 만들지 않는다. 외부에서 HC-162의 일반화를 사용했다면 해당 카드와 id의 근거에 HC-162를 포함해야 한다. alias id·대소문자 규칙은 미정이다. |
| 조회 경로와 capabilities | HC-157·HC-160. 이 접점은 capability 해석이나 기능 활성화 API를 제공하지 않는다. 선택한 조회 경로의 미검증 계약은 공급 값의 근거에 함께 넣는다. 예: CLI 호출 HC-004, CLI catalog/KB 구분 HC-075·HC-076, MCP catalog 흐름 HC-083, MCP KB 흐름 HC-084. 이들은 `문서 명시` 행이어도 확인 전에는 미검증 근거다. 버전으로 기능 지원을 추론하지 않는다(문서 04 §1 L18). |

예를 들어 MCP catalog 흐름(HC-083)을 사용해 읽은 허용 키가 미확인 메타데이터 계약(HC-159)에도 기대면 아래처럼 두 행을 함께 넣는다. **가짜 메모리 입력** 예시이며 응답 JSON이나 실제 조회를 구현한 것이 아니다. 사용한 다른 미확인 행이 있으면 함께 추가한다. `tests/evidence.rs`의 `provider_example_combines_route_and_value_contracts`가 같은 값을 구성해 Catalog 조회 뒤 두 ID와 미검증 상태를 확인한다.

```rust
use hbs_catalog::{ContractId, Evidence, InvalidContractId, Knowledge, UnverifiedBasis};

fn supplied_keys() -> Result<Knowledge<Vec<String>>, InvalidContractId> {
    let keys = Knowledge::Provided {
        value: vec!["FakeKey".to_owned()],
        evidence: Evidence::Unverified(UnverifiedBasis::new(
            ContractId::new("HC-083")?,
            vec![ContractId::new("HC-159")?],
        )),
    };
    Ok(keys)
}
```

필수 schema 누락·빈 stdout·해석 실패는 해석 계층에서 typed 오류로 반환해야 하며 `Catalog::new` 성공이나 빈 목록으로 대신해서는 안 된다(문서 04 §2 L33, FB-1). 정상 응답에서 특정 선택 항목이 제공되지 않은 경우의 `NotProvided`와 조회 자체 실패를 섞지 않는다.

## 5. 가정과 호출자가 가정하면 안 되는 것

| HC | 적용하는 가정 / 미확정으로 남기는 것 |
|---|---|
| HC-154 | 분류를 명시적으로 받을 통로만 제공. 어떤 필드에서 읽는지 미정. 이름으로 분류·시간·지속 동작을 추론하지 않음. |
| HC-157 | capability에서 지원을 읽는 것은 후속 해석 계층. 이 모듈은 지원 여부를 만들어 내지 않음. |
| HC-158 | 세 버전을 독립 입력으로 받을 수 있음. 응답 내 위치와 버전 간 일치·호환 의미는 미정. |
| HC-159 | 열거된 명령의 메타데이터를 내부 구조로 전달할 수 있음. wire key·타입·role/effect 값 집합·생략의 의미는 미정. |
| HC-160 | 조회 전송 방식의 동등성은 후속 해석 계층의 가정. 이 모듈은 전송을 선택하지 않음. |
| HC-161 | 본문과 완독/부분의 관찰 결과를 받을 수 있음. continuation 두 종류의 차이·호출 방법·본문 내부 형식은 미정. |
| HC-162 | 이 모듈은 id 합성 가정을 적용하지 않음. 외부에서 적용했다면 근거를 전달해야 함. |
| HC-188 | **가정 대장 14.1절에 등록된 가정(매니저 결정):** 이름·alias의 대소문자 무시는 ASCII만. 그 밖은 동일 scalar만 일치. 실제 hilbench의 Unicode 비교 규칙은 미정. |
| HC-213 | **연동 미검증:** 명령별 대기 성격과 최대 대기 Params 키를 기계적으로 공급받을 수 있다는 가정. 분류(HC-154)와 별개다. 응답 필드·값 집합·목록 완전성·timeout 필수 범위·cycle 기여·timeout 도달 동작은 미정이다. 현재 응답에는 정보가 없다(Q-54). |
| HC-214 | 최대 대기 값의 표기와 단위에 관한 **연동 미검증** 가정. 이 모듈은 키 이름만 보존하며 수치 해석을 적용하지 않는다. T035에서 다룬다(Q-54). |
| 새 행 후보(번호 미정) | **연동 미검증:** 명령마다 지속 자원 시작·종료 및 context 정의·참조 역할과 증거 종류를 catalog 또는 KB에서 기계적으로 읽을 수 있다는 가정. 이유: 실행 모델의 자원·context·증거 표현에 필요. 미정: 필드, 타입, 값 집합과 의미 매핑, 역할 복수성·완전성, 카드별 예외. 틀리면 역할·증거가 미확정으로 남고 해당 분석·표시를 확정할 수 없다. HC-154와 별개인 새 행으로 등록을 제안하며, HC-159가 이 매핑까지 확인했다는 뜻은 아니다. |

항목이 항상 제공된다고, 제공된 값이 확인됐다고, 세 버전이 같아야 한다고, KB가 늘 완독됐다고 가정하면 안 된다. 허용 키가 있다고 값 타입·단위·필수·조건부 입력을 알 수 있는 것도 아니다(문서 01 §5 L64, 문서 04 §1 L19). lifecycle의 `context_param` 하나로 모든 자원 key나 start/stop 연결을 확정하지 않는다(문서 03 §5 L66~L68). `Evidence::Confirmed`는 이 모듈의 연동 검증 결과가 아니라 공급자의 책임 있는 입력이다.

새 역할이 있어도 자원 key·의존성·start/stop 짝을 자동 확정할 수 없다. `role` 문자열을 호출자가 재해석하거나, `EvidenceKind`를 시간 계산·프레임 소비 순서·최종 PASS/FAIL 결과로 바꾸지 않는다(문서 03 §4 L58·L61~L62, §5 L67~L68). 제안 HC-179의 기계 판독 계획 API가 이미 있는 것으로 취급하지 않는다(문서 01 §5 L65, 문서 03 L99).

대기 성격의 `NotProvided`는 **그 명령이 대기하지 않는다는 뜻이 아니다**. `Other`도 직접 대기나 조건 대기로 임의 해석하지 않는다. 조건 대기의 키 이름이 있다고 그 행에 값이 존재하거나 유일·유효하다는 뜻이 아니며, 그 키가 허용 키 목록에 포함되거나 필수라는 보장도 없다. 최대 timeout을 실제 충족 시각·소요 시간·PASS/FAIL 결과로 바꾸지 않는다(문서 03 §3 L49~L50).

**현재 실제 hilbench 연결에서는 이 항목이 늘 `NotProvided`이고 조건 대기의 최대 시간은 미확정이다.** HC-196~HC-204에는 이 정보를 제공하는 응답 계약이 없으며 KB 본문 내부 구조도 미정이다. 값은 시험의 가짜 명령 지식에서만 공급한다. 제안 P2의 행별 최대 timeout이 이미 제공되거나, 명령별 Params 키 계약과 같다고 가정하지 않는다(HC-050·HC-213, Q-54).

## 6. 다른 작업의 fixture 사용

위치: `crates/hbs_catalog/fixtures/catalog.rs`. **가짜** 개발 자료이며 실제 catalog가 아니다. 문서 예시 명령 이름과 가짜 이름 외의 키·lifecycle·effect·KB·버전은 모두 지어낸 값이다. 버전은 `FAKE-RUNNER-T008`, `FAKE-CATALOG-T008`, `FAKE-KB-T008`이며 모든 공급 값이 미검증이다. 미제공 분류·alias·키와 일부/완독/완독 미확인 카드가 함께 있다.

fixture는 라이브러리 모듈이 아니고 `#![cfg(test)]`가 걸린 테스트 전용 소스다. product feature나 debug 빌드 여부에 의존하지 않는다. release 제품의 공개 표면과 바이너리에 fixture 데이터가 들어가지 않는다. 다른 crate의 integration test는 공개 API만 사용하는 이 소스를 직접 포함한다. 예: `crates/hbs_plan/tests/catalog_fixture.rs`:

```rust
#[path = "../../hbs_catalog/fixtures/catalog.rs"]
mod catalog_fixture;

#[test]
fn can_receive_knowledge() {
    let snapshot = catalog_fixture::snapshot();
    assert_eq!(snapshot.commands().len(), 4);
}
```

소비 crate에는 허용된 `hbs_catalog` 의존이 필요하다. 제품에서 `hbs_catalog::fixtures`로 가져오는 경로는 없으며 compile-fail doctest로 확인한다. release integration test는 테스트이므로 fixture를 사용할 수 있다. 설치본 조회가 안 될 때 fixture를 fallback으로 사용하는 것은 금지한다.

T016 공용 fixture는 `crates/hbs_catalog/fixtures/roles.rs`다. 기존 `catalog.rs`와 그 네 명령·버전·기대값은 바꾸지 않았다. 새 파일 역시 `#![cfg(test)]`로 제한되며 위 예제에서 경로를 `../../hbs_catalog/fixtures/roles.rs`로 바꾸어 포함할 수 있다. `snapshot()`은 가짜 명령 다섯 개를 준다: Known·미제공·미검증·Other·저장 증거. 네 역할과 세 증거 종류, 복수 역할, 한글·BMP 밖 원문, 여러 HC ID를 포함한다. `Known`은 시험용 입력 주장일 뿐 실제 설치본 확인이 아니다. 이 fixture의 HC ID도 문서 의미를 시험하는 근거이며 아직 없는 wire 매핑의 근거를 지어내지 않는다.

T034 공용 fixture는 `crates/hbs_catalog/fixtures/waits.rs`다. `#![cfg(test)]`인 별도 파일이며 제품 모듈에서 포함하지 않는다. 위와 같이 테스트에서 경로를 `../../hbs_catalog/fixtures/waits.rs`로 지정해 `snapshot()`을 쓴다. 가짜 명령 다섯 개로 알려진 직접 대기, 미제공, 여러 미검증 근거가 있는 조건 대기(한글·공백·BMP 밖 문자 키), 모르는 원문, 분류·허용 키와 맞지 않는 조건 대기를 제공한다. 모든 값은 시험용이며 실제 공급 경로의 fallback으로 쓰지 않는다. 기존 두 fixture와 소비자의 기대값은 바꾸지 않았다.

## 7. 검증과 측정

- `tests/contract.rs`: 공개 접점의 상태·충돌·문자 위치·원문 보존·가짜 fixture 검증.
- `tests/evidence.rs`: 조회 경로의 HC ID, 기존 14개 ID, 문서 4절의 공급자 예제, 번호 상한 없는 원문 보존, 형식 거절과 오류 원문을 검증한다. 미검증 근거의 순서·중복과 최소 한 개 보장도 조회 결과에서 확인한다.
- `tests/roles.rs`: 새 두 필드의 모든 상태 조합을 이름·alias 정확 조회와 검색에서 확인한다. 복수 역할·순서·중복, 최소 한 개/여러 근거 ID, 명시적 빈 목록, `Other` 원문 바이트, 문자열에서 추론하지 않음, 기존 원문과의 독립성, 공용 fixture를 검증한다. 기존 T008·T011 시험과 `hbs_plan` 소스·기대값은 수정하지 않는다.
- `tests/waits.rs`: 대기 갈래별 알려짐·미검증(단일/복수·중복 ID)과 미제공, 이름·alias 정확 조회와 검색, 키·모르는 원문의 바이트 보존, 허용 키와 분류의 불일치 보존, 양방향 추론 금지, 기존 fixture 미제공과 새 공용 fixture를 검증한다. `WaitForCanSleep`·`Wait`·`WaitTime`·`WaitForFake`와 `timeout`은 추론 금지를 확인하는 가짜 시험 입력뿐이다. 기존 시험과 `hbs_hilbench` 공급 코드는 바꾸지 않는다.
- `tests/properties.rs`: 고정 seed 8008, 256회. Unicode scalar 벡터로 만든 독립 oracle과 정확 조회·모든 부분 일치를 비교한다. 임의 질의 외에도 공급 이름·alias 및 일부 문자열로 양성 결과를 확인한다. 빈 입력·제어 문자·한글·BMP 밖 문자와 별도 100,006자 이름 사례를 포함한다.
- `examples/measure_catalog.rs`: 명령 2,000개 + alias 2,000개를 메모리에서 만드는 가짜 측정용 example. `cargo run --release --locked -p hbs_catalog --example measure_catalog`. 이름 hit/miss 각 100,000회, 부분 검색 2,000회, 전체 후보 검색 200회를 각 5묶음 측정한다. 생성·warmup은 제외하고 결과 할당·해제는 포함한다. 시간에 대한 통과 임계값은 없다. 결과는 작업 보고서에 적는다.

검증은 지시서 경로를 전달한 gate로 한다. 함수 검증과 성능 측정은 실제 hilbench 연동 완료의 근거가 아니다.
