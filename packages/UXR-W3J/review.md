# UXR-W3J 검토
- reviewed_commit: 12eabc53cf71043d663c62f7597025605c702ed2 | base: 51f3079ad968d49f86939d20e51d914beff11816 | verdict: 수정 필요

## 수행한 검증
- `brief.md`, `scope.txt`, `fix.md`, `report.md`를 읽고 `git diff 51f3079ad...12eabc53c`를 끝까지 읽었다(56파일). 엔진 렌즈(brief의 「별도 검토의 초점(엔진)」)에 맞춰 `hbs_engine`의 `inspect.rs`, `walk.rs`(`stop_now`, `note_stop`, `judged_line`, `unfilled`, `not_done`, `round`, `lets_of`, `Walk::names`), `walk/slots.rs`의 `finish`, `value.rs`의 `Slots`, `debug.rs`, `engine.rs`의 장부 갱신을 둘레 코드와 함께 읽었다.
- 전송: `hbs_wire`의 `bodies/debug_control.rs`, `control/debug.rs`, 손 기준 `fixtures/s16/control/values.*`, 동결 바이트 시험(`without_the_request_the_bytes_are_those_of_before`). 호스트: `hbs_cli`의 `run_bridge/debug.rs`, `engine_control.rs`와 `fx_live`의 두 새 시험. 클라이언트·모델·뷰·조립의 diff.
- 범위: 바뀐 경로가 모두 `scope.txt`의 `path`·`protected` 줄 안이다. 커밋 메시지는 영어이고 귀속 줄이 없다. 작업 트리는 깨끗하다. worktree의 `target\uxr\gate-core-fix1.txt` 끝 줄이 `[gate] PASS (...)`다.
- cargo와 gate는 돌리지 않았다(지시대로).

### 엔진 렌즈의 세 물음
1. **동결한 바이트.** 엔진은 늘 `bindings`·`stopped_by`를 짓지만 호스트 `inspected(i, values)`가 `values`를 청하지 않은 시작에서는 두 멤버를 `None`으로 두고, 코덱은 `None`이면 쓰지 않는다. `DebugStart::values`도 `None`이면 쓰지 않는다. `fixtures/s9/live/`의 손 기준이 그대로 읽히고 써지는 시험, 호스트에서 `values` 없는 실행의 관찰에 두 멤버가 없음을 보는 시험이 있다. 확인함.
2. **아는 것만 싣는가.** 이름의 상태는 슬롯 그대로이고 민감한 슬롯은 채워져 있어도 `Sensitive`(값 없음)다. 계획이 `secret-flow`로 민감한 이름의 복사를 막으므로(`observe.rs`의 `slot_source`) 민감한 값이 다른 `let`으로 새지 않는다. 판정 줄 사본은 `Engine`이 효과에서 본 기록 줄 그대로다(`record_failed`로 걸러진 뒤에 본다). 원천은 `Inspection::source` 하나다. 앞 회차 값은 F1 고침으로 `let`에서는 막혔으나 중첩 반복 변수에 같은 구멍이 남았다(아래 F1).
3. **읽는 일이 실행을 바꾸는가.** `Engine::inspection`은 `&self`다. 새 상태(`Slots::earlier`, `Section::stop_notes`, `Debugger::failure`, `VerdictLedger`)는 걷기가 쓰기만 하고 읽는 곳은 `inspect.rs`뿐이다(grep으로 확인). 효과·호출·안전 계획을 만드는 길에 새 분기가 없다. `debug_failure`를 상자에 넣은 것은 꺼내는 곳(`step`, `cut_part`)이 같은 값을 쓴다. 호스트 시험이 `values`를 청한 실행과 청하지 않은 실행의 기록이 같음을 본다. 확인함.

