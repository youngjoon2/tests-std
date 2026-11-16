# T035 r1 보고
- Instruction-Rev: 9
- task: T035-plan-conditional-wait | round: 1 | status: done
- branch: task/T035-plan-conditional-wait | commit: b002b4b198feb3b77f8673b8473892bf36eba0ea | gate: PASS

## 변경 요약

- `PlannedRow`에 공급된 대기 성격과 행별 조건 대기 상한 사실을 더했다. `upper_bound`, `StudioPlan`, `UpperBoundMayCompleteEarlier`가 실제 대기와의 차이를 표현한다(문서 03 §3 L49, HC-057).
- 공급된 키를 그대로 Params에서 읽고, 누락·모호·판독 불가·빈 값·0·표기·범위 초과를 구분한다. 직접 waitTime과 조건 상한은 숫자 판독을 공유하되 외부 사유는 따로 낸다(HC-189·HC-214).
- Conditional이 공급된 행의 슬롯은 상한의 유효성과 무관하게 `ConditionalWaitCycleUnspecified`를 낸다. 상한과 직접 대기·공유 창·다른 행을 더하지 않는다(T035 결정 3).
- T034 공용 fixture를 그대로 포함하고 별도 T035 유효 상한 fixture를 추가했다. T031 r1 F1의 다섯 Params 판독 사유도 분류 미확정/원문 Wait 양쪽에서 고정했다.
- 접점 설명 문서 6.1·7·8·16절을 갱신했다. 허용 범위 밖 변경과 의존성 변경은 없다.

## 수용 기준별 근거

아래 파일명은 `crates/hbs_plan/tests/` 아래다. 기대값의 문서 절·줄, HC ID와 결정 번호는 각 시험에 적었다.

| 기준 | 근거 |
|---|---|
| 시험 공급자 | `conditional_wait.rs::shared_catalog_fixture_retains_all_five_supplied_states_and_exact_key_spelling`가 T034 다섯 명령을 수정 없이 포함. `fixtures/conditional_wait.rs`는 분류 미제공·조건 대기·읽히는 FakeLimit 키인 별도 가짜 공급자다. |
| 1 | `supplied_upper_bound_is_independent_of_classification_and_preserves_evidence`: 125ms와 alias의 007→7ms, 상한 의미·Studio 출처·행 ID·HC-057/213/214·공급 Evidence 전체와 alias 근거를 단정. 분류는 `ClassificationNotProvided` 그대로다. |
| 2 | `maximum_value_and_key_failures_are_distinct_without_window_fallback`: 키 Missing/Ambiguous, 대소문자·둘레 공백·빈 쌍·잘못된 쌍, 빈 값/0/00/부호/소수/단위/false/비ASCII 숫자/공백/u64 초과를 각각 확인. `absent_knowledge_and_lookups_reuse_existing_reasons`는 스냅샷 없음·명령 없음·명령 모호함, 공용 fixture 시험은 미제공·Other 원문·Wait 충돌을 확인한다. |
| 3 | 공용 fixture 시험: 공백 포함 공급 키 그대로의 행은 `Unique` 쌍 안 값의 `Unresolved(SurroundingWhitespace)`를 따라 최종 `DocumentInput(SurroundingWhitespace)`. 공백을 제거한 행 키는 Missing. 지시서의 중간 조회 갈래 설명과의 차이는 아래에 적었다. |
| 4 | `names_params_and_other_catalog_fields_do_not_supply_wait_behavior`: 가짜 WaitForCanSleep/WaitForFake 및 alias, timeout 키와 허용 키가 있어도 공급 미제공이면 상한 미확정. 기존 Action 관측 창은 유지. 문서 03 §3 L51, HC-059. |
| 5 | `conditional_rows_block_only_the_shared_window_without_summing_any_time`: 같은 슬롯의 상한 31ms/29ms와 직접 Wait 17ms가 각각 그대로이며 공유 창은 미확정. WindowTime 300ms도 행 사실로 독립 보존. |
| 6 | 위 슬롯 시험과 `classification_combinations_keep_their_own_order_and_uncertainty`: 조건 행 단독, Action 동반, Expect 동반, 분류 미제공/Other, 충돌 행에서 cycle 원인이 별도로 남고 상한·분류·Action 순서는 각 계약을 따른다. |
| 7 | 기존 T013·T015·T017·T031 기대값은 변경하지 않았다. `existing_direct_wait_values_survive_and_maximum_is_not_a_studio_timeout_check`와 T034 직접 대기 시험은 Wait+Direct/미제공의 직접값 50ms·WindowTime 대체값 100ms 및 timeout 검사 미추가를 확인한다. |
| 8 | `checks.rs::unknown_wait_time_presence_preserves_document_reading_reason`, `wait_wait_time_presence_preserves_document_reading_reason`: 두 종류 행마다 9개 입력으로 다섯 사유를 고정. MalformedRow는 Command 의미 컬럼도 없어 분류 자체가 미확정임을 보존한다. M9/M10 각각 두 시험 실패(exit 101)를 실제 확인했다. |
| 9 | `conditional_wait_properties.rs`: seed 35035로 384회 작은 임의 문서·네 공급 상태 혼합, seed 35036으로 256회 독립 양수 상한 oracle. 입력은 최대 16조각/행, 명령 6개 이하. 원문·catalog·행 참조·결정성·상한·분류/cycle 미확정과 공급 근거를 검증한다. |
| 10 | `docs/interfaces/hbs_plan.md` 6.1절 표면/조합/키 판독/슬롯 관계, 7절 이유, 8절 HC-057/213/214와 금지 추론, 16절 fixture/시험. |
| 11 | `Cargo.toml`/lock 무변경. 일반 의존은 hbs_doc/hbs_catalog 그대로. 최종 gate 결과는 아래 원문. |

