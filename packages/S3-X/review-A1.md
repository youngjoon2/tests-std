# S3-X-A1 검토 (렌즈 A1: 엔진 안전 핵과 PC 저장)
- reviewed_commit: 049ca48246511d3a2173a1f2e31beed73af690a7 | base: b0ba87854ef6f0a20b41498067fd3f1070df40d3 | verdict: 수정 필요

주요 7개(F1~F7), 경미 6개. 차단(fail-open으로 한계를 넘어 보내거나 토큰이 새는 것)은 찾지 못했다. F1·F2·F6은 무장과 안전화 경로에 있다.

## 수행한 검증
- 읽은 문서: AGENTS.md 전부, 판정 24~62절, 설계 07-engine.md, 03-device-types.md, 16장 3.1·3.6절, 보고의 N1, N2, N3, N4e, GATE(RF37, 재개, 인계), ON 소절.
- 엔진 소스 전문: `arming.rs`, `session.rs`, `session_run.rs`, `journal.rs`, `ladder.rs`, `control.rs`, `safety.rs`, `sim_safety.rs`, `safe_order.rs`, `target.rs`, `lib.rs`, `fixtures/mod.rs`. diff로: `guard.rs`, `run.rs`, `engine.rs`, `port.rs`, `judge.rs`, `stream.rs`, `walk.rs`(안전과 정리 기한 부분).
- 계약: `hbs_engine.md` 17절 전부, `safety-gate.md` 전부.
- 엔진 시험: stage_three의 `arming.rs` 앞부분, `durability.rs` 앞부분, `fault_positions.rs`, `mod.rs`, `interruption.rs`의 준비부. stage_two와 harness의 바뀐 단언. `safety-gate.md`가 이름 댄 시험 32개가 모두 있음을 grep으로 확인.
- `hbs_rpc`, `hbs_machine_store`는 하위 검토로 src·tests diff 전부와 두 계약 문서를 읽혔고, F7, F12, `end_recorded` 호출부는 직접 grep으로 다시 확인했다.
- cargo와 gate는 돌리지 않았다.

## 수용 기준 대조
- 판정 28(잠금 키): 키는 `TransportAddress::normal_form` 하나. unit, 신원, 이름은 키에 들지 않고 시험이 있다. 충족.
- OD-88(잠금 수명): 엔진이나 기록된 어댑터 하나라도 Alive이면 Busy. 생성 시각까지 맞추고 모르는 관찰은 LifeUnknown. 저장 계층은 충족. 제품 길에서 고아를 거두지 않는다(F7).
- 판정 30: `WATCHDOG_PERIOD` 2 s, 받아들인 값 [1 s, 2 s]와 `state = armed`. 되읽기는 `confirmed_by` 읽기로만, 출처가 같아야 함. 승인은 "not_checked"로 기록. OVP/OCP는 최대 이하·nominal 이상, nominal 없으면 검사 안 함으로 기록. 일부만 들어가면 되돌리거나 조이고 거부. 충족(F6 제외).
- 판정 31: SessionOpened 때의 A/B/A 거부와 다른 접속점 허용은 충족. 실행 중에 생기는 교차는 F2.
- 판정 32: 접속점마다 `round_origin`, 같은 접속점은 직렬, 확인 읽기는 모든 Safe 뒤. 충족.
- 판정 37: `GetSystemWindowsDirectoryW`, 환경을 읽지 않음, 실패는 띄우기 전 오류. 충족. 시험의 질은 F12.
- HB-24와 판정 43: 계획 저장 → 의도 쓰기 Ok → CheckedCall, 의도 쓰기 실패면 호출 없이 안전화, 판이 바뀌면 통전 중 채널의 의도를 다시 씀. 기록부 항목은 판정 43·45·46의 칸을 지님. 충족. 기록의 정직성은 F4.
- 판정 45: `SessionEndpoint::resolve`가 끝점 하나만 받는다. 충족.
- 토큰: 비공개 단위 구조체, Debug는 자리표시만, 효과나 기록에 실리지 않음. 충족.
- end_recorded: 제품에서 부르는 곳은 `hbs_cli/src/machine.rs:135` 하나. 충족.
- SafeOnEof와 Job 확인: kill-on-close 없음, Drop이 아무것도 끝내지 않음, breakaway 재시도 없음, `containment`가 Err이면 셋 다 Err. 충족.
- reserve/kick 칸: reserve 0~15, 16 이상은 띄우기 전 거부, kick 칸 독립 8칸. 충족.
- 무장 거부 이유의 닫힌 표: 미충족(F8). "Finished 뒤 모든 입력 거부"(4.4): 미충족(F1). 실행 중 유휴 한계: 설계와 다름(F3). 17.13 O3 "거절은 안전화"의 시험: 없음(F5).

