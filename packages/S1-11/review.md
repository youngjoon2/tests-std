# S1-11 검토
- reviewed_commit: 61dc60c4dacaadca16abbc8563db80ec189991ba | base: 49f9e9cdb08e6d4da18f5336fd597aea0b1f95b8 | verdict: 수정 필요

## 수행한 검증
- 읽은 것: `AGENTS.md`(worktree), `brief.md`, `scope.txt`, `docs/interfaces/hbs_engine.md` 전체, `S1-C/decisions.md` 전체, `hbs_cli.md` 6.5·6.6·8.4절. 계획기와 맞는지 보려고 `hbs_plan`의 한계 대기(`action.rs`), 안전 상태 낮추기(`roles.rs`, `observe.rs`), 값 묶기(`value.rs`), `hbs_bench::LimitBinding`, `hbs_catalog`의 필드 타입 규칙도 읽었다.
- `git diff 49f9e9c...61dc60c`(22개 파일, 7425줄 더함 77줄 지움)를 끝까지 읽었다: `src/` 아래 `engine.rs fit.rs guard.rs judge.rs lib.rs run.rs`, `tests/` 아래 `context fitting guard harness inputs lines lost properties replay replies safing scenarios surface windows`, 지운 `skeleton`.
- 범위: 바뀐 경로는 모두 `crates/hbs_engine/src/*.rs`나 `crates/hbs_engine/tests/**`다. `Cargo.toml`과 lock은 바뀌지 않았다. 커밋 메시지는 `S1-11: ...` 꼴이고 귀속 줄이 있다. 작업 트리는 깨끗하다.
- 찾아본 것: `src`와 `tests`에 `std::fs`, `include_str`, `std::env`, 스레드, 시계, `HashMap`, `HashSet`, `sleep`, `#[ignore]`이 없다. `src`에는 `unwrap`, `expect`, `panic!`, `unreachable!`가 없다(`unwrap_or` 셋뿐이다). `allow`와 `expect` 속성도 없다. `hbs_engine`에는 `NotInThisStage`가 남지 않았다. `hbs_cli`는 엔진의 그 갈래를 이름으로 쓰지 않는다.
- `CheckedCall`을 짓는 곳은 `guard.rs`의 `read`와 `Admitted::next` 둘뿐이다. 모듈 밖에서는 `parts()`(`pub(crate)`, 빌림)로만 내용을 본다. `Run`은 입력마다 복제되지만 그 안에 `CheckedCall`이 없다. `Engine`과 `Effect`에는 `Clone`이 없다.
- 시험마다 어떤 변이를 잡는지 따져 보았다. 아래 결함 F1~F4와 F8이 잡히지 않는 변이다.
- cargo와 gate는 돌리지 않았다(주도 세션의 지시가 없다).

## 수용 기준 대조
1. 13절 항목: 시뮬레이터 시나리오 다섯(`scenarios`), 재생 둘(`replay`), 11절 사례를 모두 맞춰 보았다. `limit_runtime`, `limit_rules`, `unbound_runtime`, `effect_refused`, `precondition_*`는 `guard`에, `args_mismatch`는 `fitting`에 있다. `setup_expect_fails`, `teardown_*`, `earlier_error`는 `context`, `weak_origin`, `observation_gap`, `edge_straddle`, `too_few_samples`는 `windows`, `reply_*`는 `replies`, `end_state_*`와 `two_roles`는 `safing`, `port_lost*`는 `lost`에 있다. 결정성은 `scenarios`와 `properties`가, 4.4절의 받지 않는 입력은 `inputs`와 `properties`가 본다. 거부 사례마다 호출 기록을 단언한다. 속성 시험에는 `failure_persistence: None`이 있다. 충족이다. 다만 이 꾸러미의 목표("계약 문서가 보장한다고 적은 동작이 시험으로 확인된다")에는 F1과 F2의 빈 곳이 있다.
2. `NotInThisStage`는 없다. 골격 시험(여덟 계획이 `NotInThisStage`)은 `fitting::every_runnable_plan_of_the_slice_fits_its_declarations`(여덟 계획이 맞는다)로 바뀌었다. 충족이다.
3. gate는 확인하지 못했다(`report.md`가 없다. "확인하지 못한 것").
4. 기준 사건 여덟을 머리와 꼬리를 뺀 몸과 줄마다 `==`로 견준다(`assert_lines`). fixture는 고치지 않았다. 코드로는 충족이다. 통과 여부는 실행하지 않아 모른다.
5. `limit_runtime`은 최대 24 V 프로필로 지은 계획을 `dut_board_a()`로 돌린다. `unbound_runtime`은 `dut_board_a()`로 지은 계획을 `dut_no_feeds()`로 돌린다. 충족이다.
6. 가드는 깎지 않고 거부한다. 항목은 `AboveMax`, `Negative`, `Incomparable`로 가른다. 인자 이름이 선언과 맞지 않으면 `ContextMismatch`다. `CheckedCall`은 가드 모듈만 짓는다. 충족이다. 규칙의 순서 하나는 시험이 없다(F4).
7. 이 검토가 그 별도 검토다.

