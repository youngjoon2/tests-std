# T017 r1 보고
- Instruction-Rev: 8
- task: T017-plan-evidence | round: 1 | status: done
- branch: task/T017-plan-evidence | commit: 0d9e7241b5ea286fff246fd7718fc910efdd7bad | gate: PASS

## 변경 요약

- `calculate_analysis`와 소유형 `Analysis`를 추가했다. 같은 입력에서 Plan·Relations·증거·Studio 검사 사실을 한 번씩 계산하고 정확한 문서·catalog 스냅샷을 보존한다.
- Expect의 증거를 수신 구간 / 창 끝 부근 지점 / 저장 데이터 연결 / 미확정으로 표현한다. 판정 시점은 별도 `Fact<()>`이며 항상 HC-063·Q-52의 미확정이다.
- waitTime 조건·활성 자원·정의 전 참조에 대해 해당함 / 해당하지 않음 / 검사할 수 없음을 제공한다. 출처는 `Studio`이고 검사 불가 집계를 제공한다.
- 분류·역할·증거 조회의 명령 판독을 T018 `Row::command_name()`으로 통합했다. 공백을 trim하지 않고 HC-191과 원래 사유를 남긴다.
- T015 r2 F1의 여러 종료 후보 비선택 회귀를 추가했고 실제 변이로 실패함을 확인했다.
- 새 시험 17개를 더했다. hbs_plan 시험은 기존 69개 포함 86개다.

## 수용 기준별 근거

모든 시험은 최종 gate에서 실행했다. 문서 예제와 HC 번호는 기대값 옆 주석에 있다.

| 기준 | 근거 |
|---|---|
| 1 | `evidence.rs::document_03_example_has_three_distinct_shapes_and_missing_kind`, `unknown_catalog_command_classification_and_kind_have_distinct_reasons`, `supplied_other_raw_text_and_non_expect_mismatch_are_not_discarded`. 현재 행·공급 종류·공급 근거·적용 규칙·가정을 보존한다. 공유 관측 근거는 RowEvidence.slot으로 같은 Analysis의 Plan을 참조한다. |
| 2 | 증거 시험의 `representation` 도우미가 모든 Expect 예제에서 별도 judgment의 `Undetermined(JudgmentTimeUnspecified)`, HC-063·규칙을 확인한다. 숫자를 담지 못하는 단위 타입이다. |
| 3 | 100/300+1000 예제에서 0~300ms / 300ms 창 끝 부근 / 구간 없는 StoredResult / 종류 미제공을 각각 검증한다. |
| 4 | Action·Wait 각각과 공급 증거 4갈래의 조합을 `supplied_other_raw_text_and_non_expect_mismatch_are_not_discarded`에서 확인한다. 표현을 만들지 않고 `CannotCheck(ClassificationEvidenceMismatch)`와 공급값을 유지한다. |
| 5 | 기준 예제는 HC-205·HC-206이 결과에 남고 미검증 공급 근거 HC-190이 전파됨을 확인한다. 설명 문서 8·13절. |
| 6 | `checks.rs::explicit_wait_conditions_distinguish_match_nonmatch_unknown_and_absent`, `supplied_graph_conditions_preserve_candidate_certainty_and_source`, `unknown_roles_block_graph_claims_and_remain_visible_without_any_links`. 세 결과와 문서 전체 검사 불가 집계를 확인한다. |
| 7 | waitTime=100/001, 빈 값/인용 빈 값/0/00, -1/1.5/단위/공백/대소문자/중복/범위 초과 등을 검증한다. 키 부재는 WindowTime이 미확정이어도 검사 대상에 넣지 않는다. |
| 8 | `relation_order_keys_and_unplaced_reasons_are_forwarded_exactly`가 T015 상태의 이유 목록과 검사 이유의 동일성을 확인한다. 후보 certainty는 그대로다. |
| 9 | 모든 검사 항목의 `CheckSource::Studio`, 행·규칙·문서 및 공급 근거, `plan.inputs`의 원문·catalog 보존을 검증한다. hilbench 검사 출처나 결과 갈래는 추가하지 않았다. |
| 10 | `supplied_graph_conditions_preserve_candidate_certainty_and_source`: 재시작·시작 없는 종료·앞선 정의 없는 참조가 해당함, 정상 연결이 해당하지 않음. 역할 불명 행 하나를 더하면 관계 검사 모두 검사 불가다. 문서 02의 같은 슬롯 Expect 참조도 순서 미확정으로 남는다. |
| 11 | `relation_order.rs::earlier_start_does_not_choose_first_of_multiple_unordered_stops`. 여러 종료 중 첫 항목을 채우는 실제 변이에서 Some(EventId(1)) 대 None 검증이 실패했다. 원본 바이트 복원 후 최종 gate PASS. |
| 12 | `command_reading.rs::classification_and_roles_use_the_document_name_reader_without_trimming`: 인용/비인용 앞뒤 ASCII 공백·탭·U+00A0·U+3000, hbs_doc 판독과 분류·역할·증거 사유 일치, HC-191·원문 보존. |
| 13 | `other_command_failures_keep_the_existing_reasons` 및 기존 69개 시험. 수정한 기존 기대값은 아래 접점 절의 한 곳뿐이다. |
| 14 | `analysis_properties.rs`: 고정 seed 384개 작은 임의 UTF-8 문서/지식(0~6 명령, 종류 모든 갈래·미제공·미검증 포함)의 결정성·원문·참조·미확정, 96개 숫자 조합의 독립 관측 규칙 oracle. 한 슬롯 16/64행 구조 시험으로 새 증거 결과의 원인 복제 수가 선형임도 확인한다. |
| 15 | `docs/interfaces/hbs_plan.md` 1절 보장표, 7·8절 사유/가정, 13~15절 공개 표면·예제·경계·금지 추론·비용을 갱신했다. |
| 16 | 최종 gate PASS. 일반 의존 hbs_doc/hbs_catalog만 사용하며 Cargo.toml·Cargo.lock 불변. |
| 17 | 아래 release 측정. 1만 행의 증거·검사를 포함하는 전체 분석 중앙값 89.766ms. |