## 수용 기준 대조
1. ACC-7.44 문장마다 시험: 보고의 표대로 엔진 `tests/names`, 호스트 `fx_live`(실제 `hbs.exe engine` + `hbs-sim.exe`), 전송, 클라이언트, 모델, 뷰, 조립의 시험이 있다. 충족. 단 중첩 반복은 시험이 없다(F1).
2. 정직성: 값 없는 상태는 `쓸 수 없음(이유)`, 엔진이 주지 않은 것은 `알 수 없음`, 반복 변수 출처는 `없음(계획이 적은 값)`이다. 중첩 반복 변수가 앞 회차의 값을 지금 값으로 보이는 길이 남았다(F1).
3. 전송 왕복과 동결 바이트 시험: 있다. 충족.
4. 새 글은 두 언어 짝이고 상태 낱말은 `StatusWord`와 `language::unavailable`에서 읽는다. 시험마다 잡을 변이가 보고와 doc 주석에 있다. 충족.
5. 핵심 gate PASS: 보고와 worktree의 로그. 충족(다시 돌리지 않음).
- `fix.md` F1(반복 회차의 `let`): **해결**. `round`가 그 반복 노드 안의 `let` 슬롯(부른 그룹, 창, `step` 슬롯 포함)에 표시를 켜고 `Slots::set`이 끈다. 걷기의 읽기는 그대로다. 엔진 시험과 실제 엔진 시험이 둘째 회차의 `let` 앞에서 `Empty`를 본다. 다만 같은 규칙이 중첩된 반복 변수에는 닿지 않는다(F1, 새 결함).

## 결함
F1 [주요] `crates/hbs_engine/src/walk.rs`의 `round`(`lets_of`로 표시할 슬롯을 모음), `value.rs`의 `Slots::begin_round`. 정직성 2절 6, 수정 회차 1의 주도 세션 결정("멈춤에 싣는 이름의 값은 그 회차의 값", "`for each` 변수는 그 회차의 값").
   실패 방식: 바깥 `for each a in 1, 2` 안에 `wait 10 ms`(중단점)와 안쪽 `for each b in 9 V, 12 V` / `let c = $b`가 있는 테스트를 `values`를 청해 디버그로 돌린다. 바깥 둘째 회차의 중단점(안쪽 반복이 아직 시작하지 않음)에서 `c`는 `Empty`(바깥 회차가 표시를 켬)인데, 안쪽 반복 변수 `b`는 `Value` 12 V로 실린다. `lets_of`가 안쪽 `ForEach`의 변수 슬롯을 모으지 않아 표시가 켜지지 않고, 그 값은 바깥 첫 회차의 마지막 안쪽 회차가 채운 것이다. 기대: 바깥의 새 회차에서 아직 돌지 않은 안쪽 반복의 변수는 그 회차의 값이 없으므로 앞 회차의 값을 지금 값처럼 싣지 않는다(같은 멈춤의 안쪽 `let`과 같은 취급). `hbs_engine.md`의 「꾸러미 UXR-W3J」 절도 "바깥 반복의 다음 회차도 안쪽 노드의 `let`에 같은 표시를 켠다"로 `let`만 적는다. 중첩 반복을 보는 시험이 없다.

F2 [경미] `crates/hbs_cli/src/run_bridge/debug.rs`의 `binding`, `crates/hbs_view_run/src/inspection.rs`의 `name_text`. 계약과 다른 점의 보고 누락.
   실패 방식: `let copy = $level`(반복 변수의 복사)에 멈추면 엔진은 그 이름을 `state: value`, `origin` 없음으로 보낸다(호스트 시험이 `copy`의 `origin` `None`을 단언한다). `hbs_wire.md` 「UXR-C4」의 표는 `origin?`을 "`let`에는 있고 `loop`에는 없다"로 적는다. 보고의 「계약과 다른 점」에 이 차이가 없다. 화면은 그 이름의 출처를 `알 수 없음`으로 그리는데, 엔진은 그 값이 계획이 적은 값의 복사라는 것을 안다(기록의 그 `let` 줄도 `from level`이고 `origin`이 없다). 기대: 계약과 다른 점으로 드러나 주도 세션이 계약 글(또는 화면 낱말)을 정한다.

