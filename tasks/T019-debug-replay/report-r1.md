# T019 r1 보고
- Instruction-Rev: 8
- task: T019-debug-replay | round: 1 | status: done
- branch: task/T019-debug-replay | commit: 521027c9bd5f52f07c053a4926861f2ea1b8594c | gate: PASS
- base: d644b255c1317141d0d5c7ef44dd04be1ed92ee3

## 변경 요약

`hbs_debug`에 revision과 정확한 catalog 입력에 묶인 계획 재생을 구현했다. 첫 슬롯 경계에서 시작하여 실행 계획의 Action·Wait 순서를 따르고, Expect는 슬롯의 관측 목록으로 제공한다. 경계·명령·슬롯 끝·계획 끝을 구분한다. 여섯 조작의 가능 여부와 불가능 이유, 행 breakpoint의 해소·미해소, 세션 중 토글, 낡음과 stop을 제공한다.

계획이 미확정으로 준 슬롯은 경계만 만들며 내부 진입을 거절한다. 건너뛴 미확정 슬롯의 원래 이유는 조작 결과에 남긴다. 미배치 행과 원인은 시작부터 조회할 수 있고 모든 계획 행을 걸음 또는 비걸음 이유로 설명한다. 위치·행 조회·breakpoint 해소·조작 결과에 출처 계획을 붙인다. 시각·누적 시간·완료·판정은 만들지 않는다.

접점 문서, UI에서 포함할 가짜 fixture, 기준 시험 17개, 속성 시험 2개, 독립 release 측정 예제를 추가했다. 허용 경로 11개만 변경했으며 커밋 후 작업 트리는 깨끗하다.

## 수용 기준별 근거

시험 경로: `crates/hbs_debug/tests/contract.rs`, `crates/hbs_debug/tests/properties.rs`.