## 설계 결정과 이유

1. 공급 사실과 시간 해석을 분리했다. `wait_behavior`는 Other나 충돌도 원문과 근거를 보존한다. `conditional_wait_maximum`의 성공 여부로 분류를 채우거나 바꾸지 않는다.
2. 결정 2의 충돌에서 "둘 다 미확정"은 직접 대기와 조건 상한의 두 시간 해석으로 적용했다. 결정 3대로 원 분류와 Action 순서는 유지한다. Wait는 직접 대기 의미이므로 Conditional과 충돌한다. Action/Expect와 Conditional의 배타성은 근거가 없어 상한을 읽는다. Direct와 알려진 Action/Expect는 직접 Wait 분류 의미와 어긋나는 공급으로 처리한다. Other는 의미를 몰라 충돌을 단정하지 않는다.
3. 상한 사실을 모든 행에 두어 미제공을 대기 없음과 혼동하지 않게 했다. 이 새 사실의 모든 미확정 이유를 슬롯에 전파하지 않고, Conditional 공급과 명시적 분류 충돌만 새 관측 장애로 더한다. 대기 성격 미제공 문서의 기존 계산을 유지하기 위해서다.
4. HC-189/214의 숫자 파서는 하나로 두고 직접 대기/조건 상한의 이유로 각각 매핑한다. 두 숫자 정책의 중복 구현을 남기지 않았다. 직접 대기값·fallback·기존 이유 목록은 그대로다.
5. 시간 사실은 행마다 상수 개이고 상한 합계·시간축 끝 위치·실제 충족 시점은 만들지 않는다. 조건 상한의 빈 값/0을 timeout 필수 Studio 검사로 만들지 않는다.

## gate 출력

최종 실행: `. .\ops\env.ps1` 뒤 지시서에 지정된 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T035-plan-conditional-wait\brief.md`. Rust 1.98.1 MSVC 환경 확인. 빌드와 실행 기록은 자기 worktree의 target 아래다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-ff06bfe7a70141f4bcdbc46109945fc6.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

첫 gate는 아래 시험의 중간 조회 갈래 기대가 실제 접점 1과 달라 실패했다. 시험과 설명을 실제 조회 결과에 맞게 고쳤으며 hbs_doc이나 공급 fixture는 바꾸지 않았다.

```text
---- shared_catalog_fixture_retains_all_five_supplied_states_and_exact_key_spelling stdout ----

thread 'shared_catalog_fixture_retains_all_five_supplied_states_and_exact_key_spelling' (36316) panicked at crates\hbs_plan\tests\conditional_wait.rs:102:5:
assertion failed: matches!(document.rows()[2].params.lookup(" 최대Timeout🧪 "),
    ParamLookup::Unresolved { .. })
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    shared_catalog_fixture_retains_all_five_supplied_states_and_exact_key_spelling

test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p hbs_plan --test conditional_wait`
[gate] FAIL [tests]: cargo failed (exit 101)
```

지시서가 요구한 변이 확인은 한 번에 하나씩 `src/checks.rs`의 Missing 건너뛰기에 해당 Unresolved 사유만 더해 실행했다. 명령은 `cargo test --locked -j 4 -p hbs_plan --test checks wait_time_presence_preserves_document_reading_reason`. 두 실행 후 원본 바이트를 복구했고 최종 gate는 복구된 코드에서 실행했다.

```text
M9: KILLED; exit=101; both presence regression tests failed
failures:
    unknown_wait_time_presence_preserves_document_reading_reason
    wait_wait_time_presence_preserves_document_reading_reason
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s
M10: KILLED; exit=101; both presence regression tests failed
failures:
    unknown_wait_time_presence_preserves_document_reading_reason
    wait_wait_time_presence_preserves_document_reading_reason
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.00s
RESTORED: checks.rs original bytes
```

## 접점