## 설계 결정과 이유

1. 기존 공개 Plan/Relations의 필드를 바꾸지 않고 `Analysis`를 추가했다. 결과에 원래 Plan과 Relations를 함께 두어 입력·슬롯·관계 인덱스의 출처를 한 스냅샷에서 확인한다. 기존 편집 영향 계약은 그대로다.
2. 증거의 `Expect`와 `CannotCheck`를 구분했다. 분류 미확정 행에는 표현을 생성하지 않으면서 분류와 증거 종류의 실패 이유를 따로 보존한다. Action/Wait에 공급된 증거도 조용히 버리지 않는다.
3. 수신·상태 위치는 공유 관측을 참조하며, 상태의 숫자는 정확한 확보 시각이 아닌 창의 끝 경계다. 판정 사실에는 숫자 타입을 쓰지 않아 증거 시각으로 대체할 수 없게 했다.
4. 새 증거 사실의 직접 근거 행은 하나다. 관측의 모든 원인 행과 근거는 슬롯에 한 번만 보관하고 `slot` / `SlotObservationIncomplete`로 연결한다. 큰 슬롯에서도 원인 행×Expect 목록을 만들지 않는다.
5. waitTime 검사는 기존 직접 대기의 읽기 결과를 사용하되 명시 키의 부재를 먼저 제외한다. 따라서 기존 시간 의미를 변경하거나 별도 숫자 파서를 두지 않는다. 표기 미정은 원래 typed 사유와 Q-43 규칙으로 표시한다.
6. 관계 검사는 T015 state가 계산된 경우에만 조건을 판별한다. state가 미확정이면 이유를 그대로 전달하고, 링크가 없는 역할 불명 행에도 검사 불가를 낸다. 해당함이 0개여도 역할 정보 부족을 숨기지 않는다.
7. 명령 조회의 중복 내부 코드를 제거하고 같은 문서 이름 판독·catalog lookup을 재사용했다. 다른 기존 미확정 사유는 바꾸지 않았다.

## 1만 행 release 측정

명령: `cargo run --release --locked -p hbs_plan --example measure_analysis`.

- Rust 1.98.1 MSVC, release 최적화. 가짜 메모리 입력 10,000행/372,981바이트.
- 증거 세 종류·Other·미제공, 자원 시작/종료, context 정의/참조, 명시 waitTime=0을 포함한다.
- 워밍업 1회 + 측정 7회. 각 표본마다 결과를 해제하고 이력을 쌓지 않는다.
- 측정 범위는 `calculate_analysis` 전체: 입력 복사·Plan·Relations·증거·검사 계산을 포함한다. 문서 파싱과 결과 해제는 제외한다. 증거/검사 각각만의 순수 시간으로 분리한 수치가 아니다. 통과 시간 기준은 없다.
- 증거 항목 5,000개, 검사 항목 9,000개. 최소 84.3785ms / 중앙값 89.766ms / 최대 94.6202ms.

출력 원문:

```text
rows=10000 bytes=372981 evidence=5000 checks=9000
ExplicitWaitTime CheckSummary { applies: 1000, does_not_apply: 0, cannot_check: 0 }
ActiveResource CheckSummary { applies: 0, does_not_apply: 1000, cannot_check: 0 }
ReferenceBeforeDefinition CheckSummary { applies: 4, does_not_apply: 6996, cannot_check: 0 }
release; warmup=1 samples=7; calculate_analysis includes plan, relations, evidence, checks and owned inputs; parsing/drop excluded
analysis_ns min=84378500 median=89766000 max=94620200
```

## gate 출력

총 네 번 실행했다. 첫 실행은 추가한 시험의 Clippy 두 항목을 고친 뒤 재실행했다. 두 번째는 구현 gate PASS였다. 세 번째는 아래 의도적 변이의 실패이며, 원본 바이트를 복원했다. 네 번째는 문서까지 포함한 최종 gate PASS다. hbs_rpc의 알려진 간헐 실패는 발생하지 않았다.

