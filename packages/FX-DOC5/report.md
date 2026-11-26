# FX-DOC5 보고
- rev: 16 | package: FX-DOC5 | status: done
- branch: pkg/FX-DOC5 | commit: ab4afcf4c3ccfb53724de467d4a504ee56c2a14b | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

글만 고쳤다. 코드와 fixture 바이트는 건드리지 않았다. 커밋은 하나(`ab4afcf4`)이고 작업 트리는 깨끗하다. 바뀐 파일은 일곱이고 모두 범위 안이다(`path` 넷, `protected` 셋).

지시의 문제마다 한 일과, 주도 세션이 회차 중에 더한 판정 하나:

| # | 문제 | 고친 자리 |
|---|---|---|
| 1 | 설계 7장 95·98행이 FX-ASK2 앞의 판 | `docs/design/07-engine.md` 「사람의 줄을 기다림과 무인 실행」. 95행: 통로가 없는 실행에서 「앱이 통로를 열기 전의 엔진」을 지움(명령줄 `hbs run`과 무인 허가 실행만). 98행: 「FX-ASK2가 연다」를 지금 판으로 바꿈. 앱의 실행은 제어 통로(세 메서드, `hbs_wire.md` 25.1.2절)로 묻고, 답은 사람의 누름만이다. 하위 항목 셋을 더함: 시뮬레이션은 앱이 한계를 재고 재개 뒤 처음부터 잼, 벤치는 엔진이 재고 한계 뒤의 답을 받지 않음, FX-ASK2와 FX-ASK3이 넣음 |
| 2 | ADR 0043이 두 색인에 없음 | `docs/adr/README.md` 색인에 0043 행. 상태 칸에 구현 꾸러미(FX-ASK1·2·3, FX-AI2)와 「결정 4와 결과의 "앱이 통로를 열기 전"은 FX-ASK2로 지났다」를 적음(ADR 본문은 고치지 않음, 색인 규칙대로). `docs/design/README.md` 「7단계 뒤 … 정한 것」 목록 끝에 사람의 줄과 AI의 다음 턴 항목 |
| 3a | ux 3절 「라벨의 아이콘」의 물음 행 | `docs/spec/ux.md` 3절 표 끝에 「실행 패널의 물음」 행을 더함. 머리와 남은 시간 줄(쓸 수 없음 포함)은 `Info`, 줄의 끝은 `Warning`. 머리는 상태 낱말이 아니다. 표 앞 문단과 10절 미정 표의 꾸러미 목록에 FX-ASK3을 더함(10절에는 빠져 있던 FX-LIVE도) |
| 3b | 설명서의 자리 표시 「남은 시간 약 {n}초 · {시계}」(세 곳) | `docs/manual/README.md`의 세 곳을 「남은 시간 약 {n}초 · 엔진 시계」로 바꿈. 「앱에서 답하기」 물음 표의 남은 시간 행(시계가 이 PC의 단조 카운터라는 것과 잴 수 없을 때도 적음), 상태 낱말 아이콘 표의 정보 행, 화면 글 대조표 「실행과 디버그」(`About {n} s left · Engine clock`) |
| 3c | 「답하지 않으면」, 「정지와 일시 정지」: 벤치의 늦은 답, 시뮬레이션 재개 뒤 한계, 이미 끝난 물음 | 「앱에서 답하기」. 「답하지 않으면」에 하위 항목 셋: 물음 자리에 남는 줄의 끝, 시뮬레이션은 앱이 한계를 잼, 벤치는 엔진이 스스로 끝내고 한계 뒤의 답은 답한 것으로 보이지 않음. 새 항목 「이미 끝난 물음」: 알림 없음, 단추는 꺼진 채 끝을 기다림, 엔진이 아직 묻는 거부만 알림. 「정지와 일시 정지」에 하위 항목 둘: 시뮬레이션은 다시 한계 전체, 벤치는 남은 시간만이고 멈춘 동안 한계가 지났으면 다시 묻지 않고 시간 넘김. 「끝」, 「확인하지 않은 것」도 고침 |
| 3d | FX-ASK3 보고의 문서 요청(요청 2: 엔진 시계, 정보 아이콘, 줄의 끝 표시) | 설명서: 패널 둘러보기의 물음 행, 물음 표의 머리 행(정보 아이콘), 아이콘 표의 경고 행(줄의 끝), 대조표 세 행(쓸 수 없는 남은 시간, 줄의 끝 머리 둘, 잴 수 없는 한계의 알림), 문제 해결 「실행이 한 줄에서 나아가지 않을 때」 2, 「hbs engine」(벤치의 끝의 `answer`와 `person_answer_late`, 시뮬레이션은 통로의 상대가 잼, C4), 「지금 판의 한계 > 사람에게 묻는 줄」. ux 7절의 물음 하위 항목: 남은 시간 낱말과 하위 항목 셋(줄의 끝, 늦은 답과 이미 끝난 물음, 재개 뒤 한계) |
| 3e | ux 3절의 시계 이름 문장(판정 「FX-ASK3」 요청 1) | `docs/spec/ux.md` 3절 「규칙」의 시계 이름 항목 끝에 더함. 사람의 줄의 남은 시간은 시뮬레이션 실행에서도 이 PC의 단조 카운터(`엔진` 시계)로 잰다. 그것은 벤치·연습의 엔진 시계와 같은 카운터이고, 시뮬레이션의 가상 시계는 묻는 동안 선다 |
| 3f | `fixtures/README.md`의 `s9/operator`에 FX-ASK3의 새 fixture | 절 머리에 FX-ASK3. 머리 문단에 FX-ASK3이 대화록 하나를 더했다는 것. 표 끝에 `bench-person.transcript` 행(판, 담는 것, 손으로 씀, 읽는 시험 셋, 시험 폴더의 `bench-person.peer`와의 관계) |
| 4 | 요구 문서에 GEN-R-21 행이 없음 | `docs/spec/requirements.md` 1.6 HBT 표 끝에 `HBT-15`. 다른 행과 같은 꼴(ID, 요구, 설계, 단계)이다. 설계 칸은 「6.6절, 7장, 8장. 소유자 답(2026-11-26)의 GEN-R-21, ADR 0043」, 단계 칸은 「수정 꾸러미 FX-ASK1·FX-ASK2·FX-ASK3」 |
| 5 | 설명서의 판 줄 | `docs/manual/README.md` 3행과 80행: main `7e221ca` → `c33f1b2`(이 꾸러미의 base, FX-ASK3이 병합된 main) |
| 추가(주도 세션 판정) | ux 3절의 시계 이름 문장에 허가의 만료 시각 | 같은 항목의 「UTC는 기록 머리와 이력의 벽시계 시작 시각에만 쓴다」를 두 자리로 고침. 둘째 자리는 무인 실행 허가의 만료 시각이다: `hbs permit list`(FX-CLI2), 벤치 패널의 허가 줄, 허가 대화 상자의 만료 시각 줄이 `YYYY-MM-DD HH:MM:SS UTC`다. 실행의 시계가 아니라 사람이 정한 벽시계 순간이라 위치 낱말이 붙지 않는다. 코드는 읽기만 했다(아래 표본) |