| 기준 | 근거 |
|---|---|
| 1·2·22 | `reusable_fake_fixture_has_handwritten_positions`, `assert_position_facts`, 속성 시험의 ReplayRow 출처 검사. Mode/ProgressUnit/Source/revision과 여섯 조작의 가능 여부를 확인한다. |
| 3 | `document_examples_keep_observations_and_wait_evidence_separate_from_steps`: 실행 순서 근거, 슬롯/행 식별, 미검증 분류 근거와 HC-153 보존. 위치는 원래 Plan 사실을 대여한다. |
| 4·11 | `every_position_kind_has_a_fixed_operation_matrix`, `last_command_and_last_slot_end_have_explicit_successors`. 네 위치 종류×여섯 조작, 마지막 명령·마지막 슬롯 끝. 문서 §4 표. |
| 5 | `step_in_follows_numeric_slots_and_file_action_order_with_detached_rows`, `document_examples_keep_observations_and_wait_evidence_separate_from_steps`: 뒤섞인 슬롯·떨어진 같은 슬롯 행, 문서 03 §1 L19~L20와 문서 02 §3 L52~L54. |
| 6 | 위 문서 예시 시험과 fixture의 Expect-only 슬롯. 경계·명령·슬롯 끝에서 관측을 제공하되 Expect 걸음은 없다. |
| 7 | `arbitrary_documents_catalogs_and_operations_preserve_replay_contracts`의 `assert_row_coverage`, `assert_all_reachable_rows`: 계획의 모든 행을 정확히 한 상태로 설명하고 가능한 명령 위치를 빠짐없이 걷는다. |
| 8 | `uncertain_slot_retains_every_row_and_refuses_to_enter`: 원인 행과 CommandMissing을 보존하며 알려진 Action만 걷지 않는다. |
| 9 | `unplaced_rows_and_plan_supplied_impact_are_exposed`: TC만 읽힌 gap과 두 번호 모두 읽지 못한 gap의 원인·영향 표시. `unknown_boundary_is_reported_as_skipped_only_when_its_interior_is_bypassed`: 도착과 내부 생략 구분. |
| 10 | `empty_header_only_and_entirely_unplaced_plans_have_no_invented_steps`: 세 입력과 모든 조작에 걸음이 생기지 않고 NothingToWalk/gaps를 제공한다. |
| 12 | `skipping_operations_stop_at_intermediate_breakpoints_and_can_leave_the_hit`, `breakpoint_at_initial_boundary_does_not_prevent_leaving`: 이동 구간은 현재 제외·목적 포함이며 중간 breakpoint에 정지한다. |
| 13 | 조작 행렬, 속성 시험 `assert_operation_pair`: 조회는 순수하고 execute 거절 이유가 같으며 위치·상태가 유지된다. |
| 14 | 속성 시험 두 개: 작은 문서·명령 지식·임의 조작/breakpoint/낡음/종료의 결정성 및 8종 잘못된 public Plan 참조 거절. `malformed_public_plans_are_rejected_without_repair`도 명시 오류를 확인한다. |
| 15~18 | `breakpoints_resolve_immediately_and_shared_boundary_members_remain_independent`, `deleted_or_commented_rows_stay_unresolved_and_undo_restores_the_breakpoint`, `absent_foreign_row_id_is_reported_and_preserved` 및 미배치/미확정 슬롯 시험. 같은 경계의 여러 breakpoint도 독립적으로 유지된다. |
| 19·20 | `revision_and_exact_catalog_changes_make_staleness_sticky_and_stop_still_works`, `absent_catalog_and_available_empty_catalog_remain_distinct_inputs`: undo 후 같은 내용의 새 revision, 같은 버전의 다른 명령 레코드, None/빈 catalog, sticky 낡음과 stop. |
| 21 | 제품 소스에는 PlanReplay/Plan/Command 방식만 있다. 관찰·live·capabilities·정지 요청·순번·실행 복사본 분기, IO/시계, 제품 명령 이름이 없다. |
| 23·24 | `docs/interfaces/hbs_debug.md` §1~§9: 4.8 대응, 표면·조작 행렬·오류·해소·낡음·근거·금지 추론·다음 방식의 공개 표면 변경을 명시했다. |
| 25 | `crates/hbs_debug/fixtures/replay.rs`: cfg(test), 가짜 문서/catalog, breakpoint, 조작과 손으로 정한 기대 위치. 기준 시험이 그대로 포함해 사용한다. |
| 26 | 아래 release 측정 2회 모두 기록. 입력은 최대 2만 행, 측정은 순차 실행했다. |
| 27 | 최종 gate의 architecture/dependencies/paths PASS. 일반 의존은 hbs_plan·hbs_doc 두 개, 외부 일반 의존 0개다. |

속성 시험은 각 80사례, 고정 seed 19001, 문서 최대 23행·무작위 사건 최대 63개이며 사례 사이 상태를 누적하지 않는다. 기준 기대값 옆에 문서 절·줄, HC ID, ux/접점/T019 결정 근거를 남겼다.

## 설계 결정과 이유

- 불변 `Arc<Plan>`과 시작 Revision을 소유한다. 계산된 순서·분류·미확정을 다시 만들지 않고 그 사실의 참조를 반환한다. Plan에 revision이 없으므로 입력 계획과 revision의 짝은 호출자 계약이다.
- 시작 때 행/슬롯/위치를 한 번 색인화한다. 행 목록·근거·관측 목록을 매 위치마다 복제하지 않아 한 슬롯에 행이 많아도 제곱 메모리를 쓰지 않는다. breakpoint 위치를 BTreeMap으로 모아 현재 이후의 첫 정지점을 조회한다.
- 네 위치를 명시한다. SlotEnd는 시간이나 명령 완료가 아닌 자리다. SlotEnd의 세 step은 다음 슬롯 경계로 간다. 미확정 슬롯은 내부와 SlotEnd를 만들지 않는다.
- continue·경계 step over·step out은 미확정 내부를 건너갈 수 있지만 `skipped_slots`에 원래 슬롯과 issues를 반환한다. 경계에 도착하는 것과 그 내부를 생략하는 것을 구분한다. gap은 별도로 항상 유지한다.
- breakpoint 집합은 호출자가 소유하며 세션 stop/drop과 독립적이다. 집합의 행 ID 순서를 유지하고 미해소도 보관한다. 현재 위치의 breakpoint는 떠나는 것을 막지 않는다.
- 낡음은 sticky다. revision 또는 전체 CatalogInput 내용이 다르면 이후 되돌아가도 진행할 수 없다. stop과 과거 계획 조회는 가능하다. pause는 언제나 NoPauseTarget이다.
- 공개 Plan DTO의 잘못된 참조·중복·설명 없는 미확정은 명시적으로 거절한다. 정상적인 미확정 계획은 시작한다. 검증 과정에서 순서를 정렬하거나 명령을 다시 분류하지 않는다.
- 독립 검토에서 ReplayRow가 내보내는 명령 위치의 출처 누락을 확인해 Source::Plan을 추가했다. 속성 시험에 검증을 추가한 뒤 최종 gate를 다시 통과했다.

