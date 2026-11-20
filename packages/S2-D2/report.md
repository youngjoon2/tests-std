# S2-D2 보고
- rev: 14 | package: S2-D2 | status: done
- branch: pkg/S2-D2 | commit: f9e1d61f7e9d89c67bf646dd037671bad47ecbcd | gate: PASS

## 변경 요약

### 행 1

- **커밋과 고친 파일.**
  - 커밋: `f9e1d61f7e9d89c67bf646dd037671bad47ecbcd`. base는 `4cc3f38f34255827e3857ff27b23bd5447f6f557`이다.
  - 고친 파일은 넷이다: `docs/spec/ux.md`, `docs/architecture/interfaces.md`, `docs/architecture/quality-rules.md`, `docs/design/10-ui.md`. 설계 10장은 보호 경로이고 범위 파일이 정확히 적은 것이다.
  - 코드, 시험, fixture, 계약 문서, 결정 기록, ADR은 고치지 않았다.

- **한 일.** "적을 것"마다 고친 자리다. 문장마다 출처(계약 문서의 절, 결정 기록의 절, 참고서의 절)를 괄호에 붙였다.

  1. **Zed와 다른 점(결정 6절)**
     - OD-7(outline을 왼쪽 영역에 둠): `ux.md` 4.8 "outline"에 "Zed와 다른 점" 두 항목을 더했다.
       - 자리: 참고서 §14.4의 `dock` `right`.
       - 누르기: 참고서 §14.3.
     - OD-23(점 폴더를 나열하지 않음, 누르기는 키트 트리 규칙):
       - `ux.md` 2.1.3 끝에 새 표 "Zed와 다른 점"을 두었다. 근거는 참고서 §15.1~§15.5이고 `hbs_view_explorer.md` 49.11의 차이를 모두 옮겼다.
       - "하지 않는 것"의 파일 조작 줄에 §15.4를 더했다.
     - 2.1의 트리 규칙과 프로젝트·outline 패널(§14.3, §15.2): `ux.md` 2.1 "[출발점] 표의 포인터" 아래 하위 항목으로 적었다.
     - 줄 안 진단:
       - `ux.md` 4.1 표 끝에 다섯 줄을 더했다: 포인터 툴팁과 떠 있는 창, 스크롤바 표시, error lens, 코드 동작의 범위, 편집 예측(`hbs_ui.md` 28.15).
       - 4.8 "줄 안 진단과 빠른 수정"의 첫 항목에 "줄 안 진단"의 뜻을 적었다(참고서 §13.2~§13.4, §18의 끝).
     - 낡은 문단:
       - 2.1의 "참고서에 절이 없다" 문단을 지금의 참고서(§14~§16)로 다시 썼다.
       - 7.1의 `Ctrl-P` 줄의 근거에 `file_finder::Toggle`, 문맥 `Workspace`, §16.1, §16.6을 더했다. 셸 시험이 보는 `참고서 §9.9`는 그대로다.

  2. **새 키 표 여섯의 근거, 설계 10장**
     - `ux.md` 12절:
       - 표의 "키" 행에 문장 하나를 더했다: 새 표 여섯의 근거는 Zed 문서 사이트이고, 표가 줄마다 출처를 적는다(결정 6절).
       - "키" 행 아래에 새 항목을 두었다: 대조하는 칸, [키맵] 줄, 사이트가 키를 적지 않은 동작은 키맵을 읽지 않고 확인표가 본다는 것.
       - "참고서" 행을 과거형으로 고쳤다(§12~§18을 썼다).
     - 설계 10장:
       - "참고서가 다룬 절" 목록을 지금의 참고서로 맞췄다. 12~17절을 더했고 프로젝트 패널 트리를 4단계 목록에서 뺐다.
       - 키 표 문단에 새 표 여섯의 문장 하나를 더했다.
       - 이 둘 말고는 고치지 않았다.

  3. **편집기**
     - 28.4의 아이콘: `ux.md` 3절 끝의 새 표 "라벨의 아이콘"에 원문 편집기 줄을 두었다. `낡음`의 색조 `Hint`(S2-G1의 [출발점])도 적었다.
     - 28.15의 차이:
       - 4.1 표의 다섯 줄(위 1).
       - 4.1에 새 문단 "언어 도움의 키"를 두었다: 근거 표시, 우리가 정한 키 `escape`, `f8`, `shift-f8`, [OS 없음]과 [사이트 표기]의 키가 Windows 키와 같은지 확인하지 못한 것, 메뉴의 `pageup`/`pagedown`, 표 2의 키 보호.
       - 4.1 "언어 도움(2단계)" 문단을 지금의 참고서로 맞췄다.
     - 4.8 "완성"에 더한 것:
       - 트리거 집합: 키트의 낱말 글자, 확정한 조합, 빈 선택의 `tab`은 아님, Zed의 집합은 확인하지 못함.
       - 포커스를 잃어 확정된 조합에는 원문 뷰가 답하지 않는다(결정 17절의 (c)).
       - 메뉴 안의 키와 끝에서 도는 것.
       - 친 글자에 남는 완성 메뉴와 닫히는 빠른 수정 메뉴.
       - 포인터.
       - 키 표의 출처 줄.
     - 4.8 "줄 안 진단과 빠른 수정"에 더한 것:
       - 네 동작의 키: `ctrl-space`, `ctrl-.`, `f8`, `shift-f8`.
       - 빠른 수정 메뉴의 키와, 확정 키 `enter`의 근거(§13.7).
     - 4.4(결정 13절과 15절)에 세 항목을 더했다:
       - "맞추는 규칙": 스칼라 하나로 소문자화, `İ`, 겹치지 않음, BOM 뒤부터.
       - "모두 바꾸기의 범위": `FIND_MATCHES_MAX`에 묶이지 않음.
       - "늦은 요청": 다른 세대의 찾기 요청에는 답하지 않음, 받은 때 이미 낡은 모두 바꾸기는 `Rejected(Stale)` 알림.
     - 10절:
       - 열린 칸 "완성 메뉴, 다음·이전 진단, 빠른 수정의 키"를 지우고, 닫은 칸 표에 그 답과 적힌 곳을 더했다.
       - "상태 라벨의 아이콘 모양" 칸에 3절의 표를 가리키는 문장을 더했다.
     - S2-G1의 [출발점] 목록(밑줄, 띠, 메뉴, 도움말, 포인터)은 12절의 확인표에 넣었다(아래 9).

  4. **셸**
     - 2.1.1 "Zed와 다른 점" 표에 `ctrl-alt-,` 줄을 더했다(§3.2, `hbs_shell.md` 48.18). 7.1의 "가져오지 않는 Zed의 키" 문단에도 더했다.
     - 2.1.1 "창을 닫을 때":
       - 표의 "글" 칸에 글의 꼴을 적었다: 따옴표, 잇는 글, 끝의 글, 예 둘.
       - "덧붙임 | 없다" 줄을 더했다.
       - [출발점] 넷을 더했다:
         - 글의 꼴과 덧붙임이 없는 것(48.6의 3).
         - 다른 겹침 층과의 규칙(48.6의 2).
         - S2-G4 읽기 4.
         - 묶음의 탭이 닫힐 때(48.6의 5, S2-G4 읽기 5).
     - 2.1.2 "파일 찾기"에 [출발점] 넷을 더했다:
       - 마지막 줄 둘의 꼴(48.4의 5와 6). 두 줄은 고를 수 없다(결정 16절).
       - 목록이 바뀔 때(S2-G4 읽기 1~3).
       - 여는 키는 자기 층만 다룬다(48.3).
       - 쓸 수 없는 명령의 키는 아무 일도 하지 않는다(48.5, 48.10).
     - 11절에 "가져오지 않는 Zed의 키" 항목을 더했다: 설정 창 안의 `ctrl-,`, `ctrl-1`~`ctrl-0`, `ctrl-alt-,`.

  5. **탐색과 작업공간**
     - 결정 10절:
       - 2.1.3 "행"에 트리가 원천에 묻는다는 한 줄을 [요구]로 더했다(OD-46 (b), `hbs_ui.md` 46.18, `hbs_view_explorer.md` 49.6).
       - 같은 곳에 "걸린 행"을 [출발점]으로 더했다(46.18). 걸린 행의 아이콘은 3절의 표에도 있다.
     - 결정 11절:
       - 2.1.3 "나열하지 않는 것" 아래: `Target` 폴더는 나열한다(이름을 글자 그대로 견줌), 폴더가 아닌 것(점 파일)은 나열한다.
       - 4.7 `다시 읽기` 아래: 같은 바이트를 다시 읽으면 이력의 걸음이 없고 `저장 안 됨`만 풀린다.
       - 2.1.1 "열린 탭의 저장과 복원" 아래:
         - 상한을 넘은 파일의 거절: 1 MiB, 최근 폴더 10, 열린 문서 64. 값은 [출발점]이다.
         - `ui-state.rejected-<n>.json`의 이름.
     - 결정 14절:
       - 4.7 `다시 읽기`의 "되돌리기로 되찾는다" 문장에 출처를 붙였다(27.3의 4, 결정 14절).
       - 2.1.1의 같은 자리에 "옮기지 못한 파일은 그 자리에 남고 그 프로세스는 UI 상태를 쓰지 않는다"를 적었다(27.8의 5).

  6. **상태 낱말과 앱**
     - 3절:
       - "이 버전이 모르는 값" 줄의 "쓰는 곳" 칸에 한 꼴 `이 버전이 모르는 값 {값의 철자}`를 적었다: 빈칸 하나, 쌍점 없음, 남의 크레이트 열거는 `Debug` 글.
       - `저장 중`의 규칙을 "쓰기의 상태"로 넓히고, 설정 창 항목의 하위 항목을 더했다. 축 표 "문서" 줄의 근거 칸에 결정 13절을 더했다.
       - 메시지 목록에 상태 표시줄의 글, 알림, 탐색의 글, 설정 창의 글을 더했다.
       - 끝에 새 표 "라벨의 아이콘"을 두었다: 편집기(28.4), 탐색(49.4.3), 설정 창(49.4), 상태 항목의 아이콘과 색조(49.7의 4), 걸린 트리 행.
     - 1절:
       - 설정 항목 아래: 문제마다의 낱말과 `{이름}`, `외 {n}건`, 툴팁의 `·`.
       - 메시지 항목의 출처에 결정 13절이 말한 둘을 더했다: 메뉴가 돌리지 못한 명령, 곧바로 거절된 저장. `hbstudio.md` 49.8이 적은 탐색의 거르기 칸과 다시 읽기의 실패도 더했다.
       - 그 아래에 줄의 꼴(`외 {n}건`, `버린 알림 {d}건`)과 `NOTICES_MAX` 100을 적었다.
       - 1절 끝에 새 문단 "알림의 글"을 두었다: 49.14의 문구 함수 전부와 원문 뷰의 글 둘.
     - 2.1.3에 "문구와 메모"를 더했다. 탐색의 [출발점] 글이다: 잘린 첫 행, `보일 항목 없음`, `링크`, `·`, 메모의 꼴, 모르는 원인, `찾는 중`.
     - 11절에 새 문단 "2단계 설정 창의 [출발점]"을 두었다:
       - "바꾸면 바로"의 읽기: 글 칸은 `Enter`와 포커스가 나갈 때 쓴다. 빈 칸은 `기본값으로`와 같다.
       - 거부, 창, 검색, 키, 창을 닫고 여는 일.
       - 글 단추 `-`/`+`.
       - 49.4의 글을 담은 표.

  7. **설정 키의 이름**
     - `quality-rules.md` 2장의 설정 표 아래에 새 표 "파일의 키 | 설정(위 표의 번호)"를 두었다. 키 여덟과 출처가 있다.
     - `ux.md` 11절 "2단계에 정한 것"에 "파일의 키" 항목을 더했다.

  8. **`interfaces.md`**
     - 4장 머리 문장에 "계약 48은 4.4를, 29a는 4.10을 넓혔다"를 더했다.
     - 4.4의 키맵 문장을 열두 줄로 고쳤다.
     - 4.4 끝에 "계약 48이 넓힌 보장"을 두었다: 겹침 층, 두 키, 찾기, 창 닫기, 물음, 배치의 글, 가정하면 안 되는 것. 근거는 48.3~48.6, 48.10, 48.11, 48.14다.
     - 4.10 끝에 "계약 29a가 넓힌 보장"을 두었다: 받는 쪽이 보내는 알림, `Flow` 칸과 거절의 차례, 받는 차례와 호출자의 의무, 가정하면 안 되는 것. 근거는 `hbs_rpc.md` 29a, S2-C 결정 9절 행 a의 6과 7, 18절이다.

  9. **소유자 화면 확인표 1차**
     - `ux.md` 12절 목록의 머리를 "한 목록"으로 고치고 출처를 적었다: 계획 12절의 7, 결정 6, 8, 10, 12, 13, 17절.
     - 마지막 항목 "2단계의 새 화면과 [출발점]"을 화면마다의 하위 목록으로 펼쳐 새 항목을 합쳤다:
       - 원문 편집기: 밑줄, 띠, 메뉴, 도움말, 포인터, 낡은 표시, 구문 색과 `syntax.variable` = `editor.foreground`, 한 음절씩 조합할 때의 완성 메뉴.
       - 키: [OS 없음]·[사이트 표기]의 키, 우리가 정한 키.
       - 개요.
       - 탐색: 배치, 아이콘, 행, 걸린 행, 누르기.
       - 파일 찾기: 모양, 마지막 줄 둘.
       - 창 닫기: 확인의 모양과 글, 실제 창의 닫기 단추와 시스템 닫기.
       - 창이 뜨기까지.
       - 디스크에서 바뀐 파일의 물음.
       - 상태 항목 셋과 알림의 활성.
       - 설정 창: 둘째 창의 열기·닫기·활성 전환, 작업 표시줄, 시스템 닫기, [출발점] 동작.
       - 경로 창, 세션 복원, LF.
     - 원래 목록의 항목은 모두 남았고 서로 겹치지 않는다.

