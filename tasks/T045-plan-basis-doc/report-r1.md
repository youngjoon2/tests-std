# T045 r1 보고
- Instruction-Rev: 10
- task: T045-plan-basis-doc | round: 1 | status: done
- branch: task/T045-plan-basis-doc | commit: 1d148cf88cd23838c21cceb002a58c84af020fd3 | gate: PASS

## 변경 요약

- `docs/interfaces/hbs_plan.md` 3절에 세 근거 목록의 포함·제외, 가정 상태 행에 대한 정확성·완전성, 순서 미보장과 중복 금지를 명시했다.
- 3.1절에 공개 `Rule` 34개 전부의 이름, 문서의 단계, `reference()`의 정확 문자열, 적용 사실을 적었다. 3.2절은 사실 사이의 전달·간접 참조를 구분하고 직접 대기·실행 순서·증거·검사 집합의 예를 제공한다. 6.1·8·13·14절의 관련 근거 문장도 맞췄다.
- T044 세 관측 시험은 새 계약에 맞게 비교한다. 새 시험은 직접 대기, 실행 순서와 Action 순서, 증거 표현 세 갈래와 별도 판정, Studio 명시 waitTime 검사 세 결과의 근거를 정확히 비교한다.
- 제품 소스·매니페스트·lock은 최종 diff에 없다. 실제 hilbench·장비·화면 확인은 수행하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 문서 3절 세 목록 표, 3.1절 Rule 34행 표, 3.2절 전달 규칙과 사실별 집합 예. 순서는 미보장이고 모든 목록의 중복은 금지한다. |
| 2 | `observation_basis.rs`의 T044 세 시험; `basis_contract.rs::direct_wait_basis_tracks_only_the_selected_time_source`, `execution_and_action_order_have_separate_exact_bases`, `evidence_shapes_and_judgment_keep_exact_direct_bases`, `studio_wait_checks_preserve_exact_basis_for_each_outcome`. 세 목록의 정확 집합을 비교한다. |
| 3 | 아래 필수 변이 세 가지가 각각 예상 시험에 걸렸다. 각 실행은 cargo 종료 101이고 값·시간 기대를 바꾸지 않은 근거 변이만으로 실패한다. |
| 4 | `rule_documentation.rs::rule_table_covers_every_variant_and_exact_reference`. 단일 갈래 목록에서 값 배열과 exhaustive match를 함께 만든다. 열거형 추가·삭제·이름 변경은 컴파일로, 문서 행 누락·추가·중복 및 참조 변경은 표 대조로 검출한다. 추가 갈래·참조 변경·문서 행 삭제 변이도 확인했다. |
| 5 | T044의 rules, 가정 상태 HC, catalog_evidence 기대 항목은 그대로다. 문서 명시 행의 존재/부재만 비교 대상에서 제외했으며 전체 목록의 중복 금지는 유지했다. 자세한 전후는 아래 설계 결정에 적었다. |
| 6 | 최종 gate PASS. `git diff --check` 통과. 기준 커밋부터 변경은 허용된 문서 한 파일과 tests 아래 네 파일뿐이다. 제품 소스·매니페스트·lock diff 없음. |

### 변이 결과

모든 변경은 이 worktree에서 하나씩 적용했다. 원본을 바이트 배열로 보관하고 `finally`에서 복구한 다음 바이트 동일성을 확인했다. 임시 스크립트와 로그는 `target/T045/` 아래에만 두었다. gate에는 복구된 제품 소스를 사용했다.

필수 세 변이는 `src/window.rs`의 슬롯 계산 마지막에서 `PlannedSlot`을 만들기 직전, 이미 계산된 관측의 `basis`만 바꿨다. 명령은 `cargo test -p hbs_plan --locked -j 4 --test observation_basis`다.