### release 측정

명령: `cargo run --release -j 4 -p hbs_debug --example measure_replay --locked`. 최종 gate 뒤 순차 실행했다. 편차 확인을 위해 생성된 같은 release exe를 한 번 더 실행했고 아래에 두 번 모두 남긴다. Rust 1.98.1 MSVC, 최적화 release, 가짜 Action 문서, 단일 슬롯과 슬롯당 10행 두 배치다. 각 항목 1회 warmup 후 7회 중앙값, 한 번에 하나의 세션만 유지한다.

문서 파싱·계획 계산·breakpoint 입력 준비·세션 해제는 시간에서 제외한다. 시작에는 세션 색인 할당과 breakpoint 해소가 들어간다. continue/step에는 시작이 들어가지 않고 breakpoint는 0개다. step에는 루프와 결과 검사가 들어간다. 시작은 breakpoint 0개와 정확히 1,000개를 각각 측정한다. 모든 걸음 수와 마지막 위치를 검사한다. 시계 코드는 example에만 있고 제품 라이브러리에 링크되지 않는다.

단위는 ns이며 출력 그대로다.

```text
첫 실행
rows,layout,slots,positions,step_calls,start_0_ns,start_1000_ns,continue_ns,step_all_ns
10000,one_slot,1,10003,10002,2463700,2329100,500,340000
10000,ten_rows_per_slot,1000,12001,12000,2651600,2477800,400,382600
20000,one_slot,1,20003,20002,6693700,5957200,500,838800
20000,ten_rows_per_slot,2000,24001,24000,6391500,6928300,600,1554200

동일 실행 파일 재측정
rows,layout,slots,positions,step_calls,start_0_ns,start_1000_ns,continue_ns,step_all_ns
10000,one_slot,1,10003,10002,2332200,2465600,600,422900
10000,ten_rows_per_slot,1000,12001,12000,2539700,2715500,300,451700
20000,one_slot,1,20003,20002,4720200,4916300,400,868300
20000,ten_rows_per_slot,2000,24001,24000,6000100,6476000,500,1442700
```

재측정에서 행을 두 배로 늘리면 단일 슬롯 시작은 2.02배(bp0)/1.99배(bp1000), 전체 step은 2.05배였다. 슬롯당 10행에서는 시작 2.36배/2.38배, 전체 step 3.19배였다. 첫 측정의 다슬롯 전체 step은 4.06배였으므로 이 측정만으로 다슬롯의 시간 비례를 확정하지 않는다. 편차 원인은 분리하지 않았다. continue는 알려진 끝으로 색인을 따라가므로 300~600ns 수준이며 이 작은 측정치의 비율로 확장성을 판단하지 않는다.

코드상의 비용은 시작 평균 O(n log n + b log b), 추가 메모리 O(n+b), 이동 O(log b + log n + k)다(k는 이번에 생략된 미확정 슬롯 수). 각 명령에서 전체 행·슬롯·breakpoint를 다시 훑는 경로는 없다. 측정은 수용 기준의 통과 임계값이 아니며 위 관측 범위만 보고한다.

## gate 출력