## 수용 기준별 근거

### 1. 문제 1~5의 대조표

위 「변경 요약」의 표다. 문제 3은 지시의 항목마다 3a~3f로 나눴다. 주도 세션이 더한 허가 만료 시각은 「추가」 행이다.

### 2. 설명서의 화면 글과 코드의 글(대조한 표본)

| 설명서·ux의 글 | 코드 |
|---|---|
| 「사람의 답을 기다림 · 질문」, 「… · 지시」, 정보 아이콘 | `crates/hbs_view_run/src/person.rs` 64~71행 `"사람의 답을 기다림 · {kind}"`, 51~60행 `"질문"`/`"지시"`, 289~294행 `Icon::Info` |
| 「남은 시간 약 {n}초 · 엔진 시계」 / `About {n} s left · Engine clock`, 올림 | `person.rs` 77~87행 `"남은 시간 약 {seconds}초 · {clock} 시계"`(`subsec_nanos() != 0`이면 올림), `debug_controls.rs` 79~81행 `ClockName::Engine` → `StatusWord::Engine`(ux 3절 `엔진`/`Engine`) |
| 남은 시간 줄의 정보 아이콘 | `person.rs` 297~302행 `Icon::Info` |
| 「남은 시간 · 쓸 수 없음(한계를 잴 수 없음)」 / `Time left · Unavailable (limit cannot be measured)` | `person.rs` 88~93행 |
| 「사람의 줄의 한계를 이 시계로 잴 수 없음 · 남은 길이 {n} ns」(알림) | `crates/hbs_runs/src/control.rs` 760~768행 |
| 「질문 · 운영자 응답 시간 넘김」, 「지시 · …」, 경고 아이콘, 단추 없음 | `person.rs` 99~120행(`"{kind} · {how}"`, 116행), `hbs_runs/src/words.rs` 99행(`Timeout` → `운영자 응답 시간 넘김`), `person.rs` 243~260행 `Icon::Warning` |
| 줄의 끝은 다음 물음과 실행의 끝이 지움 | `hbs_runs/src/control.rs` 753~757행(`person_end = None`), 889~892행 |
| 이미 끝난 물음에 간 답은 알림 없음, 단추는 꺼진 채 | `control.rs` 549~553행 `Err(error) if error.person_asking_ended() => {}`(`answering`이 남아 `person.rs` 133~135행이 단추를 끔) |
| 엔진이 아직 묻는 거부만 알림이고 단추가 다시 켜짐 | `control.rs` 591~612행(`answering = None`, `RunsEvent::ControlError`) |
| 「예 · 쓸 수 없음(엔진 응답 대기)」 | `hbs_view_run/src/panel.rs` 597~598행, 614~625행 |
| 벤치: 한계에서 엔진이 그 줄을 `timeout`으로 끝냄, 멈춘 동안 한계가 지났으면 다시 묻지 않음 | `crates/hbs_engine/src/walk.rs` 3594~3606행(`!cx.simulated() && run.now >= person.until`이면 묻지 않고 `Timeout`) |
| 벤치의 늦은 답 `person_answer_late`, 끝의 `answer` `timeout` | `fixtures/s9/operator/bench-person.transcript` 12~13행, `hbs_wire.md` 25.1.2.1 |
| 시뮬레이션은 재개 뒤 한계 전체를 다시 잼 | `hbs_cli.md` 「FX-ASK3」의 C1, `hbs_engine.md` 17.8.1 「제어」 |
| 허가 만료 `YYYY-MM-DD HH:MM:SS UTC`(ux 3절, 추가 판정) | `crates/hbs_cli/src/permits.rs` 139~148행 `expiry_in`(`"{year}-{month}-{day} {hour}:{minute}:{second} UTC"`). `crates/hbs_view_bench/src/approval.rs` 227~238행 `permit_line`(벤치 패널의 허가 줄 `만료 {utc_text}`), 680~686행(허가 대화 상자 `만료 시각 · {utc_text} · UTC 초 {at}`), 183~198행 `utc_text` |

