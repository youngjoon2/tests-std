# T015 r1 보고
- Instruction-Rev: 8
- task: T015-plan-resources-impact | round: 1 | status: done
- branch: task/T015-plan-resources-impact | commit: cdda5d590bb4848b3e12927f0933d72413606401 | gate: PASS

## 변경 요약

- 지정 기준 커밋 `77acb80be25aaa302ddd885c5b931784333098f2`에서 지정 브랜치를 만들었다. 변경은 `crates/hbs_plan/**`, `docs/interfaces/hbs_plan.md`의 10개 파일이다. 커밋 후 작업 트리는 깨끗하다.
- T016의 공급 역할만 사용하는 지속 자원·context 후보 그래프를 추가했다. 키·순서·역할 미확정, 공급 근거, TC 경계, 중첩 시작, 시작 없는 종료, 정의 없는 참조를 보존한다. 모든 연결은 Candidate다.
- 같은 Editor를 소유하는 `EditSession`과 불변 스냅샷의 다섯 편집 영향 비교를 추가했다. 미확정을 NoChange로 바꾸지 않고, 다른 세션·다른 지식은 행 대응을 만들지 않는다.
- T013 F1 회귀 테스트를 추가했다. 기존 계산 파일 `calculate.rs`, `row.rs`, `window.rs`와 기존 테스트 기대값은 바꾸지 않았다.
- gate 전체 통과. `hbs_plan`은 contract 25, impact 12, properties 2, relations 10, 합계 49개 테스트 통과다. 기존 26개에 23개를 추가했다.

## 수용 기준별 근거

테스트 위치는 별도 표기가 없으면 `crates/hbs_plan/tests/`다. 기대값 옆에 문서 절·줄/HC 근거가 있다.