첫 gate PASS 후 출처 표면 보완으로 최종 gate를 재실행했다. 두 번 모두 PASS다. notice-1이 지정한 `malformed_input_is_visible_and_connection_continues`의 `missing process identifier` 실패 발생 횟수는 **0회**이고, 다른 실패도 없었다. `hbs_rpc`는 수정하지 않았다.

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-b045d184fe0e4d39ba138a0424442d91.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

전체 실행 로그는 자기 worktree의 `target/t019-gate-r1.log`, `target/t019-gate-final.log`에 있다. 측정 로그는 `target/t019-measure.log`, `target/t019-measure-repeat.log`다. 커밋 대상이 아닌 생성물은 전부 target 아래에 두었다.

## 접점

- 설명 문서: `docs/interfaces/hbs_debug.md`.
- 공개 표면: `crates/hbs_debug/src/lib.rs`가 `model.rs`의 타입들과 `session.rs`의 Session을 내보낸다. `index.rs`는 비공개다.
- 상대 트랙 fixture: `crates/hbs_debug/fixtures/replay.rs`의 DOCUMENT, snapshot(), scenario(). `cfg(test)`이며 문서 §9의 include 예시대로 창 없는 integration test에서 사용할 수 있다.
- 사용하는 접점은 기준 main의 hbs_plan T013 확정 부분과 hbs_doc RowId·Revision뿐이다. hbs_catalog는 시험/측정 입력 생성의 dev 의존이다. 다른 접점의 변경은 없다.

## 지시서와 다른 점, 남은 것

범위 이탈과 미완료 요구사항은 없다. 설명 문서에 다음 방식의 확장 시 현재 공개 enum/생성자/결과가 바뀔 수 있음을 명시했으며 지금 쓰지 않는 live 코드는 만들지 않았다.

다른 문서에서 숫자가 우연히 같은 RowId를 넘기는 오용은 현재 문서 접점으로 식별할 수 없다. RowId·Revision·breakpoint를 같은 Editor 계보에 묶는 호출자 계약을 문서에 명시했다. 새로 연 파일의 breakpoint 대응과 문서 간 식별은 지시서대로 모델 계층 범위다.

화면은 이번 범위가 아니며 데스크톱 입력·화면/창 조회·실제 AI CLI·hilbench·장비 실행을 하지 않았다. 이 작업의 기능 검증은 모두 창 없는 시험이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반 의존 hbs_doc을 추가했고 기존 hbs_plan을 유지했다. dev 의존은 승인된 hbs_doc·hbs_catalog·proptest =1.12.0(std만)이다. Cargo.lock 변경은 hbs_debug 항목의 hbs_catalog·hbs_doc·proptest 연결 3줄뿐이며 새 외부 패키지는 없다. 외부 소스를 가져오지 않았다. 기존 저장소의 가짜 hbs_plan fixture는 시험에서 참조한다. gate가 라이선스·출처 정책을 통과했다.

## "연동 미검증"으로 둔 가정

HC-149의 슬롯 묶음/숫자 순서, HC-153의 Wait 배치, HC-154의 공급 분류와 명령 지식의 미검증 근거를 실행 계획 그대로 전달한다. fixture의 분류는 실제 설치본 조회가 아닌 가짜 공급값이다. 계산 근거의 다른 HC ID도 원래 Plan에서 읽는다. 새로운 hilbench 동작을 가정하지 않았고 가정 대장 추가 제안은 없다. SlotEnd 및 Expect 비걸음은 T019의 Studio 재생 결정이며 hilbench의 실제 완료/판정 시점이 아니다.

## 매니저에게 요청

다른 접점 변경이나 새 의존성 요청은 없다. 병합 시 지시서에 적힌 대로 등록부 4.8의 세션 중 breakpoint 해소, ux 7의 Action·Wait 진행 단위와 조작 표를 이번 접점 문서에 맞춰 반영하면 된다. 보호된 등록부/ux 문서는 수정하지 않았다.

## 사용자 지시

> [dev-b] T019 r1: D:\hbstudio-wt\coord\tasks\T019-debug-replay\brief.md를 읽고 수행

> [dev-b] T019 r1 알림: D:\hbstudio-wt\coord\tasks\T019-debug-replay\notice-1.md를 읽고 참고