- **계획과 달라진 곳과 이유**
  1. **결정 17절도 옮겼다.** brief의 필독은 6, 8, 10~16절이다. 그러나 결정 17절이 S2-D2를 이름으로 적었다: 한 음절씩 조합할 때의 완성 메뉴를 확인표에 올린다. 같은 절의 (c)(포커스가 없는 편집기의 완성 요청에는 답하지 않음)도 4.8의 트리거 설명에 한 줄로 넣었다. 결정이 앞선다는 brief의 규칙을 따랐다.
  2. **결정 6절의 "우리가 정한 키는 확인표가 본다"를 확인표에 넣었다.** brief 9의 목록에는 이름이 없지만, 같은 결정이 그 키를 확인표로 넘겼다. 확인표의 "키" 항목이다.
  3. **같은 꼴의 낡은 미래형 문장("참고서에 더한다")을 더 고쳤다.** S2-Z1이 적은 둘 말고 2.1.3 머리, 4.1 "언어 도움(2단계)", 4.8 outline 첫 줄, 12절 "참고서" 행이다. 모두 참고서 §12~§17이 병합된 사실로 고쳤다.
  4. **`hbstudio.md` 49.19의 읽기 2와 3을 11절에 적었다.** 설정 창만 닫으면 앱이 끝나지 않는다. 설정 창이 열려 있을 때 `설정: 설정 열기`는 그 창을 활성으로 한다. 결정 13절이 받아들인 읽기이고 화면에 보이는 동작이다.
  5. **설정 키를 `quality-rules.md` 2장 표의 "설정" 칸에 넣지 않고 따로 표를 두었다.** 그 표를 시험 셋이 읽는다:
     - `hbs_view_settings`의 `every_label_is_the_setting_name_of_quality_rules_2`가 "설정" 칸을 항목 이름과 글자 그대로 견준다.
     - `settings_table()`이 머리 다섯 칸을 견준다.
     - `hbs_workspace`의 `table_rows()`는 2장에서 첫 칸이 수인 줄을 모두 읽고 번호가 1~9인지 본다.
     그래서 새 표의 첫 칸은 수가 아니라 키 이름이다.
  6. **7.1의 키 표에는 줄을 더하지 않았다.** 계약 28의 시험 `no_language_key_is_a_key_of_the_editor_the_find_bar_or_the_shell`이 언어 키가 7.1에 없는지 본다. 언어 도움의 키는 4.1과 4.8에 적었다.
  7. **3절 축 표의 "문서" 줄은 이름과 낱말을 그대로 두고 근거 칸만 고쳤다.** 세 크레이트의 시험이 `| 문서 | 저장 안 됨 / 저장 중 |`를 읽는다. 넓힌 뜻은 규칙 문단에 적었다.