### 3. 핵심 gate

PASS(아래). 시험 2101개 통과, 실패 0. 커밋한 것과 같은 작업 트리에서 돌렸고, gate가 도는 동안과 그 뒤에 파일을 고치지 않았다.

## 설계 결정과 이유

- **남은 시간은 낱말 그대로 적었다.** 시계 이름이 늘 `엔진`이라 FX-DOC4가 둔 자리 표시 `{시계}`를 「엔진 시계」로 바꿨다. 영어도 `Engine clock`이다.
- **잴 수 없는 한계의 줄과 알림도 적었다.** 지금 엔진으로는 닿지 않는 길이다(wire가 거부한다, FX-ASK3 F3). 화면 글이라 대조표에 넣었다. 설명서에는 「지금의 엔진은 그런 물음을 보내지 않습니다」를 함께 적었다.
- **벤치의 재개 뒤.** 엔진의 걷기(`walk.rs` 3595행)가 재개 때 `now >= until`이면 다시 묻지 않고 `timeout`으로 끝낸다. 그때는 열린 물음이 없어 앱에는 줄의 끝이 서지 않는다. 그래서 「다시 묻지 않고 그 줄은 `운영자 응답 시간 넘김`으로 끝납니다」까지만 쓰고, 패널이 끝을 보인다고 쓰지 않았다.
- **설계 7장 98행은 하위 항목으로 나눴다.** 한 문장에 담기에는 시뮬레이션과 벤치의 한계가 다르다.
- **요구 행은 HBT 표에 두었다.** `ask`·`operator`는 스크립트의 줄이다. 번호는 HBT-14(제외) 다음인 HBT-15다. 표마다 제외 행이 끝에 있지만 번호를 오름차순으로 두는 쪽을 택했다(있는 번호는 바꾸지 않았다).
- **ADR 0043 본문은 고치지 않았다.** 결정 4와 「결과」의 「앱이 통로를 열기 전」이 지난 일이 되었다는 것은 ADR 색인 규칙대로 상태 칸에 적었다.
- **허가 만료 시각에는 위치 낱말이 없다는 것을 적었다.** 「모든 시각에는 위치 낱말과 시계 이름이 붙는다」의 예외다. 코드의 세 자리 모두 위치 낱말 없이 `UTC`만 붙인다.
- **ux 3절의 두 낱말 표는 그대로다.** `hbs_schema`의 시험이 `StatusWord::ALL`과 견준다. 새 상태 낱말은 없다. 고친 곳은 「규칙」 아래(시계 이름 항목, 아이콘 표)이고, 그 시험이 자르는 범위(「규칙 [요구]」 앞) 밖이다. ux를 읽는 다른 시험(`spec_table`, `contains`, 축 행의 `find`)과도 겹치지 않는 것을 읽어 확인했고, gate의 시험 단계가 통과했다.
- **ux 10절 미정 표의 꾸러미 목록에 FX-LIVE를 더했다.** 3절 문단에는 있는데 10절에는 빠져 있었다.

