# T019 r1 리뷰
- task: T019-debug-replay | round: 1 | reviewed_commit: 521027c9bd5f52f07c053a4926861f2ea1b8594c
- main_at_review: c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9 | merge_tree: 10a4849e61c9b167a837a917a56ff8ace6839d1d | conflict: 없음
- gate_on_merge: PASS (hbs_rpc 간헐 실패 0회) | verdict: 수정 필요 (주요 1, 경미 2)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 앞선 시험 병합: 처음에는 main 287d222f159e1415755e40522dc265ea7e014d47 위에서 했다(merge_tree `c61e709fc647bb8432eafe1f2a2a90637f0a1181`, gate PASS, 시험 226개). 그 뒤 main이 c4bbb62로 움직였다. 287d222..c4bbb62는 `docs/contracts`의 두 파일뿐이다. 매니저의 요청대로 c4bbb62 위에서 시험 병합과 gate를 다시 했고, 머리의 값은 그 결과다.

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9`. 브랜치의 기준은 d644b25이고 커밋은 하나다(`rev-list --count d644b25..521027c` = 1). 기준 뒤에 main에 들어온 코드는 T015(hbs_plan)다.
   - 2~4단계: `switch --detach c4bbb62` → `merge --no-ff --no-edit 521027c` 충돌 없음. 시험 병합 커밋은 `f9c71d68e8913ada79a80ea0849db0916c1d8d39`, `HEAD^{tree}`는 `10a4849e61c9b167a837a917a56ff8ace6839d1d`다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤 main의 `tools\gate.ps1 -Tree $wt -Brief …\T019-debug-replay\brief.md -ChangeBase c4bbb62…`를 돌렸다. 시작 전 여유 commit은 13.5 GiB였다.
     - 결과: PASS, exit 0. 통과한 시험은 226개이고, hbs_debug는 contract 17, properties 2다. hbs_rpc 간헐 실패는 만나지 않았다.
   - 6단계: `git diff --stat c4bbb62...521027c` → 11개 파일이다. `Cargo.lock`, `crates/hbs_debug/**`(Cargo.toml, examples, fixtures, src 4, tests 2), `docs/interfaces/hbs_debug.md`가 바뀌었다. 모두 수정 가능 경로와 허용된 보호 경로 안이다. gate도 "11 changed paths authorized"다.
   - 줄바꿈: `git ls-files --eol`로 보면 바뀐 11개 파일이 모두 `i/lf w/lf`다.
2. **구현을 읽기 전에 문서에서 계산한 기대값**
   - 표기: B=슬롯 경계, C=명령, E=슬롯 끝. 분류는 가짜 명령 지식이 준다.

   | 입력 | 기대(근거) | 구현과 시험 |
   |---|---|---|
   | 문서 03 §1 L19~L20: (1,1)에 Action 100, Action 300, Expect 1000 | step in: B(1,1) → C(A100) → C(A300) → E(1,1) → 끝. Expect에는 서지 않고, B·C·E에서 관측으로 보인다(§1 L9, 결정 2·3) | 같다. `document_examples_keep_observations_and_wait_evidence_separate_from_steps` |
   | 문서 02 §3 L51~L54 | B(1,1) → C(SetContextValue) → E(1,1) → B(1,2) → C(Wait) → E(1,2) → 끝. ExpectContextValue는 관측이다 | 같다. 같은 시험 |
   | 파일에서 뒤섞인 TC#·Sequence, 떨어진 같은 슬롯 행 | TC#, Sequence 오름차순으로 슬롯을 걷고, 슬롯 안은 Action·Wait 파일 순서(L8·L9, HC-040·041·149·153) | 같다. `step_in_follows_numeric_slots_and_file_action_order_with_detached_rows`, fixture `scenario()` |
   | 슬롯 경계에서 step over / step out | 다음 슬롯 경계 / 다음 TC의 첫 슬롯 경계(ux 7 L205·L207) | 같다. `every_position_kind_has_a_fixed_operation_matrix` |
   | pause | 늘 불가. 멈출 대상이 없다(ux L203) | 같다. 낡거나 끝난 세션에서도 같은 이유다 |
   | Action 순서가 미확정인 슬롯 | 경계에는 선다. 안으로 들어갈 수 없고, 이유는 계획의 원인이다. 건너면 건넌 사실이 남는다(결정 4) | 같다. `uncertain_slot_retains_every_row_and_refuses_to_enter`, `unknown_boundary_is_reported_as_skipped_only_when_its_interior_is_bypassed` |
   | 미배치 행 | 그 행이 들어갈 수 있는 범위의 위치에 "순서가 불완전함"이 붙는다(기준 9). 범위는 TC를 읽었으면 그 TC, 못 읽었으면 전체다 | **TC를 읽지 못하고 Sequence는 읽은 행에서 다르다(F1)** |
   | 빈 문서, 헤더만 있는 문서, 모든 행의 TC를 못 읽은 문서 | 걸음이 없고 걸을 것이 없다는 이유가 보인다 | 같다. `empty_header_only_and_entirely_unplaced_plans_have_no_invented_steps` |

   - 문서가 정하지 않은 것은 기대값을 만들지 않았다: 슬롯 끝에서 각 step의 행선지, 계획 끝의 "순서 불완전". 둘 다 설명 문서가 정했다(§4 L102, §3 L74).
3. **미배치 행의 세 경우 찔러 보기** (review worktree 안의 임시 시험 `crates/hbs_debug/tests/zz_review_probe.rs`. 지금은 지웠다)
   - 입력: 헤더 뒤에 `1,1,FakeAction,,0,a` / `2,1,FakeAction,,0,b`와 셋째 행 하나. 분류는 `fixtures/replay.rs`의 `snapshot()`이 준다. step in을 반복하되, 불가능하면 step over로 걸었다. 결과는 위치마다 `order_incomplete` 값이다.

   | 셋째 행 | gap scope | T015가 든 시험 병합 트리 | T019 커밋 자체(기준 d644b25, T015 전) |
   |---|---|---|---|
   | `bad,5,FakeAction,,0,c` (TC 못 읽음, Sequence 읽음) | AllTestCases | (1,1)·(2,1)의 action_order가 Determined다. 그래서 B·C·E 여섯 위치가 모두 **false**이고, PlanEnd만 true다 | 두 슬롯이 미확정이다. B(1,1)·B(2,1)이 true이고 PlanEnd도 true다 |
   | `bad,1,…` | AllTestCases | B 둘 true, PlanEnd true | 같다 |
   | `1,bad,…` | TestCase(1) | B(1,1) true. TC 2의 위치는 false다 | 같다 |
   | `bad,bad,…` | AllTestCases | B 둘 true, PlanEnd true | 같다 |

   - 287d222와 c4bbb62의 hbs_plan은 같다(그 사이의 커밋은 문서뿐이다). 그래서 첫 줄의 결과는 c4bbb62 병합 트리에도 그대로다.
   - 같은 시험으로 TC 1이 (1,1) det, (1,2) 분류 미확정, (1,3) det이고 TC 2가 (2,1)인 문서를 걸었다. B(1,1)에서 step out을 하면 B(2,1)에 서고, `skipped_slots`는 [(1,2)]다. 기대와 같다.
4. **코드 읽기** (diff 전체와 병합 상태의 파일)
   - `index.rs`: 계획을 한 번 색인한다.
     - 노드 순서: 슬롯마다 경계가 있고, Action 순서가 Determined이면 명령과 슬롯 끝이 이어진다. 마지막이 PlanEnd다.
     - 미확정 슬롯은 경계 노드만 만들고 `blocked`에 넣는다.
     - 검증: 모든 행이 슬롯이나 gap 하나에만 있는지, Action 순서가 그 슬롯의 Action·Wait 전부인지 본다. 원인 없는 미확정은 `InvalidPlan`으로 거절한다.
     - 다음 TC와 다음 경계는 뒤에서부터 한 번 계산한다.
   - `session.rs`
     - 조작: continue는 PlanEnd, 경계의 step over는 다음 경계, 경계의 step out은 다음 TC, 명령의 step out은 슬롯 끝으로 간다. 나머지는 다음 노드다.
     - breakpoint는 `(현재 제외, 목적 포함]` 범위의 첫 정지점에서 멈춘다.
     - 건넌 미확정 슬롯은 `blocked.range(previous..cursor)`다. 출발 경계는 포함하고 도착 경계는 제외한다.
     - `availability`의 우선순위는 설명 문서 §5와 같다.
     - `unreachable!` 셋은 시작할 때 검증한 불변식이다(ER-5 "panic은 깨진 내부 불변식에만").
   - `model.rs`: `Source`, `Mode`, `ProgressUnit`은 값이 하나씩이다(Plan, PlanReplay, Command). 관찰·live의 값이나 분기는 없다.
   - 제품 소스를 검색했다. 문자열 리터럴(명령 이름)이 없다. 시계·파일·프로세스·네트워크·스레드·환경 변수도 없다. T015의 표면(자원, context, relation, impact)도 쓰지 않는다(결정 12).
   - `examples/measure_replay.rs`
     - 입력은 1만, 2만 행이고 2만을 넘지 않는다.
     - `Instant`는 example에만 있다. 세션은 한 번에 하나만 살아 있다.
     - debug 빌드에서는 실행을 거부한다.
     - 측정은 다시 돌리지 않았다(통과 기준이 아니다).
   - `fixtures/replay.rs`: `#![cfg(test)]`이고, 이름은 모두 Fake/가짜다. 기대 위치는 손으로 적었다.
   - 의존: 일반 의존은 hbs_plan, hbs_doc이다. dev 의존은 hbs_doc, hbs_catalog, proptest =1.12.0(std)이다. `Cargo.lock`은 hbs_debug 항목의 3줄만 바뀌었다. 새 외부 패키지는 없다.
   - private 값: 사용자 경로, 포트, 주소, 계정이 없다.
5. **변이 시험** (한 번에 하나씩. 매번 `crates/hbs_debug/src`를 되돌리고 `cargo test -j 4 -p hbs_debug --test contract --test properties`. 287d222 병합 트리에서 했다. 스크립트는 scratchpad에 있다)

   | 변이 | 내용 | 결과 |
   |---|---|---|
   | skip_includes_arrival | 미확정 경계에 막 도착한 것도 건넌 것으로 보고 | 잡힘(1) |
   | skip_never | 건넌 미확정 슬롯을 보고하지 않음 | 잡힘(2) |
   | stop_at_current | 지금 위치의 breakpoint가 떠나는 것을 막음 | 잡힘(6) |
   | ignore_intermediate | 건너는 사이의 breakpoint를 무시 | 잡힘(4) |
   | stepout_next_boundary | 경계의 step out이 다음 경계로 감 | 잡힘(1) |
   | stepover_enters | 경계의 step over가 슬롯 안으로 들어감 | 잡힘(3) |
   | **planend_complete** | PlanEnd의 `order_incomplete`가 늘 false | **살아남음(F2)** |
   | stale_revision_only | 낡음 판단에서 명령 지식 입력을 무시 | 잡힘(2) |
   | stale_not_sticky | 옛 입력을 다시 알리면 현재로 돌아감 | 잡힘(1) |
   | stale_moves | 낡은 세션이 진행함 | 잡힘(1) |
   | enter_unknown | 미확정 슬롯 안으로 step in 허용 | 잡힘(2) |
   | coarse_never_stops | 거친 해소(경계)의 breakpoint가 멈추지 않음 | 잡힘(2) |
   | **coarse_reason_fixed** | 거친 해소의 이유가 늘 `Observation` | **살아남음(F3)** |
   | stop_twice | 끝난 세션에 stop이 다시 됨 | 잡힘(1) |
   | observe_unknown | 분류 미확정 행도 관측 목록에 넣음 | 잡힘(1) |
   | next_tc_flat | 다음 TC 계산이 다음 경계와 같음 | 잡힘(1) |
   | disable_ignored | breakpoint를 꺼도 남음 | 잡힘(1) |

   - 17개 가운데 15개가 잡혔다. 괄호는 실패한 시험 수다. 끝난 뒤 `git status --porcelain`은 임시 시험 파일 하나만 보였고, 그 파일은 지웠다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | `mode()`, `progress_unit()`, `start(plan, revision, …)`. fixture 시험 |
| 2 | 확인됨 | 위치·조작 결과·해소·행 설명에 `Source::Plan`이 붙는다. `Position`에 시각, 경과 시간, 판정 필드가 없다. 슬롯의 계획 사실은 계획 참조로만 읽는다(지시서 "그 밖의 제약" 허용 범위) |
| 3 | 확인됨 | `slot`, `command`, `order_basis`, `slot.action_order.basis`(HC-153, 미검증 근거). 시험 확인 |
| 4 | 확인됨 | `Location` 네 종류 |
| 5 | 확인됨 | 수행한 검증 2의 표 |
| 6 | 확인됨 | `observations`는 파일 순서 목록이다. 실행 순서가 아니라는 말이 문서 §3과 타입 주석에 있다 |
| 7 | 확인됨 | `assert_row_coverage`(속성 시험), 변이 observe_unknown |
| 8 | 확인됨 | 수행한 검증 2·5 |
| 9 | **미충족(F1)** | 시작 결과에 미배치 행이 모두 보고되는 것(`gaps()`), 그 행을 어느 슬롯에도 끼우지 않는 것은 확인됨. "들어갈 수 있는 범위의 위치에 순서가 불완전함"은 T015가 든 main 위에서 TC를 읽지 못한 행에 대해 맞지 않는다 |
| 10 | 확인됨 | 세 입력 × 여섯 조작 |
| 11 | 확인됨 | 조작 행렬 시험(위치 넷 × 조작 여섯)과 슬롯 끝·계획 끝 시험. 설명 문서 §4 표 |
| 12 | 확인됨 | 변이 stop_at_current, ignore_intermediate |
| 13 | 확인됨 | `assert_operation_pair`(조회의 순수성, 같은 거절 이유, 위치 불변). 이유 여섯 갈래 |
| 14 | 확인됨 | 속성 시험 두 개(80사례, 고정 seed. 낡음·끝남·없는 행 ID 포함) |
| 15 | 확인됨 | `Breakpoints`는 호출자가 소유하고 stop 뒤에도 그대로다. 행 ID를 쓴다 |
| 16 | 확인됨(F3 경미) | 해소의 세 갈래가 보이고 시험이 있다. 거친 해소의 이유(Observation / SlotOrderUndetermined)를 고정하는 시험이 없다 |
| 17 | 확인됨 | 삭제·주석화 → RowAbsent, undo → 다시 해소 |
| 18 | 확인됨 | `set_breakpoint`, `replace_breakpoints`. 변이 disable_ignored |
| 19 | 확인됨 | undo 뒤 같은 내용의 새 revision, 같은 버전 라벨의 다른 명령 레코드, None과 빈 스냅샷 |
| 20 | 확인됨 | 낡음은 되돌아가지 않고, 진행은 불가, stop은 가능, 위치에 낡음이 붙는다 |
| 21 | 확인됨 | 수행한 검증 4. 관찰·live의 값, 빈 분기, 쓰이지 않는 코드가 없다 |
| 22 | 확인됨 | 공통 보장 다섯이 계획 재생으로 시험된다. pause는 "불가능(이유)"다 |
| 23 | 확인됨 | 설명 문서 §8. 공개 enum과 생성자가 깨지는 변경이라고 밝혔다 |
| 24 | 확인됨 | 설명 문서 §1~§9. 기준이 든 "가정하면 안 되는 것" 넷이 §7에 있다(L136~L139) |
| 25 | 확인됨 | `fixtures/replay.rs`. `#![cfg(test)]`이고 가짜임을 밝혔다 |
| 26 | 확인됨 | 보고서에 두 번 측정한 값과 조건, 방법이 있다. 여러 슬롯 배치의 전체 step은 행이 두 배일 때 3.19배·4.06배였고 보고서가 그렇게 밝혔다. 통과 기준은 아니다 |
| 27 | 확인됨 | gate의 Architecture PASS. 일반 의존 둘 |

## 결함

F1 [주요] `crates/hbs_debug/src/index.rs:162~164`(`incomplete`는 슬롯 action_order의 `UnplacedRows` 이유로만 정한다), `src/session.rs:92~94`(`order_incomplete`), `docs/interfaces/hbs_debug.md` §3 L74. 속성 시험 `tests/properties.rs:143~149`도 같은 규칙을 기대값으로 쓴다.
- 어긴 요구: 수용 기준 9("그 행이 들어갈 수 있는 범위(그 TC, 또는 전체)의 위치에는 '순서가 불완전함'이 붙는다"), 결정 4, I4·FB-7.
- 근거 사실: main의 `docs/interfaces/hbs_plan.md` 4절(T015)은 TC를 읽지 못하고 Sequence를 읽은 행을 이렇게 다룬다. "`OrderScope::AllTestCases`로 전체 TC 범위의 실행 순서 미확정을 보존한다. 슬롯 내부의 action_order와 observation에는 읽힌 Sequence가 같은 슬롯에만 전파한다." 즉 T015 뒤에는 슬롯 내부가 확정이어도 실행 순서는 미확정일 수 있다. 실행 계획은 그 범위를 `order.gaps`의 scope로 준다.
- 실패 방식
  - 입력: 헤더 뒤에 `1,1,FakeAction,,0,a` / `2,1,FakeAction,,0,b` / `bad,5,FakeAction,,0,c`. 분류는 fixture `snapshot()`이다.
  - 시험 병합 트리에서 관찰된 것
    - 실행 계획: gap이 하나(scope AllTestCases)이고, (1,1)·(2,1)의 action_order는 Determined다.
    - 재생: B(1,1) → C → E(1,1) → B(2,1) → C → E(2,1)의 여섯 위치가 모두 `order_incomplete == false`다. PlanEnd만 true다. 건넌 미확정 슬롯도 없다.
  - 기대: 셋째 행은 (1,5)가 되어 (1,1)과 (2,1) 사이에서, 또는 (2,5)가 되어 (2,1) 뒤에서 실행될 수 있다. 그 행이 들어갈 수 있는 범위가 전체이므로, 위치마다 순서가 불완전하다는 것이 보여야 한다.
  - 지금은 화면이 이 문서를 빈틈 없는 경로처럼 처음부터 끝까지 걷게 된다.
- T015와의 관계
  - T019 커밋 자체(기준 d644b25)에서는 같은 입력의 두 슬롯이 미확정이었다. 그래서 두 경계가 true였다(수행한 검증 3).
  - 이 결함은 T015가 든 main 위에 병합할 때 생긴다. 지시서는 "두 동작에서 결과가 같은 입력으로 기대값을 잡으라"고 했다. 그래서 기존 시험은 이 입력을 쓰지 않았고, 깨지지 않는다.
  - 속성 시험의 생성기는 이 입력(`bad`나 빈 TC와 읽힌 Sequence)을 만든다. 하지만 기대값이 구현과 같은 규칙이어서 잡지 못한다.

F2 [경미] `crates/hbs_debug/src/session.rs:92`(`map_or(!self.gaps().is_empty(), …)`), 설명 문서 §3 L74 "PlanEnd에서는 gap이 하나라도 있으면 true다".
- 어긴 요구: 테스트 규칙(동작이 깨지면 실패해야 한다). 수용 기준 9와 관련된다.
- 실패 방식: 변이 planend_complete(PlanEnd의 `order_incomplete`를 늘 false로)에서 hbs_debug 시험 19개가 모두 통과한다. 미배치 행이 있는 문서에서 계획 끝이 "완전한 경로의 끝"처럼 보여도 시험이 알리지 않는다.

F3 [경미] `crates/hbs_debug/src/session.rs:280~284`(`CoarseReason`), 설명 문서 §6 표. `tests/contract.rs:315~319`는 `Resolution::SlotBoundary { .. }`만 본다.
- 어긴 요구: 테스트 규칙. 수용 기준 16(거친 해소)과 결정 5에 관련된다.
- 실패 방식: 변이 coarse_reason_fixed(이유를 늘 `Observation`으로)에서 시험이 모두 통과한다. 그러면 Action 순서가 미확정인 슬롯의 Action 행 breakpoint가 "Expect라서 경계로 해소됨"으로 보인다. 그래도 시험이 알리지 않는다.
- 거친 자리로 해소됐다는 사실 자체는 보이므로 경미로 둔다.

## 지시서의 문제

- 지시서 "그 밖의 제약" L122의 문장이다. "재생은 실행 계획이 준 미확정을 그대로 쓰고, 그 범위를 스스로 계산하지 않는다. 시험의 기대값은 두 동작에서 결과가 같은 입력으로 잡는다(예: TC#와 Sequence를 둘 다 읽지 못한 행, TC#만 읽은 행)."
  - 예로 든 두 입력은 T015 전후로 결과가 같다. 결과가 달라지는 유일한 입력(TC만 못 읽은 행)은 예에 없다.
  - 그래서 "슬롯 action_order의 이유만 쓴다"는 설계가 지시서와 맞는 것처럼 읽힐 수 있었다.
  - 모순은 아니다. 기준 9가 범위를 "(그 TC, 또는 전체)"로 적었고, 실행 계획이 그 범위를 gap의 scope로 준다. 이 범위를 쓰는 것은 다시 계산하는 것이 아니다. 그래서 F1은 결함으로 셌다.
- 기준이 정하지 않은 경우가 하나 있다.
  - 입력: TC를 읽었으나 그 TC에 알려진 슬롯이 없는 미배치 행. 예: `2,1,FakeAction,,0,b` / `1,bad,FakeAction,,0,c`.
  - 이 행은 (2,1)보다 먼저 실행된다. 그러나 기준 9의 "그 TC의 위치"가 하나도 없다. 그래서 구현은 PlanEnd 말고 아무 위치에도 표시를 달지 않는다. T015 전후가 같다.
  - 첫 위치 B(2,1)에서는 앞에 순서가 빠져 있다는 것이 보이지 않는다. 기준 문장 밖이라 결함으로 세지 않았다. 매니저가 정할 일이다.

## 확인하지 못한 것과 이유

- 실제 창에서의 동작(현재 위치 강조, breakpoint 표시, 키): 이번 범위에 화면이 없다. UI의 M3 작업에서 사람이 확인한다.
- 실제 hilbench가 필요한 것: 계획 재생은 hilbench의 실제 명령 순서를 확인하지 않는다(문서 03 §6 L85). 분류는 가짜 명령 지식이 준다. 실행 계획을 통해 받은 분류의 근거(HC-154 등)는 연동 미검증이다.
- 측정: 보고서의 값을 다시 측정하지 않았다. 여러 슬롯 배치에서 시간이 행 수에 비례하는지는 보고서도 확정하지 않았다. 코드 읽기로는 각 조작이 전체 행이나 breakpoint를 다시 훑지 않는다.
- UI 트랙이 다른 크레이트의 시험에서 fixture를 `#[path]`로 포함하는 것: 직접 해 보지 않았다. 이 크레이트의 시험이 같은 방식으로 포함해 쓰는 것만 확인했다.
- 계획과 revision의 짝(보고서가 밝힌 한계)
  - `Revision`은 "Monotone within one Editor … Not a content hash or a global identity"(`hbs_doc/src/edit.rs:11`)다. `Plan`에는 revision이 없다. 그래서 세션은 받은 계획이 그 revision에서 나왔는지, 다른 Editor의 같은 숫자 revision인지 알 수 없다.
  - 설명 문서 §2 L59가 이것을 호출자의 계약으로 밝혔다. §7에는 "낡은 세션의 RowId·Span·위치를 현재 문서에 그대로 적용하지 않는다"가 있다.
  - 리뷰어 의견: 4.8 "세션은 하나의 revision에 묶인다"에 비추어 받아들일 만하다. 세션은 시작 revision을 들고 있고, 다른 revision을 알리면 되돌릴 수 없는 낡음이 된다. 문서의 계보를 아는 것은 모델 계층(`hbs_project`)이고, 그 일을 이 모듈 안에서 검증하려면 hbs_doc이나 hbs_plan의 접점이 바뀌어야 한다(이번 범위 밖).
  - 다만 이 문장이 §7("가정하면 안 되는 것" 목록)이 아니라 §2에 있다. 모델 계층의 지시서에 이 계약을 옮겨 적는 편이 좋다.

## gate 출력

c4bbb62 위 시험 병합 트리. 전체 로그는 `D:\hbstudio-wt\review-2\target\t019r1-gate-c4bbb62.log`다. clippy 단계의 `NativeCommandError` 줄은 cargo가 stderr에 쓴 진행 줄을 PowerShell이 감싼 것이고, 실패가 아니다.

```text
[gate] START inputs
> git merge-base --is-ancestor d644b255c1317141d0d5c7ef44dd04be1ed92ee3 HEAD
> git merge-base --is-ancestor c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T019-debug-replay\brief.md; change-base=c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_plan)
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_debug)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.63s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review-2\target
...
     Running tests\contract.rs (target\debug\deps\contract-04a33cfbad976e92.exe)
running 17 tests
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-a2214097de53b920.exe)
running 2 tests
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
...
(전체 226개 통과, 실패 0)
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-aab03278b9fb401cb3469f17574f6bfd.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
