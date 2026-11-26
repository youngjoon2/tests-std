# FX-DOC4 보고
- rev: 16 | package: FX-DOC4 | status: done
- branch: pkg/FX-DOC4 | commit: 601b8b0da425c401ca3c5f22bac94b248336efef | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(조율 폴더 `D:\hbstudio-wt\coord\packages\FX-DOC4\report.md`에 쓰는 것이 거부되었다(하위 에이전트는 보고 파일을 쓰지 못함). 아래가 보고 본문 전체다. 그 자리에 옮겨 주기 바란다.)

## 변경 요약

글만 고쳤다. 코드 파일은 건드리지 않았다. 예외는 지시 목표 3의 fixture 하나(`git rm`)다. 커밋은 하나(`601b8b0d`)이고 작업 트리는 깨끗하다.

지시의 문제마다 한 일:

| # | 문제 | 한 일 |
|---|---|---|
| 1 | FX-ASK2의 설명서·안내 몫 | 고침. 설명서, ux 6·7절, fixture 안내, `hbs_engine.md` 17.8.1(아래 표) |
| 2 | 설계 README 52행의 FX-START 「하는 중」 | 고침. FX-START가 들어왔다고 적음(시뮬레이션은 프로필마다 한 실행, 벤치·디버그 실행은 프로필 하나). 판의 main을 `7e221ca`로 |
| 3 | `hbs_engine.md` 1553행 「ADR은 문서 꾸러미가 쓴다」 | 고침. 「결정 기록 [ADR 0041](../adr/0041-host-only-code-commands-in-simulation.md)」 |
| 4 | `hbs_workspace.md` 601행 `[출발점](OD-23)` | 고침. `[출발점] (계획의 OD-23)`. 링크가 아니게 됨 |
| 5 | `fixtures/s4/control/protection.peer` | 읽는 곳이 없어 `git rm`으로 지움. 안내의 행을 지우고 지운 사실을 한 문장으로 남김 |

- **설명서** `docs/manual/README.md`
  - 판 줄 둘: main `7e221ca`. 「사진에 대해」의 사진 없는 화면에 「실행 패널의 물음」
  - 「판정 읽는 법 > 사람에게 묻는 줄」
    - 「기다림의 한계」: 상한 1분, 벤치에서는 장비 그대로이고 워치독 유지가 돎
    - 옛 「알아 두기: 지금 판에는 답할 사람의 자리가 없습니다」를 세 소절로 바꿈
      - 「앱에서 답하기」: 물음의 줄 표(머리, 글, 자리, 남은 시간, 단추), 답하는 차례, 답하지 않으면, 답하는 사람, 실행 상태, 정지와 일시 정지, 벤치 실행, 끝, 결과, 확인하지 않은 것
      - 「답할 사람이 없는 실행」: 명령줄 `hbs run`과 무인 허가 실행
      - 「쓰고 미리 보는 곳」: 각 절로 가는 링크
  - 이유 낱말 표의 `운영자 없음`, `운영자 응답 시간 넘김` 행: 「앱이 모르는 값으로 보인다」를 지움
  - 「완성과 빠른 수정」: 줄 머리 후보의 `ask`, `operator`(자리, 창 안에서는 없음, 도움말 두 줄)
  - 「단계 보기」 계획 메모 표: 사람의 줄 행, 「모름(사람의 답)」. 「다이어그램 보기」: 「대기」 표지, 축에 서지 않음
  - 「선언 고르기」: `ask`, `operator` 행(칸 「질문」, 「지시」, 앱이 따옴표로 감쌈, 파일 깊이에는 없음)
  - 「키워드 줄의 값 폼」: 두 키워드, 칸 「질문」, 「지시」. 따옴표째 적고 따옴표 없는 낱말은 「선언된 타입의 값이 아님」
  - 「패널 둘러보기」: 맨 위 「물음」 행
  - 「판정 행과 증거 행」: `ask`의 증거 행 「사건 {n} · {원천} · 값 {답} · 출처 사람의 답」
  - 「계획 재생」: 사람의 줄에도 서고 묻지 않음
  - 「hbs engine」: 제어 통로의 `run.person_asked`, `run.person_answer`, `run.person_ended`
  - 상태 낱말: 아이콘 표(정보)에 물음의 남은 시간 줄. 실행 상태 표 뒤에 「묻는 동안도 `실행 중`, 「사람의 답을 기다림」은 라벨」. 판정 이유의 문단을 지금 판으로
  - 문제 해결: 새 항목 「실행이 한 줄에서 나아가지 않을 때」
  - 용어 풀이 「사람의 줄」, 화면 글 대조표(단계와 다이어그램, 구조 편집, 명령 패널, 실행과 디버그, 결과), 「지금 판의 한계 > 사람에게 묻는 줄」