## 결함
F1 [주요] `crates/hbs_engine/src/run.rs:471-473`. `Input::Safety`를 `is_finished` 검사(505-507)보다 먼저 처리한다. `hbs_engine.md` 4.4 "`Finished` 뒤의 모든 입력은 `Err(AlreadyFinished)`다".
   실패 방식: 첫 Stop 뒤 정리를 마치고 `Finished(Interrupted)`를 낸 뒤 둘째 Stop(또는 `Control(Safety)`, Console Close)이 오면 엔진이 받는다. `Stage::Finished`에서 Safing으로 돌아가 `Effect::Safe`를 다시 내고 끝 상태 줄과 둘째 `Finished`를 낸다(control.rs:192-203, 155-160). `is_finished()`가 다시 false가 된다. 세션에서는 `begin_safety`가 접속점마다 Safe를 다시 내고, 정상 종료로 토큰이 남은 세션에 Wake가 오면 Kick을 내며(session_run.rs:622-631), Arm이 오면 보호 쓰기 Call을 낸다. 기대: 끝난 엔진은 Safety 입력도 `AlreadyFinished`로 거부하고 효과를 내지 않는다. tests/inputs/mod.rs:220-230은 Safety 입력을 넣지 않아 못 잡는다.

F2 [주요] `crates/hbs_engine/src/session.rs:391-404`, `journal.rs:152`, `safe_order.rs:51-59`. refresh_plans가 통전 역순으로 순서를 다시 지어 검사하고 오류는 `UnexpectedInput`이다. 판정 31.1(첫 energize 전 거부), `hbs_engine.md` 4.4(UnexpectedInput은 호스트 결함), 설계 7장의 안전 순서.
   실패 방식: safe_order가 없고 같은 접속점에 장비 A(a1, a2)와 B(b)가 열린 차례 [a1, a2, b]로 있으면 SessionOpened의 검사는 지난다. 테스트가 a1.on, b.on 뒤 a2.on을 부르면 authorize의 refresh_plans가 [a2, b, a1]을 지어 `safe_order_interleaved`가 `EngineError::UnexpectedInput`으로 나간다. 그 오류를 부른 정상 입력(a2.on 앞 setpoint 읽기의 답)이 거부되고 엔진 상태는 그 앞에 멈춘다. a1과 b가 통전된 채 엔진은 사다리도, 끝 상태도, 꼬리도 내지 않는다. 호스트는 `bench/drive.rs:115`에서 오류로 빠지고 장비 쪽은 EOF의 저장 계획에만 기댄다. 기대: 거부가 통전 전에 서고, 실행 중이면 그 호출을 보내지 않고 까닭을 기록하고 안전 순서로 간다. 시험은 순수 함수만 본다(stage_three/control.rs:198-228).

F3 [주요] `crates/hbs_engine/src/session.rs:660-664`, `control.rs:127-148`, `session_run.rs:610-620`. idle_at을 무장 완료 때만 정하고 실행 활동으로 다시 세지 않는다. 설계 7장 "무장한 채 한가한 벤치에는 유휴 한계가 있다".
   실패 방식: 무장 뒤 300 s가 지나면 테스트가 돌고 있어도 `idle_expired`로 무장이 풀리고 비상 안전화로 실행이 중단된다(프로필의 idle_limit이 짧으면 그 값). 3단계 호스트에는 KeepArmed 생산자가 없어서 5분을 넘는 벤치 실행은 언제나 중단된다(허가의 무인 실행도). 기대: 유휴 한계는 무장한 채 실행하지 않는 동안만 흐른다. 계약 17.8의 "무인 무장 5분 상한"이 구현의 읽기라 주도 세션의 판정이 필요하다.

F4 [주요] `crates/hbs_engine/src/ladder.rs:175`, `journal.rs:198-227`, `journal.rs:309-312`. 정직성 2·6, `hbs_engine.md` 17.10. 시뮬레이터 길(control.rs:204-214)은 NotSent 줄과 까닭을 쓴다.
   실패 방식: 연습·벤치 세션에서 가드를 지난 main.on이 계획 저장과 의도 쓰기를 기다리는 동안 `Invalidated(Tripped)`(→ `authorization_invalidated`), `JournalResult(Err)`, 다른 안전화가 오면 Authorization이 버려지고 그 동작 줄이 기록에 어떤 꼴로도 남지 않는다. walk는 그 동작을 `Acting::Sent`로 안다. `authorization_invalidated`의 까닭도 기록되지 않는다(무장 중이었으면 kind `safety_requested`인 `Arm(Disarmed)`만). 기대: 보내지 않은 동작 줄이 NotSent와 그 까닭으로 남는다. durability.rs:176-226, 482-503은 Call이 없다는 것만 본다.