| 기준 | 근거 |
|---|---|
| 1 | `relations.rs::resource_order_crosses_tc_and_slot_boundaries_with_overlap_chain`: 공급 역할, 키, start/stop, Candidate, HC-070. `doc02_context_roles_make_candidates_and_retain_supplier_assumptions`: HC-159/190과 T015-A1/A2 보존. |
| 2 | 같은 자원 시험의 파일상 종료→시작 순서를 숫자 TC/Sequence로 다시 정렬하고 1→2→3 TC를 잇는다. `unplaced_rows_and_hidden_roles_taint_pairing_without_losing_endpoints`: 미배치 원인은 gaps에, 연결 상태는 미확정, 읽힌 끝점과 키는 유지. |
| 3 | `keys_never_fall_back_and_keep_ambiguity_and_notation_reasons`: 키 미제공·부재·중복·case 후보·빈 값·공백 미확정. `exact_values_are_case_sensitive_without_coercion_and_family_is_ignored`: 값 case 구분, 0/false 문자열, family 제외. 설명 문서 10.1절. |
| 4 | `roles_unknown_empty_other_missing_command_and_no_catalog_remain_visible`: 역할 미제공·알려진 빈 목록·Other 원문·명령 없음·빈 Catalog·Catalog 없음 각각을 보존. |
| 5 | `resource_order_crosses_tc_and_slot_boundaries_with_overlap_chain`: 중첩 시작 사슬, StopWithoutStart, OpenAtDocumentEnd. `long_overlap_runs_have_linear_edge_and_provenance_counts`: 64/128/256개 같은 키 시작과 종료의 선형 연결. 경고 출력은 없음. |
| 6 | `context_persists_and_references_use_latest_preceding_supplied_definition`: TC 2의 정의→TC 3 참조, TC 4 재정의→TC 5 참조. HC-071. |
| 7 | `doc02_context_roles_make_candidates_and_retain_supplier_assumptions`: 문서 02 §3 L52~L53 원문과 가짜 공급 역할/key/contextVar. counter 연결과 두 가정 후보 및 공급 근거를 확인. 역할 미제공에서는 두 행이 unknown_roles에 남음. |
| 8 | `context_persists_and_references_use_latest_preceding_supplied_definition`: ReferenceWithoutDefinition. build/HW 검사 결과 타입 없음. 문서 02 §3 L60, HC-109. |
| 9 | `impact.rs`의 기준 시험들: 관련 행·슬롯·전후 Plan/Relations/Wait 사실 참조·근거. 시간은 모두 StudioPlan. |
| 10 | `action_reordering_exposes_before_and_after_action_sequence`, `doc03_expect_time_does_not_extend_actions_and_action_edit_changes_winner`, `expect_only_time_edit_recalculates_the_shared_maximum`, `expect_slot_move_reports_both_windows_and_unknown_reception_range`, `doc02_wait_move_preserves_direct_wait_and_exposes_new_position`, `wait_move_inside_action_order_reports_positions_even_if_shared_cycle_is_unknown`, `duplication_reports_new_overlap_and_changed_context_source_with_evidence`. 다섯 경우와 복제 후 context 정의 후보 변경 확인. |
| 11 | `expect_reordering_keeps_consumption_notice_without_guessing_channel_keys`: 같은 슬롯의 Expect 재정렬, HC-066, ObservationAndConsumptionChange와 ChannelIdentityNotProvided. Params의 channel/id 모양을 실제 의미로 해석하지 않음. |
| 12 | Action 100/300 + Expect 1000→2000은 공유 300 유지와 HC-047. Action 300→400은 공유 400과 해당 결정 행. Expect Sequence 1→2는 기존 슬롯 300, 새 Expect-only 슬롯 1000 및 HC-061. Wait는 문서 02 §3 L54의 직접 100ms를 유지하며 Sequence 2→4. |
| 13 | `unknown_facts_do_not_become_no_effect_even_when_unchanged`: 깨진 행·미배치·읽지 못하는 시간·Catalog 없음·편집 뒤 미확정. `description_edits_and_undo_report_no_change_when_semantics_are_known`: 계산 가능한 불변 사실은 NoChange. |
| 14 | `unrelated_editors_and_changed_catalog_content_never_produce_row_impacts`: 같은 바이트라도 다른 Editor는 DifferentEditSessions와 빈 영향 목록. 버전이 같아도 역할 내용이 다른 Catalog는 DifferentCatalogs. 별도 객체라도 정확한 내용이 같으면 허용. 설명 문서 11절. |
| 15 | `generated_small_documents_and_role_catalogs_are_total_deterministic_and_bounded`: 240개 작은 생성 문서, 깨진 Params·인용·번호·시간, 미제공·빈·Other 역할, 빈/없는 Catalog. 두 계산 및 같은 세션 비교가 동일하고 원문이 유지됨. 사례별 상태 해제. 기존 properties 2개도 그대로 통과. |
| 16 | 각 `Fact`에 rows/basis, 새 Rule의 문서 절·줄/HC 참조. 공급 미검증은 이벤트→연결→PersistentRelations 영향으로 보존. 공유 원인의 간접 참조는 결과 내 gaps/unknown_roles/events/slot action_order로 해소. |
| 17 | `docs/interfaces/hbs_plan.md` 1절 보장 표, 10~12절 신규 표면/후보 규칙/가정/불일치/메모리/금지 추론. |
| 18 | gate PASS. T013 기존 시험 기대값 유지. `cargo tree --locked -p hbs_plan -e normal`의 일반 의존은 hbs_catalog, hbs_doc뿐. Cargo.toml/Cargo.lock 변경 없음. |
| 19 | 아래 release 측정. 1만 행, 가짜 입력, warmup 1 + 표본 7. 같은 키 5천/1만 행의 이벤트·연결·중첩 참조·근거 행 참조 수 확인. |
| 20 | `contract.rs::single_wait_cycle_is_independent_of_explicit_wait_magnitude_and_has_order_basis`: 200/100, 17/3, 8/8, 7/91의 직접 대기와 공유 cycle을 각각 기대값으로 고정. 값 대신 미확정을 내면 value assertion이 실패한다. |
| 21 | 같은 F1 시험에서 action_order의 HC-153과 observation의 HC-153을 서로 독립된 assertion으로 확인. 순서 쪽 근거만 삭제해도 실패한다. 변이를 실제 주입하는 별도 실행은 하지 않았다. |

## 설계 결정과 이유