- **ux** `docs/spec/ux.md`
  - 6절: 사람의 줄은 간격의 표지(`WaitGap`) 하나, 기준 앞 줄 끝, 길이 `모름(사람의 답)`, 축에 서지 않음
  - 7절: 실행 패널의 물음 하위 항목(머리는 라벨, 상태는 `실행 중`, 답은 사람의 누름만, 한계는 실제 시간, 엔진 응답 대기, 사라지는 때, 3절의 이유와 출처, 계획 재생)
  - 3절의 두 표는 건드리지 않았다(`hbs_schema`의 `each_word_in_both_ux_tables_has_its_declared_translation`가 `StatusWord::ALL`과 견준다)
- **fixture 안내** `fixtures/README.md`
  - `s4/control`: `protection.peer` 행을 지우고 지운 사실을 한 문장으로 적음
  - `s9/operator`: 머리에 FX-ASK2. 표 끝에 FX-ASK2의 손 기준 넷(`person.transcript`, `project/tests/answered.hbt`, `answered.run.jsonl`, `readable.cases`). 판, 담는 것, 읽는 시험을 적음
- **계약 문서**
  - `hbs_engine.md` 17.8.1 「명령줄 호스트」: 「앱의 통로는 꾸러미 FX-ASK2가 연다」를 지금 판으로. 엔진 모드는 제어 통로로 묻는다: 세 메서드, `hbs_wire.md` 25.1.2절, `hbs_cli.md` 「엔진 제어의 사람의 줄」
  - `hbs_engine.md` FX-ENG3 절의 D-8 문장(문제 3)
  - `hbs_workspace.md` 601행(문제 4)
- **설계** `docs/design/README.md` 52행(문제 2). `06-script-format.md`, `08-debugging.md`는 읽었고 FX-ASK2 뒤에 낡은 문장이 없어 고치지 않았다.

## 수용 기준별 근거

### 1. 문제 1~5의 대조표

위 「변경 요약」의 표. 문제 1의 세부(지시 목표 1의 항목마다):

| 다룰 것 | 설명서 | ux | 안내·계약 |
|---|---|---|---|
| 답하는 화면 | 「앱에서 답하기」, 「패널 둘러보기」의 물음 행, 문제 해결 | 7절 하위 항목 | `hbs_engine.md` 17.8.1 |
| 기다림과 남은 시간 | 「기다림의 한계」, 물음의 줄 표의 남은 시간, 「답하지 않으면」 | 7절 | - |
| 새 이유 낱말과 출처의 화면 글 | 이유 낱말 표, 증거 행, 상태 낱말의 판정 문단, 판정 요약 예, 대조표 | 7절(3절 표는 FX-ASK1 그대로) | - |
| 완성·삽입 메뉴·키워드 값 폼 | 「완성과 빠른 수정」, 「선언 고르기」, 「키워드 줄의 값 폼」, 대조표 | - | - |
| 계획 투영의 길이 낱말, 디버그 색인 | 단계 보기 표, 다이어그램, 「계획 재생」, 대조표 | 6절, 7절 | - |
| 새 제어 통로 메시지 | 「hbs engine」 | - | `hbs_engine.md` 17.8.1 |
| 새 fixture | - | - | `fixtures/README.md` `s9/operator` 넷 |
| FX-ASK2 보고 요청 2(`hbs_engine.md` 17.8.1, README) | - | - | 둘 다 함 |

목표 4(「지금 판의 한계」와 판 줄): 판 줄 둘을 `7e221ca`로 바꿨다. 「지금 판의 한계 > 사람에게 묻는 줄」은 지금의 한계로 바꿨다. 남은 한계는 셋이다: 물음은 패널 맨 위에만 서고 패널을 앞으로 내지 않음, 명령줄은 `운영자 없음`, 실장비와 묻는 동안의 조작 화면은 확인하지 않음. 그 밖의 「지금 판의 한계」 항목은 FX-ASK2가 바꾸지 않았다.

### 2. 설명서의 화면 글과 코드의 글(대조한 표본)

