# S1-C 검토 (2부: 행 e~g)
- reviewed_commit: 72794df9dd2b16a70d980c1c7a7b59c66d5f9f57 | base: 692cea276a1ba8258af5faeb418a4c8e6b0f3f14 | verdict: 수정 필요

검토 에이전트 둘이 크레이트를 나눠 보았다. 주도 세션이 두 결과를 이 파일에 모았다(검토 에이전트의 F 번호 앞에 A와 B를 붙인다).

## A: 엔진, 계획, 기록, 쌍둥이

- verdict: 수정 필요

### 결함

AF1 [주요] crates/hbs_plan/tests/kind/mod.rs:60-63 (the_subset_boundary_keeps_the_spelling_of_the_script_layer). 수용 기준 1(전체 gate 통과)과 계획 C-1(상류 크레이트의 골격 표시는 그 크레이트의 물결 꾸러미가 없앤다). 시험은 자기 크레이트 밖의 이유로 깨지지 않아야 한다(AGENTS 12).
   실패 방식: 시험이 `hbs_script::ScriptKind::NotInThisStage.as_str()`를 부른다. 이 가지의 base(692cea2)에서는 컴파일되지만, main에서는 S1-4가 그 갈래를 이미 없앴다(main에서 `git grep NotInThisStage -- crates/`가 아무것도 내지 않는다). 계약 2부를 main과 합치면 `hbs_plan`의 통합 시험 대상이 컴파일되지 않고 gate가 clippy/test 단계에서 FAIL이다. 기대: 이 꾸러미의 시험은 상류 꾸러미가 병합된 main 위에서도 컴파일되고 통과한다. 같은 꼴의 결함이 `hbs_bench` 시험에서 이미 나와 main 커밋 99f89c8로 고쳐졌다. 범위 안의 다른 크레이트(`hbs_engine`, `hbs_record`, `hbs_sim`)에는 상류 골격 표시를 부르는 곳이 없다.

AF2 [주요] docs/interfaces/hbs_engine.md 6.1절 3, 6.2절 마지막 행, 15절 14 / 기록 꼴 hbs_record.md 4.2절 `refusal`. 설계 7장 "최대값 초과와 음의 값은 거부한다 ... 한계와 그 출처를 이름으로 든다", HB-12, 정직성 규칙 5(값에는 출처가 있다). 정적 쪽은 `limit-negative`라는 따로 된 종류를 가진다.
   실패 방식: 실행 중 거부에서 음의 값이나 묶음과 견줄 수 없는 값을 `limit_refused`로 쓰고, 노트에는 묶음의 최대(`limit: rail.vbat.max`, `bound: 16 V`)를 든다. 1단계 실제 프로세스로 닿는다: 시뮬레이션 모델에 `[initial.main] voltage = "-5 V"`(hbs_bench는 `after` 말고는 음수를 거부하지 않고, hbs_sim 4.3절은 같은 차원의 양을 받는다)를 두고 `main.on`을 돌리면 기록은 `"error":"limit_refused","refusal":[{"limit":"rail.vbat.max","limit_kind":"voltage","bound":{"value":"16","unit":"V"},"got":{"value":"-5","unit":"V"},"from":"main.setpoint.voltage"}]`가 된다. -5 V는 16 V를 넘지 않으므로 줄은 값이 어기지 않은 한계를 이름으로 들고 거부의 실제 까닭(음의 값)을 말하지 않는다. 견줄 수 없는 인자(예: 다른 선언으로 지은 계획의 `voltage=2 A`)도 같다. 기대: 기록 줄이 값이 실제로 어긴 것을 보인다. 기록 핵심은 단계 끝에 동결되는데 `RefusalError`와 `refusal` 항목에 그것을 담을 꼴이 없다(문서 스스로 "가르는 꼴이 없다"고 적었다).

AF3 [경미] docs/interfaces/hbs_engine.md 11절("이 짓는 법은 주도 세션의 결정을 기다린다"), 15절 13 / docs/interfaces/hbs_plan.md 13절 14("주도 세션의 결정이 필요하다"). decisions.md 9절 52, 58: `limit_runtime`과 `unbound_runtime`은 선택 (a)로 정해졌다.
   실패 방식: S1-11과 S1-8이 읽는 계약 문서가 정해진 것을 아직 열린 물음으로 적는다. 구현 꾸러미가 문서만 읽으면 (a)/(b) 가운데 고를 일이 남은 것으로 보인다. 기대: 문서가 정해진 방법(a)을 정한 것으로 적는다. 내용(한계가 넓은 손 프로필로 지은 계획을 `dut_board_a()`로 돌림)은 결정과 같다.