1. **T013을 확장만 함.** 기존 Plan과 Fact의 필드와 계산은 그대로 두고 `calculate_relations` 및 별도 스냅샷 비교 API를 추가했다. Rule/Reason에는 새 갈래만 추가했다. F1은 테스트만 보강했다.
2. **전부 후보.** T016은 명령별 의미를 제공하지만 행 짝을 명시하지 않는다. Confirmed를 만드는 경로가 없다. 역할이 Known이더라도 링크는 Candidate다. Determined는 공급된 후보 그래프의 계산 가능 여부다.
3. **압축된 후보 그래프.** 숫자 슬롯→그 슬롯의 파일 행 순서로 후보를 찾는다. 각 시작은 다음 같은 키의 공급 종료를 후보로 갖고, 중첩 시작은 바로 이전 열린 시작 하나를 가리킨다. 종료 하나에 여러 시작 후보가 연결될 수 있지만 모든 가능한 시작×종료 조합을 열거하지 않는다. context 참조는 가장 최근의 선행 공급 정의 하나가 후보다. 이는 실제 평가 순서·확정 짝을 주장하지 않는 후보 선택 규칙이다.
4. **모호한 공급 목록 순서를 실행 순서로 쓰지 않음.** 역할마다 이벤트를 남기고, 한 행 안의 자원 역할 복수/중복 또는 context 역할 복수/중복은 SameRowRoleOrder다. 다른 영역의 복수 역할은 독립적이다.
5. **미확정 전파.** 관여를 모르는 행은 가려진 시작·종료·정의일 수 있으므로 관계의 완전한 짝 판정을 보수적으로 막는다. 미배치 행도 TC를 넘는 관계의 순서를 막는다. 키와 알려진 끝점은 유지하고 불명 부분만 state에 남긴다. 공유 원인 표를 간접 참조하여 연결마다 모든 원인 행을 복사하지 않는다.
6. **행 ID의 세션 범위를 실제로 강제.** Document에는 cross-parse 세션 식별자가 없으므로 단순 토큰/원문/RowId 동등성에 의존하지 않았다. EditSession이 Editor를 소유하고 수정 참조를 내보내지 않는다. 기존 Editor도 소유권을 넘겨 시작할 수 있다. 스냅샷 비교에서 세션과 정확한 Catalog 내용을 검사한다. 외부 모듈의 접점은 수정하지 않았다.
7. **전후 사실 공유.** 영향은 다섯 항목으로 집계하고 SnapshotFacts를 Arc로 공유한다. 바뀐 행 수만큼 큰 슬롯이나 관계 그래프를 복제하지 않는다. Wait 위치는 실제 ms가 아니라 Action/Wait 순서 인덱스다.

### release 측정

명령: `cargo run --release --locked -j 4 -p hbs_plan --example measure_relations`.

- 1만 행, 1만 슬롯, 402,005바이트의 메모리 가짜 문서. 자원 시작·context 정의·context 참조·자원 종료 4행 묶음 2,500개이며 TC를 넘는다.
- Rust 1.98.1 MSVC release. warmup 1회 후 7표본의 min/median/max. 표본마다 Editor와 스냅샷을 해제하며 이력을 누적하지 않는다.
- 자원·context 진입점은 T013 Plan 계산과 결과 할당/해제를 포함한다. 파싱 제외.
- 셀 하나(WindowTime 100→300)를 바꾼 후 스냅샷 재계산과 두 스냅샷 영향 비교를 별도로 측정했다. 편집·파싱 제외. 비교는 영향 할당/해제를 포함하며 전후 사실은 공유된다.
- 중앙값: 자원·context 70.9734ms, 편집 후 전체 스냅샷 55.9829ms, 영향 비교 10.4501ms. 통과 기준으로 사용하지 않았다.

```text
rows=10000 events=10000 resources=2500 contexts=5000 bytes=402005
release; warmup=1 samples=7; parse/edit excluded; relations includes T013 plan and drop; compare includes allocation/drop; snapshots shared
relations_ns min=66207600 median=70973400 max=79764000
after_snapshot_ns min=52868100 median=55982900 max=63617800
compare_ns min=9775000 median=10450100 max=12795900
overlap_rows=5000 events=5000 resources=5000 overlaps=4999 state_row_refs=9999
overlap_rows=10000 events=10000 resources=10000 overlaps=9999 state_row_refs=19999
```

메모리는 RSS 추정 대신 저장 구조와 원소 수로 확인했다. 같은 키의 미종료 시작 5천→1만 행에서 이벤트/연결은 5천→1만, 중첩 참조는 4,999→9,999, 근거 행 참조는 9,999→19,999다. 종료까지 넣는 64/128/256행 시험도 연결당 근거 행이 최대 3개임을 확인한다. 큰 슬롯의 Wait 미확정 시험은 슬롯 근거를 반복 복사하지 않고 단일 간접 이유를 유지한다.