## 결함
F1 [주요] `crates/hbs_engine/src/judge.rs:308-310`(`always`의 어긴 표본이 창 끝에 걸침). 계약 5.3절 "어긴 표본이 창 끝에 걸치면 판정 불가(가장자리에 걸침)"를 보는 시험이 없다. 이 꾸러미의 목표와 보장 8(근거 없는 줄은 통과가 아니다)이 걸린다.
   실패 방식: 본문 `main.on` 아래 `within 1 s`, `always main.voltage in 11 V .. 13 V`를 둔다. d + T(1 s)에 물은 표본이 9 V를 1.05 s에 답한다. 기대는 판정 불가(`edge_straddle`)다. 이 갈래를 지워도 그 표본은 `_ => {}`로 빠진다. 그러면 `at_end`에서 덮임이 온전하고(물은 순간이 정확히 d + T) 표본이 둘 이상이어서 `pass`가 기록된다. 어긴 값이 통과가 되는데 지금의 시험은 모두 통과한다. `windows`의 `edge_straddle`은 `expect`만 보고, 속성 시험의 `check`는 판정 낱말을 보지 않는다.

F2 [주요] `crates/hbs_engine/src/run.rs:1130-1139`, `1162-1163`(`setup`이 멈추는 조건). 계약 5.5절 표의 `setup` 행 "통과가 아닌 판정(실패, 판정 불가, 오류)"에서 판정 불가와 창 안의 오류를 보는 시험이 없다. 시험이 있는 것은 창 밖 `expect`의 실패(`setup_expect_fails`)뿐이다.
   실패 방식: `setup`에 `main.set ...`과 `within 200 ms`, `expect main.setpoint.voltage in 11 V .. 13 V`를 둔다. 표본의 출처가 `commanded_unconfirmed`이거나, 표본 읽기가 `not_sent`다. 기대는 `setup` 멈춤, 본문의 판정 줄 미평가(`earlier_error`), `flow` `stopped_on_error`, `setup_failed`다. 1130의 갈래에서 `Verdict::Inconclusive(_)`를 빼거나, 1133에서 `Section::Setup`을 빼거나, 1163을 `Fail`과 `Error`로 좁힌다. 그러면 준비가 확인되지 않은 채 본문이 돈다. 그래도 지금의 시험은 모두 통과한다.

F3 [경미] `crates/hbs_engine/src/judge.rs:342`, `368-371`(`always` 통과의 출처). 계약 5.4절 "표본 가운데 가장 낮은 출처(`Origin::rank`)"를 보는 시험이 없다.
   실패 방식: 창 안의 `always` 표본 가운데 하나가 `acknowledged`이고 나머지가 `measured`다. 기대하는 통과 줄의 `origin`은 `acknowledged`다. 이 자리에 마지막 표본의 출처를 쓰도록 바꿔도 시험은 모두 통과한다. 시나리오와 시험의 `always` 표본은 모두 출처가 같다.

F4 [경미] `crates/hbs_engine/src/guard.rs:396-410`(한계 규칙의 순서). 계약 15절의 14 "견줄 수 없음, 음의 값, 최대 초과의 순서로 본다"에서 앞의 두 규칙의 순서를 보는 시험이 없다. 가드의 거부 기록이 걸린다.
   실패 방식: `voltage` 묶음(V)에 `-5 A`인 값이 온다(인자나 되읽은 필드). 기대는 `incomparable`이다. 음의 값 점검을 비교 앞으로 옮기면 `negative`가 기록되는데 시험은 모두 통과한다. `limit_rules`의 두 사례는 음수이면서 견줄 수 있는 값이거나, 견줄 수 없으면서 양수인 값이라 순서를 가르지 못한다.

F5 [경미] `crates/hbs_engine/src/fit.rs:110-113`. 1단계에 없는 노드 갈래를 만나면 계획의 첫 역할을, 역할이 없으면 DUT 프로필의 이름(`dut.name`)을 `ContextMismatch { role }`의 역할로 댄다. 계약 3절은 `role`을 "문제가 난 역할"이라고 정하고, `hbs_cli.md` 8.4절은 그것을 "계획의 역할 <role>"로 찍는다.
   실패 방식: 역할 없이 계약 25의 노드만 가진 계획이 오면 사용자에게 "계획의 역할 board_a이 선언과 맞지 않는다"가 보인다. 기대는 역할이 아닌 이름을 역할로 보이지 않는 것이다. 1단계 계획 IR로는 닿지 않는다.