AF4 [경미] docs/interfaces/hbs_engine.md 5.2절 `Invoke` 행, 5.5절 표의 `teardown` 행. 하류 꾸러미가 지어내지 않고 구현할 수 있어야 한다(이 꾸러미의 목표). 미평가는 언제나 이유와 함께 보인다(ux.md 3절).
   실패 방식: `teardown`의 동작이 `done`으로 끝나지 않으면 그 창의 판정 줄은 "돌지 않은 판정 줄"로 미평가를 받는다(5.2절). 그러나 5.5절은 미평가의 이유를 본문(`earlier_failure`/`earlier_error`)과 `setup`(`earlier_error`)에만 정하고 `teardown` 행은 아무것도 말하지 않는다. 기준 기록도 이 경우를 고정하지 않는다. S1-11이 `NotEvaluatedReason`을 스스로 골라야 하고, 고른 바이트가 동결되는 기록에 들어간다.

AF5 [경미] docs/interfaces/hbs_engine.md 4.4절과 15절 6 (역할마다 채널 정확히 하나, 아니면 `UnexpectedInput`) / docs/interfaces/hbs_cli.md 11.2절 `device.open` 행("채널이 하나 이상"). 계약 문서와 이웃 계약이 경계의 입력 범위에서 서로 맞아야 한다(검토 지시: 크레이트 사이를 넘는 형식).
   실패 방식: 어댑터(예: 재생 상대의 손 쓴 대화록)가 `device.open`에 채널 둘을 답하면 호스트는 받아들여 `OpenedRole { channels: ["1","2"] }`로 `Started`를 넣고, 엔진은 `Err(UnexpectedInput)`을 돌려준다. hbs_cli.md 8절대로 호스트는 "내부 결함" 메시지와 종료 4, 꼬리 없는 기록(머리뿐)을 낸다. 장비 쪽 답의 문제가 `open_failed` 고장 줄이 아니라 호스트 결함으로 보인다. 기대: 두 문서가 받는 채널 수에서 같다. 실제 시뮬레이터는 채널 하나만 답하므로 1단계 시나리오로는 닿지 않는다.

AF6 [경미] docs/interfaces/hbs_engine.md 3절 4, 6.1절 2·3. 계획 2.3절: 가드는 계획 노드가 아니라 선언을 읽어, 계획기를 돌아 지은 계획도 점검을 끌 수 없다.
   실패 방식: `Engine::new`는 노드의 동작·읽기·필드가 타입에 있는지만 보고, 가드는 한계가 붙은 매개변수만 본다. 인자 이름의 집합은 어디서도 선언에 대지 않는다. `main.set` 노드에 선언에 없는 `(ramp, 1 s)`가 있거나 필수 인자가 빠진 `RunnablePlan`(fixture나 손 지은 계획)은 `new`와 가드를 지나 `Effect::Call`이 되고 요청으로 나간다. 쌍둥이는 `Rejected`로 답하지만 그 판단은 장비 쪽에 맡겨진다. 기대: 선언이 기술하지 않는 호출이 가드를 지나지 않거나, 문서가 그것을 1단계 가드가 하지 않는 것(10절 표)으로 적는다. 1단계 제품 경로의 계획은 계획기(`arg-unknown`, `arg-missing`)를 거치므로 닿는 길은 fixture뿐이다.