F5 [주요] `crates/hbs_engine/src/session_run.rs:325-340`, `ladder.rs:178-333`, `ladder.rs:557-565`. lane.cause는 Cancel/WaitT1 표지, 확대 표지, unknown 끝 상태에만 기록되고 Safe 표지의 detail은 None. `hbs_engine.md` 17.3 KickRejected 행("이유 보존", 생산자 "링크"), 17.13 O3 "거절은 안전화".
   실패 방식: 걸린 호출이 없을 때(본문 wait 중) `KickRejected { detail }`가 오면 엔진은 모든 접속점을 안전화하고 확인되면 끝내는데, 그 detail은 어떤 기록 줄에도, `Finished(Interrupted)`에도 실리지 않는다. hbs_link와 hbs_cli에는 KickRejected 생산자가 없고 kick 쓰기 거절은 `hbs_link/src/host.rs:685-694`에서 LinkError로 빠진다. 이 입력의 동작을 보는 시험이 없다(stage_three/mod.rs:85는 입력 목록에만).

F6 [주요] `crates/hbs_engine/src/guard.rs:726`(`arming`), `arming.rs:123-133`. `hbs_engine.md` 17.4 "바깥 팩 타입·확인되지 않은 제품 타입의 동작은 선언보다 낮추지 않고 energize 이상으로 취급한다"(OD-22, HB-13). admit은 guard.rs:469-477(476행)에서 이 승격을 한다.
   실패 방식: 역할의 타입이 Product가 아닌(Enabled) 팩에서 오고 그 타입이 protection이나 watchdog 그룹에 Setpoint 동작을 가지면, 무장 절차가 토큰 없이 그 동작을 Setpoint로 가드에 통과시켜 Call로 보낸다(`access.product_type`을 보지 않음). 기대: 비제품 타입의 그 동작은 energize 이상이라 토큰 없는 무장 절차에서 나가지 않거나 그 이유로 무장이 거부된다. 시험이 없다.

F7 [주요] `crates/hbs_cli/src/machine.rs:247-333`(`OrphanRecovery`). 설계 7장 통전 기록부("다음 시작은 …채널을 이름으로 알리고, 자기가 남긴 고아 어댑터를 끝낸 뒤"), OD-88 (c), UC-3.10, `safety-gate.md` 2절.
   실패 방식: `OrphanRecovery::inspect`를 부르는 곳은 `hbs_cli/tests/gate/orphans.rs`와 `tests/machine_host`뿐이다. 엔진이 죽고 고아 어댑터가 살아 있으면 제품의 다음 시작(run --bench, safe, probe, engine)은 그것을 알리지도 끝내지도 않는다. `end_recorded`는 제품 길에서 닿지 않는다. 잠금은 고아가 스스로 끝날 때까지 Busy다(fail-closed). G7은 시험에서만 지은 길로 "자동 확인"이 되었다.

F8 [경미] 계약에 없는 거부 이유 둘. `hbs_engine.md` 17.5 "무장 거부의 `Detail.kind`는 이 표의 닫힌 기계적 이유": `arming_interrupted`(`control.rs:31`, `ladder.rs:168, 1003, 1350`, `session_run.rs:100`), `permit_plan_unfit`(`session.rs:633`).

F9 [경미] `crates/hbs_engine/src/guard.rs:1126-1219`, `lib.rs:45`(공개 `RecoveryConfirmation`). `hbs_engine.md` 17.1 "가드의 `CheckedCall` 생성자는 fixture에도 없다".
   실패 방식: `RecoveryConfirmation::call(serial)`은 엔진 상태 기계 밖에서 호출자가 고른 번호로 `CheckedCall`을 몇 번이든 만든다(인자 없는 Observe 확인 읽기라 효과는 낮다). 생성자와 `for_plan`의 규칙은 계약 문서에 없다.

F10 [경미] `crates/hbs_engine/tests/harness/mod.rs:205-208`. AGENTS 12절.
   실패 방식: 하네스의 단언이 `deadline_ms == DEADLINE_MS`에서 `0 < d <= DEADLINE_MS`로 풀려 정리 밖 호출 기한을 1 ms로 줄이는 변이도 통과한다.