초기 Clippy 실패 부분 원문:

```text
error: you seem to be trying to use `match` for destructuring a single pattern. Consider using `if let`
   --> crates\hbs_plan\tests\checks.rs:209:9
error: constant `CONTEXT` is never used
 --> crates\hbs_plan\tests\..\fixtures\relations.rs:9:11
[gate] FAIL [clippy]: cargo failed (exit 101)
```

변이: `if let [stop] = stops.as_slice()`를 `if let Some(stop) = stops.first()`로 바꾼 상태에서 동일 gate를 실행했다. 실패 부분 원문:

```text
---- earlier_start_does_not_choose_first_of_multiple_unordered_stops stdout ----

thread 'earlier_start_does_not_choose_first_of_multiple_unordered_stops' (15328) panicked at crates\hbs_plan\tests\relation_order.rs:57:5:
assertion `left == right` failed
  left: Some(EventId(1))
 right: None
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    earlier_start_does_not_choose_first_of_multiple_unordered_stops

test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

error: test failed, to rerun pass `-p hbs_plan --test relation_order`
[gate] FAIL [tests]: cargo failed (exit 101)
```

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-5c41417010d9464f95675f3e86ba22c7.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 16 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

로컬 기록: `target/t017-final-gate.log`, `target/t017-mutation-gate.log`, `target/t017-measure.log`. 생성물은 target 아래에만 남겼다. 툴체인 설치·삭제나 별도 다운로드는 하지 않았다. 커밋 후 작업 트리는 깨끗함을 확인했다.

## 접점

추가 전: `calculate -> Plan`, `calculate_relations -> Relations`, 편집 영향 API만 있었다. 증거 표현·별도 판정 시점·세 상태의 Studio 검사 사실을 내는 표면은 없었다.

추가 후: `calculate_analysis -> Analysis`; `RowEvidence / EvidenceStatus / EvidenceShape / StoredResultProducer`; `StudioCheck / CheckSource / CheckKind / CheckMatch / CheckTarget / CheckSummary`; `Analysis::check_summary / has_unchecked`. `Rule`, `Reason`에는 갈래만 추가했다. 기존 Plan/Relations/편집 표면의 필드는 유지한다. 상대 트랙 fixture는 `crates/hbs_plan/fixtures/evidence.rs`이며 사용과 출처 해석은 설명 문서 13~15절에 있다.

기존 기대값 변경은 `tests/contract.rs::catalog_lookup_controls_alias_and_ascii_case_without_normalization`의 ` FakeAlias` 한 행이다.

- 전: `Reason::CommandMissing`
- 후: `Reason::DocumentInput(hbs_doc::Uncertainty::SurroundingWhitespace)`

빈 셀, dash, 의미 컬럼 부재, 셀 해석 미확정 사유는 기존대로이며 별도 회귀 시험도 추가했다. T015 r2 F1은 제품 로직 변경 없이 회귀 시험만 추가했다.

## 지시서와 다른 점, 남은 것

없음. 조건 대기 timeout, 실제 프레임/실측/PASS·FAIL, 저장 데이터의 생산자 연결, channel/id 판별, hilbench 정적·build·lint 출력 통로는 지시서대로 범위 밖이다. 측정은 증거·검사를 포함한 전체 분석의 합산 시간이며 설명 문서와 출력에 범위를 명시했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·Cargo.toml·Cargo.lock 변경 없음. 외부 코드 반입 없음. 수정 경로는 `crates/hbs_plan/**`, `docs/interfaces/hbs_plan.md`뿐이다.

## "연동 미검증"으로 둔 가정

- HC-205: 수신 윈도우를 슬롯의 계획 공유 관측 창으로 연결한다. 실제 수신 종료·Expect 자체 WindowTime 예외·overrun은 미정이다.
- HC-206: 상태 확보의 위치를 같은 창의 끝 부근으로만 나타낸다. 정확한 확보 ms·부근의 폭·실제 완료 기준은 미정이다.
- 기존 HC-190(기계 공급 종류/역할과 완전성), HC-191(둘레 공백 이름 판독), HC-189(ASCII waitTime), HC-194/195(관계 키 해석), T013의 시간·문서 가정을 이어받는다. 공급자의 미검증 근거 ID는 결과에 유지한다.
- 새 HC 후보는 필요하지 않았다. 판정 시점 Q-52, waitTime 표기 Q-43, 조건 대기 Q-26, 검사 출력 Q-17·Q-27을 임의로 채우지 않았다.

## 매니저에게 요청

추가 요청 없음. 접점 6의 추가 표면과 설명 문서 리뷰·병합 대상이다.

## 사용자 지시

> [dev-a] T017 r1: D:\hbstudio-wt\coord\tasks\T017-plan-evidence\brief.md를 읽고 수행

