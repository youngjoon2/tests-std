# T019 r2 보고
- Instruction-Rev: 8
- task: T019-debug-replay | round: 2 | status: done
- branch: task/T019-debug-replay | commit: 8c6c6a1914db6dae712984813ae49be7cb62d510 | gate: PASS
- base: 162c13d39cda487234520c27e18f64248f0d706b
- r1 rebase 전: 521027c9bd5f52f07c053a4926861f2ea1b8594c
- r1 rebase 후: c9fac3e2b1752cae7c5b19d0ab40b0925c51ff84

## 변경 요약

지정된 main 위로 r1을 충돌 없이 rebase하고, 그 위에 r2를 별도 커밋했다. `git range-diff`에서 r1의 전후 패치는 동일하다(`521027c = c9fac3e`).

F1을 수정했다. 실행 순서의 불완전 여부는 슬롯 내부의 Action 순서가 아니라 `order.gaps`의 scope를 따른다. 전체 TC scope는 모든 알려진 위치에, TC scope는 그 TC의 모든 위치에 표시한다. Action 순서가 확정된 슬롯도 실행 순서는 불완전할 수 있다.

범위 안에 알려진 슬롯이 없는 TC는 실행 순서상 바로 뒤 TC의 첫 슬롯 경계에만 표시한다. 그 슬롯의 명령·끝이나 두 번째 슬롯까지 표시를 넓히지 않는다. 뒤에 알려진 위치가 없으면 PlanEnd에 표시한다. PlanEnd는 기존 계약대로 gap이 하나라도 있으면 불완전하다.

F2·F3의 검증 누락을 보완했다. PlanEnd의 gap 유무와 거친 breakpoint 해소 이유를 직접 비교한다. 속성 시험에서 제품의 Action-order 판별을 복제하던 기대값을 제거하고, 리뷰 입력과 빈 TC 범위 사례를 위치별 손 기대값으로 고정했다. 접점 문서도 r2 결정 1~3에 맞췄다.

r2 변경 파일은 허용 범위의 6개다. 최종 gate에서 hbs_debug 기준 시험 20개와 속성 시험 2개를 포함한 전체 워크스페이스 검증이 통과했다. 커밋 뒤 작업 트리는 깨끗하다.

## 수용 기준별 근거

시험 파일은 `crates/hbs_debug/tests/contract.rs`, `crates/hbs_debug/tests/properties.rs`다.

| 기준 / 수정 항목 | 근거 |
|---|---|
| 9, F1, r2 결정 1 | `global_order_gap_marks_every_position_even_with_determined_action_orders`: 리뷰의 `1,1` / `2,1` / `bad,5` 입력과 빈 TC 변형. 두 슬롯의 내부 순서가 확정이어도 경계·명령·끝 여섯 위치와 PlanEnd가 모두 true다. 미확정 슬롯 생략 목록은 비어 있다. |
| 9, r2 결정 2 | `unplaced_tc_without_slots_marks_the_initial_boundary_only`: 지시서의 `2,1` / `1,bad` 입력을 그대로 고정. B(2,1)=true, C/E=false, PlanEnd=true다. |
| 9, r2 결정 2의 경계 | `empty_tc_scopes_mark_only_the_next_first_position_or_plan_end`: 알려진 TC 2/6과 빈 TC 1(앞), 3/5(중간·같은 후속 경계), 7(뒤), gap 없음. TC 6의 두 번째 슬롯과 명령·끝으로 표시가 번지지 않음을 확인한다. 파일 순서는 실행 순서와 다르다(문서 03 §1 L8, HC-040). |
| 9·10, F2 | `unplaced_rows_and_plan_supplied_impact_are_exposed`의 Continue 결과가 PlanEnd=true임을 확인. `empty_header_only_and_entirely_unplaced_plans_have_no_invented_steps`는 빈 문서·헤더만 있으면 false, 전체 scope 또는 TC scope의 미배치만 있으면 true임을 모든 조작 전후에 확인한다. |
| 8·16, F3 | `uncertain_slot_retains_every_row_and_refuses_to_enter`: Action·분류 미확정·Expect 세 breakpoint 모두 `CoarseReason::SlotOrderUndetermined`를 직접 비교. gap 없는 분류 미확정 슬롯의 `order_incomplete`는 false다. 확정 Expect의 `Observation` 검증도 유지한다. |
| 7·13·14 | 기존 속성 시험 두 개를 유지. `assert_position_facts`에서 Action-order issue로 불완전 여부를 재계산하던 기대값을 제거했다. gap 없는 계획의 표시는 false라는 불변식은 유지하며, gap 범위별 위치는 위 기준 시험이 독립 검증한다. |
| 24, r2 결정 3 | `docs/interfaces/hbs_debug.md` §3의 표시 의미·빈 TC 범위, §7의 계획/revision 짝에 대한 호출자 책임, §9의 회귀 시험 설명. |
| 1~6·11~12·15·17~23·25 | r1 보고서의 기준별 시험과 fixture를 유지하고 이번 전체 gate에서 다시 통과했다. 출처·관측·걸음·breakpoint·낡음 계약과 관찰/live 범위는 바꾸지 않았다. |
| 26 | r1 보고서의 release 1만/2만 행 측정 기록을 유지한다. r2는 결함 셋과 결정 셋의 범위로 제한하여 별도 성능 측정을 반복하지 않았다. 추가 색인의 비용은 아래와 같다. |
| 27 | 최종 gate의 format·clippy·tests·dependencies·paths PASS. 외부 일반 의존 추가 없음. |

## 설계 결정과 이유