F11 [경미] `crates/hbs_machine_store/src/codec.rs:434-450, 491-495`, `records.rs:189, 205`, `write.rs:217`, `fixtures/s3/store/energize-before-recovery.json`. AGENTS 10절(호환 분기 없음), 판정 43.2, `hbs_machine_store.md` 9절의 닫힌 null 규칙.
   실패 방식: 판 1에서 `recovery_plan`이 없는 `intent_kind: energize` 항목과 `open_target_values`가 없는 항목이 Format 오류 없이 읽히고, 같은 소유자의 `record_intent`는 그런 항목을 충돌 검사 없이 덮어쓴다. 출시된 적 없는 모양을 손 fixture와 시험이 유효한 판 1로 고정한다. 짝이 되는 갈래가 `hbs_cli/src/bench/recovery.rs:182-204`에도 있다. 기대: 닫힌 문법대로 거부.

F12 [경미] `crates/hbs_rpc/src/process.rs:325-330`(`empty_environment_child`). AGENTS 12절, 판정 37.3.
   실패 방식: 자식이 받은 SystemRoot를 시험 대상인 `platform::system_root()`의 답과 견주므로, 그 함수가 `GetSystemDirectoryW`의 답이나 고정 문자열을 돌려주는 변이도 통과한다.

F13 [경미] `crates/hbs_rpc/src/windows/identity.rs:129-156`(`recorded_life`). AGENTS 9절.
   실패 방식: `RecordedLife::NotThatProcess` 갈래의 시험이 없어(`hbs_link/tests/gate/mod.rs`는 Gone과 Alive만) 생성 시각을 견주지 않고 PID만 비교하는 변이가 통과한다(fail-closed 쪽).

## 계약의 문제
- `hbs_engine.md`가 S3-ON 뒤의 코드와 어긋난다: 2절 104행과 17.1절(1085행)은 "`RunTarget`은 `Simulated` 하나"라고 적고, 표면 목록에 `RunTarget::Bench`, `SessionEndpoint`, `RecoveryConfirmation`이 없다. 17.3절은 KickRejected 생산자를 "링크"라고 적지만 그런 생산자는 없다.
- 시작 지연의 단위: 17.9절은 "앞선 장치들의 최악 안전화 시간 합"이라는데 구현은 역할마다 장비 예산을 더한다(session.rs:268-274, 450-456). 같은 장비의 둘째 역할이 장비 예산 하나(fixture 11 100 ms) 뒤에 시작하고 그 뒤 장비는 예산을 두 번 기다린다. "장치"가 역할인지 장비인지 주도 세션이 정할 몫이다.
- 무장 도중 워치독 트립: 장비마다 차례로 `watchdog.arm`을 넣고 kick은 무장이 끝난 뒤에만 시작한다. 장비가 여럿이면 첫 장비의 arm 뒤 남은 교환이 2 s를 넘을 수 있고 실장비에서 무장 도중 트립한다(fail-safe지만 계약이 다루지 않는다).
- `hbs_machine_store.md`: 3절 `record_intent` 시그니처에 넷째 인자 `Option<RecoveryPlan>`이 없고, 8절 Survivor에 `recovery`가 없고, 9절 `energize.json` 견본에 `recovery_plan`이 없다. 9절의 null 규칙과 구현이 다르다. 복구 계획 절이 12절 "고정 문구" 아래에 붙어 있다.
- `hbs_rpc.md` 478-483행: SafeOnEof를 띄울 때 `containment()`가 Err이면 어떻게 되는지 적지 않는다(코드는 띄우기 전 OperatingSystem 오류로 낸다, fail-closed).

## 확인하지 못한 것
- `walk.rs` diff의 기록·접기 부분(판정 39~42) 세부, `hbs_record`의 접기와 종료 코드(렌즈 밖).
- 호스트가 EngineError를 받은 뒤의 실제 처리(F2는 `bench/drive.rs:115`까지만).
- hbs_cli 렌즈에 넘길 관찰: `bench/connection.rs:247`은 EOF 한도를 선언한 어댑터가 없으면 `HostLimits::PRODUCT.reap`를 기본값으로 쓴다.
- stage_three의 `releases.rs`, `images.rs`, `control.rs`와 `arming.rs` 뒷부분은 줄마다 읽지 않았다.
- breakaway를 허용하는 Job, OS 접근 거부 같은 오류 경로, Windows 밖, 실제 Winsock, 실장비 시간 특성. cargo와 gate는 돌리지 않았다.

REVIEW S3-X-A1 049ca48 verdict=수정 필요