F6 [경미] `crates/hbs_engine/src/judge.rs:102-122`과 `fit.rs:265-270`. `fit::value_fits`는 `Int`와 `Bool`의 확인 조건을 맞는다고 받는다. 그런데 `judge::compare`와 `holds`는 `Int`끼리와 `Bool`끼리를 `Incomparable`로 본다. `Holds::Incomparable`의 주석("not the same kind of value ...")과도 맞지 않는다.
   실패 방식: 확인 읽기 필드가 `bool`인 손 지은 타입(`enabled == false`)으로 짓는 엔진은 받아진다. 그러나 확인 읽기가 `false`를 선언한 출처로 돌려줘도 끝 상태는 `confirmed`가 아니라 `commanded`나 `unknown`이다. `int` 필드의 `expect n == 3`에 3이 와도 판정은 `error`다. 기대는 맞는 값이 맞다고 판정되는 것, 아니면 받지 않는 것이다. 복호된 1단계 타입의 읽기 필드는 양과 열거뿐이라서 손 지은 타입으로만 생긴다.

F7 [경미] `crates/hbs_engine/src/judge.rs:311`, `333`. `always`의 맞는 표본이 창 끝에 걸치면 판정 불가(`edge_straddle`)로 하고, 그것을 덮임 점검과 표본 부족 사이에 두었다. 계약 5.3절은 이 경우를 정하지 않는다("계약의 문제" 1). 보고서가 없어 결정이 보고되지 않았고 시험도 없다.
   실패 방식: `within 0 s`인 `always`에서 하나뿐인 표본을 정확히 d + T에 묻고 나중에 답하며 값이 맞다. 지금 코드는 `edge_straddle`을 낸다. 5.3절의 글자대로 읽으면 표본 부족이나 통과로도 읽힌다. 311이나 333을 지우거나 순서를 바꿔도 시험은 모두 통과한다.

F8 [경미] `crates/hbs_engine/src/run.rs:1415-1430`(안전 계획 저장 중에 잃음). 5.8절 표의 `StoreSafePlan` 행에서 `Written(ReplyLost)`와 `Written(Deadline)`을 보는 시험이 없다. `lost::port_lost_at_every_other_exchange`는 `NotWritten`만 본다.
   실패 방식: 저장 요청을 쓴 뒤 연결이 끝난다. 기대는 `safe_plan` 줄 `unknown`, `{kind: reply_lost}`다. `StoreSafePlan`을 잃을 때 늘 `not_sent`와 `PortLost::detail`을 쓰도록 바꿔도 시험은 모두 통과한다. 속성 시험은 줄의 결과를 보지 않는다.

## 계약의 문제
1. 5.3절은 `always`의 맞는 표본이 d + T에 걸칠 때를 정하지 않는다. `always` 규칙의 글자("덮임이 온전하고 표본이 둘 이상이면 통과")와 "표본이 통과의 근거가 되는 것은 그 구간이 [s, d + T] 안에 있을 때뿐이다"가 이 경우에 서로 다른 답을 준다. 구현은 판정 불가(가장자리에 걸침)를 골랐고, 관측 공백 다음이자 표본 부족 앞에 두었다(F7). 주도 세션이 정해야 한다.
2. 5.3절의 "비교"는 양과 낱말만 말하고 `Int`와 `Bool`은 말하지 않는다(F6). 1단계의 복호된 타입에는 생기지 않지만, `DeviceType`은 공개 필드로 손으로 지을 수 있다.
3. 6.1절 3번 표의 "최소 아래" 행은 `min_origin`이 있다고 본다. 그런데 `LimitBinding`은 `min: Some`에 `min_origin: None`을 담을 수 있다. 그때 가드(`guard.rs:422-431`)와 계획기(`hbs_plan/src/action.rs:229-238`)는 둘 다 하한 미만 노트를 소리 없이 쓰지 않는다. 서로는 맞지만 정한 곳이 없다. `DutProfile::limit`은 둘을 늘 함께 채우므로 손 지은 프로필에서만 생긴다.
4. 3절은 1단계에 없는 노드 갈래(`PlanNodeKind`은 `#[non_exhaustive]`)에 `ContextMismatch`가 어느 역할을 댈지 정하지 않는다(F5).

## 확인하지 못한 것
- `D:\hbstudio-wt\coord\packages\S1-11\report.md`가 검토할 때 없었다. 그래서 gate 출력(수용 기준 3과, 범위의 `crate hbs_cli` 시험), 구현 에이전트가 적었을 설계 결정과 계약과 다른 점, 리드에게 하는 요청을 대조하지 못했다. F7처럼 계약 밖에서 정한 것이 보고되었는지도 모른다.
- cargo를 돌리지 않았으므로 시험이 실제로 통과하는지(특히 기준 사건 여덟과 줄마다 같은지)는 읽어서만 보았다.
- `Run`을 입력마다 복제하는 비용은 계획 크기에 비례하고 실행 길이에 비례하지 않는다고 읽었다. 재지는 않았다.

REVIEW S1-11 61dc60c4dacaadca16abbc8563db80ec189991ba verdict=수정 필요