- **계약 문서와 결정이 다른 곳.** 결정을 따라 적었다.
  - 모르는 값의 꼴: `hbs_view_explorer.md` 49.4.2의 `open_error_note`는 `쓸 수 없음(이 버전이 모르는 값: …)`로 쌍점이 있다. 결정 13절의 한 꼴은 쌍점이 없다. 3절과 2.1.3에 결정의 꼴을 적고, 2.1.3에 S2-G5가 탐색을 그 꼴로 맞춘다고 적었다.

## 수용 기준별 근거

1. "적을 것" 1~9: 위 "행 1"의 1~9가 항목마다 고친 파일과 절이다. 문장마다 괄호에 출처가 있다.
2. 핵심 gate: PASS(아래 "gate 출력").
   - `ux.md`, 참고서, `quality-rules.md`를 `include_str!`로 읽는 크레이트 일곱의 시험이 고치지 않은 채 통과했다: `hbs_ui`, `hbs_shell`, `hbs_view_explorer`, `hbs_view_settings`, `hbs_view_source`, `hbs_workspace`, `hbstudio`.
   - 쓰기 전에 그 시험들이 읽는 자리를 읽고 피했다. 시험이 읽는 것은 절 머리, 절의 첫 표, 글자 그대로 찾는 문장이다.
   - 그래서 절 머리를 더하지 않았다. 새 글은 굵은 글 문단과 하위 항목뿐이다.
   - 시험이 읽는 표의 앞에 새 표를 두지 않았다.
   - 시험이 찾는 문장은 글자 그대로 두었다.