| 설명서 | 코드 |
|---|---|
| 「사람의 답을 기다림 · 질문」, 「… · 지시」 | `hbs_view_run/src/person.rs` 41~45행 `"사람의 답을 기다림 · {kind}"`, 34·35행 `"질문"`, `"지시"` |
| 「남은 시간 약 {n}초 · {시계}」, 올려 셈, 1초마다 | `person.rs` 49~56행 `"남은 시간 약 {seconds}초 · 실제 시간"`(초는 `subsec_nanos() != 0`이면 올림), 159행 `left.min(1 s)`. 끝의 시계 이름은 아래 「설계 결정」 |
| **[예]** **[아니오]** **[확인]** | `hbs_runs/src/words.rs` 95~97행 `"예"`, `"아니오"`, `"확인"` |
| 「예 · 쓸 수 없음(엔진 응답 대기)」 | `hbs_view_run/src/panel.rs` 599~610행 `"{label} · 쓸 수 없음({r})"`, 582행 `"엔진 응답 대기"`, `person.rs` 70~71행 |
| 「answered.hbt · 줄 8」 꼴의 「{파일} · 줄 {n}」 | `hbstudio/tests/fx_ask2/mod.rs` 240행 |
| 「답을 기다리는 물음 없음」, 「이 줄이 받지 않는 답」 | `person.rs` 114·127행 |
| 「물음이 바뀜」, 「답이 엔진 응답을 기다림」 | `hbs_runs/src/control.rs` 505~506·511~512행 |
| 「사건 7 · 시뮬레이션 · 값 예 · 출처 사람의 답」 | `hbs_view_results/src/words.rs` `evidence`, `tests/results/fx_ask2.rs` 40행 |
| 「판정 · 통과 1 · 실패 1 · 판정 불가(운영자 응답 시간 넘김) 1」 | `hbs_view_run/tests/run/fx_ask2.rs` 213행 |
| `Not evaluated (Operator did not answer in time)` 꼴 | `hbs_runs/src/words.rs` 61~62행(판정 불가), 69~70행(미평가), `with_reason` |
| 「모름(사람의 답)」, 「계획 · 상대 · 기준 앞 줄 끝 · 길이 모름(사람의 답)」 | `hbs_workspace/src/display_words.rs` 47~49행, `tests/derived/fx_ask2.rs` 100행 |
| 다이어그램의 「대기」 표지 | `hbs_view_diagram/src/timeline.rs` 21행 `(MarkKind::WaitGap, "Wait", "대기")`, `layout.rs` 353~363행 |
| 구조 편집의 칸 「질문」, 「지시」 | `hbs_view_command/src/author.rs` 869·870행, `hbs_workspace/src/form/author.rs` 903·904행 |
| 값 폼의 칸 「질문」, 「지시」, 거절 「선언된 타입의 값이 아님」 | `hbs_view_command/src/rows.rs` 94·95행, `hbstudio/tests/fx_ask2/value_form.rs` 80행 |
| 완성의 도움말 두 줄 | `hbs_catalog/src/keyword.rs` 267~276행 |
| 완성의 자리(창 안에서는 없음) | `hbs_plan/src/complete.rs` 919~935행 `ITEMS` |
| 계획 재생이 그 줄에 섬(「계획 재생 · 계획 · answered.hbt · 줄 {n}」) | `hbstudio/tests/fx_ask2/mod.rs` 215~216행 |
| `run.person_asked`, `run.person_answer`, `run.person_ended` | `fixtures/s9/operator/person.transcript`, `hbs_wire.md` 25.1.2 |
| 물음이 패널 맨 위 | `hbs_view_run/src/panel.rs` 731~733행 `.children(self.person_area(cx))`가 단계 줄 앞 |

### 3. `fixtures/README.md`가 모든 폴더를 적음

- `fixtures/` 아래 폴더 184개를 나열해 README와 대조했다(PowerShell, 읽기만).
- FX-DOC3 기준(`ae7a2dd`) 뒤에 생긴 폴더는 `s9/operator/project`와 `s9/operator/project/tests` 둘뿐이다(`git diff --name-status ae7a2dd5 7e221cac -- fixtures`). 새 행 `project/tests/answered.hbt`가 둘을 적는다.
- 경로 꼬리가 글자 그대로 없는 폴더는 FX-DOC3 보고와 같은 꼴로 적혀 있다.
  - 중괄호 묶음: `s2/script/{…,fix,fmt}`, `s3/conformance/{malformed,wrong_sim}/`
  - 그 폴더가 든 프로젝트 fixture의 절: `s2/demo`, `s3/demo`, `s5/demo`, `s8/multi_profile`, `s9/twin`, `s9/sim_command` 등의 `.hbstudio/packs/…`, `duts/`, `tests/`
  - 절 이름: `s3/driver_std`, `s3/link`, `s3/store`
  - 절 안의 하위 경로: `s9/live/project`, `s9/operator/diag`, `s9/register/pack`, `s9/sim_monitor/project`, `s4/frozen-product/packs`, `s4/transport/asymmetric_hid`, `s5/debugger/native-t32`, `s7/d26/types`, `s8/multi_profile_variants/{added,edited}`, `s3/user/packs/demo/{0.1.0,0.2.0}`
