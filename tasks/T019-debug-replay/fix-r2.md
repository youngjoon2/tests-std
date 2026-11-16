# T019 r2 수정 전달
- task: T019-debug-replay | round: 2 | based_on: review-r1.md
- rebase: 필요. 브랜치 `task/T019-debug-replay`를 main `162c13d39cda487234520c27e18f64248f0d706b` 위로 rebase한 뒤 고친다. 그 main에는 T015가 들어 있고(실행 계획에서 미배치 행이 슬롯 안 사실에 미치는 범위가 좁아졌다), 아래 F1은 그 위에서만 나타난다. T020도 들어 있어 `hbs_rpc`의 간헐 실패가 고쳐져 있다.

r1에서 확인된 것: main c4bbb62 위의 시험 병합에 충돌이 없고 gate가 통과한다. Expect는 관측으로 보이고, 슬롯 끝에 시간이나 완료의 뜻이 없고, 미확정 슬롯을 건넌 사실이 결과에 남고, 관찰과 live의 값이나 분기가 없다. 리뷰어의 변이 17개 가운데 15개가 걸렸다. 이 회차는 아래 결함 셋을 고치고 매니저 결정 셋을 반영한다.

## 반드시 고칠 결함
> F1 [주요] `crates/hbs_debug/src/index.rs:162~164`(`incomplete`는 슬롯 action_order의 `UnplacedRows` 이유로만 정한다), `src/session.rs:92~94`(`order_incomplete`), `docs/interfaces/hbs_debug.md` §3 L74. 속성 시험 `tests/properties.rs:143~149`도 같은 규칙을 기대값으로 쓴다.
> - 어긴 요구: 수용 기준 9("그 행이 들어갈 수 있는 범위(그 TC, 또는 전체)의 위치에는 '순서가 불완전함'이 붙는다"), 결정 4, I4·FB-7.
> - 근거 사실: main의 `docs/interfaces/hbs_plan.md` 4절(T015)은 TC를 읽지 못하고 Sequence를 읽은 행을 이렇게 다룬다. "`OrderScope::AllTestCases`로 전체 TC 범위의 실행 순서 미확정을 보존한다. 슬롯 내부의 action_order와 observation에는 읽힌 Sequence가 같은 슬롯에만 전파한다." 즉 T015 뒤에는 슬롯 내부가 확정이어도 실행 순서는 미확정일 수 있다. 실행 계획은 그 범위를 `order.gaps`의 scope로 준다.
> - 실패 방식
>   - 입력: 헤더 뒤에 `1,1,FakeAction,,0,a` / `2,1,FakeAction,,0,b` / `bad,5,FakeAction,,0,c`. 분류는 fixture `snapshot()`이다.
>   - 시험 병합 트리에서 관찰된 것
>     - 실행 계획: gap이 하나(scope AllTestCases)이고, (1,1)·(2,1)의 action_order는 Determined다.
>     - 재생: B(1,1) → C → E(1,1) → B(2,1) → C → E(2,1)의 여섯 위치가 모두 `order_incomplete == false`다. PlanEnd만 true다. 건넌 미확정 슬롯도 없다.
>   - 기대: 셋째 행은 (1,5)가 되어 (1,1)과 (2,1) 사이에서, 또는 (2,5)가 되어 (2,1) 뒤에서 실행될 수 있다. 그 행이 들어갈 수 있는 범위가 전체이므로, 위치마다 순서가 불완전하다는 것이 보여야 한다.
>   - 지금은 화면이 이 문서를 빈틈 없는 경로처럼 처음부터 끝까지 걷게 된다.
> - T015와의 관계
>   - T019 커밋 자체(기준 d644b25)에서는 같은 입력의 두 슬롯이 미확정이었다. 그래서 두 경계가 true였다(수행한 검증 3).
>   - 이 결함은 T015가 든 main 위에 병합할 때 생긴다. 지시서는 "두 동작에서 결과가 같은 입력으로 기대값을 잡으라"고 했다. 그래서 기존 시험은 이 입력을 쓰지 않았고, 깨지지 않는다.
>   - 속성 시험의 생성기는 이 입력(`bad`나 빈 TC와 읽힌 Sequence)을 만든다. 하지만 기대값이 구현과 같은 규칙이어서 잡지 못한다.
>
> F2 [경미] `crates/hbs_debug/src/session.rs:92`(`map_or(!self.gaps().is_empty(), …)`), 설명 문서 §3 L74 "PlanEnd에서는 gap이 하나라도 있으면 true다".
> - 어긴 요구: 테스트 규칙(동작이 깨지면 실패해야 한다). 수용 기준 9와 관련된다.
> - 실패 방식: 변이 planend_complete(PlanEnd의 `order_incomplete`를 늘 false로)에서 hbs_debug 시험 19개가 모두 통과한다. 미배치 행이 있는 문서에서 계획 끝이 "완전한 경로의 끝"처럼 보여도 시험이 알리지 않는다.
>
> F3 [경미] `crates/hbs_debug/src/session.rs:280~284`(`CoarseReason`), 설명 문서 §6 표. `tests/contract.rs:315~319`는 `Resolution::SlotBoundary { .. }`만 본다.
> - 어긴 요구: 테스트 규칙. 수용 기준 16(거친 해소)과 결정 5에 관련된다.
> - 실패 방식: 변이 coarse_reason_fixed(이유를 늘 `Observation`으로)에서 시험이 모두 통과한다. 그러면 Action 순서가 미확정인 슬롯의 Action 행 breakpoint가 "Expect라서 경계로 해소됨"으로 보인다. 그래도 시험이 알리지 않는다.
> - 거친 자리로 해소됐다는 사실 자체는 보이므로 경미로 둔다.