## 설계 결정과 이유

- 새 글은 기존 절의 굵은 문단과 하위 항목으로만 넣었다. `#` 머리를 더하면 시험의 `section()`이 끝나는 자리가 바뀐다.
- [요구]와 [출발점]은 계약과 결정이 단 표시를 따랐다.
  - 계약이 [출발점]으로 적은 값은 [출발점]으로 적었다: 48.4의 마지막 줄, 48.6의 2, 49.14의 글, 탐색과 설정 창의 글과 아이콘, UI 상태의 상한.
  - 결정이 정한 것은 [요구]로 적었다: 행의 원천, Zed와 다른 점의 표.
- 계약의 글은 글자 그대로 옮겼다. 자리 표시만 우리말로 썼다(`{raw}` → `{원문}` 같은 것). 원문이 있는 곳을 출처로 적었다.

## gate 출력

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-D2\scope.txt base=4cc3f38f34255827e3857ff27b23bd5447f6f557; 4 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 4 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 253 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 316 include_str!/include_bytes! call(s) in 14 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 979 files outside legacy/ (979 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 24 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/architecture/quality-rules.md, docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/architecture/quality-rules.md, docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 772 file(s) from 35 dep-info file(s); none under legacy/, every .rs file scanned; 181 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- `test result: ok` 24개, `FAILED` 0개다. stderr는 비어 있었다.
- 전체 기록: `D:\hbstudio-wt\g1\target\s2d2\gate1.out`, `D:\hbstudio-wt\g1\target\s2d2\gate1.err`.

## 계약과 다른 점, 남은 것

- **계약과 다른 점.** 위 "계약 문서와 결정이 다른 곳"의 하나(탐색의 모르는 값의 꼴)다.
- **남은 것.** 이 꾸러미의 범위나 결정에 없어서, 지어내지 않으려고 적지 않았다. 아래 "리드에게 요청" 1과 2다.
  - 2단계 키 표 여섯에서 가져오지 않는 Zed의 키의 목록이 `ux.md`에 없다.
    - 예: 모달 outline `ctrl-shift-o`와 outline 패널 `ctrl-shift-b`(§14.5), 프로젝트 패널 `ctrl-shift-e`(§15.5), 프로젝트 진단 `ctrl-shift-m`(§13.7), 최근 프로젝트 `ctrl-r`(§17.4).
    - `ux.md` 12절은 가져오지 않은 Zed의 키를 차이로 적으라고 한다.
    - 탐색의 키(§15.5)와 편집 예측(§12.6)은 계약이 적은 대로 적었다.
  - 모달 outline(§14.1)이 hbstudio에 없다는 문장이 없다.
  - 참고서 §15.1은 프로젝트 패널의 기본 자리를 `dock` `right`로 적는다. `ux.md` 1은 탐색을 왼쪽에 둔다. 참고서의 그 값이 맞는지 다시 볼 일과, 차이로 적을지가 남았다.
  - `interfaces.md` 4.3에 계약 28(키트 몫)이 넓힌 보장이 없다. brief 8은 4.4와 4.10만 적었다.
  - `interfaces.md` 3.3과 3.5의 참고서 시기 문장은 그대로다. S2-D1 결정 7절이 단계 끝 문서 정리로 넘긴 것이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. "남은 것"의 세 가지를 `ux.md`에 차이로 적을지 정해 주십시오: 2단계 키 표 여섯에서 가져오지 않는 Zed의 키, 모달 outline, 프로젝트 패널의 기본 자리. 적는다면 다음 문서 꾸러미의 몫입니다.
2. 단계 끝 문서 정리에 넣어 주십시오: `interfaces.md` 4.3의 계약 28 보장, 3.3과 3.5의 시기 문장.
3. "계획과 달라진 곳과 이유" 1~4를 받아들이거나 되돌려 주십시오: 결정 17절, 결정 6절의 키, 더 고친 낡은 문장, 49.19의 읽기 2와 3.
4. 이 보고를 `D:\hbstudio-wt\coord\packages\S2-D2\report.md`로 저장해 주십시오. 도구가 이 에이전트의 파일 쓰기를 막았습니다.

