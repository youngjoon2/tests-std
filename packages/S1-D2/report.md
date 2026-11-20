# S1-D2 보고
- rev: 14 | package: S1-D2 | status: done
- branch: pkg/S1-D2 | commit: 9f743d6a7a0f2075c47d2cfdbb7c70863a96cf2c | gate: PASS

## 변경 요약

### 문서 정리

- **커밋**
  - 커밋은 `9f743d6a7a0f2075c47d2cfdbb7c70863a96cf2c`이고 base는 `0718024b834e9393bd15fd91edb7bea118f3c77a`다.
  - 바꾼 경로는 26개다(새 파일 1, 고친 파일 25). 모두 `scope.txt` 안이다.
  - 635줄을 더하고 477줄을 지웠다.
  - 코드, 시험, fixture, 도구, 정책은 바뀌지 않았다.
- **행을 닫으며 한 일**
  - `git status --porcelain`으로 확인했다. 바뀐 경로 26개가 모두 세 단위의 경로 안이고, 밖은 없다.
  - 26개 모두 CR이 0개이고 BOM이 없다.
  - 핵심 gate를 한 번 돌렸고 PASS였다. 고친 것은 없다. rustfmt, 줄 끝, 이름 모두 손댈 것이 없었다.
  - 통과한 작업 트리를 그대로 커밋했다.
  - 단위 사이의 기댐 하나를 확인했다. `hbs_rpc.md` 286행(단위 B)은 `interfaces.md` 4.10의 "장비 연결의 받기"(단위 A)를 가리킨다. 그 절이 있고 같은 커밋에 들었다.
- **단위 A (G 계약)**: 대상은 `hbs_ui.md`, `hbs_shell.md`, `hbs_workspace.md`, `architecture/interfaces.md`다.
  - 세 계약 문서의 골격 글을 지금의 구현에 맞췄다. 상태 줄과 "구현과 시험" 절을 고쳤고, 오류 열거에서 `NotInThisStage`를 뺐다.
  - S1-CG 결정 7~12절이 받아들인 읽기를 적었다.
    - 편집기: 46.3, 46.6~46.9, 46.11, 46.12, 46.23
    - 키트 부품: 46.16~46.21
    - 셸: 46.3, 46.4, 46.6, 46.8, 46.11, 46.13, 46.15
    - 문서 서비스: 3.1, 3.7, 3.11, 4~6절, 9절, 10.10
  - `interfaces.md` 4.3과 4.4에 계약 46이 넓힌 보장을 옮겼다. 4.10에는 계약 20이 넓힌 보장을 적었다(장비 연결의 받기, OD-37).
- **단위 B (N 계약)**: 대상은 `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_bench`, `hbs_files`, `hbs_catalog`, `hbs_rpc`, `hbs_testkit`, `hbs_plan`, `hbs_record`, `hbs_wire`와 `hbs_sim` 1~16절이다.
  - 열두 문서에서 골격 글을 지웠다.
    - 머리와 상태 줄
    - 2절의 `NotInThisStage` 갈래와 골격 표
    - 진단 종류의 `not-in-this-stage` 행
    - "이 단계에 없는 것"의 본문 행
  - "구현 꾸러미가 닫는 것"은 "닫은 것"으로 고쳤다. 시험 경로는 main의 `tests/<모듈>/`로 적었다.
  - S1-C 결정 12절과 13절의 읽기를 `hbs_plan`, `hbs_bench`, `hbs_record`, `hbs_sim`, `hbs_wire`에 적었다.
  - `hbs_rpc`: 받는 쪽 분류는 도착 순서를 바꾸지 않는다고 적었다.
- **단위 C (기준과 설계)**
  - `ux.md`: 1, 2.1, 2.1.1, 2.1.2, 3, 4.3, 4.4, 4.7, 10, 12절을 고쳤다. 고정 어휘에 `저장 중`을 더했다.
  - `glossary.md`와 `requirements.md`(UI-2, UI-11)를 고쳤다.
  - `zed-reference.md` 1.1과 `quality-rules.md`(ER-6, PF-3, TS-11, ER-7)를 고쳤다.
  - 설계 10장, 12장, 14장을 고쳤다.
  - 새 ADR 0027을 썼다(상태 "제안"). README 색인에 한 줄을 더했다.

#### 계획과 달라진 곳과 이유

**단위 A**
- `hbs_ui.md` 46.8에도 적었다. 지시가 든 절은 46.3, 46.6, 46.7, 46.9, 46.11, 46.12, 46.23뿐이었다. 그러나 결정 7절 읽기 9의 두 항목(두 번 누르기, gutter 누르기)이 46.8의 것이다.
- 결정 파일에 받아들임이 없는 것은 적지 않았다.
  - S1-G2 "남은 것" 3
  - S1-G2 설계 결정 1(`set_items`로 채움)과 2(이력에 중복 없음)
  - S1-G1a 설계 결정 둘(CRLF 지우기는 묶음에 들지 않음, 포커스 없이도 캐럿을 기록함)
  - S1-G3 설계 결정 2(`bytes` 값)
- 46.7의 내어쓰기 문장은 결정 7절 읽기 5대로 그대로 두었다.

**단위 B**
- 결정 파일에 없는 읽기는 넣지 않았다(brief의 "범위 밖").
  - S1-9 결정 4~7
  - S1-8 결정 1, 2, 5, 6, 12, 14, 16
  - S1-6 a~h
  - S1-5 1~15
  - S1-7 요청 2
- 세 문서의 "주도 세션의 확인이 필요하다"는 그대로 두었다. 행 d의 요청 36과 42에 대한 답이 결정 파일에 없다.
  - `hbs_bench` 14절
  - `hbs_files` 13절
  - `hbs_catalog` 15절
- `hbs_sim.md` 6.2절 4번(정착 상한)은 base의 코드에 없다. 그 코드는 S1-10b `966f40a`에 있다(`MAX_CHANGING_ROUNDS` = 1024). 그래서 값은 적지 않았다. 대신 "후속 꾸러미 S1-10b가 넣는다"로 표시했다. 머리 8행도 같다.
- `hbs_files.md` 11절의 `runs.txt` 항목은 "닫히지 않음"으로 적었다. 어떤 시험도 `runs.txt`를 읽지 않는다.
- `hbs_wire.md` 16절 4행의 "엔진의 골격(`hbs_engine::CallSerial`)"은 남겼다. `hbs_engine`은 아직 골격이라 맞는 글이다.

**단위 C**
1. `ux.md` 4.7과 ER-7을 고쳤다. 계획 밖의 일이다.
   - ux.md 4.7은 "임시 파일을 남기지 않는다"고 단정했다.
   - 그런데 결정 11절 1과 코드(`hbs_workspace/src/disk.rs:130-136`)는 지우기가 실패하면 임시 파일이 남는 것을 받아들인다.
   - 열기 오류의 차례(결정 8절 2, 11절 2)도 ux.md 4.7과 ER-6에 넣었다.
2. `저장 중`을 설계 10장과 용어집에도 넣었다.
   - 고정 어휘의 뜻은 용어집에 있고, 근거 칸은 설계 10장을 가리킨다. 그래서 세 곳이 같은 말을 해야 했다.
   - ADR 0027 A의 3에 적었다.
3. 14장 판정 줄에 `value`를 넣지 않았다.
   - OD-13은 `value`를 넣으라고 적었다.
   - 그러나 그 줄은 콘솔 줄의 판정이다. 글 값은 1단계 기록에 철자가 없다(`hbs_record.md` 4.5, 계약 24).
   - 그 까닭을 예의 곁에 적었다. ADR 0027 근거 C4에 "주도 세션이 정한다"고 적었다.
4. 14장 판정 줄에 `gap`을 넣지 않았다.
   - 사건 관측의 간격은 1단계에 정의가 없다.
   - `step:1`에는 "계약 25가 더한다"는 주를 달았다.
5. 상태 표시줄 항목은 `ux.md` 1절의 목록에 넣지 않았다.
   - 항목의 자리가 결정에 없다.
   - 그래서 [요구] 줄을 따로 두고, 자리는 10절의 [미정]으로 보냈다.
6. 표의 포인터는 `ux.md` 2.1절에 두었다.
   - 지시가 든 절에는 표가 없다.
   - 트리의 포인터도 함께 적었다.

**행을 닫는 에이전트**: 고친 것이 없어서 달라진 곳도 없다.

## 수용 기준별 근거

### 기준 1: "고칠 것" 1~13

1. **골격 글 (단위 A)**
   - `hbs_ui.md`
     - 46의 상태 줄을 바꿨다.
     - 46.1: `NotInThisStage` 항목을 "오류 갈래"로 바꿨다.
     - 46.2: "구현과 시험"으로 다시 썼다.
     - 46.3, 46.16~46.20: 오류 열거 여섯에서 `NotInThisStage`를 뺐다.
     - 46.10: `input_buffer.rs` 줄을 S1-G1a가 더한 넷으로 바꿨다.
     - 46.21: 시험 모듈 표를 고쳤다.
     - 46.23: 제목을 고쳤다.
   - `hbs_shell.md`
     - 상태 줄을 바꿨다.
     - 46.1: "구현과 시험"으로 다시 썼다.
     - 46.2: `ShellError`와 `TabError`에서 `NotInThisStage`를 뺐다.
     - 46.11과 46.13의 골격 문장을 지웠다.
     - 46.14와 46.15의 5, 6을 고쳤다.
   - `hbs_workspace.md`
     - 머리를 고쳤다.
     - 2절: 오류 넷을 고치고, 크레이트 안쪽의 `from_raw` 둘을 적었다.
     - 6절, 7절, 8.1을 고쳤다.
     - 9절: "구현과 시험"으로 다시 썼다.
   - 근거
     - S1-G1a 보고
     - S1-G1b 보고의 "남은 것" 11
     - S1-CG 결정 10절 요청 4
     - S1-G2 보고의 "남은 것" 7
     - 결정 12절 4
     - S1-G3 보고