기존 표면에 다음만 더했다. `PlannedRow::wait_behavior: Fact<WaitBehavior>`, `PlannedRow::conditional_wait_maximum: Fact<ConditionalWaitMaximum>`, `ConditionalWaitMaximum { upper_bound, source, semantics }`, `ConditionalWaitSemantics::UpperBoundMayCompleteEarlier`, Rule 4종과 아래 Reason 11종이다. 상대 트랙은 `crates/hbs_plan/fixtures/conditional_wait.rs`의 `DOCUMENT`, `snapshot()`을 시험에서 `#[path]`로 포함해 쓸 수 있다. T034 공급 fixture는 원래 경로 그대로다.

| 분류 | 성격 | 직접 대기 | 조건 상한 | 관측의 새 원인 |
|---|---|---|---|---|
| Wait | 미제공 | 기존 계산 | WaitBehaviorNotProvided | 없음 |
| Wait | Direct | 기존 계산 | DirectWaitHasNoConditionalMaximum | 없음 |
| Wait | Conditional | ClassificationWaitMismatch | ClassificationWaitMismatch | 불일치와 cycle 미정 |
| Action/Expect | Conditional | None | 공급 키로 계산 | cycle 미정 |
| Other/미제공 | Conditional | None | 공급 키로 계산 | cycle 미정, 기존 분류 이유도 유지 |
| Action/Expect | Direct | None | ClassificationWaitMismatch | 불일치 |
| Other/미제공 | Direct | None | DirectWaitHasNoConditionalMaximum | 없음, 기존 분류 이유 유지 |
| Wait | Other | OtherWaitBehavior | OtherWaitBehavior | 직접 대기 미확정 |
| 나머지 | Other | None | OtherWaitBehavior | 없음 |
| 나머지 | 미제공 | None | WaitBehaviorNotProvided | 없음 |

공급 키는 trim·대소문자 변환·Unicode 정규화·허용 키 검사를 하지 않고 글자 그대로 `Params::lookup`에 전달한다. 조회 및 쌍 값의 미확정도 그대로 잇는다.

새 이유: `WaitBehaviorNotProvided`, `OtherWaitBehavior(raw)`, `ClassificationWaitMismatch`, `DirectWaitHasNoConditionalMaximum`, `MissingConditionalWaitParam(key)`, `AmbiguousConditionalWaitParam(key)`, `EmptyConditionalWaitMaximum`, `ConditionalWaitMaximumNotation`, `ConditionalWaitMaximumOverflow`, `NonPositiveConditionalWaitMaximum`, `ConditionalWaitCycleUnspecified`. 지식/명령/명령 셀 조회의 기존 이유와 `DocumentInput(Uncertainty)`도 재사용한다.

## 지시서와 다른 점, 남은 것

- 지시서는 공백 포함 T034 키를 그대로 쓴 경우 `Params::lookup` 자체가 Unresolved라고 설명한다. 현재 hbs_doc의 `lookup`은 동일 철자 키가 하나이면 `Unique(pair)`이고 `pair.value`가 `Input::Unresolved(SurroundingWhitespace)`다(`crates/hbs_doc/src/params.rs`의 lookup/parse_pair). 최종 상한의 판독 불가와 원래 이유는 요구대로 유지했다. 접점 1을 바꾸지 않고 실제 결과를 따르는 시험·문서를 냈다. 공백 없는 키는 Missing이다.
- 실제 hilbench에서는 대기 성격이 늘 미제공이다. Q-54의 별도 공급 계약 결정과 연동 확인은 남아 있다. 가짜 공급자로만 상한을 검증했다.
- UI·실제 충족 시각·timeout 도달 동작·필수 timeout 검사·공유 cycle 합성·전체 시간 합계·디버그 재생은 요청 범위 밖이다. 화면 도구, 데스크톱 입력, 실제 hilbench 실행을 사용하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 일반 의존은 hbs_doc/hbs_catalog 그대로이며 Cargo.toml/Cargo.lock을 수정하지 않았다. 외부 코드·크레이트를 가져오지 않았다. 저장소 내 T034 테스트 fixture만 수정 없이 포함했다.

## "연동 미검증"으로 둔 가정

- HC-213: 명령별 성격/키를 기계적으로 공급받는다는 가정. 현재 실제 응답에는 없으며 이름/KB 본문으로 메우지 않는다(Q-54).
- HC-214: 조건 상한 값을 ASCII 양의 정수 ms로 읽는다는 가정. 단위·표기·범위의 실제 수용은 미확인이다.
- HC-057: 최대와 실제 충족 시점을 구분하는 문서 근거. 계산값을 실제 대기나 실행 결과로 승격하지 않는다.
- 공급 Evidence의 미검증 ID 전체와 기존 문서/직접 대기 가정을 보존한다. 새 가정 행 제안은 없다.

## 매니저에게 요청

새 의존성·접점 변경 요청은 없다. 공백 포함 키의 중간 조회 갈래에 관한 지시서 설명 차이를 확인해 주면 된다. 이 차이는 최종 요구 동작을 막지 않는다. Q-54는 기존 결정 대기대로 남긴다.

## 사용자 지시

> [dev-b] T035 r1: D:\hbstudio-wt\coord\tasks\T035-plan-conditional-wait\brief.md를 읽고 수행