F3 [경미] `crates/hbs_engine/src/walk.rs`의 `unfilled`(`Unfilled::Errored` 갈래). 품질 규칙(상한, 스냅샷 비용).
   실패 방식: 계속하는 부분(정리, `ctx.part.goes_on()`)에서 `let`이나 노드가 값을 내지 못하면 `note_at`과 `note_line`이 `goes_on` 검사 앞에서 불려 `Section::stop_notes`에 줄이 쌓인다. 그 부분에서는 `stop_now`가 불리지 않으므로 아무도 쓰지 않고 비우지도 않는다. 정리 안의 `repeat`처럼 같은 줄이 여러 번 오류를 내면 부분이 끝날 때까지 회차마다 늘어나고, `Run`은 입력마다 복제되므로 그 목록도 입력마다 복제된다. 기대: 멈춤을 낸 줄만 적히고, 멈추지 않는 부분에는 쌓이지 않는다(`not_done`은 `goes_on` 뒤에서 적는다).

F4 [경미] `crates/hbs_engine/tests/names/mod.rs`. 계약 「UXR-C4」의 「시험」 목록("중단점과 일시 정지의 `None`, 계속한 뒤의 `None`")의 일부가 없음.
   실패 방식: 사람의 일시 정지(`Paused`)에서 `stopped_by`가 `None`인지 보는 엔진 시험이 없다. "계속한 뒤"는 실행이 끝나 들여다보기 자체가 `None`인 경우만 본다: 실패 멈춤 뒤 다른 멈춤(중단점, 일시 정지)에서 까닭이 사라지는지는 보지 않는다. 지금은 `inspect`가 단계를 `AtFailure`로 거르므로 동작은 맞지만, 그 거름이나 `Debugger::change`의 비움이 빠지는 변이를 잡는 시험이 없다.

## 계약의 문제
- `hbs_wire.md` 「UXR-C4」의 `origin?` 글("`let`에는 있고")은 반복 변수나 출처 없는 이름을 복사한 `let`을 다루지 않는다(F2). 화면이 그 경우에 무엇을 보일지(`알 수 없음`인지 `없음(계획이 적은 값)`인지)도 `ux.md` 7.2에 없다.
- 계약은 "민감한 값을 판정한 줄은 기록이 쓴 그대로 표지를 싣는다"고 적지만 `StoppedVerdict`에는 표지 멤버가 없고 기록(판 7의 가림)도 아직 없다. 지금은 엔진이 민감한 읽기를 돌리지 않아(`fit.rs`의 `NOT_IN_THIS_STAGE`, `observe.rs`) 드러날 값이 없다. P3-C2/P3-C4 뒤에 판정 줄 사본이 기록보다 더 드러내지 않는지 다시 봐야 한다.
- 반복이 끝난 뒤 반복 변수가 마지막 회차 값으로 남는 것은 계약("슬롯 그대로")과 시험이 받아들인다. F1의 규칙(앞 회차 값을 싣지 않음)과 이 규칙의 경계(반복 밖에서 본 반복 안의 이름)는 문서에 없다.

## 확인하지 못한 것
- cargo, gate, 시험을 돌리지 않았다. F1과 F3은 코드를 읽어 낸 것이고 실행해 재현하지 않았다(F1의 예는 중첩 `for each`가 문법에 허락된다는 가정 위다: `children`과 `lets_of`가 `ForEach` 안의 `ForEach`를 다루므로 계획에 있을 수 있다).
- 화면 모양(GUI 실물 확인은 보고대로 화면 크기로 찍지 못함). 소유자 확인 필요(ACC-7.51).
- 판정 줄 장부 256줄 상한이 창 줄의 기다리는 멈춤에서 넘치지 않는다는 보고의 논거는 코드로 따라가 보았으나 많은 관측자가 같은 순간에 통과 아닌 줄을 쏟는 경우는 시험이 없다.
- `stop_now`가 앞서 적힌 `section.halt`(교환 중 들어온 오류)로 멈출 때 `step`이 그 멈춤의 줄이 아니라 나중에 적힌 `note_at`의 줄이 될 수 있는지는 확인하지 못했다.

REVIEW UXR-W3J 12eabc53cf71043d663c62f7597025605c702ed2 verdict=수정 필요