2. **받아들인 읽기 (단위 A)**
   - 편집기
     - 46.3: 결정 7절 읽기 1과 3
     - 46.6: 호출자 의무(결정 10절 요청 3, 읽기 10)
     - 46.7: 읽기 2~5와 "새로 생긴 CRLF"
     - 46.8: 읽기 9
     - 46.9: 읽기 1과 7
     - 46.11: 읽기 6과 8
     - 46.12: `constructed`는 그 프레임에 그린 줄 수다(요청 4). 읽기 9도 적었다.
     - 46.23: 결정 7, 9, 10절
   - 키트 부품
     - 46.16~46.20: 결정 9절 읽기 1~9
     - 46.21: gallery의 `Ctrl+W`(요청 3)
   - 셸
     - 46.3: 결정 12절 읽기 3~6과 15
     - 46.4: 읽기 8과 답 1
     - 46.6: 읽기 8, 9와 "남은 것" 5
     - 46.8: 읽기 10~12와 답 3
     - 46.11, 46.13
     - 46.15: 결정 7절
   - 문서 서비스
     - 3.1의 7번: 크기 먼저라 `TooLarge`다(결정 11절 2).
     - 3.7: 임시 파일의 이름. 둘째 원인은 표면에 없다(11절 1).
     - 3.11의 4번: `notify`를 부르지 않는다(11절 3).
     - 4절
     - 5.3과 5.5: `hbs_ui.md` 46.7과 `hbs_shell.md` 46.7을 가리킨다(결정 8절 5).
     - 6절, 9절, 10.10
3. **`interfaces.md` (단위 A)**
   - 4장 머리를 고쳤다.
   - 4.3: 계약 46 보장 8줄을 더했다. ADR 0025의 색 예외를 가리킨다.
   - 4.4: 키맵 "열 줄"과 보장 7줄을 더했다.
   - 4.10: 예외 둘을 적었다. "계약 20이 넓힌 보장"에는 OD-37, `Urgent` 예약 칸, 도착 순서, `connect`, 보내는 긴급 칸, `serve_stdio`의 EOF를 적었다.
4. **N 문서의 골격 글 (단위 B, 열두 문서)**
   - 머리와 상태 줄을 "구현되었다(구현 꾸러미 S1-n, ACC-…)"로 바꿨다.
   - 2절의 갈래와 골격 표를 지웠다.
   - `not-in-this-stage` 행을 지웠다(script, bench, catalog, plan).
   - "닫은 것"을 쓰고 `tests/<모듈>/`을 적었다.
   - `hbs_sim` 15절을 고쳤다.
   - `hbs_wire` 16절 3행을 고쳤다.
   - "확인했다"로 바꾼 곳
     - script 15절(S1-C 결정 7절 27)
     - plan 13절, record 14절, sim 16절, wire 16절(결정 9절 53)
     - testkit(결정 6절 14)
5. **S1-C 결정 12절과 13절 (단위 B)**
   - `hbs_plan`: 4.3, 8, 13절(16~25행)
   - `hbs_bench`: 4절
   - `hbs_record`
     - 4.3: 묶음 A의 다섯 멤버. 기록 줄의 라벨은 `WrongType { field }`다.
     - 6.1과 6.3: S1-9 결정 1~3
     - 14절: 20~22행
   - `hbs_sim`
     - 7.2: 단락 평가 없음
     - 6.2의 4번: `Unsettled { at }`, S1-10b
     - 4.4와 8: `Unsettled { at: Nanos(0) }`
     - 14절
     - 16절: 17~19행
   - `hbs_wire`
     - 3절, 4절
     - 5절: `MAX_DEPTH` = 128이면 `NotObject`다. `RawJson`은 받은 글 그대로다. 모르는 철자는 묶음 A 다섯뿐이다.
     - 8절: `WrongType`과 거절 목록
     - 8절과 9.3: `DuplicateKey`(결정 13절)
     - 10절
     - 16절: 14~22행
6. **`hbs_rpc.md` (단위 B)**
   - "받는 쪽 분류"에 넷을 적었다.
     - 도착 순서를 바꾸지 않는다.
     - 예약 칸의 `Urgent`도 앞의 사건 뒤에 온다.
     - 예약 칸은 `EVENT_CAPACITY` 밖에 있다.
     - 차 있지 않으면 보통 칸을 쓴다.
   - "가정하면 안 되는 것"에 한 줄을 더했다.
   - 4.10을 가리키는 문장을 고쳤다.
   - 근거: S1-C 결정 13절, S1-3 요청 1, `hbs_rpc/src/queue.rs:27-29, 78-84, 121-146, 431-456`
7. **`hbs_text`와 `hbs_catalog` (단위 B)**: 4와 같다.
8. **`ux.md` (단위 C)**
   - S1-CG 계획 7.2절의 항목은 S1-U1이 이미 넣었다.
   - 1절: [요구] 줄(GD-19, B7). 자리는 10절 [미정]이다.
   - 2.1: 표와 트리의 포인터
   - 2.1.1: 한 줄 제목, 1단계 탭의 `저장 중`, 모달의 돌기와 답 누르기, 바깥 누르기, 층이 닫힐 때의 포커스
   - 2.1.2: 바깥 누르기, 명령의 설명, 한 줄 규칙
   - 3절: `저장 중`과 GD-19
   - 4.3: A1.1~A1.11과 답 a, d, e, 결정 7절 읽기 5
   - 4.4: A1.12, A1.13, A1.3과 답 c
   - 4.7: 계획 밖(C1)
   - 12절: 팔레트 폭, S1-G1b 보고 10, S1-G2 "남은 것" 6, 활성 탭을 다시 누름(결정 12절 1)
9. **용어집과 요구 (단위 C)**
   - `glossary.md` 3장: 머리, `저장 중` 행, 장 끝
   - `requirements.md` UI-2(241행)
   - UI-11(250행): ADR 0025 B7, S1-CG 결정 4절 4
10. **`zed-reference.md` (단위 C)**
    - 1.1 표의 8~11절 행을 고쳤다.
    - 미래형 둘을 과거형으로 고쳤다: ux.md 12절, 설계 12장 42행.
    - "4단계 전에 쓴다"는 그대로 두었다. 아직 없는 절이다.
11. **`quality-rules.md` (단위 C)**
    - ER-6: `hbs_workspace::DOCUMENT_MAX_BYTES`, GD-15, `OpenError::TooLarge`, 크기 먼저
    - PF-3: 상수와 GD-15
    - TS-11: `hbs_testkit`의 `supervise`(계약 47)
    - ER-7: C1
12. **설계 (단위 C)**
    - 10장
      - 32행: 탭 띠 예외
      - 41행
      - "문서" 목록에 `저장 중`(C2)
    - 12장
      - 계약 13~21과 43~47
      - 계약 46의 키트와 모달
      - N 차선 계약 꾸러미(S1-C 결정 2.5, 2.8)
      - G 계약 꾸러미 둘
      - 물결 표: `hbs_wire`는 3, `hbs_run_store`와 `hbs_simhost`는 4, `hbs_cli`는 5(결정 2.4, OD-23)
      - 2단계 조립 줄의 상태 표시줄 항목
    - 14장
      - 타입 발췌: `packs\std\types\supply.type.toml`과 같다(OD-3).
      - 시뮬레이션 모델: 규칙 키, `emit`, `[initial.<역할>]`(OD-4)
      - 판정 줄: `"clock":"engine"`과 `"source":"bench"`. 멤버 차례는 `fixtures\s1\runs\pass.run.jsonl`과 같다(OD-13, 3.10).
      - 시뮬레이션 실행: `"clock":"virtual"`
13. **ADR 0027 (단위 C)**
    - `docs\adr\0027-stage-1-contract-alignment.md`를 썼다. 상태는 "제안"이다.
    - README 색인에 한 줄을 더했다.

### 기준 2: 골격 글

- 행을 닫으며 다시 grep했다.
  - 대상: 열네 계약 문서와 `hbs_sim.md` 1~16절
  - 찾은 말: `NotInThisStage\|not-in-this-stage\|이 단계에 없음`
- 남은 것은 모두 "그런 갈래는 없다"는 문장이다.
  - 상태 줄: text 7, schema 7, script 8, bench 8, files 8, catalog 8, testkit 8, plan 8, record 9, wire 8, sim 8행
  - rpc 223행
  - 표의 연혁 칸 둘(wire 304행, sim 487행)
- 단위 A가 G 문서 셋에서 grep한 결과는 0건이다. 찾은 말은 `골격|NotInThisStage|이 단계에 없음|주도 세션의 확인이 필요|…`였다.
- 코드 쪽
  - hbs_ui, hbs_shell, hbs_workspace의 `NotInThisStage`는 0건이다.
  - base에서 그 갈래가 남은 크레이트는 hbs_cli, hbs_engine, hbs_run_store, hbs_simhost다. 넷의 문서는 범위 밖이다.
  - gate scans가 센 marker는 27회다.

