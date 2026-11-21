# S2-UX 보고
- rev: 14 | package: S2-UX | status: done
- branch: pkg/S2-UX | commit: 598588d9d94ac5db40acb84a2fa60545c1b58d7a | gate: PASS

## 변경 요약

### 본문

- **커밋:** 598588d9d94ac5db40acb84a2fa60545c1b58d7a. base f0cf176 위의 커밋 하나다. 고친 파일은 docs/spec/ux.md 하나다.
- **목표 1: 넘긴 줄.** 계약에서 옮겨 적었고 새 규칙과 새 낱말은 없다. 절마다 한 일:
  - **1절, 메시지 항목(54행).** 알림의 출처에 둘을 더했다.
    - 설정 창의 칸(검색 칸, 글 칸, 테마 모드의 콤보 상자)이 거절하거나 그리지 못한 것.
    - 탭이 닫힌 뒤 실패한 저장.
    - 두 출처의 까닭도 한 문장씩 적었다: 보일 탭과 문서 항목이 없다는 것, 알림이 주 창의 메시지 항목에 보인다는 것.
  - **1절, "알림의 글" 표.**
    - 행 둘을 더했다: "탭이 닫힌 뒤 실패한 저장"(70행)과 "설정 창의 칸이 거절하거나 그리지 못한 입력"(81행).
    - 표의 머리말에서 글자 그대로의 원문이 있는 곳으로 `hbs_view_settings.md` 49.4도 들게 했다.
  - **2.1.2절, "목록이 바뀔 때"(327행).** "조합이 검색어를 바꾸지 않고 끝나도 그때 `찾는 중`이 된다"를 더했다. 계약의 "그 사이에 새 목록이 왔으면 아무 일도 없다"도 옮겼다.
  - **4.8절, 진단 띠(799행).** 경로가 유니코드가 아니고 `import` 줄이 있는 문서를 다루는 하위 줄 하나를 더했다.
    - 두 층이 돌지 않는다.
    - 그 이유의 글은 `들여올 파일을 읽지 못함: 경로가 유니코드가 아님`이다.
    - 지어낸 `import-missing`은 없다.
    - `import` 줄이 없는 문서는 그대로 결합한다.
  - **4.8절, "띄우는 때"(779행).** 하위 줄 하나를 더했다.
    - 답이 올 때 편집기에 포커스가 있어야 메뉴가 선다.
    - 포커스가 떠난 뒤 온 목록은 메뉴도 알림도 되지 않는다.
    - 명시적 요청도 같다. 편집기 밖에서 연 팔레트의 `편집기: 완성 보이기`는 아무것도 보이지 않는다(2단계의 한계, 12절).
  - **3절, `찾는 중`(477행).** "개요가 그 문서의 첫 개요를 배경에서 짓는 동안"을 더했다.
- **목표 2: 소유자 화면 확인표 1차의 빈 곳.**
  - 12절 목록의 머리말에 출처를 더했다: 결정 20, 23, 25, 29, 30, 31, 33, 34절과 S2-END 목록 3절.
  - 2단계 묶음의 보고 목록을 넓혔다: S2-CGc2, S2-G1~S2-G11, S2-GD, S2-RF-G.
  - 항목은 화면별 묶음 안에 더하거나 넓혔다. 줄 번호는 아래 "수용 기준별 근거"의 2에 있다.
- **목표 3: 띄우는 방법.** 12절 목록의 첫 하위 줄(1207행)에 적었다: `D:\hbstudio`에서 `.\ops\env.ps1` 뒤 `.\tools\cargo.ps1 run -p hbstudio --release`. 예제 폴더는 `fixtures\s2\example`이고 복사해서 연다.

**계획과 달라진 곳과 이유**

1. **4.8절 개요의 [요구] 줄 아래에 하위 줄 하나를 더 적었다(827행).** 지시는 3절의 `찾는 중`만 들었다. 그런데 4.8절은 "분석이 아직 없으면 `찾는 중`"이라고만 적고 있었다. 그대로 두면 3절과 4.8절이 개요의 `찾는 중`을 다르게 말한다. 그래서 `hbs_view_source.md` 9.7의 2와 4, 9.16의 3을 옮겨 적었다.
   - 첫 개요를 짓는 동안은 `찾는 중`이다.
   - 새 분석의 개요를 짓는 동안은 보이던 개요다(낡았으면 `낡음`).
   - 선택이 다른 문서로 옮기면 보이던 개요를 버린다.