- 슬롯 단위 `incomplete`를 없애고 각 재생 위치의 색인에 `order_incomplete`를 둔다. 빈 TC 범위의 후속 경계만 표시하려면 같은 슬롯의 경계와 명령·끝을 구분해야 한다.
- gap에서 전역 표시와 TC 집합을 준비한다. 실행 계획의 scope만 쓰며 행의 TC/Sequence를 다시 해석하거나 슬롯 내부의 미확정 이유에서 실행 순서 범위를 추론하지 않는다.
- 알려진 슬롯을 원래 순서대로 색인화하면서 TC별 첫 경계를 기록한다. 알려진 슬롯이 없는 TC는 숫자 순서상 다음 TC의 첫 경계 하나에 표시한다. gap을 가상 슬롯이나 명령으로 삽입하지 않는다.
- gap/TC 색인은 시작 시 한 번 만든다. gap마다 모든 슬롯을 훑지 않는다. 기존 시작 비용 평균 O(n log n + b log b), 추가 메모리 O(n+b), 위치 조회 O(1)의 상한을 유지한다. n은 계획 행·슬롯 수, b는 breakpoint 수다.
- PlanEnd의 불완전 표시는 모든 gap의 존재 여부를 보존한다. 명령 순서의 확정, 계획 끝 도달, 완전한 실행 경로 확인을 같은 뜻으로 취급하지 않는다.
- 계획과 시작 revision이 실제로 한 짝인지 검증하는 새 기능은 만들지 않았다. 승인된 호출자 계약을 금지 추론 절에도 명시했다.
- 최초 gate에서 새 경계 시험의 TC `0`이 `hbs_doc`의 `ZeroIdentity` 미확정으로 처리되어 실패했다. 입력 자체가 의도한 특정 TC scope가 아니었다. 유효한 양수 TC 2/6과 빈 TC 1/3/5/7로 수정했으며 제품 구현이나 손 기대값의 논리는 변경하지 않았다.

## gate 출력

각 실행 셸에서 `. .\ops\env.ps1`로 Rust 1.98.1 MSVC를 확인한 뒤 다음 명령을 순차 실행했다.

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T019-debug-replay\brief.md -ChangeBase 162c13d39cda487234520c27e18f64248f0d706b
```

첫 gate는 추가한 기준 시험의 입력 오류로 실패했고, 해당 시험 입력을 수정한 뒤 최종 gate는 PASS다. `query owned tree: missing process identifier`는 두 로그 모두에 없었다. 그 오류를 재실행으로 넘긴 일이 없다. 최초 로그는 `target/t019-gate-r2.log`, 최종 로그는 `target/t019-gate-r2-final.log`다.

첫 실패 부분과 마지막 요약부 원문:

```text
failures:

---- empty_tc_scopes_mark_only_the_next_first_position_or_plan_end stdout ----

thread 'empty_tc_scopes_mark_only_the_next_first_position_or_plan_end' (40588) panicked at crates\hbs_debug\tests\contract.rs:431:9:
assertion `left == right` failed
  left: SlotBoundary(SlotKey { tc: 1, sequence: 1 })
 right: Command { slot: SlotKey { tc: 1, sequence: 1 }, row: RowId(2) }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    empty_tc_scopes_mark_only_the_next_first_position_or_plan_end

test result: FAILED. 19 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p hbs_debug --test contract`
[gate] FAIL [tests]: cargo failed (exit 101)
```

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-b86754cb48894c399bd0fcaa8d59e56b.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

공개 타입·필드·함수 시그니처 추가나 삭제는 없다. `Position::order_incomplete`의 계약을 바로잡았다.

- 전: 슬롯 action_order의 `Reason::UnplacedRows` 여부로 슬롯 위치를 표시했다. PlanEnd는 gap 존재 여부였다. 범위 안에 위치 없는 TC의 후속 경계 표시는 없었다.
- 후: `order.gaps`의 scope가 덮는 모든 위치와 빈 TC 범위 바로 다음 첫 경계를 표시한다. PlanEnd의 gap 존재 여부 규칙은 유지한다. Action 순서의 미확정 여부와 별개다.

설명 문서는 `docs/interfaces/hbs_debug.md`다. 상대 트랙 fixture는 기존 `crates/hbs_debug/fixtures/replay.rs`이며 변경하지 않았다. 새 기준 사례는 `tests/contract.rs`에 있다. hbs_plan·hbs_doc의 접점 변경 요청은 없다.

## 지시서와 다른 점, 남은 것

gate 호출에 `-ChangeBase 162c13d39cda487234520c27e18f64248f0d706b`를 추가했다. `brief.md`의 base는 r1의 `d644b255...`로 남아 있으므로, 그대로 검사하면 rebase로 들어온 다른 작업의 변경까지 T019 변경 경로로 판정한다. 수정 지시서가 지정한 새 기준 커밋으로 검사 범위를 맞췄으며 지시서나 gate 파일을 고치지 않았다.

F1·F2·F3와 r2 결정 1·2·3의 미완료 항목은 없다. 추가 사용자 확인이나 매니저 결정이 필요한 사항은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

r2 새 의존성이나 lock 변경은 없다. rebase에서 기존 r1의 `Cargo.lock` hbs_debug 항목(hbs_catalog·hbs_doc·hbs_plan·proptest)이 새 main과 충돌 없이 맞물렸다. r1 매니페스트 변경은 그대로다. 외부 패키지 추가나 외부 코드 반입은 없다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 계획·명령 지식의 근거와 미검증 표시를 그대로 보존한다. 이번 변경은 Studio 재생 표시 계약이며 hilbench의 동작이나 실제 연동 성공을 새로 주장하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T019 r2: D:\hbstudio-wt\coord\tasks\T019-debug-replay\fix-r2.md를 읽고 수행