### 기준 3: 링크와 절 인용

- 단위 A: 링크 대상은 bash `-e`로, 절은 머리글 grep으로 확인했다.
- 단위 B: `git diff -U0`가 더한 줄을 일회용 Python으로 검사했다(링크, 절 제목, "N절의 k" 행). 결과는 problems 0이다.
- 단위 C: `python -I` 링크 스크립트의 결과는 missing 0이다. 절은 머리를 grep해 확인했고, 단위 A가 고친 뒤 다시 확인했다.
- 행을 닫으며: `hbs_rpc.md` 286행이 가리키는 `interfaces.md` 4.10의 "장비 연결의 받기"가 있다.

### 기준 4: 문서와 코드

단위마다 base `0718024`의 위치를 댔다.

- **A**
  - `hbs_ui/src/editor/mod.rs:488-519`
  - `input_keymap.rs:19-44`
  - `tabs.rs:51-72`
  - `hbs_shell/src/shell_tabs.rs:89-157`
  - `shell_palette.rs:283-346`
  - `hbs_workspace/src/errors.rs:24-89`
  - `disk.rs:26-60`(`notify` 0건)
  - `hbs_rpc/src/queue.rs:121-146`
- **B**
  - 열거 열다섯에 `NotInThisStage`가 없다.
  - `hbs_plan/src/action.rs:177-241`
  - `hbs_record/src/fold.rs:303-370`
  - `hbs_sim/src/run.rs:139,199-208`
  - `setup.rs:468-471`
  - `hbs_wire/src/json.rs:21-24`
  - `mask.rs:13-30`
- **C**
  - `hbs_workspace/src/snapshot.rs:26-27`
  - `disk.rs:26-38, 130-136`
  - `hbs_ui/src/table.rs:277`
  - `modal.rs:186-192`
  - `src/fixtures/cases.rs`의 A1.x
  - `hbs_shell/src/shell.rs:841-853`
  - `hbs_testkit/src/supervisor.rs`
  - `packs/std/types/supply.type.toml`
  - `fixtures/s1/runs/pass.run.jsonl`(n 13, 22, 25)

### 기준 5

핵심 gate가 PASS다. 이름 훑기와 private 경로 훑기를 포함한다.

## 설계 결정과 이유