N행과 공급 역할 이벤트 R개에 대해 결과 구조는 O(N+R)다. 공급 역할 목록의 중복까지 각각 보존하므로, 공급자가 한 명령에 N개 중복 역할을 주고 그 명령을 N행 사용하면 입력 역할 전개 자체가 R=N²이 될 수 있다. 이것은 임의의 start/stop 짝 교차곱에서 생기는 증식이 아니며, 현재는 공급 목록을 조용히 축약하지 않는 쪽을 택했다. 통상 고정 길이 역할 목록에서는 행 수에 선형이다.

## gate 출력

최종 실행은 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T015-plan-resources-impact\brief.md`다. 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-b2bfa5b51e9a4bd9bfccf8300cdc7eeb.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

초기 실행의 컴파일 실패도 기록한다. 신규 비교 코드에서 Hash가 없는 기존 SlotKey를 HashMap 키로 사용했다. 기존 타입을 변경하지 않고 신규 비교 색인을 BTreeMap으로 바꾼 뒤 통과했다. 실패 출력:

```text
error[E0277]: the trait bound `model::SlotKey: std::hash::Hash` is not satisfied
   --> crates\hbs_plan\src\impact.rs:459:14
    |
459 |             .collect();
    |              ^^^^^^^ the trait `std::hash::Hash` is not implemented for `model::SlotKey`
    |
help: the trait `std::iter::FromIterator<(K, V)>` is conditionally implemented for `std::collections::HashMap<K, V, S>`
   --> /rustc/48a229ceaefd4985c50990b14116b6d856af0985/library\std\src\collections\hash\map.rs:3005:0
   ::: /rustc/48a229ceaefd4985c50990b14116b6d856af0985/library\std\src\collections\hash\map.rs:3007:12
    |
    = note: unsatisfied requirement introduced here: `model::SlotKey: std::hash::Hash`
    = note: required for `std::collections::HashMap<model::SlotKey, &model::PlannedSlot>` to implement `std::iter::FromIterator<(model::SlotKey, &model::PlannedSlot)>`
note: required by a bound in `std::iter::Iterator::collect`
   --> /rustc/48a229ceaefd4985c50990b14116b6d856af0985/library\core\src\iter\traits\iterator.rs:2077:4