## 매니저 결정

1. **실행 순서의 미확정은 실행 계획이 준 범위를 쓴다.** T015 뒤의 실행 계획에서는 슬롯 안의 사실(Action 순서, 관측 창)의 미확정과 실행 순서의 미확정이 따로다. 실행 순서의 미확정 범위는 실행 계획이 자리를 정하지 못한 행마다 준다(`docs\interfaces\hbs_plan.md` 4절). 재생은 그 범위를 그대로 쓴다. 이것은 범위를 다시 계산하는 것이 아니다.
   - r1 지시서의 "시험의 기대값은 두 동작에서 결과가 같은 입력으로 잡는다"는 문장은 거둔다. rebase 뒤에는 동작이 하나다. 리뷰가 지적한 대로 그 문장의 예가 이 경우를 가렸다.
2. **범위 안에 위치가 하나도 없는 미배치 행**(리뷰 "지시서의 문제" 둘째. 수용 기준 9의 보완이다).
   - 예: `2,1,FakeAction,,0,b` / `1,bad,FakeAction,,0,c`. 둘째 행은 TC 1의 어딘가에서, 곧 (2,1)보다 먼저 실행된다. 그런데 TC 1에는 알려진 슬롯이 없어 붙일 위치가 없다.
   - 이런 행이 있으면, 실행 순서에서 그 범위가 놓일 자리 바로 뒤의 첫 위치에 "순서가 불완전함"이 붙는다. 뒤에 위치가 없으면 계획의 끝에 붙는다. 위 예에서는 첫 위치인 (2,1)의 슬롯 경계다.
   - 그래서 "순서가 불완전함"은 이렇게 읽힌다: 이 위치가 속한 범위에, 또는 이 위치에 오기 직전의 자리에, 자리를 정하지 못한 행이 있을 수 있다. 설명 문서에 이 뜻을 적는다.
3. **계획과 revision의 짝은 호출자의 계약이라는 점**(보고서가 밝힌 한계)은 받아들인다. 설명 문서의 "호출자가 가정하면 안 되는 것"에도 적는다(지금은 2절에만 있다).

## 기각하거나 보류한 것과 이유

- 기각한 것은 없다. F2와 F3은 경미하지만 같은 회차에서 함께 고친다.

## 범위

- 위 결함 셋과 매니저 결정 셋. 그 밖의 변경은 하지 않는다. 공개 표면을 바꾸면 보고서 "접점" 절에 전과 후로 적는다.
- 속성 시험의 기대값이 구현과 같은 규칙을 다시 쓰지 않게 한다. 리뷰가 든 입력(TC를 읽지 못하고 Sequence는 읽은 행)과 결정 2의 입력을 기대값이 손으로 정해진 기준 시험으로 둔다.
- 설명 문서 `docs/interfaces/hbs_debug.md`가 고친 동작과 같아야 한다.
- 수정 가능 경로와 제약은 지시서(`D:\hbstudio-wt\coord\tasks\T019-debug-replay\brief.md`)와 같다. rebase로 `Cargo.lock`의 `hbs_debug` 항목이 맞물리게 한다. 새 외부 패키지는 없다.
- rebase 뒤 r1 커밋의 해시가 바뀐다. 그 위에 새 커밋으로 고친다. 보고서에 rebase 전과 후의 커밋을 적는다.
- main의 `hbs_rpc` 간헐 실패는 T020으로 고쳐졌고, rebase할 main에 들어 있다. 그래서 `notice-1.md`의 규칙은 rebase 뒤에는 쓰지 않는다. rebase 뒤의 gate에서 그 오류(`query owned tree: missing process identifier`)가 다시 나오면 다시 돌려 넘기지 말고 출력을 보고서에 적는다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T019-debug-replay\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T019-debug-replay\brief.md`
- 창의 마지막 줄: `REPORT T019 r2 <커밋> gate=PASS|FAIL`