## gate 출력

```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

같은 실행의 요약부(로그 `D:\hbstudio-wt\g2\target\fxdoc5-gate1.log`):

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FX-DOC5\scope.txt base=c33f1b26118f8a38cf72164436a2f8725c28a2ee; 7 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 7 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 807 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3160 files (3148 text, 12 binary and not read, 0 unreadable); 14 banned terms; 144 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Selection: owners of changed files []; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2110 file(s) from 69 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 445 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

1. **범위 밖의 낡은 문장 하나(설계 6장).** `docs/design/06-script-format.md` 186행은 「한계는 앱이 실제 시간으로 재고, 지나면 시간 넘김이다(FX-ASK2)」라고 적는다. 벤치에서는 엔진도 자기 시계로 재고 그 줄을 스스로 끝낸다(FX-ASK3). 틀린 문장은 아니지만 벤치의 몫이 빠졌다. 이 꾸러미의 보호 목록에 6장이 없어 고치지 않았다.
2. **쓸 수 없는 남은 시간의 아이콘.** 코드는 「남은 시간 · 쓸 수 없음(한계를 잴 수 없음)」도 `Info`로 그린다(`person.rs` 297~302행. 남은 시간 줄은 늘 같은 아이콘이다). ux 3절의 다른 화면은 `쓸 수 없음`을 대개 `Warning`으로 그린다. 지금 엔진으로는 닿지 않는 줄이라 코드대로 적었다.
3. **설계 README 52행의 판(`main 7e221ca`).** ADR 0040 구현 상태를 그 main 기준으로 적은 문장이고, FX-ASK3이 그 상태를 바꾸지 않아 그대로 두었다. 지시의 문제 5는 설명서의 판 줄만이다.
4. **소유자 확인 필요(화면).** FX-ASK3 보고와 같다.
   - 실행 패널 맨 위의 줄의 끝(「질문 · 운영자 응답 시간 넘김」, 경고 아이콘)과 정보 아이콘이 붙은 물음 머리가 실제 창에서 어떻게 보이는지
   - 답 단추의 Tab 차례
   - 실장비 벤치에서 묻는 동안 장비가 그대로인지(실장비 확인)
5. **fixture.** 새 fixture도, 바꾼 fixture도 없다. 이 꾸러미는 지시대로 `fixtures/README.md`만 고쳤다(공통 규칙 3절의 예외).
6. **절차.**
   - 파일은 편집 도구로만 고쳤다.
   - 셸은 읽기, git, gate에만 썼다.
   - 하위 에이전트, GUI, 화면 읽기 도구는 쓰지 않았다.
   - 조율 폴더에 보고를 쓰지 못했다(맨 위).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 이 보고 본문을 `D:\hbstudio-wt\coord\packages\FX-DOC5\report.md`에 옮겨 주기 바란다(하위 에이전트의 파일 쓰기가 거부됨).
2. 설계 6장 186행(위 1)을 그 장이 보호 목록에 든 꾸러미에서 맞춰 주기 바란다. 「앱이 잰다」에 벤치의 엔진 몫(엔진이 스스로 끝냄, 늦은 답은 받지 않음)을 더하면 된다.
3. 쓸 수 없는 남은 시간 줄의 아이콘(위 2)을 `Info`로 둘지 판단을 청한다. 바꾸려면 `hbs_view_run` 코드의 몫이다.

REPORT FX-DOC5 ab4afcf4c3ccfb53724de467d4a504ee56c2a14b gate=PASS