### 계약의 문제
- hbs_engine.md 6.2절의 `value_unreadable` 조건 "값이 선언한 타입과 단위(필드의 unit)의 양이 아님"이 단위 기호의 같음인지 차원의 같음인지 정하지 않는다. hbs_wire.md 4절의 `value_from_wire`는 같은 차원의 아무 단위를 바꾸지 않고 받고, hbs_cli.md 11.1절은 그것을 `Done`으로 넘기며, variants.lines 26행은 `voltage`를 `12000 mV`로 담은 `done` 사전 조건 읽기를 가진다. `V` 필드에 `12000 mV`가 오면 S1-11이 `on`을 `precondition_unverified(value_unreadable)`로 거부할지 12 V로 견줄지 지어내야 한다.
- 계획 2.3절의 미평가 행(`samples` 0)과 hbs_engine.md 5.5절(본문 실패 뒤 남은 창 줄은 미평가)이 겹치면, 창에서 이미 표본을 받은 미판정 줄이 `not_evaluated`, `samples` 0으로 기록되는데 같은 단계의 `window` 읽기 줄들이 기록에 있다. 줄 하나가 표본 수를 0이라 하고 바로 앞 줄들이 그 표본을 보인다. 계획이 정한 꼴이라 결함으로 적지 않았다. 기준 기록은 이 경우를 고정하지 않는다(fail_current는 창 끝에서만 실패한다).
- hbs_record.md 5.4절의 "호스트가 쓰는 자세한 것" 표는 `fault` `port_lost`의 자세한 것을 `stdout_closed` 하나로 적지만, hbs_cli.md 8.4절과 18절 9는 `deadline`, `transport`, `not_understood`, `unencodable`도 쓴다. 엔진은 `PortLost::detail`을 그대로 옮기므로 구현을 막지는 않지만, 두 문서가 같은 낱말 목록을 말하지 않는다.
- hbs_engine.md 15절 11: 끝 안전화 중 확인 읽기에서 포트를 잃으면 `commanded`가 참이었어도 끝 상태는 `unknown`이다. 계획 2.3절의 끝 상태표(쓸 수 없는 확인 읽기와 `commanded` 참은 지령됨(확인 불가))와 계획의 포트 잃음 규칙(모든 채널 알 수 없음)이 이 칸에서 서로 다른 답을 주고, 문서는 뒤의 것을 골랐다. `safe` 줄이 `commanded` 참을 담으므로 숨는 것은 없다. 주도 세션의 확인 대상으로 남긴다.
- fail_teardown은 계획 1.3절이 보이려는 "테스트 1의 `main.off`가 기다리던 활성화를 없앴다"를 기준 바이트로 가르지 못한다: 테스트 1이 시각 0에 끝나 테스트 2의 `on`도 시각 0이므로, 활성화가 남았어도 없어졌어도 전류는 300 ms에 나타난다. 그 동작은 hbs_sim.md 13.3절 b·c·i의 표 시험만이 고정한다.