2. **진단 띠의 자리는 4.8절에서 고치지 않았다.** 4.8절은 "메시지 띠의 위"라고 적고, 구현은 뷰의 맨 위 줄이다(`hbs_view_source.md` 9.14의 읽기 1). 결정 30절의 1이 이것을 소유자가 본 뒤에 적는다고 정했으므로 확인표 항목(1236행)에만 적었다.
3. **2부 알림의 글 하나는 계약 문서의 표에 없다.** `편집기: 빠른 수정: 캐럿 아래에 고칠 수 있는 진단이 없습니다`(1262행)가 그것이다.
   - inventory 3절이 든 글이고, 앱이 실제로 보이는 글이다.
   - 계약에 있는 것은 꼴 `{명령 제목}: {원인}`뿐이다(`hbstudio.md` 49.21, 49.29의 3).
   - 뒤쪽 글은 키트 코드에 있다: `crates/hbs_ui/src/editor/mod.rs`의 `EditorError::NoFixUnderCaret` `Display`.
   - `crates/hbstudio/tests/scenario/commands.rs`가 이 합친 글과 그 수준 `Warning`을 확인한다.
4. **기존 문장은 고치지 않고 더하기만 했다.** ux.md를 읽는 일곱 크레이트의 시험이 문장과 표 머리를 `contains`로 보기 때문이다. 새 표 행도 시험이 첫 줄로 찾는 머리(`| 진단 |`, `| 판정 |`, `| 풀리지 않음 |`)로 시작하지 않는다.

**주도 세션에 넘길 요청**

1. inventory 1절의 "`ux.md`" 묶음에는 소유자가 확인표를 본 뒤 ux.md에 적을 것이 남아 있다. 이번 꾸러미는 그 가운데 확인표에 올리는 것만 했다.
   - 결정 29절의 1: S2-CGc2의 [출발점] 글과 값.
   - 결정 30절의 1: 띠의 자리와 아이콘. 4.8절 "메시지 띠의 위"의 문구도 여기에 든다.
   - 결정 31절의 2: 편집기 명령 거절 수준의 맞춤.
2. 12절 1207행에 주 체크아웃의 경로 `D:\hbstudio`를 적었다. 지시가 그렇게 적었다. 이 경로는 `docs/process/`와 `AGENTS.md`에도 있고 사용자 이름이 든 경로는 아니다.

## 수용 기준별 근거

**1. 목표 1의 줄마다 그 글이 병합된 계약 문서의 절**

| ux.md의 줄 | 글 | 병합된 계약 |
|---|---|---|
| 1절 메시지 항목의 출처: 설정 창의 칸의 거절과 그리기 실패(54행) | (출처) | `hbstudio.md` 49.8(출처 목록의 "설정 창의 칸의 사건(`FieldRejected`, `RenderFailed`)"), 49.13, 49.30의 1. `hbs_view_settings.md` 49.16의 1과 4 |
| 1절 메시지 항목의 출처: 탭이 닫힌 뒤 실패한 저장(54행) | (출처) | `hbstudio.md` 49.8("탭이 닫힌 뒤 실패한 저장(49.5의 7)"), 49.5의 7, 49.30의 2 |
| 1절 "알림의 글" 표(81행) | `{칸의 이름}: {키트의 글}`. 검색 칸은 `설정 찾기`. 예: `설정 찾기: 줄바꿈은 넣을 수 없음` | `hbs_view_settings.md` 49.4의 문구 함수 표 `field_failure_text`, 49.16의 1. 예는 `hbstudio.md` 49.30의 1의 시험 글 |
| 1절 "알림의 글" 표(70행) | `저장하지 못함: {경로}: {원인}` | `hbstudio.md` 49.14의 문구 함수 표 `closed_save_failed_text`(원인은 `save_cause_text`, 남은 임시 파일 포함), 49.30의 2 |
| 2.1.2절 "목록이 바뀔 때"(327행) | 조합이 검색어를 바꾸지 않고 끝나도 그때 `찾는 중` | `hbs_shell.md` 48.19의 S2-G4 읽기 1(끝 문장), 48.20의 1과 3 |
| 4.8절 진단 띠(799행) | `들여올 파일을 읽지 못함: 경로가 유니코드가 아님` | `hbs_view_source.md` 9.9 표의 `LayerReason::PathNotUnicode` 행, 9.16의 1. `hbs_workspace.md` 27.42의 2(같은 글), 27.29 블록(갈래) |
| 4.8절 "띄우는 때"(779행) | 답이 올 때 편집기에 포커스가 있어야 메뉴가 선다 | `hbs_view_source.md` 9.5의 1과 2, 9.16의 2. `hbstudio.md` 49.21의 셋째 글머리, 49.30의 5 |
| 3절 `찾는 중`(477행)과 4.8절 개요(827행) | 첫 개요를 짓는 동안 | `hbs_view_source.md` 9.7의 2("그 문서의 첫 개요를 배경에서 짓는 중이면 `Pending`(`OUTLINE_PENDING`, `찾는 중`)"), 9.7의 4, 9.16의 3 |