- 설계 10장, 12장, 14장의 개정은 ADR 0027 하나에 적었다. 계약을 따라오는 개정이다.
- 결정에 없는 것은 짓지 않고 남겼다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n6 scope=D:\hbstudio-wt\coord\packages\S1-D2\scope.txt base=0718024b834e9393bd15fd91edb7bea118f3c77a; 26 changed path(s)
[gate] policy from D:\hbstudio-wt\n6\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 26 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
> cargo fmt --all -- --check
[gate] START layers
> cargo metadata --format-version 1 --all-features --locked
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 176 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 643 files outside legacy/ (643 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 27 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
> cargo deny --manifest-path D:\hbstudio-wt\n6\Cargo.toml --metadata-path D:\hbstudio-wt\n6\target\gate-dependencies-603094a525e64491a3c1817a4f41d3c6.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\n6\deny.toml check licenses sources
licenses ok, sources ok
[gate] Selection: owners of changed files []; crate entries []
[gate] START clippy
[gate] Clippy: no crate selected
[gate] START tests
[gate] Tests: no crate selected
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 앞의 작업 트리에서 돌았다. 그 뒤 아무것도 고치지 않고 `git add -A docs`로 커밋했다. 기록은 `D:\hbstudio-wt\n6\target\s1-d2-gate.log`에 있다.

## 계약과 다른 점, 남은 것

- **main이 base 뒤로 나아갔다.**
  - base 뒤에 들어온 커밋
    - S1-10b: `966f40a`, `aa0f33f`
    - S1-12b: `fc8b6ad`, `23d3378`
    - S1-13: `516aa01`, `abc6b03`
    - S1-14: `7526549`, `938d0b7`
  - 이 커밋들은 `docs/`를 바꾸지 않았다(`git diff --stat 0718024 main -- docs/`가 비었다). 그래서 글의 충돌은 없을 것이다.
  - 그러나 병합하면 낡는 글이 셋 있다.
    - `hbs_sim.md` 8행과 6.2절 4번은 "S1-10b가 넣는다"고 적는다. main에는 이미 상한 1024가 있다.
    - S1-12b가 요청한 문장(`hbs_wire` 8절과 13절, `hbs_record` 4.1의 표준 십진수)이 없다.
    - `hbs_wire` 4절의 "표준 글이 아닌 철자도 읽힌다"는 base의 동작이다.
- "확인이 필요하다"가 남았다: `hbs_bench` 14절, `hbs_files` 13절, `hbs_catalog` 15절.
- `hbs_files` 11절의 `runs.txt`는 닫히지 않았다.
- 화면의 모양은 소유자 확인이 필요하다. ux.md 12절의 확인표에 있다.
- 14장의 벤치 판정 줄은 견줄 기준 파일이 없다.

## 의존성과 lock 변경

없음

## 리드에게 요청

1. **병합할 때.** `hbs_sim.md` 8행과 6.2절 4번을 지금의 main(S1-10b)에 맞추고, S1-12b의 문장을 넣어야 한다. 이 base에는 그 코드가 없어서 고치지 않았다(단위 B 요청 3, 4).
2. **ADR 0027.** 두 가지를 정해 주기 바란다. "승인"으로 바꿀 때 함께 정하면 된다.
   - 단위 C의 2: 10장과 용어집의 `저장 중`
   - 단위 C의 3과 4: 14장의 `value`와 `gap`

   출처 칸이 생긴 뒤에 S1-C 결정 14절이 나왔지만, 단위 C와는 관계가 없다.
3. **결정이 없는 것**
   - S1-1 요청 1: `hbs_text.md` 4.3절 8번과 코드가 다르다. 시험은 `edit::a_patch_that_rewrites_the_same_lines_follows_the_rules_inside_a_changing_call`이다.
   - 행 d의 요청 36과 42, S1-5와 S1-6의 읽기
   - S1-12b 요청 2: 묶음 A도 표준 글만 받는가
   - S1-G2 "남은 것" 3
   - 적지 않은 설계 결정: S1-G2 결정 1과 2, S1-G1a의 CRLF와 캐럿, S1-G3 결정 2
   - S1-7 요청 1: `runs.txt` 다이제스트를 견주는 시험을 맡을 꾸러미가 필요하다.
4. **범위 밖의 문서 불일치**
   - `interfaces.md` 3.2절 70행과 3.3절 88행이 미래형이다. 3.1과 3.2의 상태 칸도 있다.
   - `docs/process/lead.md` 63행과 ADR 0018의 결과가 미래형이다.
   - 설계 12장의 "일하는 방식"이 ADR 0026과 다르다.
   - `requirements.md`에 상태 표시줄 항목의 UI 행이 없다.
   - `hbs_shell.md` 455, 556, 631행은 `저장 중`에 백틱이 없다.
   - `hbs_ui.md` 199행 "U1b의 몫"은 피벗 전의 글이다.
   - ADR README 규칙의 "(0024와 0025가 그렇다)"에 0027을 더할지 정해 주기 바란다.
5. **낡은 코드 주석**
   - `crates/hbs_workspace/tests/surface/mod.rs` 1행
   - `crates/hbs_catalog/src/fixtures/registry.rs` 3행
   - `crates/hbs_simhost/tests/support/mod.rs` 2행


## 단위 보고: A G 계약

## 단위 보고: A G 계약 (S1-D2, worktree D:\hbstudio-wt\n6)

커밋하지 않았다. git의 index, 가지, worktree는 건드리지 않았다. 고친 파일은 내 경로의 넷뿐이다. 같은 worktree에서 다른 에이전트가 고친 파일(B, C의 경로)은 읽기만 했다.
- D:\hbstudio-wt\n6\docs\interfaces\hbs_ui.md
- D:\hbstudio-wt\n6\docs\interfaces\hbs_shell.md
- D:\hbstudio-wt\n6\docs\interfaces\hbs_workspace.md
- D:\hbstudio-wt\n6\docs\architecture\interfaces.md

### 고칠 것 1: 골격 글 (세 문서)
- **hbs_ui.md**
  - 계약 46 머리의 상태 줄을 바꿨다.
  - 46.1의 `NotInThisStage` 항목을 "오류 갈래" 한 줄로 바꿨다.
  - 46.2 "골격"을 "구현과 시험"으로 다시 썼다: 부품, 소스, 채운 꾸러미, 시험 모듈.
  - 46.3, 46.16~46.20의 오류 열거 여섯에서 `NotInThisStage`를 뺐다.
  - 46.10 표의 `input_buffer.rs` 줄을 S1-G1a가 더한 넷으로 바꿨다.
  - 46.21: 시험 모듈 표, 견본 문장, 46.23의 "골격에 맞춰 적은 것" 제목.
  - 근거: S1-G1a 보고, S1-G1b 보고의 "남은 것" 11, 결정 10절 요청 4.
- **hbs_shell.md**
  - 상태 줄을 바꿨다.
  - 46.1 "골격"을 "구현과 시험"(shell.rs, shell_tabs.rs, shell_palette.rs)으로 다시 썼다.
  - 46.2의 `ShellError`와 `TabError`에서 `NotInThisStage`를 뺐다.
  - 46.11의 골격 문장을 지웠다. 46.13의 "46.1의 이 단계에 없음" 줄을 지웠다.
  - 46.14의 `tabs`, `palette` 줄과 46.15의 5, 6을 고쳤다.
  - 근거: S1-G2 보고의 "남은 것" 7, 결정 12절 4.
- **hbs_workspace.md**
  - 머리 두 줄을 고쳤다.
  - 2절: 오류 넷에서 `NotInThisStage`를 뺐다. 골격 표 자리에 크레이트 안쪽의 `from_raw` 둘을 적었다.
  - 6절 첫 줄을 지웠다. 7절의 `from_raw` 문장을 고쳤다.
  - 8.1의 `documents` 줄을 고쳤다.
  - 9절을 "구현과 시험"으로 다시 썼다(소스 셋, `tests/documents/`의 다섯 모듈).
  - 근거: S1-G3 보고.

### 고칠 것 2: 받아들인 읽기
**편집기 (결정 7, 10절)**
- 46.3: `reveal`은 두 끝을 먼저 본다(결정 7절 읽기 1). `Err` 뒤 위젯이 그대로인 것은 `Err`를 낼 수 있는 호출 여섯 모두에 해당한다(읽기 3).
- 46.6: 새 단락 "찾기 칸과 앱 바인딩: 호출자의 의무"를 썼다(결정 10절 요청 3, 읽기 10). 46.13의 의무 목록에도 한 줄을 더했다.
- 46.7
  - 낱말 이동과 위아래 이동은 선택이 있으면 머리에서 옮기고 접힌다(읽기 4).
  - 선택이 있을 때 낱말 지우기는 선택을 지운다(읽기 4).
  - 쪽 이동의 읽기(읽기 5).
  - `Undo`·`Redo`의 `changed.end`를 앞의 캐럿 자리로 당긴다(읽기 2).
  - 새 항목 "새로 생긴 CRLF"(읽기 3).
  - 내어쓰기 문장은 결정 7절 읽기 5대로 그대로 두었다.
- 46.8: 두 번 누르기의 부류, gutter 누르기(읽기 9).
- 46.9: `Replaced`의 `old.start == new.start`, 닫힌 구간, 당기기(읽기 1). 막대가 없을 때의 `perform`(읽기 7).
- 46.11: `CloseFind`가 바꾸기 줄을 접는다(읽기 6). 단추(읽기 8).
- 46.12: `constructed`는 그 프레임에 그린 줄 수다(요청 4). 포인터 아래 줄의 토큰, 모양이 바뀌면 캐럿을 드러냄(읽기 9).
- 46.23
  - 결정 7절, 9절, 10절을 머리에 더했다.
  - "주도 세션의 확인이 필요하다"를 "셋 모두 받아들여졌다"로 바꿨다.
  - 새 단락 둘: "S1-G1a의 요청과 답"(수정 회차의 시험과 사례, 읽기 열의 자리)과 "S1-G1b의 읽기와 답".

**키트 부품 (결정 9절)**
- 46.16: 줄바꿈은 넷 모두 검사, 늦은 답보다 검사가 먼저, 꺼진 칸, 이유는 준 글 그대로(읽기 1~4).
- 46.17: `Selected`와 `set_row_count`, 스크롤 막대 없음, 머리 행의 경계(읽기 5, 9, 7).
- 46.18: 트리의 읽기 5, 6, 9.
- 46.19: 답을 누름, 폭 24rem, `focused`, 답의 테두리 상자(읽기 8, 7).
- 46.20: 탭 기록의 테두리 상자(읽기 7). `TabItem::tooltip`은 어떤 글이든 받는다(결정 7절). 견본의 닫기 키 문장.
- 46.21: 견본의 `Ctrl+W`(결정 9절 요청 3).

**셸 (결정 7, 12절)**
- 46.3: 검사 차례(읽기 5), 이미 활성인 탭에도 `Activated`(6), 새 항목 "가운데의 본문"(4와 15), 닫은 뒤의 사건 차례(3).
- 46.4: 가운데가 숨었을 때의 상태 표시줄(읽기 8). 활성 탭을 다시 누름(답 1).
- 46.6: 층이 닫힐 때 포커스가 없었던 경우(읽기 8), 층과 앱 메뉴(9), 1단계의 한계("남은 것" 5).
- 46.8: `쓸 수 없음(…)` 꼴은 셸이 만든다. 묻는 때(10), `run_command`는 층을 보지 않음(12), 셸의 명령 넷도 미룸(11), 검색 칸의 거절과 그리기 실패(답 3).
- 46.11: 가정하면 안 되는 것에 활성 탭을 다시 누르는 경우를 더했다.
- 46.13: 2단계에 가는 것 둘(검색 칸 오류를 보일 자리, 다시 누를 때의 포커스)과 "남은 것" 4.
- 46.15
  - 46.15의 읽기 2를 결정 7절이 받아들였다고 적었다.
  - 결정 7절이 툴팁 검사의 자리를 받아들였다고 적었다.
  - 새 단락 "S1-G2의 읽기와 답".

**문서 서비스 (결정 8, 11절)**
- 3.1의 7번: 열기 오류가 둘이면 `TooLarge`다(결정 11절 2번).
- 3.7의 4.2번: 임시 파일 이름. 3.7의 5번: 둘째 원인은 표면에 없다(1번).
- 3.11: 새 4번, `notify`를 부르지 않는다(3번).
- 4절: 정하지 않았다던 줄을 지우고 두 줄을 더했다.
- 5.3과 5.5: "계약 46"을 `hbs_ui.md` 46.7과 `hbs_shell.md` 46.7로 바꿨다(결정 8절 5번).
- 6절: 계약 27의 줄 둘을 더했다. 9절: 시험하지 않은 갈래를 받아들였다. 10.10: 답을 적었다. 1절 근거 표 두 줄.

### 고칠 것 3: interfaces.md
- 4장 머리에 넓힌 계약을 적었다.
- 4.3에 "계약 46이 넓힌 보장" 여덟 줄을 더했다(hbs_ui.md 46.13, 46.16, 46.19, 46.20, 46.22에서 옮김). 색 규칙 줄에서 탭의 이름 붙은 예외(ADR 0025)를 가리킨다.
- 4.4의 키맵 줄에 "열 줄: 계약 4의 셋과 계약 46의 일곱"을 더했다. 같은 절에 "계약 46이 넓힌 보장" 일곱 줄을 더했다(hbs_shell.md 46.3, 46.6, 46.8, 46.11).
- 4.10
  - "어긋난 입력은 버리지 않고"에 예외 둘을 적었다.
  - 기한 있는 대기 문장을 과거형으로 바꿨다.
  - "계약 20이 넓힌 보장"을 더했다: 장비 연결의 받기(OD-37), `Urgent`의 받는 예약 칸, 도착 순서, `connect`는 옛 보장 그대로, 보내는 긴급 칸 둘, `serve_stdio`의 EOF, 가정하면 안 되는 것.

### 코드 근거 (main = base 0718024, n6의 코드는 바뀌지 않음)
**crates/hbs_ui/src**
- editor/mod.rs: 488-519(오류 열거), 814-818, 949-995, 1314, 1324-1349, 1373-1441, 1598-1602, 1774, 1862-1869
- editor/text.rs: 285-312, 451-459
- editor/rules.rs: 39-46, 136-145
- editor/element.rs: 244-250, 364, 989-1040
- input_keymap.rs: 19-44, 99-106
- input_buffer.rs: 181-202
- picker.rs: 273-311, 404-415, 571-586
- table.rs: 192-222, 413-422
- tree.rs: 204-263
- modal.rs: 132, 231-279, 289, 308-309
- tabs.rs: 51-72, 101-104, 676-678

**crates/hbs_ui의 견본, 시험, fixture**
- examples/gallery/tabs.rs: 23-27, 213-224
- tests/surface/editor.rs: 156-197
- src/fixtures/cases.rs: 2216, 2219

**crates/hbs_shell/src**
- command.rs: 147-154
- document_tab.rs: 104-116
- shell_tabs.rs: 89-157, 353-363, 418-426, 455-529
- shell.rs: 660-676, 873-880
- shell_palette.rs: 105-113, 155-175, 206-227, 283-346, 351-399

**crates/hbs_workspace/src**
- errors.rs: 24-89
- disk.rs: 26-60, 78-104, 131-137
- documents.rs: 208
- ids.rs: 18-21, 37-40
- `notify`는 0건이다.

**crates/hbs_rpc/src**
- queue.rs: 19-29, 121-146(FIFO 하나라 도착 순서가 그대로다)
- rpc.rs: 31-38, 486-512

### 계획과 달라진 곳과 이유
- 46.8에도 적었다. 지시는 46.3, 46.6, 46.7, 46.9, 46.11, 46.12, 46.23만 들었다. 그러나 받아들인 읽기 9의 두 항목(두 번 누르기, gutter)이 46.8의 것이다.
- 받아들임이 결정 파일에 없는 것은 적지 않았다.
  - S1-G2 "남은 것" 3: 떠 있는 확인의 글은 뜰 때의 제목이다.
  - S1-G2 설계 결정 1(띠를 처음부터 `set_items`로 채움)과 2(이력에 중복 없음).
  - S1-G1a 설계 결정: CRLF 지우기는 묶음에 들지 않음, 포커스가 없어도 캐럿을 기록함.
  - S1-G3 설계 결정 2: 자란 파일의 `bytes` 값.

### 돌린 명령과 결과
- grep `골격|NotInThisStage|이 단계에 없음|주도 세션의 확인이 필요|구현 꾸러미가 바꾼|S1-G3이 채운다|S1-G2가 채운다`
  - 대상: hbs_ui.md, hbs_shell.md, hbs_workspace.md
  - 결과: 0건(exit 1)
  - interfaces.md의 "골격"은 상태 이름 "골격 병합"과 1장의 정의뿐이다.
- crates의 hbs_ui, hbs_shell, hbs_workspace에서 `NotInThisStage|이 단계에 없음`: 0건.
- 링크 확인
  - 네 문서의 `](…)` 대상을 bash로 `-e` 확인했다.
  - 실제 링크는 모두 있다. 걸린 여섯은 `[출발점](`ux.md` …)` 꼴의 기존 글이고 링크가 아니다.
  - 인용한 절(46.x, 3.x, ux.md 2.2, hbs_rpc.md의 "장비용 추가 (계약 20)")은 머리글을 grep해 모두 확인했다.
  - 코드의 `hbs_workspace.md` 9와 2 인용은 계속 맞는 절을 가리킨다.
- `tools/policy/names.json`의 낱말과 정규식을 grep -P로 네 문서에 돌렸다: 0건.
- CR 0개, UTF-8.
- cargo와 gate는 돌리지 않았다(지시).

### 확인하지 못한 것
- 핵심 gate: 행을 닫는 에이전트의 몫이다.
- 화면의 모양: 소유자 확인 필요.

### 주도 세션에 요청
1. interfaces.md 3.2의 70행과 3.3의 88행은 이미 한 일(Zed 참고서의 절을 더함)을 미래형으로 적는다. A의 항목 밖이라 그대로 두었다.
2. interfaces.md 3.1, 3.2의 상태 칸: 2절에 "구현됨" 같은 상태가 없어서 바꾸지 않았다.
3. hbs_ui.md 199행 "텍스트 편집·IME | U1b의 몫"은 피벗 전의 글이다. 범위 밖이라 두었다.
4. 코드 주석 `crates/hbs_workspace/tests/surface/mod.rs:1` "works in the skeleton"이 낡았다. 코드라 고치지 않았다.
5. S1-G2 "남은 것" 3을 계약에 적을지 정해 달라.

UNIT A G 계약 status=done


## 단위 보고: B N 계약

# 단위 보고: B N 계약 (S1-D2, worktree D:\hbstudio-wt\n6, 가지 pkg/S1-D2)

커밋하지 않았다. index, 가지, worktree를 바꾸는 git 명령은 쓰지 않았다. cargo와 gate는 돌리지 않았다. 고친 것은 내 경로의 문서 열두 개뿐이다. `hbs_sim.md`는 1~16절과 머리만 고쳤다(diff의 hunk가 모두 17절 앞에 있다). 같은 worktree에 있는 A·C 단위의 변경(`hbs_ui/shell/workspace.md`, `interfaces.md`, spec, design, adr)은 건드리지 않았다.

## 고친 파일
`docs/interfaces/` 아래 열두 개다: `hbs_text.md`, `hbs_schema.md`, `hbs_script.md`, `hbs_bench.md`, `hbs_files.md`, `hbs_catalog.md`, `hbs_rpc.md`, `hbs_testkit.md`, `hbs_plan.md`, `hbs_record.md`, `hbs_wire.md`, `hbs_sim.md`(1~16절). 226줄을 더하고 300줄을 지웠다. 모두 LF이고 BOM은 없다(Python으로 바이트를 확인했다).

## 항목별로 한 일과 근거

**4·7. 골격 글을 지금에 맞춤 (12개 문서 모두. 7의 `hbs_text`, `hbs_catalog` 포함)**

각 문서에서 이렇게 고쳤다.
- 머리 줄: "골격과 fixture는" → "코드와 fixture는".
- 상태 줄: "구현되었다(구현 꾸러미 S1-n, ACC-…)"로 바꿨다. "이 단계에 없음" 갈래가 없다고 적었다.
- 2절 코드 블록에서 `NotInThisStage` 갈래와 "끝 갈래는 골격에만 있다" 주석을 지웠다. "계약을 병합할 때의 골격" 표와 그 아래 항목도 지웠다.
- 진단 종류 표의 `not-in-this-stage` 행과 "골격 표시가 아니다" 문장을 지웠다(script, bench, catalog, plan).
- "이 단계에 없는 것" 표의 "…의 본문 | 구현 꾸러미" 행을 지웠다.
- "구현 꾸러미가 닫는 것" 절을 "닫은 것"으로 고쳐 썼다. 시험 모듈은 main에 있는 `tests/<모듈>/` 폴더로 적었고, 옛 `tests/skeleton/` 경로는 없앴다.
- "S1-n은 이 시그니처를 지킨다"는 "구현을 고치는 꾸러미는"으로 바꿨다. "(S1-2가 더한다)" 같은 미래형도 고쳤다.
- `hbs_sim.md` 15절: "골격이라 계산할 수도 없다" → 과거형.
- `hbs_wire.md` 16절 3행: "`Server::respond`는 아직 골격" → 정렬 인코더를 쓴다.

근거는 main의 코드다.
- `NotInThisStage` 0건: 다음 열거에 그 갈래가 없다.
  - `hbs_text/src/document.rs:76-82`, `buffer.rs:36-44`
  - `hbs_schema/src/decimal.rs:28-40`, `unit.rs:116-134`
  - `hbs_script/src/kind.rs:9-42`, `hbs_bench/src/kind.rs:11-46`, `hbs_catalog/src/kind.rs:11`, `registry.rs:19-22`
  - `hbs_plan/src/kind.rs:11`, `hbs_record/src/fold.rs:82`, `hbs_sim/src/error.rs:10`
  - `hbs_wire/src/common.rs:56-74`, `device.rs:395`
  - `hbs_files/src/codec.rs:28-38`, `input.rs:23-34`
- `Display` 셋: `decimal.rs:175`, `name.rs:60`, `unit.rs:286`.
- `parse`가 `from_raw`, `from_parts`를 쓴다: `hbs_text/src/document.rs:100-121`.
- 통합 시험의 `compile_error!` 문: `tests/hbs_{text,schema,script,bench,catalog,plan,record}.rs`.
- 단위 시험: `hbs_plan`은 `src/plan.rs:253`에 하나 있다. `hbs_text`는 `src/`에 있다. 나머지 크레이트의 `src/`에는 `#[test]`가 0건이라 "단위 시험" 문구를 넣지 않았다.
- `Server::respond` → `response_message` → `protocol::encode`: `hbs_rpc/src/server.rs:106-109`, `rpc.rs:601-613`.
- `hbs_files`가 `toml_edit::ImDocument`를 쓴다: `codec.rs:24,50-55`.
- `hbs_files`의 dev 의존 `hbs_record`를 쓰는 시험은 없다(Cargo.toml과 grep으로 확인).

결정이 이미 확인한 읽기는 "주도 세션의 확인이 필요하다"를 "확인했다(결정 n절)"로 바꿨다.
- script 15절(결정 7절 27)
- plan 13절, record 14절, sim 16절, wire 16절(결정 9절 53)
- testkit의 표면 추가(결정 6절 14)

**5. S1-C 결정 12절의 읽기**

- `hbs_plan.md`
  - 4.3절: 한계 판단은 가드와 같은 차례로 값 하나에 하나다. 견줄 수 없는 값은 `dimension-mismatch`나 `value-type`이고 노드가 없다. 타입에 없는 `requires_fresh` 읽기는 `unresolved`다.
  - 8절: DUT 역할의 `needs`를 읽지 않는다. 낱말 필드의 순서 비교는 계약 25의 몫이다.
  - 13절: 16~25행을 더했다(S1-8 설계 결정 3, 4, 7~11, 13, 15, "계약과 다른 점" 첫 셋, 결정 12절 2·3·4). 12행(`Plan::stub`)은 과거형으로 바꿨다.
  - 근거:
    - `action.rs:145-160`(사전 조건 읽기의 unresolved), `177-241`(judge의 차례)
    - `roles.rs:76`(`uses.needs`만 본다), `observe.rs:219-255`(낱말 비교를 막지 않는다), `value.rs:85-98`(시간)
    - `tests/cases/mod.rs`의 `limit_incomparable`, `limit_of_another_dimension`, `safe_*`, `precondition_reading_missing`
    - `tests/scenarios/mod.rs:184,287`
- `hbs_bench.md` 4절: "그룹은 계획이 본다"를 결정 12절 2로 고쳤다.
- `hbs_record.md`
  - 4.3절: 모르는 철자를 지니는 것은 묶음 A의 다섯 멤버(`mode`, `outcome`, `origin`, `clock`, 오류의 `kind`)뿐이다. 기록 줄의 라벨은 `WrongType { field }`다.
  - 6.1절: 한 줄 안의 검사 차례(S1-9 결정 1), 1단계 경로만 테스트의 줄로 받는다(결정 2).
  - 6.3절: 규칙 2~4는 후보를 주고 가장 무거운 것이 판정이며, 무게가 같으면 먼저 온 것이다(결정 3).
  - 14절에 20~22행을 더했다.
  - 근거: `hbs_wire/src/device.rs:153,266,268,274,379`(`Known` 다섯), `json.rs:334-340`(`parsed`→`WrongType`), `tests/lines/mod.rs:675`, `hbs_record/src/fold.rs:303-370`(weigh, 동점은 strict `>`), `tests/fold/mod.rs:283,391`, `tests/verdicts/mod.rs:83,171,275`.
- `hbs_sim.md`
  - 7.2절: 단락 평가가 없다. 근거 `run.rs:139,199-208`, `condition.rs:104-116`.
  - 6.2절 4번: 정착 차례의 코드 상수 상한, 넘으면 `Unsettled { at }`. "S1-10b가 넣는다"고 표시했다. 옛 4번은 5번이 되었다.
  - 4.4절과 8절: 뒤 계약 꼴은 `Unsettled { at: Nanos(0) }`(결정 12절 4). 근거 `setup.rs:468-471,513-516`.
  - 14절: "13.5절이 그 사례다"를 실제 위치로 바로잡았다(`Value`는 `tests/refusals/`, `TimeBackwards`는 13.4절 12행).
  - 16절에 17~19행을 더했다.
- `hbs_wire.md`
  - 3절: `identity`는 객체이거나 null이다(`bodies.rs:207-217`).
  - 4절: 양을 보는 차례와 수의 철자(`device.rs:506-557`, `tests/values/mod.rs:139,160`).
  - 5절:
    - 깊이 상한 `MAX_DEPTH` = 128 → `NotObject`(`json.rs:21-24`, `tests/reading/mod.rs:416`)
    - 불투명 멤버 안의 같은 키(`reading:101`)
    - `RawJson`은 받은 글 그대로 쓴다(`reading:85`)
    - `field`의 층
    - 모르는 철자는 묶음 A 다섯뿐이다
  - 8절: 기록 줄의 모르는 철자는 `WrongType`이다. 배제된 멤버, 빈 값, 멤버 순서도 적었다. 쓰지 않는 것의 넓은 목록은 `reading:484`, `common.rs:69-73`이 근거다.
  - 8절과 9.3절: 가림 함수의 셋째 답 `DuplicateKey`(결정 13절). 근거 `mask.rs:13-30`(`json::read`), `tests/masks/mod.rs:98`.
  - 10절 1·4번을 맞췄다. 16절에 14~22행을 더했다.

**6. `hbs_rpc.md`**

"받는 쪽 분류"에 넣은 것:
- 분류는 도착 순서를 바꾸지 않는다.
- 예약 칸의 `Urgent`도 앞의 사건 뒤에 온다.
- 예약 칸은 `EVENT_CAPACITY` 밖의 한 칸이다.
- 차 있지 않으면 보통 칸을 쓴다.

"가정하면 안 되는 것"에도 한 줄을 더했다. 4.10절을 가리키는 문장은 "`architecture/interfaces.md` 4.10절은 이 예외를 함께 적는다"로 바꿨다. A 단위가 이미 그렇게 썼다.

근거는 `hbs_rpc/src/queue.rs`의 세 곳이다.
- `27-29`: `URGENT_RESERVE`
- `78-84, 121-146`: `push_back`
- `431-456`: `one_urgent_event_takes_the_reserved_slot_of_a_full_queue_in_arrival_order`

## 계획과 달라진 곳과 이유
- 결정 파일에 없는 읽기는 넣지 않았다(brief "범위 밖"):
  - S1-9 결정 4~7
  - S1-8 결정 1, 2, 5, 6, 12, 14, 16
  - S1-6 a~h, S1-5 1~15
  - S1-7 요청 2: `Syntax::detail`은 빌 수 있다
- `hbs_bench`, `hbs_files`, `hbs_catalog`의 "주도 세션의 확인이 필요하다"는 그대로 두었다. 행 d의 요청 36·42에 대한 답이 결정 파일에 없다.
- `hbs_sim` 6.2절 4번(정착 상한)은 brief가 적으라고 했지만 main(0718024)의 코드에는 아직 없다. 그 코드는 S1-10b 가지 커밋 966f40a에 있다(`MAX_CHANGING_ROUNDS` = 1024). 값은 문서에 적지 않았고 "후속 꾸러미 S1-10b가 넣는다"로 표시했다.
- `hbs_files.md` 11절: `runs.txt` 항목은 "닫히지 않음"으로 적었다. 이 크레이트의 어떤 시험도 `runs.txt`를 읽지 않는다.

## 돌린 명령과 결과
- 범위 grep. 대상은 내 문서 11개와 `hbs_sim.md` 1~16절이고, 찾은 말은 `골격|NotInThisStage|not-in-this-stage|skeleton`이다.
  - 남은 것은 하나다: `hbs_wire.md` 16절 4행의 "엔진의 골격(`hbs_engine::CallSerial`)". `hbs_engine`은 main에서 아직 골격이다.
  - crates 쪽의 `NotInThisStage`는 hbs_cli, hbs_engine, hbs_run_store, hbs_simhost에만 있다. 이 문서들이 말하는 크레이트에는 0건이다.
- 링크와 절 인용 확인. 일회용 Python 스크립트로 `git diff -U0`가 더한 줄을 봤다.
  - 상대 링크의 파일이 있는지
  - `` `x.md` N절 ``의 제목이 있는지
  - 같은 문서의 N절과 "N절의 k" 행이 있는지
  - 결과는 problems: 0이다. 처음 돌렸을 때 하나가 나왔다(hbs_rpc의 4.10). 그것을 명시적으로 고쳤다.
- 문서에 적은 `tests/<모듈>/` 경로가 모두 있는지 셸로 확인했다. 모두 있다. 하나뿐인 예외는 `hbs_sim` 26절의 simhost 경로이고 내 범위 밖이다.
- `tools/policy/names.json`의 낱말 16개(hex 포함)로 내가 더한 줄을 훑었다. 0건이다.
- 표의 열 수 확인: 내가 더한 표 행에 어긋난 것은 없다. 남은 지적은 원래 있던 `\|` 행이다.

## 확인하지 못한 것
- 핵심 gate(이름 훑기, private 값 포함)는 돌리지 않았다. 행을 닫는 에이전트의 몫이다.
- S1-10b와 S1-12b가 병합된 뒤의 글은 확인하지 못했다.

## 주도 세션에 요청할 것
1. S1-1 요청 1이 결정 파일에 없다. 계약과 코드가 다른 곳이 main에 있다.
   - 같은 글로 바꾸는 패치가 줄바꿈을 넘고 같은 호출의 다른 패치가 바이트를 바꾸면, `hbs_text.md` 4.3절 8번("뒤쪽부터 한 패치씩과 같다")과 코드가 다르다.
   - 시험: `edit::a_patch_that_rewrites_the_same_lines_follows_the_rules_inside_a_changing_call`.
   - 결정이 없어 고치지 않았다.
2. 행 d의 요청 36과 42(`hbs_catalog` 15절, `hbs_bench` 14절, `hbs_files` 13절), S1-5와 S1-6의 읽기를 정해 주기 바란다. 정해지면 "확인이 필요하다"를 고친다.
3. S1-12b가 요청한 문장(`hbs_wire` 8절과 13절, `hbs_record` 4.1절의 표준 십진수)은 병합 뒤에 넣어야 한다. S1-12b 요청 2(묶음 A도 표준 글만 받는가)를 정하면 `hbs_wire` 4절의 "표준 글이 아닌 철자도 읽힌다"를 다시 본다. 이 문장은 지금 main(S1-12 결정 4)의 동작이다.
4. `hbs_sim` 6.2절 4번은 S1-10b가 병합되어야 코드와 같아진다. S1-10b를 S1-D2보다 먼저 병합하기 바란다.
5. `runs.txt`의 다이제스트와 `registry_digest`·`run_input_digest`를 견주는 시험을 맡을 꾸러미가 필요하다(S1-7 요청 1).
6. 범위 밖의 낡은 주석(코드) 둘:
   - `crates/hbs_catalog/src/fixtures/registry.rs` 3행 (S1-5 요청 2)
   - `crates/hbs_simhost/tests/support/mod.rs` 2행 (S1-12 계약 문제 7)
7. `hbs_rpc.md` 4.10 문장은 이 worktree에서 A 단위가 쓴 `interfaces.md` 4.10의 "장비 연결의 받기"에 기댄다. 둘을 함께 커밋해야 한다.

UNIT B N 계약 status=done


## 단위 보고: C 기준과 설계

# S1-D2 단위 C(기준과 설계) 보고

worktree: D:\hbstudio-wt\n6. 커밋하지 않았고 index도 건드리지 않았다. 내 경로 밖의 파일은 고치지 않았다(같은 worktree에서 보이는 `docs/interfaces/*`와 `docs/architecture/interfaces.md`의 변경은 단위 A, B의 것이다).

## 만든 파일과 고친 파일
- 새 파일: D:\hbstudio-wt\n6\docs\adr\0027-stage-1-contract-alignment.md (상태 "제안")
- 고친 파일:
  - D:\hbstudio-wt\n6\docs\spec\ux.md
  - D:\hbstudio-wt\n6\docs\spec\glossary.md
  - D:\hbstudio-wt\n6\docs\spec\requirements.md
  - D:\hbstudio-wt\n6\docs\spec\zed-reference.md
  - D:\hbstudio-wt\n6\docs\architecture\quality-rules.md
  - D:\hbstudio-wt\n6\docs\design\10-ui.md
  - D:\hbstudio-wt\n6\docs\design\12-migration.md
  - D:\hbstudio-wt\n6\docs\design\14-example.md
  - D:\hbstudio-wt\n6\docs\adr\README.md
- 모두 LF, BOM 없음, UTF-8이다.

## 항목별로 고친 곳과 근거 (수용 기준 1)

**8. ux.md**
- S1-CG plan 7.2절의 ux.md 항목은 모두 이미 있었다(S1-U1이 넣었다). 확인한 것: 7.1 키 줄, 4절과 2.1절의 "최소 기능 밖" 문장, 3.8의 차이들, GD-3, 7~9, 16, 17, 19, 24, 25, 28, 29. 그래서 아래만 더했다.
- 1절: 상태 표시줄 항목에 [요구] 줄을 더했다. 활성 문서의 `저장 안 됨`과 `저장 중`을 보이고, 2단계 조립에 들어간다(ADR 0025 GD-19, B7). 항목의 자리는 결정에 없어서 [미정]으로 두고 10절에 줄을 더했다.
- 2.1절, 키트 부품 줄: [출발점] 표의 포인터를 적었다. 누르면 고르고, 두 번 누르거나 Enter를 누르면 활성으로 하고, 휠로 넘긴다(S1-CG 결정 5절의 "Row 1 document"). 트리의 포인터도 함께 적었다(결정 9절, S1-G1b 읽기 6).
- 2.1.1절:
  - [출발점] 탭 제목과 툴팁 첫 줄은 한 줄이다(결정 5절 row 2의 1, 6절 f, 7절 reading 4).
  - "1단계 탭은 `저장 중`을 보이지 않는다"(hbs_shell.md 46.3).
  - 닫기 확인에 두 가지를 더했다. 모달의 돌기와 답 누르기는 [출발점]이다(결정 5절, 9절 item 8). 바깥 누르기는 아래에 닿지 않는다.
  - [출발점] "층이 닫힐 때의 포커스" 규칙을 적었다(결정 5절 row 2의 2, 결정 12절 2가 받아들인 S1-G2 결정 8).
- 2.1.2절:
  - 바깥 누르기는 어느 마우스 단추든 되고 아래에 닿지 않는다(결정 B4, 6절 request 1의 읽기 7). 닫힌 뒤의 포커스는 위 규칙을 가리킨다.
  - 명령의 설명은 있을 때만 보이고, 셸의 명령 넷에는 없다(결정 5절 row 2의 3).
  - "한 줄" 규칙(결정 5절 row 2의 1, G-7).
- 3절: 고정 어휘의 "문서" 행에 `저장 중`을 더하고, [요구]로 뜻과 근거(GD-19)를 적었다.
- 4.3절([출발점]):
  - 낱말 "빈 줄"(A1.7)과 "앞 방향의 선택"(A1.3)을 더했다.
  - 표의 줄: 낱말 지우기(A1.11), 선택이 있을 때의 `left`·`right`(A1.4), 위·아래(A1.5와 결정 6절 request 1의 읽기 6), 모두 선택(A1.3), 빈 선택의 `tab`(A1.1), 내어쓰기가 빈칸뿐인 줄도 깎음(결정 7절 reading 5), 줄 옮기기(A1.2, 읽기 6, 답 d), 편집 뒤의 선택(A1.10, 답 a), 두 번 누르기(A1.3).
  - 표 아래 글머리: 바꿀 것이 없으면 아무 일도 없음(A1.6), 주인의 거부(A1.8), `Err`로 끝난 호출이 묶음을 끊지 않음(답 e).
- 4.4절:
  - 빈 검색어에는 개수도 상태 문구도 없다(A1.13).
  - `ctrl-h`가 검색어를 채운다(A1.12).
  - 다음과 이전 일치는 앞 방향으로 선택하고, 도착만으로는 선택이 바뀌지 않는다(A1.3).
  - 찾기 한 번에 답은 하나다(답 c, 결정 7절 reading 2).
- 4.7절(계획에 없던 것, 아래 "계획과 달라진 곳" 1):
  - 열기 오류 둘이 겹치면 크기 오류가 먼저다(결정 8절 2, 11절 2).
  - 실패한 저장의 임시 파일 문장을 바로잡았다(결정 11절 1).
- 12절:
  - "참고서" 행을 과거형으로 고쳤다.
  - 확인표에 더한 것: 팔레트 폭, S1-G1b 보고 10의 모양들, S1-G2 "남은 것" 6(등록 패널 탭의 두 자리 포함), 활성 탭을 다시 누름(결정 12절 1).
  - 목록 머리 글을 고쳤다.
- A1.9(오류 갈래)와 답 b, 결정 7절 reading 1(`reveal`의 오류 갈래), 46.15 reading 2(`add_command`의 검사 차례)는 API 이야기라서 ux.md에 적지 않았다. 계약 문서에 남는다.

**9.**
- glossary.md:
  - 3장 머리의 "언제나"를 고쳤다. 예외가 하나이고 장 끝에 있다고 적었다.
  - `저장 중` 행을 더했다(8의 낱말과 맞춤).
  - 장 끝 문장에 "그 항목은 저장 중도 보인다"를 더했다.
- requirements.md:
  - UI-2(241행)에 이름 붙은 예외를 적었다.
  - UI-11(250행)에 "라벨 검사는 탭 띠에서 표시와 툴팁을 본다"를 더했다(ADR 0025 B7, S1-CG 결정 4절 4).

**10. zed-reference.md**
- 1.1절 표의 8~11절 행에서 "인용하는 곳"이 "아직 없다"였다. 실제로 인용하는 곳으로 바꿨다(ux.md의 절과 hbs_ui.md, hbs_shell.md).
- 같은 종류의 미래형을 두 곳 더 과거형으로 고쳤다: ux.md 12절의 참고서 행, 설계 12장 42행(S1-U1 보고 "남은 것" 6).
- 머리 표의 "4단계 전에 쓴다"는 아직 없는 절이라 그대로 두었다.

**11. quality-rules.md**
- ER-6: 상수 `hbs_workspace::DOCUMENT_MAX_BYTES`, GD-15, `OpenError::TooLarge`, 크기를 먼저 보는 차례를 적었다.
- PF-3: 주는 이미 있었다. 상수 이름과 GD-15를 붙였다.
- TS-11: 본보기 경로(없는 `crates/hbs_rpc/tests/support/bounded.rs`)를 `hbs_testkit`의 `supervise`(계약 47)로 바꿨다.
- ER-7: 임시 파일을 지우지 못하면 둘째 원인이 보이지 않는다는 주를 더했다(결정 11절 1). 계획 밖이다.

**12. 설계**
- 10장:
  - 32행 기계 검사에 탭 띠 예외를 붙였다.
  - 41행의 "언제나"를 고쳤다.
  - "문서" 목록에 `저장 중`을 더했다(계획 밖, 아래 2).
- 12장:
  - 1단계 계약 목록에 번호 13~21, 43~47을 붙였다. 계약 46에 키트 부품(모달 포함)을 적었다.
  - N 차선 계약 꾸러미의 실제 모습을 적었다(결정 2.5, 2.8).
  - G 계약 꾸러미 둘에 번호를 붙였다.
  - 참고서 문장을 과거형으로 바꿨다.
  - 물결 표를 계획 7.2절대로 바꿨다: `hbs_wire`는 물결 3, `hbs_run_store`와 `hbs_simhost`는 물결 4, `hbs_cli`는 물결 5다(결정 2.4, OD-23). 수용 칸은 계획 7.2 표에서 옮겼다.
  - 표 아래 글머리를 넣었다: 물결 2의 안쪽 차례, 당긴 이유, 후속 꾸러미 S1-10b와 S1-12b, "이 단계에 없음" 제거.
  - 2단계 물결 2의 조립 줄에 상태 표시줄 항목을 넣었다.
  - "모달이 키트 목록에 든다"와 "hbs_ui 꾸러미 둘"은 S1-U1이 이미 넣었다.
- 14장:
  - 타입 발췌를 `packs\std\types\supply.type.toml`과 같은 키로 바꿨다(OD-3). 능력 그룹, 사건, 정격은 계약 24라고 적었다.
  - 시뮬레이션 모델에 규칙 키, `emit`(계약 24), `[initial.<역할>]`(OD-4)을 적었다.
  - 판정 줄에 `"clock":"engine"`과 `"source":"bench"`를 넣고 차례를 기준 기록(`fixtures\s1\runs\pass.run.jsonl`)과 같게 했다(OD-13, 계획 3.10).
  - 시뮬레이션 실행의 `"clock":"virtual"` 문장을 더했다.
  - 주석 셋을 달았다: 멤버 차례, `value`가 없는 이유, `step:1`은 계약 25.

**13. ADR 0027**
- 형식은 README의 것이다(머리 표, 맥락, 결정 A/B/C, 근거, 결과, 대체하는 기록).
- 상태는 "제안"이다. README 색인에 한 줄을 더했다.

## 문서에 적은 동작의 근거 (수용 기준 4)
- 저장 중:
  - `crates/hbs_workspace/src/snapshot.rs:26-27`(`saving: Option<Revision>`, "A write of that revision is running")
  - `src/documents.rs:196-223`
  - `hbs_shell.md` 46.3(366행)
- 크기 먼저:
  - `crates/hbs_workspace/src/disk.rs:26-38`
  - `tests/documents/open.rs:145`(`a_file_over_the_limit_that_is_not_utf8_is_too_large`)
- 상수: `src/documents.rs:18`, `src/errors.rs:35`
- 임시 파일: `disk.rs:79-103`, `130-136`
- 표와 트리의 포인터:
  - `crates/hbs_ui/src/table.rs:277`
  - `tests/table/mod.rs:202`, `225`
  - `tests/tree/mod.rs:339`
- 모달의 돌기와 누르기:
  - `crates/hbs_ui/src/modal.rs:186-192`
  - `tests/modal/mod.rs:168`, `218`
- 층이 닫힐 때의 포커스:
  - `crates/hbs_shell/src/shell_tabs.rs:418-431`, `517-529`
  - `tests/palette/mod.rs:249`, `tests/tabs/mod.rs:701`
- 바깥 누르기:
  - `crates/hbs_shell/src/shell.rs:841-853`
  - `tests/palette/mod.rs:198`, `tests/tabs/mod.rs:782`
  - `crates/hbs_ui/tests/surface/kit.rs:429`
- 한 줄 규칙과 설명:
  - `crates/hbs_shell/src/command.rs:54-61`, `121-126`
  - `tests/surface/mod.rs:103`, `228`
  - `tests/tabs/mod.rs:290`
- 활성 탭을 다시 누름: `crates/hbs_ui/src/tabs.rs:308-316`(바뀔 때만 emit)
- 편집기 규칙(`crates/hbs_ui/src/fixtures/cases.rs`):
  - A1.4: 695행
  - A1.5: 720행
  - A1.3: 754, 2789, 3449행
  - A1.1: 1033, 2427행
  - A1.11: 1508행
  - A1.7: 1690, 1870행
  - A1.6: 1705, 1889, 2040행
  - A1.10: 1898행
  - 답 a: 1927행
  - A1.2: 1969행
  - 답 d: 2073행
  - A1.8: 2991행
  - A1.12: 3504행
  - A1.13: 3525행
  - 답 c: 3639~3680행
  - 답 e: 967행
- 감독기: `crates/hbs_testkit/src/lib.rs:1-17`, `src/supervisor.rs`, `crates/hbs_rpc/tests/support/kit.rs:2-4`
- 14장:
  - `packs/std/types/supply.type.toml` 전체
  - `fixtures/s1/project/duts/board_a.sim.toml`, `board_a_foreign.sim.toml`
  - `fixtures/s1/runs/pass.run.jsonl`의 판정 줄(n 13, 22, 25)
  - 글 값에 철자가 없다: `crates/hbs_wire/src/line_write.rs:405`, `hbs_record.md` 4.5

## 계획과 달라진 곳과 이유
1. **ux.md 4.7과 ER-7을 고쳤다(계획 밖).** ux.md 4.7은 "임시 파일을 남기지 않는다"고 단정했다. 그런데 결정 11절 1과 코드(`disk.rs:130-136`)는 지우기가 실패하면 임시 파일이 남는 것을 받아들인다. 문서가 코드와 다르게 말하던 곳이라 고쳤다. 열기 오류의 차례(결정 8절 2, 11절 2)도 ux.md 4.7과 ER-6에 넣었다.
2. **`저장 중`을 설계 10장과 용어집에도 넣었다.** 고정 어휘(ux.md 3절)는 낱말의 뜻을 용어집에 두고, 근거 칸은 설계 10장을 가리킨다. 그래서 세 곳이 같은 말을 해야 했다. 설계 변경은 ADR 0027 A의 3에 적었다. 받아들이지 않으면 10장의 그 문장과 용어집 행을 되돌리면 된다.
3. **14장 판정 줄에 `value`를 넣지 않았다.** OD-13은 `clock`, `source`와 함께 `value`도 더한다고 적었다. 그런데 그 줄은 콘솔 줄(`uart.line contains`)의 판정이고, 글 값은 1단계 기록에 철자가 없다(`hbs_record.md` 4.5, 계약 24). 철자를 지어 넣지 않고 그 까닭을 예의 곁에 적었다. 결정 파일에 이 경우의 답이 없다. ADR 0027 근거 C4에 "주도 세션이 정한다"고 적었다.
4. **14장 판정 줄에 `gap`을 넣지 않았다.** hbs_record.md 5.2절의 "창 안 expect 통과" 행은 간격을 둔다. 하지만 사건(콘솔 줄) 관측의 간격은 1단계에 정의가 없어서 지어내지 않았다. 경로 마디 `step:1`은 그대로 두고 "계약 25가 더한다"는 주를 달았다(`hbs_schema.md` 8.3).
5. **1절의 상태 표시줄 목록에는 넣지 않았다.** 항목의 자리가 결정에 없어서([출발점] 목록의 왼쪽이냐 오른쪽이냐), 따로 [요구] 줄을 두고 자리는 10절의 [미정]으로 보냈다.
6. **표의 포인터를 2.1절에 두었다.** 지시가 꼽은 절은 4.3, 4.4, 2.1.1, 2.1.2인데 그 어디에도 표가 없다. 그래서 키트 부품 일반 규칙이 있는 2.1절 글머리에 두었다. 트리의 포인터도 함께 적었다.

## 돌린 명령과 결과
- 링크 검사: 바꾼 10개 파일의 마크다운 상대 링크가 가리키는 파일이 있는지 보는 스크립트(`python -I`, 스크래치패드의 links.py). 결과는 "checked 10 files; missing 0"이다.
- 절 번호 확인:
  - 추가한 줄의 절 인용을 뽑아 대상의 머리를 grep으로 확인했다: ux.md 1, 2.1, 2.1.1, 2.1.2, 3, 4.2, 4.3, 4.7, 10, 12절, `hbs_shell.md` 46.3, 46.6, 46.8, `hbs_ui.md` 46.7, 46.9, 46.17~46.19, `hbs_record.md` 4, 4.5, 5.2, `hbs_schema.md` 8.3, `interfaces.md` 3.2, `zed-reference.md` 1.1, 8~11.
  - 단위 A의 편집 뒤에도 그 머리들이 있다(재확인).
- 이름 훑기 사전 점검: `tools/policy/names.json`의 terms 16개를 바꾼 파일에서 부분 문자열로 찾았다. 0건이다.
- 골격 낱말: 내 파일들에서 `골격`, `NotInThisStage`, `이 단계에 없음`을 grep했다. 나온 것은 개념을 설명하는 일반 문장(용어집 5장, TS-18, 설계 12장 "일하는 방식")과 내가 쓴 "크레이트마다 마지막 꾸러미가 '이 단계에 없음'을 없앤다"뿐이다. 크레이트를 골격으로 말하는 글은 없다.
- 줄바꿈과 BOM: 10개 모두 LF이고 BOM이 없다.
- cargo와 gate는 돌리지 않았다(지시대로).

## 확인하지 못한 것
- 핵심 gate: 행을 닫는 에이전트가 돌린다. private 값은 넣지 않았다. 새 경로 표기는 `.hbs-save-<프로세스>-<n>.tmp`, `packs\std\...`, `fixtures\s1\...`, coord 패키지 경로이고, coord 경로는 ADR 0025와 같은 방식으로 적었다.
- 화면의 모양: 소유자 확인표에 올렸고 보지 않았다.
- 14장의 벤치 실행 판정 줄은 어느 기준 파일과도 바이트로 견줄 수 없다(벤치와 콘솔 줄은 1단계에 없다).

## 주도 세션에 요청할 것
1. 위 "계획과 달라진 곳" 2(설계 10장과 용어집의 `저장 중`)와 3·4(14장의 `value`와 `gap`)를 받아들이거나 고칠지 정해 주세요. ADR 0027을 "승인"으로 바꿀 때 함께 정하면 됩니다.
2. 고치지 않은 불일치. 범위 밖이거나 결정이 없다.
   - `docs/architecture/interfaces.md` 3.2절 70행 근처의 "1단계의 G 차선 꾸러미를 시작하기 전에 … 절을 더한다"가 미래형이다(단위 A의 경로).
   - 같은 종류의 미래형이 `docs/process/lead.md` 63행과 ADR 0018의 결과에도 있다(범위 밖).
   - 설계 12장의 "일하는 방식"은 "검토 에이전트는 꾸러미마다"라고 적는데, ADR 0026(별도 검토는 위험한 크레이트에만)과 다르다. 결정에 설계 개정이 없어서 손대지 않았다.
   - `requirements.md`에 2단계 조립의 상태 표시줄 항목(ADR 0025 B7의 요구)을 적은 UI 행이 없다.
   - 계약 문서(`hbs_shell.md` 455, 556, 631행)는 `저장 중`을 백틱 없이 쓴다. 이제 고정 어휘이니 단위 A나 단계 끝 문서 꾸러미가 맞추면 좋다.
   - ADR README 규칙의 "(0024와 0025가 그렇다)"에 0027을 더할지 정해 주세요. 나는 색인 한 줄만 더했다.
3. ADR 0027의 출처 칸이 결정 파일의 절을 가리킨다. 그 뒤에 S1-C 결정 14절이 생겼지만 내 단위와는 관계가 없다.

UNIT C 기준과 설계 status=done