help: consider annotating `model::SlotKey` with `#[derive(Hash)]`
   --> crates\hbs_plan\src\model.rs:21:1
    |
 21 + #[derive(Hash)]
 22 | pub struct SlotKey {
    |

error[E0599]: the method `get` exists for struct `std::collections::HashMap<model::SlotKey, &model::PlannedSlot>`, but its trait bounds were not satisfied
   --> crates\hbs_plan\src\impact.rs:462:50
    |
462 |                 && let Some(after) = after_slots.get(&slot.key)
    |                                                  ^^^ method cannot be called due to unsatisfied trait bounds
    |
   ::: crates\hbs_plan\src\model.rs:21:1
    |
 21 | pub struct SlotKey {
    | ------------------ doesn't satisfy `model::SlotKey: std::hash::Hash`
    |
    = note: the following trait bounds were not satisfied:
            `model::SlotKey: std::hash::Hash`
help: consider annotating `model::SlotKey` with `#[derive(Hash)]`
   --> crates\hbs_plan\src\model.rs:21:1
    |
 21 + #[derive(Hash)]
 22 | pub struct SlotKey {
    |

Some errors have detailed explanations: E0277, E0599.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `hbs_plan` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_plan` (lib test) due to 2 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)
```

## 접점

- 추가 공개 표면: `calculate_relations`, `Relations`, `RelationEvent`, `EventId`, `RelationPosition`, `ResourceConnection/State`, `ContextConnection/State`, `ConnectionCertainty`, 두 가정 후보 상수.
- 편집 영향 표면: `EditSession`, `EditSnapshot`, `SnapshotFacts`, `WaitLocation`, `compare_edits`, `EditImpacts`, `EditImpact`, `ImpactKind/Change/Notice/FactRef`.
- 기존 Rule/Reason에 위 계산의 문서 근거와 typed 미확정 갈래 추가. 기존 함수 서명·DTO 필드·계산 동작 유지.
- 상대 트랙용 가짜 fixture: `crates/hbs_plan/fixtures/relations.rs`. 기존 `fixtures/plan.rs`도 그대로 유지. 둘 다 test 전용이며 release 제품 라이브러리에 포함되지 않는 모듈이다.
- 호출 방식·미확정 간접 참조·전후 사실 인덱스·세션 소유권 계약은 `docs/interfaces/hbs_plan.md` 10~12절.

## 지시서와 다른 점, 남은 것

- 범위 이탈 없음. 조건 대기, 증거 종류/판정 시점, Studio 검사 표시는 T017에 남긴다. 실제 hilbench·장비·AI 프로세스·GUI 입력이나 화면 읽기는 실행하지 않았다.
- 수신 증거 범위의 값과 같은 channel/id 판별은 미확정이다. 후보 연결을 확정으로 승격하지 않았다.
- 기존 문서의 단순 RowId 비교만으로 다른 편집 세션을 판정할 수 없어서 소유 Editor 스냅샷 API를 선택했다. 다른 모듈 수정 없이 요구한 불일치 동작을 강제한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 새 외부 의존, Cargo.toml/Cargo.lock 변경, 외부 코드 복사 없음. 일반 의존은 hbs_catalog와 hbs_doc뿐이다. 데이터와 명령은 명백한 가짜 fixture 또는 문서 예시다.

## "연동 미검증"으로 둔 가정

| 후보/기존 근거 | 내용 | 이유 | 미정 | 틀렸을 때 영향 |
|---|---|---|---|---|
| T015-A1: 가정 대장 HC 행 등록 제안 | lifecycle.context_param은 해당 행의 Params 키 이름을 가리킨다 | 문서 03 §5 L66은 활용한다고만 하며 키를 얻을 해석이 필요함 | 실제 의미·경로·간접 참조 규칙 | 키를 못 읽거나 잘못된 자원/context 후보를 만든다 |
| T015-A2: 가정 대장 HC 행 등록 제안 | 해당 Params 값을 대소문자 구분, 공백 제거·Unicode 정규화·수치 변환 없이 해석된 문자열 그대로 비교 | 자원 동일성의 재현 가능한 후보 계산이 필요함 | 실제 case/공백/문자 정규화·타입 비교 규칙 | 동일 자원을 분리하거나 다른 자원을 묶어 중첩·연결·편집 영향을 잘못 보인다 |
| HC-190, HC-159 | 공급 역할과 context_param의 매핑·원문은 공급자가 준 근거대로 사용 | 실행 모델에서 이름이나 role/family 글자로 의미를 추측하지 않음 | 실제 공급 응답과 역할 목록 완전성 | unknown_roles와 미확정 연결이 늘어난다 |
| HC-069, HC-070, HC-071 | 후보 연결, 자원/context의 TC 경계 지속 | 인계 문서의 의미를 계획 후보로 계산 | 실제 행 짝과 명령별 평가 시점 | 후보 선택과 실제 실행이 다를 수 있다 |
| HC-151, HC-152, HC-153 및 기존 T013 근거 | 기존 시간 계획과 Wait 순서/단일 cycle 계산 | T013 확정 계산을 그대로 사용 | 혼합 Wait 합성 등 기존 미정 유지 | 전후 계획 시간/위치가 실제 실행과 다를 수 있다 |

T015-A1/A2는 등록된 HC ID라고 주장하지 않는다. 코드의 Basis에 후보 이름을 남기며 설명 문서에서 "연동 미검증" 표시를 요구한다. 후보 선택 순서와 압축 방식은 Studio의 표현 정책이고, hilbench의 확정 자원 의미로 사용하지 않는다.

## 매니저에게 요청

- T015-A1/A2를 `docs/contracts/assumed-contract.md`에 HC 후보 행으로 등록해 주기 바란다. 등록 후 상수 식별자를 공식 HC ID로 연결하는 후속 작업을 지정하면 된다.
- 접점 6의 추가 표면과 fixture를 검토해 확정해 주기 바란다. 외부 의존이나 다른 모듈 변경 요청은 없다.

## 사용자 지시

> [dev-b] T015 r1: D:\hbstudio-wt\coord\tasks\T015-plan-resources-impact\brief.md를 읽고 수행