### 수행한 검증
- brief.md, scope.txt, decisions.md 전부, plan.md 0~3장, 4장의 계약 19·21·43·44, 5~7장과 8장 표, report.md 행 e~g를 읽었다.
- 범위의 diff 692cea2..72794df를 읽었다: crates/hbs_engine·hbs_plan·hbs_record·hbs_sim의 src(fixtures 포함)와 주요 tests, docs/interfaces/hbs_engine.md·hbs_plan.md·hbs_record.md 전부, hbs_sim.md 1~16절, fixtures/s1/runs/** 전부, fixtures/s1/digests/runs.txt.
- 다이제스트를 따로 다시 계산했다: runs.txt, tests.txt, duts.txt, types.txt의 23개 값 모두 Git Bash `sha256sum -c`로 OK.
- 기록 9개와 variants.lines를 독립된 스크립트(Python -I)로 보았다: n이 0부터 빈틈없음, source가 마지막이고 모두 simulated, 공백 없는 정규 JSON, 줄 종류마다와 안의 객체(step, detail, refusal, below_min, values, channels, plan, inputs, roles, diagnostics) 키 순서가 계획 3.10절 순서, 시각 멤버가 있으면 clock, reason은 inconclusive/not_evaluated/skipped에만, values는 done에만, done이 아닌 action/read에는 detail, 거부된 action에는 t 없음, 머리가 인용한 다이제스트가 각 입력과 runs.txt의 값, step의 in이 그 시험 파일의 다이제스트.
- pass 기록 32줄을 계획 1.3·2.3절에서 손으로 따라가 계산했다(표본 순간, 표본 수 4와 11, gap 100000000, 근거 구간, 0.25 A의 자릿수를 hbs_schema.md 4.4절 convert와 checked_add 규칙으로, wait의 t와 late, 안전화와 끝 상태). fail_current(37줄), fail_teardown(40줄), foreign_setpoint, no_verdict(below_min 둘), limit_static(줄 5 열 22, 범위 95..98을 바이트로 셈), nothing, sim_lost, peer_faults(열 테스트, 원문 두 줄)도 계획과 결정에 대 보았다.
- 타입 있는 사건 fixture(scenarios.rs), 결과 fixture(results.rs의 판정, checks, 끝 상태, 종료 코드 0,1,1,2,2,3,0,2,2), 계획 fixture(hbs_plan scenarios.rs와 parts.rs)를 기록 바이트와 시험 파일 줄에 대 보았다.
- pass, foreign_setpoint, no_verdict, peer_faults, sim_lost 대화록의 호출 번호, 값, 응답 원문, 오류 detail 글을 같은 시나리오의 기록과 견주었다.
- hbs_sim.md 13.2절, 13.3절 a·b·c·d·i, 13.5절 22~24를 3~7절의 규칙으로 손으로 다시 셌다(모두 맞음).
- CheckedCall: 필드가 guard 모듈 비공개, 생성자·Clone·Default·From·fixture 없음, Effect::Call이 그것을 요구함, engine.rs와 port.rs가 짓지 못함을 확인했다. 한계 위반은 깎지 않고 거부(엔진 6절), 쌍둥이는 인자를 받은 그대로 쓴다.
- 범위 안에서 NotInThisStage, todo!/unimplemented!/unwrap/expect(시험 밖), allow, 사적 값(사용자 경로, 사설 주소, COM)을 grep했다. NotInThisStage는 계획 4장의 자리(EngineError, PlanKind+build, FoldError, SimError)에만 있다. 행 e~g에 보호 경로 변경이 없다.
- main(D:\hbstudio)을 git grep으로 보아 상류 골격 표시가 모두 없어졌음을 확인했고, 범위 안에서 상류 골격 표시를 부르는 곳을 찾았다(F1 한 곳).
- decisions.md 2절 1·3, 6절 5·19, 7절 28·29, 8절, 9절 52·53·57·58·63·72를 범위의 문서와 fixture에 대 보았다.

### 확인하지 못한 것
- cargo와 gate는 돌리지 않았다(지시). 시험이 실제로 통과하는지, compile_fail 문서 예가 의도한 오류 코드로 실패하는지(stable rustdoc은 코드를 강제하지 않는다)는 보지 않았다.
- 기록과 variants.lines가 hbs_wire 코덱으로 같은 바이트로 왕복하는지(S1-12의 일, 다른 검토 몫).
- variants.rs(558줄)의 line_variants()를 variants.lines와 줄마다 견주지 않았다. 개수(45)와 몇 줄의 꼴만 보았다.
- hbs_plan tests/nodes, hbs_record tests/steps·support·spelling을 끝까지 줄마다 읽지 않았다(구조와 대조 대상만 보았다).
- fail_current, fail_teardown, sim_faults 대화록과 대화록 variants.lines는 바이트로 견주지 않았다(다른 검토 몫).
- hbs_sim.md 17~27절, hbs_cli.md, hbs_wire.md, hbs_run_store.md는 범위의 문서와 맞닿는 곳만 읽었다.
- main과 계약 2부를 실제로 합쳐 빌드해 보지 않았다. F1은 main의 소스를 읽어 판단했다.
- hbs_bench의 복호기가 시뮬레이션 모델의 `[initial]`에서 음의 양을 받는다는 것(F2가 닿는 길)은 hbs_bench.md를 읽어 판단했고 main의 구현으로 확인하지 않았다.

## B: 전송, 저장, 시뮬레이터 호스트, 명령줄

- verdict: 수정 필요

### 결함

BF1 [주요] docs/interfaces/hbs_cli.md 6.5절(쓰기 전 거절과 응답 전 끝남, 259-260행), 11.1절 '연결이 응답 전에 끝남' 행(474행), 11.2절 initialize 행의 '연결 끝', 8.5절 port_lost 행. 계획 계약 21의 응답 대응표는 기록되는 자세한 것을 'the end reason'이라고 적는다. hbs_record.md 5.4절은 stdout_closed를 hbs_rpc의 EndReason::StdoutClosed라고 정한다. 정직성 규칙 2와 5(원인을 지어내지 않는다), 기본값 채우기 금지에도 걸린다
   실패 방식: device.invoke 하나가 걸려 있는 동안 시뮬레이터 stdout 읽기가 실패하거나, 짝 없는 응답(UnknownId, Normal 분류)이 넘쳐 hbs_rpc가 EndReason::Fault(..)로 연결을 끝낸다고 하자. 그러면 요청은 NoResponse(Fault(..))로 끝난다. 이 문서대로면 호스트는 PortLost { Written(ReplyLost), detail: {kind: stdout_closed} }를 주고, 기록의 fault port_lost에는 stdout_closed, stderr에는 '출력이 닫혔다'가 남는다. 쓰기 전에 거절된 요청도 '연결이 끝났으면' 어떤 끝 이유든 stdout_closed다. 기대: 실제로 일어난 끝 이유가 기록되어야 한다. 그렇지 않으면 StdoutClosed가 아닌 이유에 쓸 낱말을 계약이 줘야 한다. 지금은 S1-15가 일어나지 않은 원인을 적거나 hbs_record.md에 없는 낱말을 지어내야 한다

BF2 [경미] docs/interfaces/hbs_cli.md 11.2절 device.open 행('채널이 하나 이상'), 6.5절('channel은 연 채널'). 계약끼리 맞아야 한다. hbs_engine.md 15절 6: 1단계 엔진은 역할마다 채널이 정확히 하나라고 보고, 그렇지 않은 Started는 UnexpectedInput이다
   실패 방식: 재생 상대나 맞지 않는 어댑터가 device.open에 channels ["1","2"]로 답한다. hbs_cli.md는 이 답을 done으로 받고 Started { opened: [1,2] }를 준다. 엔진은 UnexpectedInput으로 답하고, 실행은 '내부 결함' 메시지와 함께 꼬리 없는 기록, 종료 4로 끝난다. 그 뒤의 호출이 어느 채널로 갈지도 정해지지 않았다. 기대: 호스트의 받는 규칙이 엔진과 같아서(1단계는 채널 하나) 이 답이 fault open_failed(종료 2)가 된다

BF3 [경미] docs/interfaces/hbs_cli.md 6.2절 'Output은 2다'와 13절 보장 1, crates/hbs_cli/src/error.rs CliError::exit_code. 계획 계약 21의 보장: 종료 코드는 쓰고 다시 읽은 기록의 fold이거나, 기록을 쓸 수 없었으면 4다(진실은 하나)
   실패 방식: 14번에서 기록이 0이나 1로 접혔는데 stdout에 결과 줄을 쓰지 못하면(닫힌 파이프) run은 Err(Output)를 돌려주고 종료 코드는 2다. 같은 문서의 13.1과 계획의 보장은 이 경우에도 fold의 코드여야 한다고 말한다. 두 진술이 이 길에서 어긋나서 S1-15가 어느 쪽을 지킬지 고를 수 없다

BF4 [경미] docs/interfaces/hbs_cli.md 7.2절 Skipped 행과 18절 6, crates/hbs_cli/tests/scenarios/mod.rs skipped(). decisions.md 9절 73: SkipReason::FeatureMissing의 낱말은 '필요한 기능 없음'이다. 상태 낱말은 고정 어휘다
   실패 방식: 7.2절의 표대로 S1-15가 Skipped(FeatureMissing)를 쓰면 '건너뜀(기능 표지 없음)'이 되고 scenarios 시험의 기대도 같은 글이다. 주도 세션이 정한 낱말은 어디에도 없다. 1단계 fold는 테스트에 Skipped를 주지 않으므로 1단계 실행에는 나오지 않는다

BF5 [경미] crates/hbs_cli/tests/link/mod.rs LINK_ONLY. hbs_cli.md 9절과 계획 계약 21: 장비 호출의 입구는 link 모듈 하나이고 CheckedCall만 받는다(I12, HB-11). 시험은 잡을 변이를 이름 댈 수 있어야 한다(AGENTS 9절)
   실패 방식: link.rs 밖의 모듈이 link.rs가 내준 연결의 &mut을 타입 추론으로 받는다고 하자. 그 모듈이 `.request_in(Lane::Normal, "device.invoke", ..)`에 `hbs_wire::device::Invoke { .. }`를 부호화해 보내면 connect_device, Connection, LaunchSpec, DeviceInvoke, into_parts를 하나도 쓰지 않는다. 시험은 통과하고 CheckedCall 없는 장비 호출이 나간다. 기대: S1-15 뒤에도 남는 이 시험이 link.rs 밖의 둘째 invoke 길(`Invoke` 구조체, `request_in`/`request`, 메서드 글)을 잡는다

BF6 [경미] crates/hbs_simhost/tests/premises/mod.rs(73-242행), crates/hbs_simhost/tests/support/mod.rs(52-65행). AGENTS 5절 규칙 5와 설계 11장 규칙 5: 전송 필드 이름은 hbs_wire에만 있다(DR-5). 목록에 없는 이름은 검토가 본다(계획 3.9절)
   실패 방식: hbs_simhost의 시험이 묶음 A의 멤버 이름을 글자로 써서 대화록을 읽는다: "outcome", "values", "verb", "revision", "unit", "origin", "t", "clock", "code", "message", "data", "kind", "params", "result", "error". support/mod.rs는 gate 목록에 있는 to_ns만 피했다('its name is a wire field name'). 그래서 규칙이 gate가 보는 곳에서만 지켜진다. 묶음 A의 멤버 이름을 바꾸는 계약 변경이 생기면 hbs_wire 밖의 이 시험도 찾아 고쳐야 한다

BF7 [경미] docs/interfaces/hbs_cli.md 11.1절 '알아듣지 못한 것' 행, 8.5절과 11.2절의 port_lost 자세한 것과 docs/interfaces/hbs_record.md 5.4절. 계약끼리 맞아야 한다. 하류 꾸러미(S1-9, S1-12, S1-15)가 같은 줄의 낱말을 서로 다른 문서에서 읽는다
   실패 방식: 모르는 종류의 오류 응답(variants.lines 25줄의 busy)에 대해 hbs_cli.md는 text를 '받은 result나 error 멤버의 JSON 글'로 적고, hbs_record.md 5.4는 '받은 result의 JSON 글'로 적는다. 오류 응답에는 result가 없다. 한도가 지나 잃은 경우나 틀린 sim.advance 답으로 잃은 경우의 fault port_lost 자세한 것도 다르다. hbs_cli.md는 deadline, not_understood, transport, unencodable을 쓰는데 hbs_record.md 5.4는 포트 고장의 kind로 stdout_closed 하나만 든다

BF8 [경미] docs/interfaces/hbs_sim.md 27절 H7과 21.1절 표(Ok(Unsupported)), 22절 unsupported 행. 한 문서 안의 계약이 서로 맞아야 한다(decisions.md 9절 65: H1~H12는 검토가 결함을 찾지 않으면 확정이다)
   실패 방식: H7은 'unsupported와 out_of_range는 계획이 적은 넷에만 쓴다'고 적는다. 그런데 21.1절은 세계의 Ok(Unsupported)를 오류 unsupported로 옮기고, 22절은 '쌍둥이에 항목이 없음, 사건 읽기'도 unsupported로 든다. 타입에는 있고 쌍둥이가 Unsupported로 답하는 멤버를 받으면 S1-14는 두 규칙을 함께 지킬 수 없다. tests/premises도 그런 오류 답을 표 밖으로 거절한다. supply@1만 있는 1단계에서는 닿지 않는다

BF9 [경미] docs/interfaces/hbs_cli.md 6.3절 inputs 행('요청에 준 그대로'), 3.3절('인자는 OsString 그대로 경로가 된다'). 하류 꾸러미가 지어내지 않고 구현할 수 있어야 한다. hbs_record::InputRef::path는 String이다
   실패 방식: 유니코드가 아닌 경로(짝 없는 서로게이트가 든 Windows OsString)를 테스트 파일로 주면 parse_args는 받는다. 그러나 기록 머리의 inputs[].path를 '그대로' String에 담을 수 없다. 손실 변환을 할지, 거부할지, 어느 CliError가 될지 문서가 말하지 않는다. S1-15가 지어내야 하고, 손실 변환을 고르면 기록이 없는 파일 이름을 적는다

BF10 [경미] crates/hbs_run_store/tests/skeleton/mod.rs a_run_record_keeps_its_events_and_the_bytes_of_a_torn_line, crates/hbs_cli/tests/surface/mod.rs usage_errors_name_the_argument_or_the_option, host_limits_are_a_copy_value, a_request_is_plain_data_with_the_path_and_the_expected_digest_of_each_input. AGENTS 9절: 새 시험마다 그것이 잡을 변이 하나를 이름 붙인다. 댈 수 없으면 결함이다
   실패 방식: 이 시험들은 평범한 데이터의 파생 PartialEq, Copy와 필드 대입만 본다. 계약 코드를 어떻게 바꿔도(파생을 빼면 컴파일이 실패할 뿐) 실패하지 않으므로 잡는 변이를 댈 수 없다

### 계약의 문제
- fail_teardown의 취소 주장이 기준 파일로 확인되지 않는다: 테스트 1이 가상 시각 0에서 끝나서 테스트 2의 on도 0이다. 그래서 테스트 1의 off가 대기 중이던 활성화를 취소했든 안 했든 끌어쓰기는 300 ms에 나타난다. 계획 1.3절은 이 시나리오가 취소를 보인다고 적지만, 대화록이 고정하는 바이트(그리고 S1-14의 바이트 비교)로는 취소하지 않는 시뮬레이터를 잡지 못한다. 취소는 hbs_sim의 ACC-1.10 표 시험에만 남는다.
- 설계 7장은 레일 min 아래 설정에 '계획과 결과에 정격 하한 미만을 붙인다'고 적는다. 1단계에는 이 낱말이 사용자에게 보이는 곳이 없다: 계획은 진단을 내지 않고(Invoke::below_min만 있다), hbs_cli.md 7.1절의 결과 줄에도 없다. no_verdict의 5 V 설정은 run.jsonl의 below_min에만 보인다. 계획 OD-26의 stdout 꼴이 그렇게 정해져 있어 결함이 아니라 계약의 빈자리로 적는다.
- decisions.md 9절이 수정 회차로 미룬 것이 이 커밋에는 아직 없다(예정대로다): 68(시뮬레이터 쪽 값 변환 두 함수. hbs_sim.md 27절의 '받는 쪽의 값 변환' 물음과 21.1절이 그것에 기댄다), 62(fixtures/README.md의 variants 예외 문장. README 표는 아직 '줄마다 같은 바이트로'라고 적는다).
- hbs_rpc.md는 '엔진 호스트는 기한 없이 기다리지 않는다'고 적는데, hbs_cli.md 5절의 한도는 요청의 응답에만 걸려 있다. connect_device(async)를 어느 한도로 기다릴지와, 그 한도가 지났을 때 launch_failed의 자세한 것이 무엇인지 정해져 있지 않다. S1-15가 정해야 한다.
- hbs_cli.md 6.1절 0번: std::path::absolute(out)이 실패하면 Store(Create)이고 종료 4다. 이때는 실행 폴더도 기록도 아직 없다. 같은 절은 1~6번의 실패를 '폴더 없음, 종료 2'로 묶는다. 명령줄에서는 빈 --out이 Missing이라 닿지 않지만, 다른 호출자(RunRequest)에게는 4의 뜻(기록 미완)과 맞지 않는다.

### 수행한 검증
- brief.md, scope.txt, decisions.md 전부를 읽었다. plan.md에서는 0장, 1.1~1.5, 2.3, 3.6~3.12, 계약 18·19·21·44·47, 5·6장, 7.2를 읽었다. report.md에서는 행 f·g와 요청 51~74를 읽었다. worktree의 AGENTS.md도 읽었다.
- git diff 692cea2..72794df 가운데 이 검토의 몫을 끝까지 읽었다: crates/hbs_wire, hbs_run_store, hbs_simhost, hbs_cli의 src와 tests, hbs_wire.md, hbs_run_store.md, hbs_sim.md(머리말과 17~27절), hbs_cli.md 전부, fixtures/s1/transcripts의 아홉 파일 전부.
- pass를 손으로 따라갔다: 계획 1.3절의 시간표, pass.transcript, pass.run.jsonl을 맞대 보았다. 호출 c1~c21, sim.advance 11개(창 10과 wait 1), 표본 순간 0~10p, 규칙 활성화가 300 ms에 0.25 A, expect의 근거 [3p,3p]·표본 4·간격 p, always의 근거 [0,10p]·표본 11, wait의 [1e9,1.1e9]·late 0, 끝 안전화와 확인 읽기 off, end_state confirmed가 서로 맞는다.
- fail_current, fail_teardown, foreign_setpoint, no_verdict, peer_faults, sim_lost는 대화록과 같은 id의 기록을 주요 줄마다 맞대 보았다. 견준 것: 호출 번호, 멈춤 규칙, 거부된 on에 요청이 없음, below_min, 오류 종류와 detail, not_understood 원문이 peer_faults_results.lines와 같음, commanded false 뒤 end_state failed, sim_lost의 reply_lost·stdout_closed·port_lost.
- sim_faults의 오류 넷(subscribe unsupported, 99999999 out_of_range, trip unsupported, 판 1 다시 저장 out_of_range)을 hbs_sim.md 22절과 맞대 보았다. variants.lines의 철자 덮음(mode, outcome, origin, clock, error kind와 모르는 철자 하나씩)과 모르는 멤버 넷도 확인했다.
- 레지스트리 다이제스트와 pass의 실행 입력 다이제스트를 sha256sum으로 따로 계산했다. runs.txt, 대화록의 manifest_sha256, 기록 머리와 같다. limit_static의 진단 위치(5줄 22칸, 범위 [95,98])를 바이트를 세어 확인했다.
- hbs_cli.md와 hbs_sim.md가 부르는 상류 시그니처가 골격에 있는지 확인했다: read_input, resolve_sibling, profile_name_of, registry_digest, run_input_digest, decode_dut_profile, decode_sim_model, decode_type, Registry::new·lookup·TypeLookup, PlanInput, hbs_script::parse, hbs_rpc의 LaunchSpec·Environment·Termination·connect_device·serve_stdio·Server::respond·Outcome, EndReason. 8절 메시지 표가 TextError, TomlError, InputError, RegistryError, StoreError, EngineError, FoldError, UsageError의 갈래를 모두 덮는지도 보았다.
- hbs_rpc의 protocol::encode가 envelope 키를 정렬하고 error 멤버를 RawValue로 그대로 두는 것을 확인했다. 대화록의 오류 응답 꼴 {"error":{code,message,data},"id","jsonrpc"}과 맞는다.
- CheckedCall이 guard 모듈 밖에서 만들어지지 않는지 보았다(비공개 필드, Clone·Default 없음). hbs_cli의 link 훑기 시험이 무엇을 잡고 무엇을 놓치는지도 보았다.
- NotInThisStage를 네 크레이트의 파일별로 셌다. 계획 4장의 자리(WireError, ValueFault, StoreError, UsageError, CliError)와 결정 9절 70의 HostError, 그리고 그것을 확인하는 시험에만 있다.
- 바뀐 파일에 CR, BOM, private 값(사용자 경로, 실제 주소와 시리얼)이 없는지 grep으로 보았다. variants.lines는 192.0.2.x와 EXAMPLE0001만 쓴다. hbs_wire 밖의 .rs에 쓰인 전송 필드 이름 글자도 grep으로 찾았다.
- 결정 2절 1·2(정리 실패 낱말, OD-18 문구), 6절 5·23(메시지 표), 7절 28·29, 9절 61·66·68·70·73과 맞대 보았다.

### 확인하지 못한 것
- cargo와 gate는 돌리지 않았다(지시). 보고서의 행 f·g 핵심 gate PASS를 다시 확인하지 않았다. 전체 gate(수용 기준 1)는 아직 아무도 돌리지 않았다(요청 67).
- fail_current, fail_teardown, foreign_setpoint, no_verdict, peer_faults, sim_lost는 모든 바이트를 손으로 따라가지 않았다. 손으로 끝까지 계산한 것은 pass 하나다. 나머지는 주요 줄과 hbs_wire의 records 시험이 보는 대응에 기댔다.
- fixtures/s1/runs의 기록 기준 파일과 hbs_record::fixtures의 타입 있는 사건이 한 줄씩 같은지는 보지 않았다(다른 검토 에이전트의 몫). 기록 variants.lines도 보지 않았다.
- hbs_sim.md 1~16절(순수 부분), hbs_engine.md, hbs_record.md, hbs_plan.md는 내 경로와 맞닿는 곳만 읽었다.
- hbs_wire의 shapes와 variants 시험이 3.8절 표의 모든 멤버와 JSON 타입을 빠짐없이 덮는지는 줄마다 대조하지 않았다.
- Server::respond가 정렬된 키 인코더를 쓰는지(S1-3), 빈 환경 ExplicitOnly(vec![])에서 hbs-sim.exe가 뜨는지, 재생 상대의 일지 비교가 실제로 맞는지는 볼 수 없다. 본문이 골격이다.
- compile_fail 문서 예의 오류 코드가 stable에서 강제되는지 확인하지 않았다.