| 임시 변경 | 실패한 시험 / 관찰 |
|---|---|
| 사용하지 않은 가정 HC-213을 `basis.assume("HC-213")`으로 더함 | T044 세 시험 모두 실패. 실제 assumptions에만 HC-213이 있고 기대에는 없다. |
| 사용한 HC-153을 `basis.assumptions.retain(…)`으로 뺌 | `direct_wait_without_supplied_behavior_has_exact_observation_basis` 실패. 기대 HC-153만 실제 목록에 없다. 나머지 두 관측 시험은 통과한다. |
| 근거의 `FileRowOrder`를 `NumericSlotOrder`로 교체 | T044 세 시험 모두 rules의 정확 집합 비교에서 실패. 관측값과 `Observation::rule`은 그대로다. |

추가 검증:

| 임시 변경 | 결과 |
|---|---|
| 문서 명시 HC-041을 관측 assumptions에 한 번 더하고 세 목록을 모두 뒤집음 | T044 세 시험 모두 PASS. 이번에 보장하지 않기로 한 포함 여부와 순서를 고정하지 않는다. |
| 문서 명시 HC-041을 assumptions에 두 번 직접 추가 | T044 세 시험 모두 중복 단정으로 실패. 필터 전에 전체 목록 중복을 검사한다. |
| `NumericSlotOrder.reference()`의 HC-149를 HC-150으로 바꿈 | `rule_table_covers_every_variant_and_exact_reference` 실패. 실제 참조와 문서 참조의 차이를 표시한다. |
| 제품 Rule에 임시 갈래와 그 reference arm을 추가 | 제품은 해당 갈래를 처리하지만 문서 대조 시험의 exhaustive match가 E0004로 컴파일 실패한다. |
| 문서의 `NumericSlotOrder` 표 한 행을 삭제 | 동일 표 대조 시험 실패(실제 33행, 기대 열거형 34갈래). |

추가 표 변이의 명령은 `cargo test -p hbs_plan --locked -j 4 --test rule_documentation`다. 임시 변경은 커밋에 포함하지 않았다.

## 설계 결정과 이유

1. 기대 근거는 문서 3.1의 규칙 이름·적용 사실, 3.2의 전달 규칙, 4·5·6·8·13·14절의 도메인 규칙에서 정했다. 실행 결과나 입력 사실의 실제 basis를 복사·병합해 기대값을 만들지 않았다. 입력은 손으로 쓴 작은 가짜 CSV와 공급 명령뿐이다.
2. `tests/support/basis.rs`는 가정 대장의 상태 열을 읽는다. **문서 명시** ID만 집합 비교에서 제외하고 **가정** ID는 추가·누락 없이 비교한다. 미등록 ID나 다른 상태를 조용히 버리지 않으며, 문서 명시 행도 필터 전 중복 검사에 포함한다. 규칙과 Evidence는 전체 정확 집합을 비교한다.
3. T044 변경 전에는 assumptions 전체 길이와 항목을 고정했으므로 HC-041 같은 문서 명시 행을 더해도 실패했다. 변경 후에는 가정 상태 부분집합만 정확 비교한다. 기존 기대에 적힌 가정 HC의 추가·삭제는 없다. rules와 catalog_evidence의 정확성도 유지했다. T044 리뷰 V4처럼 문서 명시 HC-058의 포함 여부만 바꾸는 변경은 이제 계약 위반으로 단정하지 않는다. HC-213 혼입과 HC-153 누락은 계속 실패한다.
4. T044의 기존 “처음 쓰인 순서이지만 순회가 미정” 설명을 제거했다. 새 계약은 순서 자체를 보장하지 않는다. 비교는 순서를 무시하되 같은 항목이 두 번 나오면 실패한다.
5. 직접 대기 시험은 명시값과 WindowTime 선택을 각각 검증하여 사용하지 않은 시간 판독 근거가 섞이지 않게 했다. 실행 순서는 분류/시간/Params를 받지 않고 Action 순서만 분류와 HC-153을 받는 것을 따로 확인한다. 증거 표현은 관측 basis를 복제하지 않는 간접 참조 계약을 따르고, 판정 시점 근거도 별도로 검사한다. 검사 사실은 해당함·해당하지 않음·미확정 각각을 확인한다.
6. Rule 표의 참조 기대값은 문서에서 직접 읽는다. 시험에 참조 문자열 사본을 두지 않았다. 컴파일 가능한 갈래 목록은 exhaustive match와 함께 정의하여 새 갈래를 조용히 빠뜨릴 수 없게 했다. 의미·적용 사실의 문장 자체는 문서 검토와 사실별 행동 시험으로 확인한다.