**2. inventory 3절의 "(ux.md 12에 없음)"과 일부만 있는 항목마다 12절의 줄**

줄 번호는 커밋 598588d의 docs/spec/ux.md의 것이다.

| inventory 3절의 항목(출처) | inventory의 표시 | 12절의 줄 |
|---|---|---|
| 실제 Windows 창에서 "끊김 없음"(R6). 아니면 줄 길이 한도를 다시 봄(결정 20절) | 없음 | 1222 "끊김" |
| S2-CGc2의 [출발점] 글과 값: 9.9의 글, `QUICK_FIX_TITLES`, `Unresolved`의 꼴, 층 이름 셋, `팩: 알 수 없음`, 명령과 패널 id(결정 29절의 1) | 없음 | 1241(9.9의 글, 층 이름 셋, `팩: 알 수 없음`, `Unresolved`의 모양, 명령 id와 패널 id), 1232(`QUICK_FIX_TITLES`), 1246(패널 id), 1262(2부 알림 수준) |
| 진단 띠가 뷰의 맨 위에 있음, 띠 항목의 [출발점] 아이콘과 색조, 0인 수의 색조 `Hint`(결정 30절의 1) | 없음 | 1236(자리), 1237(아이콘과 색조, 0인 수) |
| 진단 띠(S2-G10 수용 4): 자리, 바탕과 선, 줄 넘김, 항목마다의 아이콘과 색조, 0인 수의 색조, `텍스트: 낡음`, 층마다의 `쓸 수 없음(이유)`, `std: 제품 자리(미검증)`(결정 31절의 3) | 없음 | 1236(자리, 바탕, 선, 줄 넘김), 1237(아이콘과 색조, 0인 수), 1238(`텍스트: 낡음`, 층마다의 `쓸 수 없음(이유)`, `std: 제품 자리(미검증)`) |
| 편집기 안의 그림: 실제 분석의 토큰 색, 밑줄과 메시지 띠의 낱말, 편집 뒤의 낡은 표시(결정 31절의 3) | 없음 | 1230(토큰 색), 1224(밑줄), 1225(낱말 `문제`, `경고`, `풀리지 않음`, `힌트`), 1229(낡은 표시) |
| 완성 메뉴: 실제 항목, 메모, 옆 도움말의 `제공 안 됨`, 빈 목록이 오면 앞 메뉴가 닫힘(결정 31절의 3) | 없음 | 1226(항목, 메모, 빈 목록), 1227(`제공 안 됨`) |
| 빠른 수정 메뉴의 제목과 자리(결정 31절의 3) | 없음 | 1232 |
| 들여쓰기 단위: 4칸 파일의 `tab`, TOML의 2칸(결정 31절의 3) | 없음 | 1233 |
| 설치 폴더 옆 `packs`에서 읽은 레지스트리, 그 폴더가 없을 때의 띠와 완성(결정 31절의 3) | 없음 | 1239 |
| 팔레트의 명령 넷과 실제 Windows의 키(결정 31절의 3) | 키 쪽만 있음 | 1244(넓힘: 명령 넷이 그 키로 도는 것) |
| 왼쪽 영역의 두 패널 `탐색`과 `개요`, 그 띠, 패널 바꾸기(결정 31절의 3) | 없음 | 1246 |
| 패널 id `hbstudio.panel.outline`(결정 31절의 3) | 없음 | 1246 |
| 개요의 `낡음`과 `쓸 수 없음` 라벨(결정 30절의 1) | "상태 문구"만 있음 | 1248(넓힘) |
| 개요의 상태 줄, 행의 깊이, 트리의 선택으로 보이는 캐럿의 행, `enter`나 두 번 누르기(결정 31절의 3) | 일부 있음 | 1247(깊이, `enter`와 두 번 누르기, 트리의 선택인 캐럿 행), 1248(상태 줄의 세 글) |
| 탐색의 배치와 간격(결정 23절의 4, 읽기 8) | 배치만 있음 | 1250(넓힘: 여백, 간격, 토큰) |
| 거르는 동안 문제가 있는 폴더가 접혀 보이는 모양(결정 23절의 4, 읽기 1) | 없음 | 1252 |
| 탐색에서 테스트 열기: 첫 분석 뒤 그 테스트의 줄로 감(결정 31절의 3) | 없음 | 1255 |
| 설정 창의 [출발점](49.15): 배치, 꺼진 컨트롤, 상태 라벨의 색조, 발췌의 `…`, 폴더 이름(결정 25절의 5) | 없음 | 1265(넓힘) |
| 2부 알림 수준, 메시지 항목의 2부 알림, 그 `Warning` 아이콘(결정 29절의 1, 30절의 3, 31절의 3) | 없음 | 1262 |
| 편집기 명령 거절의 수준 전부(결정 31절의 2와 3) | 없음 | 1263 |