- 빠진 폴더는 없다.

### 문제 5의 읽는 곳 찾기

모두 `target/` 밖, 저장소 전체에서 찾았다.
- `protection\.peer|control/protection|control\\protection`: README 355행 하나뿐이었다.
- `include_str!`, `include_bytes!`, 경로 글자: `s4/control"`, `"fixtures/s4"`, `join("s4")`, `{…}.peer` 꼴과 `format!`으로 짓는 `.peer`를 찾았다. 없다.
- `fs::read_dir`: 시험의 `read_dir`는 모두 scratch나 다른 fixture 트리를 읽는다. `s4/control`을 읽는 것은 없다.
- `tools/`(gate와 정책 파일)에도 없다.
- 그래서 지웠다. 지운 뒤 gate의 tests 단계가 통과한다.

### 4. gate

핵심 gate PASS(아래). 시험 2101개 통과, 실패 0. 커밋한 것과 같은 작업 트리에서 돌렸다. gate가 도는 동안과 그 뒤에 파일을 고치지 않았다.

## 설계 결정과 이유

- **FX-ASK3과 겹치는 셋은 쓰지 않았다**(지시의 판단).
  - 남은 시간 줄의 시계 이름은 코드에서 `실제 시간`이고 FX-ASK3이 ux 3절의 이름으로 바꾼다. 그래서 설명서와 대조표에 자리 표시 「남은 시간 약 {n}초 · {시계}」 / `About {n} s left · {clock}`로 적었다. 지금 코드의 글은 이 꼴에 맞는다.
  - 「답하지 않으면」에는 누가 시간 넘김을 보내는지를 쓰지 않았다(벤치의 늦은 답과 한계의 경쟁).
  - 「정지와 일시 정지」에는 재개 뒤 한계를 쓰지 않았다.
  - 엔진이 답을 거부한 뒤의 화면(F1)도 쓰지 않았다.
- **물음 머리의 아이콘은 적지 않았다.** 코드는 지금 `Warning`이다. 판정(C3)은 정보 아이콘이고 FX-ASK3이 코드를 바꾼다. 그래서 ux 3절 「라벨의 아이콘」에 행을 더하지 않았다. 설명서의 아이콘 표에는 FX-ASK3이 바꾸지 않는 남은 시간 줄(`Info`, `person.rs` 208~213행)만 넣었다.
- **ux 3절의 두 표는 그대로다.** 시험이 `StatusWord::ALL`과 견주고, FX-ASK2는 새 상태 낱말을 짓지 않았다. 새 화면 글(머리, 단추, 남은 시간)은 7절의 하위 항목에 적고, 머리는 라벨이며 상태가 `실행 중` 그대로라고 적었다(판정 FX-ASK2 요청 4).
- **「확인하지 않았습니다」로 남긴 것.** FX-ASK2 검토의 「확인하지 못한 것」과 같다.
  - 실장비 벤치에서 묻는 동안의 모습
  - 묻는 동안의 일시 정지와 계속, [안전 상태로]의 앱 화면. 일시 정지 뒤 다시 묻는다는 것은 엔진 계약(17.8.1)과 코드로 적었다.
- **`hbs_engine.md`의 링크.** 25.1.2절로 가는 앵커 링크 대신 파일 링크와 절 번호를 썼다. 앵커가 제목 글에 묶여 깨지기 쉽다.
- **`[출발점] (계획의 OD-23)`.** 같은 파일 371행 「계획 … OD-23」의 말을 따랐다. `]`와 `(` 사이에 빈칸을 두어 어떤 Markdown에서도 링크가 아니다. 603행 `[출발점](계획 4.3의 7)`은 대상에 빈칸이 있어 링크로 읽히지 않으므로 그대로 두었다.
- **protection.peer를 지운 사실.** 행만 지우지 않고 한 문장으로 남겼다. 같은 README가 지운 기준을 그렇게 적는다(`s9/conformance`의 `template.digests`).
- **설명서 내부 링크.** 머리 367개의 GitHub 앵커를 지어 모든 `](#…)` 링크를 대조했다(읽기만). 깨진 것은 0이다.