문서로 정할 수 없는 추가 기대 항목은 없다. 목록 순서와 문서 명시 HC의 assumptions 포함 여부는 미확정 구현 추측이 아니라 이번 결정으로 **보장하지 않는 항목**이다.

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T045-plan-basis-doc\brief.md`. PowerShell에서 직접 실행했고 cargo를 동시에 실행하지 않았다. 마지막 출력은 다음과 같다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-97e687120f38453cbfecbfefb90b40a9.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

## 접점

실행 계획 접점 6의 3절을 지시서 매니저 결정 1·2·3·5에 따라 변경했다. 공개 Rust 표면에는 변경이 없다. 기존 fixture도 그대로이며 새 정확 집합 예는 `tests/basis_contract.rs`와 T044 `tests/observation_basis.rs`에 있다.

순서 문장:

- 전: “`Basis`는 다음 세 항목을 분리한다. 각 목록은 처음 쓰인 순서이며 같은 항목의 중복을 제거한다.”
- 후: “`Basis`는 다음 세 항목을 분리한다. 세 목록 모두 같은 항목의 중복이 없다. 목록의 순서는 약속하지 않으며, 화면은 자기 기준으로 정렬한다.”

assumptions 문장:

- 전: “문서 읽기와 Studio 계산에 사용한 HC ID. HC-020처럼 문서 명시 해석도 포함한다. 목록의 존재는 실제 연동 확인을 뜻하지 않는다.”
- 후(포함): “문서 판독·Studio 계산에서 그 사실이 기댄 HC ID 가운데 가정 대장의 상태가 **가정**인 행 전부. 그 사실에 쓰지 않은 가정 행은 넣지 않는다.”
- 후(제외/미보장): “**문서 명시** 행은 `Rule::reference()`로 드러낸다. 그 ID가 이 목록에도 있는지 없는지는 약속하지 않는다. 공급값의 `Evidence` 안에 있는 HC ID를 이 목록으로 옮겨 세지 않으며, 규칙의 참조에 적힌 HC 전체를 복사하는 목록도 아니다.”

그 밖에 rules와 catalog_evidence의 포함/제외를 명시했고 규칙 전수 표와 전달 규칙을 추가했다. 13절의 기존 “kind.basis와 representation.basis에는 … 분류 … 해당 증거 규칙 …” 표현은 kind의 조회·종류 근거와 representation에서 합쳐지는 분류·표현 근거를 분리하여 명확히 했다.

## 지시서와 다른 점, 남은 것

없음. 보호 경로는 허용된 `docs/interfaces/hbs_plan.md`만 수정했다. 데스크톱 입력·화면 읽기·프로세스 열거는 하지 않았다. 제품 소스의 임시 변이는 지시서 수용 기준 3의 검증에 한해서 적용하고 원래 바이트로 되돌렸다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 외부 코드·의존성을 가져오지 않았고 매니페스트와 lock을 바꾸지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 제안이나 상태 변경 없음. 기존 가정 대장의 행 상태를 그대로 사용한다. 가짜 공급값에는 `Evidence::Unverified`를 사용하며 시험 통과를 실제 hilbench 연동 확인으로 취급하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T045 r1: D:\hbstudio-wt\coord\tasks\T045-plan-basis-doc\brief.md를 읽고 수행