지시가 따로 든 것:

| 지시의 항목 | 12절의 줄 |
|---|---|
| S2-RF-G의 [출발점] 글 셋 | 1264(알림의 글 둘), 1243(띠의 글) |
| S2-GD의 `DUT 절차 파일을 읽지 못함`과, `ProfileProblem::Findings`인 프로필이 `DUT 프로필을 읽지 못함`으로 보이는 것(결정 33절) | 1242 |
| 편집기 밖에 포커스가 있을 때 팔레트에서 돌린 `편집기: 완성 보이기`(결정 34절의 1) | 1234 |
| 실제 Windows 창의 끊김(R6, 결정 20절) | 1222 |
| 띄우는 방법(목표 3) | 1207 |

inventory 3절에서 "(ux.md 12에 있음)"으로 적힌 항목은 되풀이하지 않았다.

**3. 핵심 gate:** PASS. 출력은 아래에 있다.

## 설계 결정과 이유

"계획과 달라진 곳과 이유"의 1~4와 같다.

## gate 출력

커밋 직전의 같은 작업 트리에서 돌렸다. 전체 로그는 D:\hbstudio-wt\n3\target\gate-s2ux.log에 있다. 요약부:

```
[gate] Paths: 1 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 335 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1509 files outside legacy/ (1507 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 327 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1129 file(s) from 35 dep-info file(s); none under legacy/, every .rs file scanned; 338 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약 문서와 다른 글은 없다.
- 진단 띠의 자리: 4.8절의 "메시지 띠의 위"와 구현의 "뷰의 맨 위 줄"은 다르게 읽힐 수 있다. 결정 30절의 1대로 소유자가 본 뒤에 정한다. 확인표의 1236행에 적었다.
- 2부 알림 하나의 글은 계약 문서의 표가 아니라 키트 코드와 시나리오 시험에 있다. "계획과 달라진 곳과 이유"의 3이다.
- report.md 파일은 하네스가 쓰기를 막아 쓰지 못했다. 이 메시지가 그 내용이다.

## 의존성과 lock 변경

없음

## 리드에게 요청

"주도 세션에 넘길 요청"의 1과 2다. report.md를 이 내용으로 저장해 주기 바란다.