## gate 출력

```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

같은 실행의 요약부(로그 `D:\hbstudio-wt\g2\target\fxdoc4-gate1.log`):

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FX-DOC4\scope.txt base=7e221cac86f284e2b08ace5cefca8c4a3b318dea; 7 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 7 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 807 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3154 files (3142 text, 12 binary and not read, 0 unreadable); 14 banned terms; 144 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Selection: owners of changed files []; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2110 file(s) from 69 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 445 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

1. **범위 밖의 낡은 문장(설계 7장).** `docs/design/07-engine.md`의 두 줄이 FX-ASK2 앞의 판이다. 이 꾸러미의 보호 목록에 7장이 없어 고치지 않았다.
   - 95행: 통로가 없는 실행에 「앱이 통로를 열기 전의 엔진」이 들어 있다.
   - 98행: 「앱에서 사람이 답하는 통로(제어 통로와 화면)는 꾸러미 FX-ASK2가 연다」
2. **결정 기록의 색인.** ADR 0043이 두 색인에 없다. 둘 다 이 꾸러미가 정할 몫이 아니라 고치지 않았다.
   - `docs/adr/README.md`(FX-ASK1 지시: 「문서 2차가 더한다」, 범위 밖)
   - 설계 README의 「7단계 뒤 … 정한 것」 목록
3. **ux 3절 「라벨의 아이콘」의 물음 행**은 FX-ASK3 뒤의 문서 꾸러미 몫이다. FX-ASK3이 머리의 아이콘을 바꾸는데, 그 범위에 `ux.md`가 없다.
4. **FX-ASK3 뒤에 맞출 설명서 자리.**
   - 「남은 시간 약 {n}초 · {시계}」의 자리 표시: 대조표 두 곳과 아이콘 표
   - 「앱에서 답하기」의 「답하지 않으면」, 「정지와 일시 정지」: 벤치의 늦은 답, 재개 뒤 한계
5. **병합 충돌의 위험.** `hbs_engine.md` 17.8.1에서 이 꾸러미는 1305행 「명령줄 호스트」를 고쳤다. FX-ASK3(C1)은 바로 윗줄 1304행 「제어」의 「처음 물은 순간과 한계는 그대로」를 고칠 것이다. 맞붙은 줄이라 git이 충돌로 볼 수 있다. 풀 때는 두 줄 모두 각자의 새 글을 받으면 된다.
6. **요구.** `docs/spec/requirements.md`에 사람의 줄(GEN-R-21)의 요구 행이 없다. 지시가 요구를 적지 않아 짓지 않았다.
7. **소유자 확인 필요(화면).** FX-ASK2 보고와 같다.
   - 실행 패널 맨 위의 물음과 남은 시간 줄이 실제 창에서 어떻게 보이는지
   - 단계 카드와 다이어그램의 사람의 줄 행의 모양
   - 실장비 벤치에서 묻는 동안 장비가 그대로인지(실장비 확인)
8. **fixture.**
   - 지운 파일: `fixtures/s4/control/protection.peer` 하나
   - 새 fixture는 없다. 그 밖의 기존 fixture는 바꾸지 않았다.
9. **절차.**
   - 파일은 편집 도구로만 고쳤다. 지우기는 `git rm`이다.
   - 셸은 읽기, 읽기 전용 대조(폴더·링크), git, gate에만 썼다.
   - 하위 에이전트, GUI, 화면 읽기 도구는 쓰지 않았다.
   - 조율 폴더에 보고를 쓰지 못했다(맨 위).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 이 보고 본문을 `D:\hbstudio-wt\coord\packages\FX-DOC4\report.md`에 옮겨 주기 바란다(하위 에이전트의 파일 쓰기가 거부됨).
2. 설계 7장 95·98행(위 1)을 그 장이 보호 목록에 든 꾸러미에서 고쳐 주기 바란다.
3. ADR 0043을 `docs/adr/README.md`와 설계 README의 결정 목록에 넣어 주기 바란다(위 2).
4. FX-ASK3이 병합되면 위 3·4를 다음 문서 꾸러미에 넣어 주기 바란다: ux 3절의 물음 아이콘 행, 설명서의 시계 이름 자리 표시, 벤치의 늦은 답, 재개 뒤 한계.
5. FX-ASK3과 이 꾸러미를 병합할 때 `hbs_engine.md` 1304·1305행의 충돌에 유의해 주기 바란다(위 5).

REPORT FX-DOC4 601b8b0da425c401ca3c5f22bac94b248336efef gate=PASS
