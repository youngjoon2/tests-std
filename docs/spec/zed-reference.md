# Zed 기준 참고서

결정 D5("모양, 배치, 키, 상호작용은 Zed를 따른다")의 근거 자료다. Zed가 무엇을 하는지를 공개 출처와 함께 적는다. hbstudio가 무엇을 하는지는 이 문서가 정하지 않는다. 정하는 곳은 [ux.md](ux.md), [설계 10장](../design/10-ui.md), [ADR 0018](../adr/0018-zed-as-reference-revised.md), [ADR 0022](../adr/0022-carried-over-decisions.md), [quality-rules.md](../architecture/quality-rules.md)이고, 이 문서는 그곳을 가리킨다. 이 문서는 주도 세션이 고친다.

| 항목 | 내용 |
|---|---|
| 기준 버전 | Zed v1.28.1, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`(2026-11-11). hbstudio가 gpui를 고정한 커밋과 같다(`dependencies.md` 1장). 웹 자료는 2026-11-16에 읽었다. 8~10절의 근거인 Zed 문서 사이트는 2026-11-19에 읽었다. 사이트는 어느 판의 문서인지 적지 않아서 v1.28.1의 문서와 같은지는 확인하지 못했다(8.1절, 6.1절). 고정 커밋을 올리면 그 커밋의 자료와 이 문서를 다시 대조한다. 그 전에는 새 Zed 버전을 따라가지 않는다(ADR 0018의 결정 6) |
| 다루는 범위 | appearance(2절), 디버거(2.11절), 설정(3절), AI 대화(4절), 에디터(8절), 문서 탭(탭과 pane, 9절), 명령 팔레트(10절). 8~10절이 ux.md의 어느 줄의 근거인지는 11절에 있다. 그 밖의 화면의 절은 그 화면을 만드는 단계의 앞 단계에서 더한다. 완성은 2단계 전에, Extensions 쪽, 프로젝트 패널 트리, 환영 쪽, picker, 디버거 패널 배치는 4단계 전에 쓴다(ux.md 12절, 설계 10장). 이 절들은 아직 없다. 파일 찾기, 줄 안 진단, outline의 절도 아직 없다 |
| 독자 | 화면을 만드는 구현 에이전트와 그것을 보는 검토 에이전트. 새 화면을 만드는 꾸러미는 ux.md 2절의 표를 읽은 다음 이 문서의 해당 절을 읽는다(ux.md 0절) |
| 내력 | 피벗 전인 2026-11-16~17에 조사하고 검증했다. 핵심 주장 107건을 출처에서 다시 열어 판정했고(6.2절), 독립 표본 점검에서 32건 중 29건이 일치했다(2026-11-17). 피벗(2026-11-19) 뒤에 hbstudio 쪽 문장을 현재 문서에 맞췄다. 7절까지의 Zed의 사실은 조사 때 그대로다. 2026-11-19에 8~11절(에디터, 문서 탭, 명령 팔레트, ux.md와의 대응)을 더했다. 8~11절은 위의 검증을 거치지 않았고, 확인한 방법은 8.1절에 있다 |

## 0. 읽는 법

- **출처 표기.** `Z:경로:줄`은 위 커밋의 Zed 저장소 파일이다. (https://github.com/zed-industries/zed/tree/e8bc16acee5ae1937600d571d441c4b5d7b0d288). cargo의 git 체크아웃에서 읽었다. URL은 웹 출처다. hbstudio 문서는 파일 이름과 절로 적는다. `D:이름`은 Zed 문서 사이트의 쪽 `https://zed.dev/docs/이름`이다. 8~11절이 쓰고, 2026-11-19에 읽었다(8.1절).
- **라이선스 구분.** (가) 라이선스가 허용해 그대로 가져올 수 있는 값과 자산. (나) 공개된 모양과 동작을 보고 직접 구현할 것. (다) GPL 코드 없이는 얻을 수 없는 것. (다)는 우리가 정한다.
- **확인 수준.** 조사 에이전트 넷이 주제별로 출처를 달았다. 별도 검증 에이전트 넷이 그 핵심 주장 107개를 출처에서 다시 열어 판정했다(6.2절). 본문의 정정은 검증 결과를 반영했다. 일부만 확인됐거나 남은 의문이 있으면 "(확인 필요)"를, 출처에서 찾지 못했으면 "미확인"을 붙였다. 6.2절의 검증 대상이 아닌 세부 사실은 조사 때 한 번만 출처를 확인한 것이다. "미확인"은 확인하기 전에는 사실로 쓰지 않는다(ADR 0018의 결정 6). 8~11절은 이 조사와 검증의 대상이 아니다. 2026-11-19에 한 번 조사하고 원문과 다시 대조했다(8.1절). 8~11절의 "확인하지 못함"은 "미확인"과 같은 뜻이다.
- **hbstudio를 말하는 문장.** "hbstudio 쪽"으로 시작하는 문단과 표의 hbstudio 칸처럼 hbstudio를 말하는 문장은 현재 문서를 요약한 것이다. 근거가 되는 문서와 절을 함께 적는다. 이 문서와 그 문서가 다르면 그 문서가 맞다. 예외는 3.4절의 이유 칸이다. 두지 않는 Zed 설정의 이유는 이 문서가 원문이다(`quality-rules.md` 2장). [요구], [출발점], [미정]은 ux.md 0절의 표기다.
- **피벗 전 관측.** 본문의 "피벗 전 관측"은 피벗 전의 ACP 스파이크(옛 작업 번호 T003)에서 Claude와 Codex의 어댑터를 실제로 띄워 본 결과다. 이 문서의 조사와는 별개이고, 그 뒤로 다시 확인하지 않았다.
- **지킨 경계.** GPL 크레이트의 Rust 소스는 열지 않았다. 로컬 체크아웃에서 연 것은 `docs\`, `assets\settings\`, `assets\keymaps\`, `assets\themes\one\`, `assets\fonts\`·`assets\icons\`의 라이선스 파일과 파일 이름 목록, Apache-2.0인 `crates\gpui`·`gpui_windows`·`gpui_platform`·`gpui_macros`뿐이다. 웹 검색이 GPL 소스의 요약을 돌려준 경우가 세 번 있었다. 그 내용은 쓰지 않았다. ACP 어댑터 두 개(claude-agent-acp, codex-acp)는 LICENSE가 Apache-2.0임을 확인한 뒤 동작 확인용으로 소스를 읽었다. 옮긴 코드는 없다. 실제 에이전트와 CLI는 실행하지 않았다. 8~11절을 쓸 때(2026-11-19)는 Zed 문서 사이트의 쪽만 열었다. Zed 저장소의 코드와 키맵 파일, 로컬 체크아웃은 열지 않았다. 그래서 8~10절의 키는 문서 사이트가 적은 것뿐이다(8.1절).

## 요약

1. **모양(가).** One Dark와 One Light의 UI 토큰 값을 v1.28.1 `one.json`에서 전부 읽었고, 검증에서 불일치 0건이었다(2.2절). 라이선스는 MIT이고 저작권자는 "2014 GitHub Inc."다. ux.md 9절의 값 표는 2.2절을 옮긴 것이다(2.3절).
2. **치수(다).** 간격, 요소 높이, 모서리 반경은 공개 자료에 없다. 공개된 원칙은 "1rem = `ui_font_size`(16)"와 4px grid 예시뿐이다. 그래서 hbstudio가 정한다(ux.md 9절).
3. **설정.** Zed의 설정 모델은 사람이 고치는 파일과 설정 화면이 같은 파일을 쓰는 방식이다. hbstudio의 설정은 여덟이다: 에이전트 경로 다섯과 모양 셋(**테마 모드**, **UI 글꼴 크기**, **내용 글꼴 크기**)이다(`quality-rules.md` 2장). 두지 않는 Zed 설정(글꼴 이름, 밀도, dock 위치, 키맵, 에이전트 인자·환경 변수, 도구 권한 정책, MCP 등록)과 이유는 3.4절에 있다.
4. **AI 대화.** Zed가 외부 에이전트를 붙이는 방식은 hbstudio와 뼈대가 같다(ACP, 벤더 CLI 로그인, 에이전트가 주는 `configOptions`로 모델·모드 선택). 크게 다른 점이 둘 있다.
   - Zed는 에이전트가 사용자 파일을 직접 고치고 나중에 검토한다. 체크포인트는 1.27.0에서 없앴다.
   - Zed는 사용자 MCP 서버를 에이전트에 넘기고, 에이전트가 자기 설정의 MCP를 쓰는 것도 정상으로 본다.

   hbstudio에서는 에이전트가 사본을 고치고, 넘기는 MCP 서버는 조회 전용 지식 통로뿐이다(ux.md 8절, 8.1절).
5. **MCP 상속.** ACP 명세에서 `session/new`의 `mcpServers`는 "연결해야 할 목록"이지 허용 목록이 아니다.
   - Claude에는 공개 수단이 있다(`strictMcpConfig`). 어댑터 경로로 넘길 수 있는 구조이지만 실행으로 확인하지 않았다.
   - Codex는 ACP 경로에서 쓸 깔끔한 수단을 찾지 못했다.
   - Copilot은 수단이 일부만 있다(4.5절).

   그래서 hbstudio는 격리를 미검증으로 두고, 실제 에이전트는 알리고 확인한 뒤에만 띄운다(ADR 0022의 5).
6. **에디터, 문서 탭, 명령 팔레트(8~10절).** Zed 문서 사이트는 동작의 이름과 설정의 기본값은 적지만 편집 키는 거의 적지 않는다.
   - 문서에서 확인한 Windows 키는 명령 팔레트(`ctrl-shift-p`), 파일 찾기(`ctrl-p`), 열기(`ctrl-o`), 저장(`ctrl-s`), 찾기(`ctrl-f`), 붙여넣기(`ctrl-v`) 정도다.
   - 캐럿 이동, 줄 옮기기와 복제, 되돌리기, 탭 닫기와 전환의 Windows 키는 확인하지 못했다. 저장 안 된 탭의 표시와 닫을 때의 확인 창의 모양도 문서에 없다(6.1절).

   ux.md의 어느 줄이 어느 항목에 기대는지는 11절에 있다.

## 1. 적용 원칙

### 1.1 따르는 범위

모양, 배치, 키, 상호작용은 Zed를 따른다(D5, ADR 0018의 결정 1). 무엇을 따르고 무엇이 다른지는 아래 문서가 정한다.

| 알고 싶은 것 | 정하는 곳 |
|---|---|
| 화면마다 본보기인 Zed 화면과 hbstudio가 다른 점 | ux.md 2.1절의 대응표. 원문은 설계 10장의 표다 |
| Zed에 본보기가 없는 것 | ux.md 2.2절 |
| 편집기를 어디까지 만드는가 | ADR 0018의 결정 2, ux.md 4절 |
| 설정으로 두는 것 | `quality-rules.md` 2장, ADR 0022의 6. Zed 설정과의 대조는 이 문서 3.4절과 3.5절 |
| AI 대화에서 따르는 것과 다른 것 | ux.md 8절과 8.1절, ADR 0022의 3과 5 |
| 편집기 위젯, 문서 탭, 명령 팔레트가 Zed의 무엇에 기대는가 | 정하는 곳은 ux.md 2.1절과 4절이다. 그 줄마다의 Zed 쪽 근거는 이 문서 11절의 대응 표에 있다 |

다른 문서가 인용하는 이 문서의 절은 아래와 같다(2026-11-19 기준).

| 이 문서의 절 | Zed의 무엇 | 인용하는 곳 |
|---|---|---|
| 2.2절 | One 테마의 토큰 값 | ux.md 9절 |
| 2.4절 | 토큰의 용도, One 테마에 없는 디버거 토큰 | ux.md 7.1절, 9절, 10절 |
| 2.5절 | 색이 겹치는 상태 | ux.md 3절 |
| 2.6절, 6.1절 | 번들 글꼴과 한글 글리프 | ux.md 10절 |
| 2.7절 | 1rem과 4px grid | ux.md 9절 |
| 2.8절 | Windows의 제목 표시줄 | ux.md 1절 |
| 2.10절 | 아이콘 폴더의 구성 | ux.md 9절 |
| 2.11절 | 디버거 키와 문맥 | ux.md 7.1절 |
| 3.2절 | 설정 창 | ux.md 11절 |
| 3.4절 | 두지 않는 Zed 설정과 이유 | `quality-rules.md` 2장 |
| 3.5절 | 설정에서 Zed와 다르게 하는 것 | `quality-rules.md` 2장, ux.md 11절 |
| 4절 | 에이전트 패널과 검토 흐름 | ux.md 8절, 8.1절 |
| 4.1절 | 입력란의 최소 높이 | `hbs_ui.md` |
| 4.5절 | MCP 서버의 상속 | ux.md 8.1절 |
| 키 표(2.11절, 3.2절, 4.1~4.3절) | Windows 기본 키 | 설계 10장, ADR 0018의 결과, ux.md 12절 |
| 8절 | 에디터의 동작, 기본 설정값, 문서가 적은 키 | 아직 없다. 그 화면을 만드는 꾸러미가 읽는다(ux.md 0절, `interfaces.md` 3.2절의 계약 46) |
| 9절 | 탭과 pane | 8절과 같다 |
| 10절 | 명령 팔레트 | 8절과 같다 |
| 11절 | ux.md 4절과 2.1절의 줄마다의 근거 | 8절과 같다 |

### 1.2 라이선스 경계

| 구분 | 무엇 | 조건과 근거 |
|---|---|---|
| (가) | One Dark / One Light 색 값 | MIT, "Copyright (c) 2014 GitHub Inc." (`Z:assets/themes/one/LICENSE:1-3`). `one.json`의 `author`는 "Zed Industries"지만 고지에는 LICENSE의 저작권자를 적는다. hbstudio는 파일을 읽어 들이지 않고 값을 다시 적어 넣는다(ux.md 9절). 이 조건에 맞다 |
| (가) | 아이콘 | upstream Lucide. ISC이고, Feather에서 온 부분은 MIT(Copyright (c) 2013-present Cole Bemis) (https://lucide.dev/license). Zed의 `assets/icons/LICENSES`도 Lucide ISC와 Feather MIT를 적는다. 하지만 그 폴더에는 Zed 전용 그림과 벤더 로고가 섞여 있어 쓰지 않는다(2.10절) |
| (가) | 설정 이름, 기본값, 키 배치, 선택지 문자열 | 사실로서 참고한다. `default.json`과 키맵 파일의 주석 원문은 통째로 옮기지 않는다(그 파일들의 별도 라이선스는 미확인) |
| (가) | ACP 명세의 메서드·필드·값 이름 | ACP 명세와 레지스트리 저장소는 Apache-2.0 (https://github.com/agentclientprotocol/registry) |
| (가) | gpui 예제와 API | Apache-2.0. 고쳐 쓰면 `quality-rules.md` LC-3대로 출처를 남긴다 |
| (가)이지만 보류 | IBM Plex Sans, Lilex | 둘 다 SIL OFL 1.1, Plex는 Reserved Font Name (`Z:assets/fonts/ibm-plex-sans/license.txt:1-3`, `Z:assets/fonts/lilex/OFL.txt:1-3`). OFL은 허용 라이선스 목록 밖이라 보류다(`dependencies.md` 5장, ADR 0018의 결정 4). 한글 글리프는 없다고 추정한다(2.6절, 확인 필요) |
| (나) | 위젯 전부, 설정 화면, AI 패널, 권한 카드, 변경 검토 | 공개된 모양과 동작만 보고 직접 만든다 |
| (다) | 요소 높이·패딩·반경·그림자, 컴포넌트별 상태 표현의 세부, `ui_density`의 배율, 화면 문구, One 테마에 없는 토큰(indent guide, debugger)의 값 | GPL인 `crates/ui`·`theme`에만 있다. 우리가 정한다(ux.md 9절, 10절) |

### 1.3 Zed와 hbstudio 규칙이 부딪칠 때

hbstudio의 규칙이 앞선다(ADR 0018의 결정 5, ux.md 0절). 규칙의 ID는 `quality-rules.md`의 것이다. 조사에서 확인한 충돌은 다음과 같다.

| Zed의 동작 | hbstudio 규칙 | 근거 |
|---|---|---|
| 잘못된 설정값을 조용히 보정한다: `auto_compact.threshold`는 90%로, 사이드바 폭은 200–800으로 clamp | 오류나 빈 값을 조용히 기본값으로 바꾸지 않는다(FB-1, ER-4). 설정에서는 3.5절대로 한다 | `Z:docs/src/ai/agent-settings.md:83`, `Z:docs/src/reference/all-settings.md:178` |
| 에이전트가 프로젝트 파일을 직접 고치고, 사용자가 나중에 Keep/Reject한다 | 에이전트는 사본에서만 일한다. 사용자가 수락한 부분만 문서에 반영한다(ADR 0022의 3, ux.md 8절) | `Z:docs/src/ai/agent-panel.md:117-126` |
| Zed의 MCP 서버를 외부 에이전트에 넘기고, 에이전트가 자기 설정의 MCP를 읽는 것도 정상으로 본다 | 지식은 조회 전용 통로로만 준다. 에이전트에 넘기는 MCP 서버는 그것뿐이다(ADR 0022의 3, ux.md 8.1절) | `Z:docs/src/ai/mcp.md`, `Z:docs/src/ai/external-agents.md:134-135, 196-200` |
| 선택기에서 고른 것(모델, 테마, 도구 "Always")을 설정 파일에 쓴다 | 마지막 에이전트와 에이전트별 마지막 모델·모드는 설정이 아니라 UI 상태다(ST-1). "항상" 선택지는 이유와 함께 꺼 둔다(ux.md 8.1절) | `Z:docs/src/themes.md:14`, `Z:docs/src/ai/agent-settings.md:182-186`, `Z:docs/src/ai/tool-permissions.md:188` |
| `assets/icons`에 Lucide와 Zed 전용 그림, 벤더 로고가 섞여 있다 | 아이콘은 upstream Lucide 원본에서 가져온다(LC-4) | `Z:assets/icons/LICENSES`, 파일 이름 목록 |

## 2. Appearance 기준

### 2.1 테마 파일

- `one.json`은 `$schema: https://zed.dev/schema/themes/v0.2.0.json`, `name: "One"`, `themes[]` 두 개로 되어 있다. 두 테마는 One Dark(`appearance: "dark"`, `:7-8`)와 One Light(`appearance: "light"`, `:426-427`)다 (`Z:assets/themes/one/one.json:2-8`).
- 각 테마의 `style`은 점으로 구분한 평면 키다. UI 키는 Dark 139개, Light 137개다(Light에는 `version_control.conflict_marker.*`가 없다). 그 밖에 `players[8]`(`cursor`, `background`, `selection`)와 `syntax`(46키)가 있다.
- 색은 대부분 `#rrggbbaa`다. 줄 번호 계열 네 개는 6자리다.
- 테마 schema(https://zed.dev/schema/themes/v0.2.0.json)에는 각 토큰의 용도 설명이 있다. 2.4절의 대응표는 이 설명을 근거로 삼았다. schema 파일의 라이선스는 미확인이다. 설명은 인용만 하고 옮겨 적지 않는다.

### 2.2 UI 토큰 값 (가, MIT)

출처는 `Z:assets/themes/one/one.json`이다. 괄호 안은 줄 번호(Dark / Light)다. 검증 에이전트가 파일을 다시 읽어 표의 모든 칸을 대조했고 불일치는 0건이었다(6.2절). `ff`(불투명) 접미는 생략했다.

| 토큰 | One Dark | One Light |
|---|---|---|
| background | #3b414d (18) | #dcdcdd (437) |
| surface.background | #2f343e (17) | #ebebec (436) |
| elevated_surface.background | #2f343e (16) | #ebebec (435) |
| panel.background | #2f343e (49) | #ebebec (468) |
| panel.focused_border, pane.focused_border | null | null |
| title_bar.background | #3b414d (41) | #dcdcdd (460) |
| title_bar.inactive_background | #2e343e (42) | #ebebec (461) |
| status_bar.background | #3b414d (40) | #dcdcdd (459) |
| toolbar.background | #282c33 (43) | #fafafa (462) |
| tab_bar.background | #2f343e (44) | #ebebec (463) |
| tab.inactive_background | #2f343e (45) | #ebebec (464) |
| tab.active_background | #282c33 (46) | #fafafa (465) |
| editor.background | #282c33 (58) | #fafafa (477) |
| editor.foreground | #acb2be (57) | #242529 (476) |
| editor.gutter.background | #282c33 (59) | #fafafa (478) |
| editor.subheader.background | #2f343e (60) | #ebebec (479) |
| editor.active_line.background | #2f343ebf (61) | #ebebecbf (480) |
| editor.highlighted_line.background | #2f343e (62) | #ebebec (481) |
| editor.line_number / active_line_number / hover_line_number | #4e5a5f / #d0d4da / #acb0b4 (63-65) | #b4b4bb / #44454b / #61616b (482-484) |
| element.background / hover / active / selected / disabled | #2e343e / #363c46 / #454a56 / #454a56 / #2e343e (19-23) | #ebebec / #dfdfe0 / #cacaca / #cacaca / #ebebec (438-442) |
| ghost_element.background / hover / active / selected / disabled | #00000000 / #363c46 / #454a56 / #454a56 / #2e343e (25-29) | #00000000 / #dfdfe0 / #cacaca / #cacaca / #ebebec (444-448) |
| drop_target.background | #83899480 (24) | #7e808780 (443) |
| border / .variant / .focused / .selected / .transparent / .disabled | #464b57 / #363c46 / #47679e / #293b5b / #00000000 / #414754 (10-15) | #c9c9ca / #dfdfe0 / #7d82e8 / #cbcdf6 / #00000000 / #d3d3d4 (429-434) |
| text / .muted / .placeholder / .disabled / .accent | #dce0e5 / #a9afbc / #878a98 / #878a98 / #74ade8 (30-34) | #242529 / #58585a / #7e8086 / #7e8086 / #5c78e2 (449-453) |
| icon / .muted / .disabled / .placeholder / .accent | #dce0e5 / #a9afbc / #878a98 / #a9afbc / #74ade8 (35-39) | #242529 / #58585a / #7e8086 / #58585a / #5c78e2 (454-458) |
| link_text.hover | #74ade8 (99) | #5c78e2 (518) |
| scrollbar.thumb.background / .hover_background / .border | #c8ccd44c / #363c46 / #363c46 (52-54) | #383a414c / #dfdfe0 / #dfdfe0 (471-473) |
| scrollbar.track.background / .border | #00000000 / #2e333c (55-56) | #00000000 / #eeeeee (474-475) |
| search.match_background | #74ade866 (47) | #5c79e266 (466) |
| search.active_match_background | #e8af7466 (48) | #d0a92366 (467) |
| error (값 / .background / .border) | #d07277 / #d072771a / #4c2b2c (116-118) | #d36151 / #fbdfd9 / #f6c6bd (533-535) |
| warning | #dec184 / #dec1841a / #5d4c2f (146-148) | #a48819 / #faf2e6 / #f4e7d1 (563-565) |
| success | #a1c181 / #a1c1811a / #38482f (140-142) | #669f59 / #dfeadb / #c8dcc1 (557-559) |
| info | #74ade8 / #74ade81a / #293b5b (128-130) | #5c78e2 / #e2e2fa / #cbcdf6 (545-547) |
| hint | #788ca6 / #5a6f891a / #293b5b (122-124) | #7274a7 / #e2e2fa / #cbcdf6 (539-541) |
| predictive | #5a6a87 / #5a6a871a / #38482f (134-136) | #9b9ec6 / #dfeadb / #c8dcc1 (551-553) |
| unreachable | #a9afbc / #8389941a / #464b57 (143-145) | #58585a / #dcdcdd / #c9c9ca (560-562) |
| conflict | #dec184 / #dec1841a / #5d4c2f (107-109) | #a48819 / #faf2e6 / #f4e7d1 (524-526) |
| created | #a1c181 / #a1c1811a / #38482f (110-112) | #669f59 / #dfeadb / #c8dcc1 (527-529) |
| modified | #dec184 / #dec1841a / #5d4c2f (131-133) | #a48819 / #faf2e6 / #f4e7d1 (548-550) |
| deleted | #d07277 / #d072771a / #4c2b2c (113-115) | #d36151 / #fbdfd9 / #f6c6bd (530-532) |
| renamed | #74ade8 / #74ade81a / #293b5b (137-139) | #5c78e2 / #e2e2fa / #cbcdf6 (554-556) |
| hidden | #878a98 / #696b771a / #414754 (119-121) | #7e8086 / #dcdcdd / #d3d3d4 (536-538) |
| ignored | #878a98 / #696b771a / #464b57 (125-127) | #7e8086 / #dcdcdd / #c9c9ca (542-544) |
| version_control.added / modified / deleted | #27a657 / #d3b020 / #e06c76 (100, 101, 104) | 같음 (519, 520, 523) |
| version_control.word_added / word_deleted | #2EA04859 / #78081BCC (102-103) | #2EA04859 / #F85149CC (521-522) |
| version_control.conflict_marker.ours / theirs | #a1c1811a / #74ade81a (105-106) | 없음 |
| players[0] cursor / background / selection | #74ade8 / #74ade8 / #74ade83d (151-153) | #5c78e2 / #5c78e2 / #5c78e23d (568-570) |
| editor.indent_guide(_active), pane_group.border, debugger.accent, editor.debugger_active_line.background | 없음 | 없음 |

### 2.3 ux.md 9절과의 관계

- ux.md 9절의 "One Dark / One Light 토큰 값" 표는 2.2절을 옮긴 것이다. 행, 값, 줄 번호가 같다.
- 키트의 테마 시험(`crates/hbs_ui/src/theme.rs`)이 읽는 것은 ux.md의 표다. 이 문서의 표가 아니다(ux.md 9절).

표에서 알아 둘 토큰 이름:

- `ghost_element.*`는 바탕이 투명하고 hover부터는 `element.*`와 값이 같다.
- `icon.placeholder`는 `text.placeholder`와 값이 다르다.
- 글자 선택과 커서는 최상위 토큰이 아니라 `players[0].selection`, `players[0].cursor`다.
- 스크롤바 토큰은 `scrollbar.thumb.*`(background, hover_background, border)와 `scrollbar.track.*`(background, border)다.
- 검색 일치는 `search.match_background`와 `search.active_match_background` 둘이다.
- `title_bar.inactive_background`는 비활성 창의 제목 표시줄이다.
- 상태 토큰은 값, `.background`, `.border` 셋이다.

### 2.4 토큰의 용도

토큰의 용도는 테마 schema의 설명을 따른다. 어느 토큰을 hbstudio의 어느 화면 요소에 쓰는지는 ux.md 9절의 "토큰 대응" 표가 정한다. 아래는 그 표의 근거가 되는 Zed 쪽 사실이다.

| 토큰 | 용도 | 근거 |
|---|---|---|
| `background` | 앱 바탕과 빈 패널·창 | schema: background = "app background and blank panels or windows". One에서 `title_bar.background`, `status_bar.background`와 같은 값 |
| `surface.background` | 패널이나 탭처럼 바닥에 붙은 표면 | schema: surface = "grounded surfaces like a panel or tab". One에서 `panel.background`, `tab_bar.background`, `tab.inactive_background`와 같은 값 |
| `editor.background`, `tab.active_background`, `toolbar.background` | 주 내용 영역의 바탕 | Zed에서 이 셋은 같은 값이고 주 내용 영역의 바탕이다 |
| `editor.active_line.background`, `editor.line_number`, `editor.active_line_number`, `editor.hover_line_number` | 버퍼의 활성 줄과 줄 번호 | 토큰 이름 |
| `elevated_surface.background` | 떠 있는 표면: 컨텍스트 메뉴, 팝업, 대화상자 | schema: "elevated surfaces, like a context menu, popup, or dialog" |
| `element.*` | 놓인 표면과 바탕이 다른 요소 | schema: element는 놓인 표면과 바탕이 다르다 |
| `ghost_element.*` | 놓인 표면과 바탕이 같은 요소 | schema: ghost_element는 놓인 표면과 바탕이 같다 |
| `border.focused` | 키보드 포커스 | schema: "like keyboard focused list item" |
| `border.selected`, `text.accent` | 선택된 것과 강조 | schema |
| `*.disabled`(element, ghost_element, text, icon, border) | 비활성 | schema |
| `border.variant` | 두 영역 사이의 구분선 | schema: "a visual divider between two sections" |
| `error`, `warning`, `success`, `info`, `hint` | 상태 색. 각각 `.background`와 `.border`가 있다 | 토큰 이름 |
| `created`, `modified`, `deleted` | 추가, 수정, 삭제. 각각 `.background`와 `.border`가 있다 | 토큰 이름. 색이 상태 색과 겹친다(2.5절) |
| `debugger.accent`, `editor.debugger_active_line.background` | 디버거의 현재 위치와 breakpoint 표시 | Zed 문서는 테마 옵션으로 든다(`Z:docs/src/debugger.md:376-381`). 그러나 One 테마와 schema v0.2.0에는 없다 |

- One 테마에 없는 디버거 토큰의 값은 우리가 정한다. 아직 정하지 않았다(ux.md 7.1절, 10절).
- gpui에는 스크롤바 위젯이 없다(2.9절). 키트가 `scrollbar.*` 토큰으로 직접 그린다(ux.md 9절).

### 2.5 색이 겹치는 상태

One Dark에서는 여러 상태가 같은 색을 쓴다.
- warning = modified = conflict = #dec184
- error = deleted = #d07277
- info = renamed = `text.accent` = #74ade8
- success = created = #a1c181
- hidden = ignored = `text.placeholder` = #878a98

One Light도 같은 묶음이다. 따라서 Zed 색을 그대로 쓰면 색만으로는 상태를 구분할 수 없다.

**hbstudio 쪽.** (ux.md 3절)

- 모든 상태 라벨은 아이콘 + 문구를 갖는다. 색만으로 상태를 구분하지 않는다.
- success 토큰은 판정 "통과"에 쓴다. Zed의 `created`(추가) 색은 success와 같은 값이다.
- 변경 비교의 "추가"에는 `created` 색을 쓸 수 있다. 판정은 항상 아이콘 + 문구로 구분한다. 추가된 줄의 색은 검사나 실행의 성공을 뜻하지 않는다(ADR 0018의 결과).

### 2.6 글자

**기본값** (`Z:assets/settings/default.json:28-79`)

| 대상 | 기본값 |
|---|---|
| UI 글자 | `ui_font_family` ".ZedSans" = IBM Plex Sans, `ui_font_size` 16, `ui_font_weight` 400 |
| 내용 글자 | `buffer_font_family` ".ZedMono" = Lilex, `buffer_font_size` 15, `buffer_font_weight` 400 |
| 줄 높이 | `buffer_line_height`: "comfortable" = 1.618, "standard" = 1.3, `{custom}` |
| AI 패널 | `agent_ui_font_size`는 null(UI 글꼴을 따름), `agent_buffer_font_size` 12 |

- 별칭 ".ZedSans"와 ".ZedMono"가 실제 글꼴로 바뀌는 곳은 Apache-2.0인 gpui다(`Z:crates/gpui/src/text_system.rs:1268-1269`).
- 크기는 정수 6–100이다(`Z:docs/src/reference/all-settings.md:691, 7501`).

**Zed는 글자 역할을 둘로 나눈다.** UI 글자(chrome)와 내용 글자(buffer)다. 내용 영역이 여럿이면 영역마다 키를 따로 둔다: AI 패널(`agent_buffer_font_*`), Markdown 미리보기, git commit(`Z:assets/settings/default.json:72-84`).

**hbstudio 쪽.** UI 글꼴 크기와 내용 글꼴 크기를 따로 둔다. 기본값은 Zed와 같은 16과 15다. 내용 글자의 대상은 문서 편집기와 폼의 값 칸이다(ux.md 9절, `quality-rules.md` 2장). 글꼴 이름 설정은 없고 키트의 글꼴은 코드 상수다. 한글 글리프가 있는 글꼴 조합은 아직 정하지 않았다(ux.md 9절, 10절).

**글리프 fallback**
- 사용자 fallback 목록은 플랫폼 기본 fallback과 합쳐지고, macOS와 Windows에서만 동작한다(`Z:assets/settings/default.json:32-33, 60-61`, `Z:docs/src/reference/all-settings.md:666-671`).
- Windows의 gpui는 지정한 목록 뒤에 시스템 fallback을 붙인다. 목록이 없으면 DirectWrite의 기본 시스템 fallback을 쓴다(`Z:crates/gpui_windows/src/direct_write.rs:451-452, 628-630`. Apache-2.0).
- 따라서 한글 글리프가 없는 글꼴을 써도 시스템 fallback이 한글을 그릴 가능성이 높다. 어떤 글꼴이 골라지는지와 섞인 줄의 높이는 미확인이다.

**한글.** IBM Plex Sans의 한글판은 별도 패밀리(IBM Plex Sans KR)다. 번들된 IBM Plex Sans에는 한글이 없다고 추정하지만 글꼴 파일은 검사하지 않았다(확인 필요). 번들 IBM Plex Sans에는 Bold 파일이 없다(Regular, Italic, SemiBold, SemiBoldItalic).

**Windows 렌더링**
- 글자는 DirectWrite로 그린다(https://zed.dev/blog/zed-for-windows-is-here).
- `.SystemUIFont`는 시스템 아이콘 제목 글꼴을 쓴다. 이 경로에는 Segoe UI fallback이 있다(`Z:crates/gpui_windows/src/direct_write.rs:2015-2036`).

### 2.7 간격과 밀도

- v1.28.1의 `default.json`과 `docs/src`에는 `ui_density` 설정이 없다.
- 2024년 PR #11260이 테스트용 `unstable.ui_density`를 넣었다. 설명은 "Don't expect this to work well, or at all right now."다(https://github.com/zed-industries/zed/pull/11260). 지금도 동작하는지와 배율은 GPL 코드에만 있다(다).
- 공개된 원칙은 두 가지다. 1rem을 `ui_font_size`(기본 16)로 취급한다. 크기는 "4-based grids"로 나뉜다. 패딩·반경 4px, 글자 12/16px은 규칙이 아니라 예시다(https://zed.dev/blog/zed-weekly-27, 2023-11-24).
- 설정으로 드러난 치수는 다음과 같다.

  | 치수 | 값 | 출처 |
  |---|---|---|
  | `project_panel.indent_size` | 20px | `Z:assets/settings/default.json:907` |
  | 에디터 `indent_guides.line_width` | 1px | `:774` |
  | AI 패널 `max_content_width` | 850 | `:1210` |
  | `hover_popover_delay`, `hover_popover_hiding_delay` | 300ms | `Z:docs/src/reference/all-settings.md:3659-3687` |
  | 프로젝트 패널 제목 툴팁 지연 | 1500ms | `:6655` |

- **hbstudio 쪽.** 간격, 요소 높이, 모서리 반경은 우리가 정한다. [출발점]은 4px의 배수, 모서리 4px, 테두리 1px다. Zed처럼 간격과 요소 크기가 UI 글꼴 크기에 비례해서, 글꼴 크기를 바꾸면 화면 전체가 함께 커진다(ux.md 9절).

### 2.8 창의 구성

**제목 표시줄 (Windows)**
- Zed는 Windows에서 사용자 정의 제목 표시줄을 쓴다.
- 앱 메뉴가 제목 표시줄에 있고, 1.23.2부터 클릭해야 열린다(https://zed.dev/releases/stable/1.23.2). F10은 `app_menu::OpenApplicationMenu`다(`Z:assets/keymaps/default-windows.json:662`).
- `title_bar.show_menus`의 기본값은 false다(`Z:assets/settings/default.json:638`). 펼친 메뉴 막대는 기본으로 보이지 않는다는 뜻이다.
- 제목 표시줄 맨 왼쪽에는 project picker가 있고 그 오른쪽에 worktree picker가 있다(`Z:docs/src/ai/parallel-agents.md:79, 86`). 사용자 메뉴에는 Settings, Keymap, Themes, Panel Layout이 있다.
- 창 버튼(최소화·최대화·닫기)의 위치와 모양은 공개 문서에 없다(미확인).
- gpui는 Windows에서 사용자 정의 제목 표시줄(`TitlebarOptions.appears_transparent`, "macOS and Windows only")과 창 버튼 영역 판정(`window_control_area`: Drag, Close, Max, Min → HTCAPTION 등)을 제공한다(`Z:crates/gpui/src/platform.rs:2825-2831`, `Z:crates/gpui/src/window.rs:750-761`, `Z:crates/gpui_windows/src/events.rs:971-988`).

**dock과 패널**
- dock은 left, right, bottom 셋이다. 상태 표시줄에 패널마다 아이콘 버튼이 있다. 버튼 표시 여부는 각 패널의 `button` 키로 정한다(`Z:docs/src/visual-customization.md:127-136`).
- 패널 아이콘을 오른쪽 클릭하면 패널을 다른 dock으로 옮길 수 있다(`Z:docs/src/ai/parallel-agents.md:12`).
- 상태 표시줄 안에서 버튼이 어떻게 배치되는지는 미확인이다.

**패널 기본값** (`Z:assets/settings/default.json`)

| 패널 | dock | 크기 | 줄 |
|---|---|---|---|
| project_panel | right | 240, starts_open true | 888-913 |
| outline_panel | right | 300 | 1016-1018 |
| git_panel | right | 360 | 1090-1092 |
| agent | left | flexible true(비례 폭). 640 / 320은 flexible이 false일 때 | 1179-1203 |
| terminal | bottom | flexible, 640 / 320 | 2069-2081 |
| debugger | bottom | 300 / 300 | 3006-3008 |

문서끼리 다른 곳이 있다.
- `visual-customization.md`의 예시는 agent right, git left, outline left다(`:535, 599, 619`).
- `git.md:44`는 git panel이 left라고 적는다.

기본값은 `default.json`을 따른다.

**hbstudio 쪽.**

- 제목 표시줄은 앱이 그린다. 창 버튼은 gpui의 창 버튼 영역 판정을 쓴다(ux.md 1절의 [출발점]).
- 영역은 다섯이고 고정이다. 패널을 다른 영역으로 옮기는 기능과 그 설정은 없다(ux.md 1절, `interfaces.md` 4.4, ST-3).
- 패널 열기·닫기 버튼은 Zed처럼 상태 표시줄에 둔다(ux.md 1절의 [출발점]).
- 패널 크기와 열림은 설정이 아니라 자동 저장되는 UI 상태다(ux.md 1절, ST-1).

### 2.9 구성 요소의 상태와 gpui가 주는 것

- **상태 단계.** element와 ghost_element는 `background / hover / active / selected / disabled` 다섯 단계다. 테두리는 용도별로 `focused / selected / transparent / disabled / variant`가 있다. `border.transparent`는 "placeholder borders when an element gains a border on state change", 즉 상태가 바뀔 때 테두리가 생겨도 크기가 흔들리지 않게 미리 두는 테두리다(schema).
- **로딩 표시.** Zed는 스피너와 깜빡이는 라벨을 쓴다. `reduce_motion`이 이 둘을 정지 상태로 그린다(`Z:assets/settings/default.json:324-332`).
- **(다)** 버튼·입력란·선택 상자·토글·체크·툴팁·컨텍스트 메뉴·토스트·배지·모달의 모양, 그림자, 크기는 공개 자료에 없다.
- **gpui 원시 기능(Apache-2.0).** 위젯 키트가 아니라 원시 기능 목록이다.

  | 기능 | 이름 | 예제 |
  |---|---|---|
  | 모서리·테두리·그림자 | `rounded_*`, `border_*`, `shadow_*` | `shadow.rs` |
  | 상태 스타일 | `hover`, `active`, `focus`, `focus_visible`, `group_hover`, `tab_index`, `tab_stop` | `focus_visible.rs`, `tab_stop.rs` |
  | 툴팁 | `tooltip`, `hoverable_tooltip` | 없음 |
  | 떠 있는 층 | `deferred`, `anchored` | `popover.rs`, `anchor.rs` |
  | 가상 목록 | `uniform_list`, `list` | `data_table.rs`(표 형태) |
  | 스크롤 | `overflow_*_scroll` | |
  | 텍스트 | `truncate`, `text_ellipsis`, `line_clamp` | |
  | 창 | 밝기 모드 관찰(`window.appearance()`, `observe_window_appearance`), Mica 배경, OS 알림 | `system_notifications.rs` |

  **스크롤바 위젯은 없다.** 레이아웃용 `scrollbar_width`와 목록의 보조 함수만 있다. `data_table.rs`와 `list_example.rs`는 div로 직접 그린다.

### 2.10 아이콘

- Zed의 `assets/icons`에는 최상위에 SVG가 299개 있다. 하위 폴더(`file_icons/` 96개, `knockouts/` 6개)를 더하면 401개다(2026-11-17 독립 점검에서 파일 이름으로 셈).
  - 약 113개는 이름이 Lucide와 같다(`_`를 `-`로 바꾸면). 일부는 Lucide의 옛 이름이다.
  - 약 30개는 대응하는 그림이 있지만 이름이 다르다(예: `close`=x, `warning`=triangle-alert).
  - 나머지는 Zed 전용 그림과 벤더 로고다: `ai_*` 20개, `copilot*`, `github`, `zed_*`, `editor_*`, `file_icons/`의 언어 로고.

  셈은 파일 이름으로만 했다(확인 필요).
- Zed가 Lucide를 쓴다는 공개 근거는 `LICENSES` 파일뿐이다. 아이콘 설계 지침은 GPL 크레이트(`crates/icons/README.md`)에 있어 열지 않았다.
- 고지문에는 실제로 가져온 Lucide 릴리스의 LICENSE 원문을 옮긴다. Lucide 쪽 저작권 줄은 시점마다 다르다: Zed의 `LICENSES`는 "Lucide Contributors 2022", https://lucide.dev/license 는 "Lucide Icons and Contributors"다(2026-11-17 확인). Feather 유래분의 MIT 줄("Copyright (c) 2013-present Cole Bemis")은 같다.
- Lucide 기준: 기본 24×24, stroke 2px, 둥근 cap·join, 최소 1px 여백, 요소 간격 2px(https://lucide.dev/guide/basics/sizing, https://lucide.dev/guide/basics/stroke-width, https://lucide.dev/guide/design/icon-design-guide).
- Zed가 아이콘을 몇 px로 그리는지는 GPL 코드에 있다(다).
- 디버거 아이콘 이름: `debug_continue`, `debug_pause`, `debug_step_over`, `debug_step_into`, `debug_step_out`, `debug_breakpoint`, `debug_disabled_breakpoint`, `debug_log_breakpoint`, `debug_ignore_breakpoints`, `debug_detach`. 그림은 가져오지 않고 같은 뜻의 Lucide 그림을 고르는 참고로만 쓴다.
- **hbstudio 쪽.** 아이콘은 upstream Lucide 원본에서 가져온다. Zed의 아이콘 폴더에서 복사하지 않는다. 고지문에 Lucide의 ISC와 Feather 유래분의 MIT(Cole Bemis)를 함께 넣는다(ux.md 9절, `quality-rules.md` LC-4, ADR 0018의 결정 4).

### 2.11 디버거

**화면** (`Z:docs/src/debugger.md`, https://zed.dev/blog/debugger)
- 디버그 패널은 기본 bottom이고 300×300이다.
- 패널 오른쪽 위의 "+" 버튼이 새 세션 대화상자를 연다.
- breakpoint
  - 줄 번호 옆 gutter를 클릭해 건다.
  - 아이콘을 오른쪽 클릭하면 로그·조건·hit count·비활성을 고른다(`:150-159`).
  - 일부 디버그 어댑터는 breakpoint를 검증하고, hit할 수 없다고 판정된 breakpoint를 더 눈에 띄게 보인다(`:160-161`).
- 블로그가 드는 하위 영역은 threads, variables, breakpoints, call stack이다. 탭은 끌어서 재배치한다. console은 glossary의 TODO 항목에만 나온다(확인 필요).
- 도구 막대 버튼의 구성과 순서는 미확인이다.

**키 (Windows)** (`Z:assets/keymaps/default-windows.json`)

| 키 | 동작 | 문맥(언제 동작하는가) | 줄 |
|---|---|---|---|
| F4 | `debugger::Start` | 항상 | 35 |
| F5 | `debugger::Continue` | 정지 중에만. 실행 중(정지 아님)에는 아무것도 하지 않는다. 세션이 실행 중도 정지 중도 아니면 `debugger::Rerun` | 728, 740, 747 |
| F6 | `debugger::Pause` | 세션 중에만. 그 밖에는 `workspace::FocusNextPart` | 642, 1170-1173 |
| F9 | `editor::ToggleBreakpoint` | 편집 영역 | 58, 123 |
| Shift-F9 | `editor::EditLogBreakpoint` | 편집 영역 | 124 |
| F10 | `debugger::StepOver` | 정지 중에만. 그 밖에는 앱 메뉴 | 662, 748 |
| F11 | `debugger::StepInto` | 정지 중에만(Ctrl-F11도). 그 밖에는 전체 화면 | 647, 749-750 |
| Shift-F11 | `debugger::StepOut` | 정지 중에만 | 751 |
| Shift-F5 | `debugger::Stop` | 세션 중에만 | 1174 |
| Ctrl-Shift-F5 | `debugger::RerunSession` | 세션 중 | 1175 |

- `debugger::Restart` 바인딩은 없다.
- breakpoint 목록 안에서: Space로 켜고 끄고, Backspace로 지운다(`:1205-1208`).
- 변수 목록 안에서: Enter로 편집하고, Alt-Enter로 watch에 넣는다(`:1191-1198`).

**ux.md 7.1절과의 대조.** 키 배치는 같다(ux.md 7.1절의 [요구]). 문맥은 아래와 같다.

| 문맥 | Zed | ux.md 7.1절 |
|---|---|---|
| step 키가 동작하는 때 | 정지 중에만 동작한다 | 같다. 진행 중에는 step을 보내지 않는다 |
| 세션 밖의 F4, F5 | F4가 시작이고, F5는 마지막 세션 다시 실행(Rerun)이다 | F4는 실행 시작(실행 설정 화면)이다. 세션 밖의 F5는 [미정]이다(10절) |
| 세션 밖의 F6, F11 | 각각 다음 영역 포커스, 전체 화면이다 | [미정]이다(10절) |
| 세션 밖의 F10 | 앱 메뉴다 | 다르다. F10은 디버거 키로 예약되어 세션 밖에서도 앱 메뉴에 쓰지 않는다. 앱 메뉴는 Ctrl+Alt+M이다 |

## 3. 설정 기준

### 3.1 Zed의 설정 모델

**층과 우선순위**
- 기본값(`default.json`, 읽기 전용으로 열림) → 사용자 설정 → 프로젝트 설정(`.zed/settings.json`) 순이다. 뒤가 앞을 덮고, 객체 설정은 속성 단위로 합쳐진다(`Z:docs/src/configuring-zed.md:43-70`).
- 사용자 설정 안에는 release channel 블록(`stable`/`preview`/`nightly`)과 OS 블록이 있다. 덮는 순서는 최상위 → channel → OS다(`Z:docs/src/reference/all-settings.md:7559-7585`, `Z:docs/src/configuring-zed.md:76-100`).
- 이름 붙인 설정 묶음(`profiles`)도 있다.

**파일**
- `//` 주석이 있는 JSON이다. 첫 키는 `"$schema": "zed://schemas/settings"`이고, 앱이 schema를 만들어 자동완성을 준다(`Z:docs/src/configuring-zed.md:37`, `Z:assets/settings/default.json:2`).
- 처음 만드는 사용자 파일에는 주석 머리말과 `ui_font_size`, `buffer_font_size`, `theme`만 들어 있다(`Z:assets/settings/initial_user_settings.json`).

**Windows 위치.** 사람이 고치는 파일은 Roaming에, 데이터와 상태는 Local에 둔다(`Z:docs/src/configuring-zed.md:35`, `Z:docs/src/key-bindings.md:45`, `Z:docs/src/themes.md:116`, `Z:docs/src/reference/cli.md:123-127`, `Z:docs/src/troubleshooting.md:66-77`).

| 대상 | 위치 |
|---|---|
| 설정, 키맵, 테마 | `%APPDATA%\Zed\` |
| 데이터(DB, 확장, 로그) | `%LOCALAPPDATA%\Zed\` |
| API 키 | settings.json이 아닌 시스템 keychain(`Z:docs/src/ai/use-api-access.md:44`) |

**반영.** 설정 화면에서 바꾸면 파일에 자동 저장된다(`Z:docs/src/configuring-zed.md:21`). 밖에서 파일을 고쳐도 재시작이 필요 없다(`Z:docs/src/ai/external-agents.md:99`).

**오류**
- 파싱에 실패하면 시작할 때를 포함해 UI 알림을 띄운다(PR #18122, #23817).
- 설정 화면에는 "the settings file you are actively editing is in a broken or invalid state" 경고 배너가 있다(v0.210.4 릴리스 노트).
- 낡은 키는 메모리 안에서 이주해 읽고, 낡은 키가 있을 때만 이주 배너를 띄운다(PR #24621).
- 모르는 키를 어떻게 다루는지는 미확인이다.
- 반대로 개별 값을 조용히 보정하는 곳도 있다(1.3절).

### 3.2 설정 화면과 키맵 편집기

**Settings Editor** (https://zed.dev/blog/settings-ui, 2025-12-12)
- 모양
  - 별도 창이고, 왼쪽에 범주 트리, 오른쪽에 컨트롤이 있다.
  - 검색 칸에 치면 맞는 설정이 설명·컨트롤과 함께 나온다(`Z:docs/src/configuring-zed.md:21`).
  - 컨트롤 종류는 toggle, dropdown, text field, +/- stepper가 있는 숫자 칸, 각 글꼴로 미리 보여 주는 글꼴 선택기다(릴리스 노트).
- 만든 이유: "it's impossible to make new settings discoverable with a simple JSON file". 파일은 계속 남는다: "the settings.json file will always remain there".
- 화면에 아직 없는 설정은 JSON으로만 고친다(`Z:docs/src/configuring-zed.md:23`).
- 기본값으로 되돌리기가 있다(PR #59395). 위치와 모양, 바뀐 항목 표시는 미확인이다.
- 키

  | 키 | 동작 | 출처 |
  |---|---|---|
  | `ctrl-,` | 설정 창 | `Z:assets/keymaps/default-windows.json:1536` |
  | `ctrl-alt-,` | 설정 파일 | `:33` |
  | 창 안 `ctrl-f` | 검색 | `:1546` |
  | 창 안 `ctrl-,` | 지금 파일의 JSON 열기 | `:1547` |
  | 창 안 `ctrl-1`~`ctrl-0` | 사용자·프로젝트 파일 전환 | `:1551-1560` |
  | `escape`, `ctrl-w` | 창 닫기 | `:1540-1564` |

**테마 선택**
- `ctrl-k ctrl-t`로 연다. 위아래로 움직이면 바로 미리 보이고, Enter로 설정에 저장한다(`Z:docs/src/themes.md:12-14`).
- 밝기 모드 전환(`theme::ToggleMode`)은 `ctrl-k ctrl-shift-t`이고 `theme.mode`만 바꾼다(`Z:assets/keymaps/default-windows.json:688-689`).

**Keymap Editor** (v0.196.5에서 도입)
- `ctrl-k ctrl-s`로 연다(`:687`).
- 키 입력으로 동작을 검색하고 키를 녹화한다. 충돌 필터(`alt-c`)가 있다.
- 편집 결과는 `keymap.json`에 반영된다(`Z:docs/src/key-bindings.md:34-38`, `Z:assets/keymaps/default-windows.json:1461-1483`).

**hbstudio 쪽.** 설정 화면은 Zed의 설정 창을 기준으로 한다(ADR 0022의 6, ux.md 11절).

- 따르는 것: 왼쪽의 범주와 오른쪽의 항목, 검색 칸(`Ctrl+F`), 컨트롤 종류, `Ctrl+,`로 열고 `Escape`와 `Ctrl+W`로 닫기, 바꾸면 바로 반영하고 저장하기, 깨진 파일과 잘못된 값의 경고 배너, 항목마다의 "기본값으로".
- 따르지 않는 것: 사용자·프로젝트 파일 전환(층이 하나다), 키맵 편집기. 키맵은 고정이다(ux.md 7.1절, `interfaces.md` 4.4).
- Zed와 다르게 하는 것은 3.5절에 있다.

### 3.3 설정과 UI 상태

- **상태로 저장되는 것.** 열린 탭·pane, 파일별 스크롤 위치, 최근 프로젝트는 SQLite DB(`%LOCALAPPDATA%\Zed\db\0-<channel>`)에 있다. 그 파일을 옮기면 "factory" 상태로 돌아간다(`Z:docs/src/troubleshooting.md:66-85`). 창 위치·크기, dock 열림, 스레드 기록이 어디에 저장되는지는 문서에 없다.
- **끌어서 바꾼 패널 폭.** 문서는 설정값을 바꾸면 손으로 바꾼 폭이 있어도 즉시 덮는다고만 적는다(`Z:docs/src/reference/all-settings.md:192`). 손으로 바꾼 폭을 어디에 저장하는지는 적지 않았다(미확인).
- **키보드 글꼴 확대·축소.** `ctrl-=`/`ctrl--`/`ctrl-0`은 `{ "persist": false }` 인자로 묶여 있다(`Z:assets/keymaps/default-windows.json:29-32`). 설정 파일에 쓰지 않는 임시 확대로 보이지만 문서 설명은 없다(확인 필요).
- **설정 파일에 쓰는 UI 동작.** 테마 선택, 모드 전환, 모델 선택(`agent.default_model`), 도구 승인 "Always for …", MCP 서버 추가, 외부 에이전트 추가가 있다.

### 3.4 Zed 설정 가운데 두는 것과 두지 않는 것

hbstudio의 설정은 `quality-rules.md` 2장의 표에 있는 여덟 개뿐이다: 에이전트 경로 다섯과 모양 셋(ADR 0022의 6). 표에 없는 설정은 결함이다(ST-8). 아래는 Zed의 설정마다 hbstudio가 두는지와 그 이유다. "설정 N"은 그 표의 번호다.

| Zed 설정 | Zed 근거 | hbstudio | 이유 |
|---|---|---|---|
| 에이전트 실행 파일 경로 | `agent_servers.<id>.command` (`Z:docs/src/reference/all-settings.md:7124-7151`) | 둔다. 경로는 다섯이다: Claude, Codex의 `node.exe`·진입 파일·CLI, Copilot(설정 2~5, 9) | 레지스트리의 Claude 어댑터 exe는 `CLAUDE_CODE_EXECUTABLE`이 있으면 그것을, 없으면 같은 폴더의 `claude.exe`만 쓰고 없으면 오류다(claude-agent-acp v0.107.2 `src/claude-cli.ts`, `src/binary-entry.ts`). codex-acp는 `node.exe` + entry + `@openai/codex` 패키지이고 `CODEX_PATH`로 CLI를 바꾼다(README). 그래서 Codex는 경로가 셋이다(ADR 0022의 7). Claude와 Copilot의 경로가 어댑터를 가리키는지 CLI를 가리키는지는 [미정]이다(ux.md 10절) |
| 테마 모드 system / light / dark | `theme.mode`, 기본 system (`Z:assets/settings/default.json:5-13`) | 둔다(설정 6) | gpui가 OS 밝기 모드를 알려 준다(`window.appearance()`). system은 OS를 따르고, 바뀌면 재시작 없이 따라간다(ux.md 9절) |
| 테마 선택(One 밖의 테마) | `theme.light`, `theme.dark`, 테마 확장 | 두지 않는다 | 테마가 한 쌍뿐이면 고를 것이 없다(ux.md 9절, ST-3). 여러 테마는 확장 체계를 전제한다 |
| UI 글꼴 크기 | `ui_font_size` 16, 6–100 | 둔다(설정 7) | Zed에서는 1rem = `ui_font_size`라 화면 전체의 크기 조절이 된다. 화면 종류와 무관하게 의미가 있고(가독성, 고해상도), 한글 가독성에 직접 걸린다 |
| 내용 글꼴 크기 | `buffer_font_size` 15, 6–100 | 둔다(설정 8) | Zed는 UI와 내용 글자를 따로 둔다. hbstudio의 내용 글자는 문서 편집기와 폼의 값 칸이다(ux.md 9절) |
| 글꼴 이름 | `ui_font_family`, `buffer_font_family` | 두지 않는다 | 키트의 글꼴은 코드 상수다(ux.md 9절, ST-3). 한글 글리프가 있는 조합은 [미정]이다(ux.md 10절). 사용자가 한글 없는 글꼴을 고르면 fallback에 맡기게 된다 |
| 글꼴 fallback, 굵기, 기능, 줄 높이 | `*_font_fallbacks`, `*_font_weight`, `*_font_features`, `buffer_line_height` | 두지 않는다 | Windows gpui가 시스템 fallback을 붙인다(2.6절). 굵기와 ligature는 코드 글꼴 취향이다. 줄 높이는 키트가 정한다(`hbs_ui.md`) |
| 밀도 | `unstable.ui_density`(미완) | 두지 않는다 | Zed에서도 안정 설정이 아니다(2.7절). 두지 않는 설정으로 ST-3에 적혀 있다 |
| 패널 dock 위치, 기본 폭 | `*.dock`, `*.default_width` | 두지 않는다 | hbstudio의 영역은 고정이다(ux.md 1절, `interfaces.md` 4.4). 끌어서 바꾼 크기는 UI 상태다(ST-1) |
| 제목·상태 표시줄, 탭 막대 표시 | `title_bar.*`, `status_bar.*`, `tab_bar.*` | 두지 않는다 | 항목 대부분이 git·계정·버퍼 전용이다. Zed도 상태 표시줄 숨김이 "major usability problems"를 낳는다고 적는다(`Z:docs/src/reference/all-settings.md:2506`) |
| 키맵 사용자화 | `keymap.json`, `base_keymap` | 두지 않는다 | 키맵은 고정이다(ux.md 7.1절, `interfaces.md` 4.4). base_keymap은 다른 에디터 습관을 옮기려는 것이라 hbstudio에는 동기가 약하다 |
| 에이전트 인자·환경 변수 | `agent_servers.<id>.args`, `env` | 설정으로 두지 않는다 | 자식 프로세스에 넘기는 고정 인자, 환경 변수, 요청의 고정 값은 설정이 아니다. 값마다 출처와 확인한 버전을 붙여 한 곳에 두고 사용자가 바꾸지 않는다(ST-7, ADR 0022의 7). 그 값이 필요한 까닭은 4.5절에 있다 |
| 에이전트 기본 모델·모드 | `default_model`, `agent_servers.<id>.default_mode`, `default_config_options` | 설정이 아니라 UI 상태다 | Zed 문서도 외부 에이전트의 모델은 "Usually owned by the External Agent"라고 적는다. 마지막 에이전트와 에이전트별 마지막 모델·모드는 UI 상태로 기억한다(ST-1) |
| 도구 권한 정책 | `agent.tool_permissions` | 두지 않는다 | hbstudio의 정책은 고정이다. 셸 실행 요청은 기본 거부다(ux.md 8.1절). "항상" 선택지의 뜻은 4.2절에 있다 |
| 알림·소리 | `notify_when_agent_waiting`, `play_sound_when_agent_done` | 두지 않는다. 동작은 고정이다 | Zed 기본값(OS 알림 켬, 소리 끔)이 고정 동작의 [출발점]이다(ux.md 8.1절) |
| MCP 서버 등록 | `context_servers` | 두지 않는다 | 에이전트에 넘기는 MCP 서버는 Studio의 조회 전용 지식 통로뿐이다(ux.md 8.1절, ADR 0022의 3) |
| 움직임 줄이기 | `reduce_motion` | 두지 않는다 | 접근성 항목이다. Windows의 "애니메이션 효과" 시스템 설정을 따를 수 있는지는 조사하지 않았다 |

### 3.5 Zed와 다르게 하는 것

ux.md 11절은 이 절이 Zed의 설정 창보다 앞선다고 정했다. 규칙의 원문은 `quality-rules.md`의 ST-1, ST-6과 3장이다.

| 대상 | hbstudio의 방식 | 근거 |
|---|---|---|
| 잘못된 값, 깨진 파일 | 조용히 보정하지 않는다. 원문과 이유를 설정 화면에 보이고, 고치기 전에는 파일을 덮어쓰지 않는다 | ST-6, FB-1, ER-2, ux.md 11절 |
| 모르는 키 | 보존하고 "이 버전이 모르는 설정"으로 보인다 | ux.md 11절, ST-6 |
| 잘못된 값이 들어온 모양 설정 | `quality-rules.md` 2장 표의 기본값으로 그린다. 원문 값, 이유, 기본값으로 그린다는 사실을 오류가 풀릴 때까지 설정 화면과 상태 표시줄에 보인다 | `quality-rules.md` 3장의 예외, ST-6, ux.md 11절, ADR 0018의 결과 |
| 잘못된 값이 들어온 경로 설정 | "쓸 수 없음(설정 오류)"다. 기본값으로 그리는 예외는 경로 설정에 적용하지 않는다 | ST-6, ux.md 11절 |
| 선택기의 결과 | 테마 모드처럼 설정 항목인 것만 설정 파일에 쓴다. 모델, 모드, 패널 크기 같은 선택은 UI 상태다 | ST-1 |
| 설정 층 | 기본값과 사용자 설정 한 층만 둔다. 프로젝트, 채널, OS 층은 없다 | `quality-rules.md` 2장, ADR 0022의 6. 대상이 Windows 하나이고 설정이 적다 |
| 자동 저장의 범위 | 바로 저장하는 것은 앱 설정뿐이다. 설정 창을 본보기로 삼는 벤치 쪽과 DUT 프로필 쪽은 프로젝트 문서라서 자동 저장하지 않는다 | ux.md 2.1절, 11절, ST-6 |

## 4. AI 대화 기준

### 4.1 패널의 구성 (Zed)

**위치와 키**
- Agent Panel의 기본 dock은 left이고 right, bottom도 된다(`Z:assets/settings/default.json:1178-1179`).
- 포커스는 `ctrl-shift-/`, 패널 안 새 스레드는 `ctrl-n`이다(`Z:assets/keymaps/default-windows.json:703, 222`).

**새 대화**
- 새 스레드 메뉴에서 Zed Agent나 설치된 외부 에이전트를 고른다. 에이전트는 스레드마다 고정이다(`Z:docs/src/ai/agent-panel.md:36-42`).
- text thread는 없앴다(`Z:docs/src/ai/text-threads.md:9`).

**입력란**
- 보내기
  - 기본은 `enter`(`agent::Chat`)다. `use_modifier_to_send`를 켜면 `ctrl-enter`로 보낸다(`Z:assets/keymaps/default-windows.json:370-384`, `Z:assets/settings/default.json:1406-1409`).
  - `ctrl-enter`는 기본으로 "보내고 따라가기"다(`:325`).
- 최소 높이는 4줄이다(`message_editor_min_lines`).
- 붙이기
  - @-mention 대상은 파일, 폴더, 심볼, 이전 스레드, 스킬, 진단, 브랜치 diff, URL이다.
  - 선택 영역은 `ctrl-shift-.`로 붙인다(`Z:docs/src/ai/agent-panel.md:136-144`).

**진행 중에 보낸 메시지**
- 기본으로 대기열에 들어간다. 대기열 메시지는 편집·삭제할 수 있다.
- "Steer"(다음 단계에서 끼어들기)는 Zed Agent 전용이다. Zed가 외부 에이전트의 턴 경계를 알 수 없기 때문이다.
- "Send Now"는 지금 턴을 끊고 보낸다. 정지 버튼도 있다(`Z:docs/src/ai/agent-panel.md:63-70`).

**모델·모드**
- 모델 선택기는 `shift-alt-/`, 모드 순환은 `shift-tab`이다(`:255-256`).
- 외부 에이전트도 에이전트가 ACP `configOptions`로 준 선택지를 picker로 보인다(1.26.2 릴리스 노트).

**스레드 제목과 기록**
- 제목은 자동으로 만들어지고 고칠 수 있다.
- Threads Sidebar에는 기록, 보관, 영구 삭제, 가져오기(Import Threads)가 있다(`Z:docs/src/ai/parallel-agents.md:16-44`, `Z:docs/src/ai/external-agents.md:186-194`).

### 4.2 동작 표시

**도구 호출 카드**
- 응답이 스트리밍되는 동안 쓰는 도구를 보인다. 편집 카드와 터미널 카드는 기본으로 펼쳐져 있다(`expand_edit_card`, `expand_terminal_card` = true, `Z:assets/settings/default.json:1382-1389`).
- ACP 정의(https://agentclientprotocol.com/protocol/tool-calls)

  | 필드 | 값 |
  |---|---|
  | `kind` | `read`, `edit`, `delete`, `move`, `search`, `execute`, `think`, `fetch`, `switch_mode`, `other` |
  | `status` | `pending`, `in_progress`, `completed`, `failed` |
  | 내용 | `content`, `diff`(`path`, `oldText`, `newText`), `terminal`(`terminalId`) |

- 접힌 카드에 무엇이 보이는지는 미확인이다.

**권한 요청**
- 스레드 안 tool card의 메뉴로 뜬다. 선택지는 Allow once / Deny once / Always for &lt;tool&gt; / Always for &lt;pattern&gt;이다. 마지막 것은 안전한 패턴을 뽑을 수 있을 때만 나온다(`Z:docs/src/ai/tool-permissions.md:180-190`).
- 키는 `shift-alt-a` 한 번 허용, `shift-alt-q` 항상 허용, `shift-alt-x` 한 번 거절이다(`Z:assets/keymaps/default-windows.json:262-265`).
- 확인을 기다리는 스레드는 목록에 "Awaiting Confirmation"으로 보인다(1.24.2 릴리스 노트).
- ACP 쪽
  - 선택지는 에이전트가 `options`(`optionId`, `name`, `kind`)로 보낸다. `kind`는 `allow_once`, `allow_always`, `reject_once`, `reject_always`이고 UI 힌트일 뿐이다. 기억된 결정과 그 범위는 에이전트가 소유한다.
  - 턴이 취소되면 클라이언트는 대기 중인 권한 요청에 `cancelled`로 답해야 한다(MUST). 응답 모양은 `{"outcome":{"outcome":"cancelled"}}`다.
- Zed의 정책
  - 전역 기본값은 `confirm`이다. 우선순위는 내장 규칙 &gt; always_deny &gt; always_confirm &gt; always_allow &gt; 도구 default &gt; 전역 default다(`Z:docs/src/ai/tool-permissions.md:117-126`).
  - 외부 에이전트가 자기 권한 모드를 가져도 Zed의 deny·confirm이 먼저다. 에이전트의 권한 체계는 Zed가 allow할 때만 쓰인다(`Z:assets/settings/default.json:1242-1248`).
  - Zed의 OS 샌드박스는 Zed Agent에만 적용되고 외부 에이전트에는 적용되지 않는다(`Z:docs/src/ai/sandboxing.md:23-24`).
- **hbstudio 쪽.** (ux.md 8.1절)
  - 권한 카드는 대화 안의 그 도구 카드 자리에 뜬다. 선택지 문구는 에이전트가 준 이름을 그대로 보인다. 한 번 허용과 한 번 거절의 키는 Zed와 같다([출발점]).
  - "항상" 선택지는 에이전트 쪽에 기억된다(ACP). Studio가 그 결정을 보거나 되돌릴 수 없으므로 이유와 함께 꺼 둔다(ADR 0018의 결과).
  - 셸 실행 요청은 기본 거부이고 `execute`는 계속 거부한다. 다만 Codex workspace-write처럼 권한 요청 없이 실행하는 모드에서는 Studio가 끼어들 기회가 없다(피벗 전 관측, 4.5절).

**오류**
- 문서에 있는 것은 적다: 도구를 못 쓰는 모델의 "No tools", MCP 경고 아이콘, 작은 컨텍스트 창의 banner다.
- ACP의 오류 신호
  - 턴 종료 이유 `stopReason`: `end_turn`, `max_tokens`, `max_turn_requests`, `refusal`, `cancelled`
  - `notice`(`severity` `info`/`warning`/`error`)
  - 인증 필요
- 인증 실패·한도 초과·연결 끊김이 화면에 어떻게 보이는지는 미확인이다.
- **hbstudio 쪽.** 턴 종료 이유와 알림의 심각도를 원문 값과 한국어 설명으로 보인다. 인증이 필요하면 "쓸 수 없음(벤더 CLI에서 로그인 필요)"이다(ux.md 8.1절). 모르는 값은 "이 버전이 모르는 값"으로 보인다(ux.md 3절, FB-2).

**사용량.** ACP `usage_update`(`used`, `size` 필수, `cost` 선택)로 온다. 외부 에이전트는 통합에 따라 보내기도 하고 보내지 않기도 한다(`Z:docs/src/ai/agent-panel.md:29`). hbstudio 쪽: 오지 않으면 "제공 안 됨"으로 보인다(ux.md 8.1절, FB-5).

**알림**
- `notify_when_agent_waiting`: 기본 `primary_screen`. 값은 `all_screens`/`never`도 있다. 응답이 끝났을 때와 도구 확인이 필요할 때 OS 알림을 띄운다.
- `play_sound_when_agent_done`: 기본 `never`.
- 두 키 모두 앱이 뒤에 있을 때를 위한 것이다(`Z:assets/settings/default.json:1363-1377`, `Z:docs/src/ai/agent-panel.md:108-115`).

### 4.3 변경 검토

**Zed의 방식**
- 편집이 생기면 입력란 바로 위에 막대가 나와 바뀐 파일 수와 줄 수를 보인다.
- `Review Changes`(`ctrl-shift-r`)는 모든 변경을 담은 multi-buffer 탭을 연다. hunk 단위와 전체 단위로 수락·거절한다(`Z:docs/src/ai/agent-panel.md:117-126`).
- 키(`Z:assets/keymaps/default-windows.json:195-216, 322-324`)

  | 동작 | 키 |
  |---|---|
  | Keep | `alt-y` |
  | Reject | `ctrl-alt-z` |
  | Keep All | `shift-alt-y` |
  | Reject All | `shift-alt-z` |
  | Undo Last Reject | `shift-alt-u`(대화 입력란 문맥에서만) |

- 버튼의 실제 문구와 파일 단위 수락이 있는지는 미확인이다.

**체크포인트를 없앴다.** 1.27.0(2026-11-04) 릴리스 노트: "Removed agent checkpoints and the "Restore Checkpoint" button.", "To undo the agent's changes, reject its edits or use Git." 이유는 큰 Git 저장소에서 응답이 느려지거나 멈춘 것이다(https://zed.dev/releases/stable/1.27.0).

**hbstudio와 견주기.** hbstudio 칸은 ux.md 8절과 8.1절을 요약한 것이다.

| 항목 | Zed | hbstudio | 관계 |
|---|---|---|---|
| 변경의 자리 | 사용자 파일에 바로 쓰고 나중에 Keep/Reject | 에이전트는 사본을 고친다. 사용자 파일에 쓰지 않는다 | 다르다 |
| 변경 목록의 출처 | 에이전트의 편집 추적 | 턴이 끝난 뒤 Studio의 줄 비교에서만 나온다. 카드 안의 diff는 "에이전트 보고"이고 변경 제안이 아니다 | 다르다. 피벗 전 관측에서 셸로 고친 내용은 편집 diff로 보고되지 않았다 |
| 단위 | hunk, 전체 | step 단위이고 조각별로 수락한다. 표시된 조각은 "모두 수락"에서 빠진다 | 단위가 다르다 |
| 입력란 위 요약 막대와 "검토 열기" | 있음 | 턴이 끝나 변경 제안이 생기면 입력란 바로 위에 요약과 "변경 검토 열기"가 나온다 | 같다([출발점]) |
| 수락·거절 키 | Keep `alt-y`, Reject `ctrl-alt-z`, 전체 `shift-alt-y`/`shift-alt-z`, 검토 열기 `ctrl-shift-r` | Zed 배치를 따른다 | 같다([출발점]) |
| 되돌리기 | 거절하거나 Git으로 | 수락한 부분은 한 번에 되돌릴 수 있는 편집 하나로 반영된다 | 다르다([출발점]) |

### 4.4 외부 에이전트와 ACP

**설치와 등록**
- Zed는 외부 에이전트를 주로 ACP Registry에서 설치한다(`zed::AcpRegistry`, `Z:docs/src/ai/external-agents.md:16-22`).
- 레지스트리 색인은 https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json 이다. 인증을 지원하는 에이전트만 싣는다. 저장소는 Apache-2.0이다.

  | 에이전트 | id | 배포 |
  |---|---|---|
  | Claude Agent | `claude-acp` | Windows x64 바이너리 `claude-agent-acp.exe`(0.107.2) 또는 npx |
  | Codex | `codex-acp` | npx `@agentclientprotocol/codex-acp@2.6.0` |
  | GitHub Copilot | `github-copilot-cli` | npx `@github/copilot@1.0.112`, 인자 `--acp` |

  값은 latest 색인에서 읽었고 바뀔 수 있다.

**로그인**
- Claude Agent는 스레드에서 `/login`으로 한다. Zed Agent에 넣은 API 키는 외부 에이전트에 자동으로 적용되지 않는다(`Z:docs/src/ai/external-agents.md:43-45`).
- Copilot ACP 서버는 `/login` 같은 대화형 명령을 처리하지 않는다. 사전 조건은 "authenticated with GitHub or configured with a BYOK provider"다. 전송 방식을 주지 않으면 stdio가 기본이다(https://docs.github.com/en/copilot/reference/copilot-cli-reference/acp-server).
- **hbstudio 쪽.** 로그인은 각 벤더의 CLI가 한다. Studio는 토큰을 다루지 않는다(ADR 0022의 3). 로그인되어 있지 않으면 "쓸 수 없음(벤더 CLI에서 로그인 필요)"이다(ux.md 8.1절).

**모델·모드**
- ACP의 권장 방식은 `configOptions`(category `mode`, `model`, `model_config`, `thought_level`)와 `session/set_config_option`이다. 세션 모드 API는 "will be removed in a future version"이다(https://agentclientprotocol.com/protocol/session-config-options, https://agentclientprotocol.com/protocol/session-modes).
- 피벗 전 관측에서 두 어댑터가 둘 다 보냈다.
- **hbstudio 쪽.** 선택지는 에이전트가 준 것만 그린다. 모르는 종류는 "이 버전이 모르는 값"이다. 마지막 선택은 에이전트별 UI 상태다(ux.md 8.1절, FB-2, ST-1).

**외부 에이전트 스레드의 제한** (Zed 문서): Steer가 안 된다. Zed 프로필·Skills가 적용되지 않는다. 샌드박스가 적용되지 않는다. 기록 복원과 사용량 표시는 통합마다 다르다.

**세션 이어 하기.** ACP 명세에서
- `session/load`는 `loadSession` capability가 있을 때만 쓰고, 기록을 `session/update`로 재생한 뒤 응답한다.
- `session/resume`은 재생하지 않는다.
- `session/list`·`close`·`delete`는 `sessionCapabilities`에 있을 때만 쓴다(https://agentclientprotocol.com/protocol/session-setup).

**hbstudio 쪽.** 대화의 목록, 보관, 이어 하기를 두지 않는다. 창을 닫으면 대화가 끝난다(ADR 0018의 결과).

### 4.5 MCP 서버의 전달과 상속

**명세와 Zed**
- ACP 명세: "Agents SHOULD connect to all MCP servers specified by the Client." `mcpServers`는 연결할 목록이다. 허용 목록이라는 말이나, 에이전트가 자기 설정의 MCP를 쓰는 것을 제한하는 규정은 없다(https://agentclientprotocol.com/protocol/session-setup).
- fs·terminal capability가 false면 에이전트는 그 클라이언트 메서드를 부르지 말아야 한다(MUST NOT). 에이전트가 자체 도구를 쓰는 것을 막는 규정은 없다(https://agentclientprotocol.com/protocol/file-system, https://agentclientprotocol.com/protocol/terminals). 피벗 전 관측(fs·terminal false인데 자체 도구로 파일을 바꿈)은 명세 위반이 아니다.
- Zed 문서도 외부 에이전트가 자기 설정의 MCP를 함께 읽는 것을 정상 동작으로 적는다(`Z:docs/src/ai/mcp.md`, `Z:docs/src/ai/external-agents.md:134-135`). 막는 수단은 Zed 문서에 없다.

**에이전트별 공개 수단** (ACP 검증 결과를 반영해 적는다. 6.2절)

| 에이전트 | 수단 | 무엇을 막고 무엇은 못 막는가 | 판정 |
|---|---|---|---|
| Claude | Agent SDK `strictMcpConfig: true`(기본 false). CLI는 `--strict-mcp-config` | 넘긴 `mcpServers`만 쓰고 프로젝트 `.mcp.json`, 사용자 설정, 플러그인 MCP, claude.ai 커넥터를 무시한다(https://code.claude.com/docs/en/agent-sdk/typescript). 관리형 `managed-mcp.json`이 있으면 strict와 함께 쓸 때 시작이 실패한다. 관리형 allow/deny 목록은 strict로 우회되지 않는다(https://code.claude.com/docs/en/managed-mcp) | 공개 수단 있음 |
| Claude(어댑터 경로) | claude-agent-acp v0.107.2(Apache-2.0)는 SDK에 `settingSources: ["user","project","local"]`를 주고 `strictMcpConfig`는 주지 않는다. `params._meta.claudeCode.options`를 거르지 않고 SDK 옵션에 펼친다. 펼치는 자리는 `settingSources` 뒤, `cwd`·`mcpServers`·`permissionMode` 앞이다. `mcpServers`는 `_meta` 쪽과 ACP 쪽을 합치고, 이름이 같으면 ACP 쪽이 이긴다 | `session/new`의 `_meta`로 `strictMcpConfig: true`와 `settingSources`를 줄 수 있는 구조다. 피벗 전 관측에서 사용자 MCP가 함께 뜬 이유도 이것으로 설명된다. **소스를 읽고 내린 결론이고 실행으로 확인하지 않았다.** 어댑터 고유의 `_meta`라 버전마다 바뀔 수 있다 | 일부(확인 필요) |
| Claude(`settingSources: []`) | 설정 원천 끄기 | 관리형 정책과 전역 `~/.claude.json`은 그래도 읽는다("read regardless"). 사용자 범위 MCP는 `~/.claude.json`에 저장된다. 이것만으로는 막는다고 보장되지 않는다 | 부족 |
| Codex | 서버별 `mcp_servers.<id>.enabled = false` | 서버 이름을 알아야 한다. 이름을 알려면 사용자의 Codex 설정을 읽어야 한다. 설정된 서버 전체를 건너뛰는 플래그나 환경 변수는 문서에 없다(https://learn.chatgpt.com/docs/extend/mcp?surface=cli) | 일부 |
| Codex | `--ignore-user-config` | `codex exec` 전용으로만 문서화돼 있다. 어댑터가 쓰는 app-server에는 없다 | 쓸 수 없음 |
| Codex | `CODEX_HOME`을 별도 폴더로 | 설정과 함께 인증·기록도 그 폴더로 옮겨 간다. 그 폴더에서 따로 로그인해야 한다. 폴더는 미리 있어야 한다 | 가능, 비용 있음 |
| Codex | codex-acp v2.6.0의 MCP 처리 | ACP 서버를 `thread/start` config의 `mcp_servers`에 넣는다. 같은 이름이 Codex 설정에 있으면 ACP 쪽을 뺀다. 사용자 config.toml의 서버를 끄는 코드는 없다(피벗 전 관측과 같다) | 어댑터 경로 없음 |
| Copilot | `--disable-builtin-mcps`, `--disable-mcp-server=NAME`, `COPILOT_HOME` | `--disable-builtin-mcps`는 github-mcp-server, WorkIQ, browser-use, github-copilot-browser를 끈다. computer-use와 일부 플러그인 서버는 끄지 않는다. 사용자 서버는 이름마다 끈다. `COPILOT_HOME`은 `~/.copilot` 전체(인증, 플러그인, 신뢰 폴더, mcp-config.json)를 옮긴다. ACP 모드에서 이 플래그가 듣는지, `mcpServers`를 어떻게 합치는지는 문서에 없다 | 일부(미확인 많음) |

**셸과 파일 도구를 줄이는 공개 수단**

| 에이전트 | 수단 | 한계 |
|---|---|---|
| Claude | `--tools ""`, `--disallowedTools`, 어댑터의 `_meta.claudeCode.options.tools`(없으면 `_meta.disableBuiltInTools`) | `tools: []`와 `disableBuiltInTools`는 내장 도구만 끄고 MCP 도구는 남긴다. MCP 도구까지 빼려면 `--disallowedTools "mcp__*"`다. `--allowedTools`는 자동 승인일 뿐 제한이 아니다 |
| Codex | 모드 `read-only` | workspace-write + on-request는 작업 폴더 안의 편집과 명령을 묻지 않고 실행한다(https://learn.chatgpt.com/docs/agent-approvals-security). codex-acp의 기본 초기 모드는 `agent`다 |
| Copilot | `--available-tools`, `--excluded-tools` | 시작할 때 고정되는 서버 수준 설정이다 |

**요약.**

- 위 수단은 모두 벤더가 정의한 옵션이다. 쓰려면 자식 프로세스에 고정 인자와 환경 변수를 넣거나 어댑터의 `_meta` 가정에 기대게 된다.
- 물려받지 않고 띄우는 방법이 Claude에는 있을 가능성이 높다. Codex와 Copilot은 별도 설정 폴더(그리고 별도 로그인) 말고는 깔끔한 길이 없다.
- 어느 쪽이든 실제로 확인하려면 에이전트를 띄워야 한다.

**hbstudio 쪽.** (ADR 0022의 5, ux.md 8.1절)

- 격리는 미검증이다. 에이전트가 사용자 설정의 MCP 서버를 물려받지 않는다고 보장하지 않고, "격리됨"이나 "차단됨" 같은 표시도 하지 않는다.
- 실제 에이전트 프로세스는 띄우기 직전에 알리고 확인받은 뒤에만 띄운다. 확인은 띄울 때마다 받는다.
- 격리 옵션은 넘긴다. Claude에는 `session/new`의 `_meta`로 엄격한 MCP 설정을, Codex에는 전용 `CODEX_HOME`과 `CODEX_PATH`를 넘긴다. Copilot은 넘길 수단이 확인되지 않았다.
- 넘기는 고정 인자, 환경 변수, `_meta` 값은 설정이 아니다. 값마다 출처와 확인한 버전을 붙여 한 곳에 둔다(`quality-rules.md` ST-7).

### 4.6 hbstudio와 견주기

hbstudio 칸은 ux.md 8절과 8.1절을 요약한 것이다. 다른 근거는 칸에 적었다.

| 주제 | Zed | hbstudio | 관계 |
|---|---|---|---|
| 연결 | ACP, 에이전트가 런타임·인증·모델을 가짐 | ACP(ADR 0022의 3) | 같다 |
| 에이전트 선택 | 새 스레드 메뉴, 스레드마다 고정 | 대화를 시작할 때 Claude / Codex / Copilot 가운데 고른다. 대화 중에는 에이전트가 고정이다 | 같다([출발점]) |
| 붙이는 문맥 | @-mention, 에이전트가 코드베이스 전체를 검색 | 붙인 것은 입력란 위에 칩으로 보인다(파일, step 범위, 기준 판). 벤치 파일은 사용자가 명시적으로 붙일 때만 들어간다 | 다르다. Zed의 mention 칩 모양만 참고한다([출발점]) |
| 작업 위치 | 사용자 파일 | 사본 | 다르다 |
| 모델·모드 | 에이전트가 준 `configOptions`를 picker로 | 에이전트가 준 선택지만 그린다 | 같다 |
| 권한 | 카드 메뉴, 확인 대기 표시, Zed의 정책이 먼저 | 권한 카드. 셸 실행 요청은 기본 거부다. "항상" 선택지는 이유와 함께 꺼 둔다 | 카드와 키는 같다. "항상" 선택지가 다르다 |
| 도구 카드 | 편집·터미널 카드 기본 펼침 | 에이전트가 알린 종류와 상태를 아이콘 + 문구로 보인다. 카드 안의 diff는 "에이전트 보고"이고 변경 제안이 아니다 | 카드 모양은 [출발점]이다 |
| 변경 검토 | 입력란 위 막대 + 검토 탭, hunk 단위 | 입력란 위 요약 막대와 "변경 검토 열기", step 단위 | 막대와 키는 같다. 단위가 다르다(4.3절) |
| 알림 | OS 알림 켬, 소리 끔 | 창이 뒤에 있을 때 권한 확인이 필요해지거나 턴이 끝나면 OS 알림을 띄운다. 소리는 내지 않는다. 설정은 없다 | 동작은 같다([출발점]). 설정이 없는 것이 다르다 |
| 사용량 | 입력란 근처 | 에이전트가 보내면 입력란 근처에 보인다. 보내지 않으면 "제공 안 됨"이다 | 같다([출발점]) |
| 기록 | 사이드바, 보관, 가져오기 | 두지 않는다. 창을 닫으면 대화가 끝난다(ADR 0018의 결과) | 다르다 |
| MCP | Zed MCP 전달 + 에이전트 자체 MCP | 넘기는 MCP 서버는 조회 전용 지식 통로뿐이다. 에이전트가 자기 설정의 MCP 서버를 함께 띄우는 것은 막는다고 확인되지 않았다 | 다르다. 4.5절 |
| 패널 자리 | 기본 왼쪽 | 보조 영역(오른쪽 열의 아래). ux.md 1절의 [출발점] | 다르다 |

## 5. Zed와 다른 점

화면마다의 차이는 이 문서가 정하지 않는다. 원문은 설계 10장의 표이고 ux.md 2.1절이 그것을 옮겼다. Zed와 ux.md가 다르면 ux.md가 앞서고, 다른 점은 ux.md 2절에 적혀 있어야 한다(ux.md 0절).

이 문서가 다루는 범위에서 현재 문서가 적은 차이는 아래에 있다.

| 범위 | 차이 | 적힌 곳 |
|---|---|---|
| 편집기 | `.hbt`와 TOML 전용이다. 범용 코드 에디터가 아니다: 언어 확장, LSP, 멀티 커서, vim 모드가 없다 | ux.md 4절, ADR 0018의 결정 2 |
| 배치 | 영역은 고정이다. pane 분할은 첫 릴리스에 없다. 패널을 다른 영역으로 옮기는 기능이 없다 | ux.md 1절 |
| 문서 탭과 명령 팔레트 | 분할이 없다. 문서마다 원문 / 단계 / 다이어그램 하위 보기가 있다. 팔레트의 목록에는 실제로 동작하는 것만 넣는다 | ux.md 2.1절, 설계 10장 |
| 키 | 키맵 편집기와 키 설정 파일이 없다. F10은 세션 밖에서도 앱 메뉴에 쓰지 않는다 | ux.md 7.1절 |
| 설정 | 앱과 에이전트 경로만 있다. 층이 하나다. 잘못된 값을 조용히 보정하지 않는다 | ux.md 2.1절, 11절. 이 문서 3.4절, 3.5절 |
| AI 대화 | 에이전트는 사본을 고친다. 넘기는 MCP 서버는 조회 전용 지식 통로뿐이다. "항상" 선택지는 꺼 둔다. 대화의 목록, 보관, 이어 하기가 없다 | ux.md 8절, 8.1절. ADR 0018의 결과. ADR 0022의 3, 5 |
| Zed에 본보기가 없는 것 | "안전 상태로", 무장 상태, 출처와 원천 라벨, 띠 그래프, 단계 카드, 다이어그램과 타임라인, 소프트웨어의 한계 문구 | ux.md 2.2절 |

## 6. 확인하지 못한 것과 검증 기록

### 6.1 확인하지 못한 것

| 항목 | 이유 |
|---|---|
| Windows 창 버튼의 위치·모양, 상태 표시줄 버튼의 좌우 배치, 디버그 패널 도구 막대의 버튼 구성 | 공개 문서에 없다. 실제 Zed를 띄워 보지 않았다 |
| 요소 높이·패딩·반경·그림자, 아이콘을 그리는 크기, `ui_density`의 현재 동작 | GPL 코드에만 있다(다) |
| 검토 화면 버튼의 실제 문구, 파일 단위 수락, 접힌 도구 카드의 내용, 오류(인증·한도·끊김)의 화면 문구 | 문서에 없다 |
| 끌어서 바꾼 패널 폭과 창 위치의 저장 위치, `{ "persist": false }`의 정확한 뜻, 모르는 설정 키의 처리 | 문서에 없다 |
| 번들 IBM Plex Sans·Lilex에 한글 글리프가 없는지 | 글꼴 파일을 검사하지 않았다. 별도 KR 패밀리가 있다는 것에서 추정했다 |
| Windows 시스템 fallback이 한글에 고르는 글꼴과 섞인 줄의 높이 | 확인하지 않았다. 글꼴 조합은 ux.md 10절의 [미정] 항목이다 |
| claude-agent-acp에 `_meta.claudeCode.options.strictMcpConfig: true`를 줬을 때 사용자 MCP가 실제로 뜨지 않는지, load·resume에도 다시 줘야 하는지, 내장 서버도 건너뛰는지 | 실행하지 않았다. 소스 구조에서 추론했다 |
| Copilot ACP 모드에서 MCP 병합과 `--disable-*` 플래그가 듣는지 | 문서에 없다. 조사한 PC에 Copilot CLI가 없었다 |
| Codex app-server에서 사용자 설정을 무시하는 수단, `thread/start` config의 병합 방식 | 문서에서 찾지 못했다 |
| `default.json`·키맵 파일, theme schema, `assets/sounds`의 라이선스 | 별도 표기를 찾지 못했다. 그래서 값만 사실로 쓰고 파일을 옮기지 않는다 |
| zed.dev 최신판과 v1.28.1 문서의 차이 | 일부 페이지만 비교했다. 기준은 v1.28.1이다 |

**8~10절(에디터, 문서 탭, 명령 팔레트)에서 확인하지 못한 것.** 2026-11-19에 Zed 문서 사이트에서 찾지 못한 것이다. 사실로 쓰지 않는다. hbstudio에 그 동작이나 키가 필요하면 ux.md가 정한다. 눈으로 봐야 하는 것은 소유자 화면 확인표로 넘어간다(ux.md 12절). "넘어가는 곳" 칸의 ux.md 절은 지금 그 주제를 다루는 절이다.

| 항목 | 절 | 이유 | 넘어가는 곳 |
|---|---|---|---|
| 캐럿 이동, 선택 확장, 낱말 지우기의 Windows 키 | 8.2 | 문서 사이트는 이 동작들의 키를 적지 않는다. 키맵 파일은 열지 않았다 | ux.md 7.1절의 키 표 |
| 세 번 누르기와 Shift+누르기의 선택 | 8.2 | 문서에 없다 | ux.md 4절 |
| 들여쓰기와 내어쓰기의 Windows 키, `editor: tab`이 들여쓰기가 되는 조건, Tab 키와의 묶음 | 8.3 | 문서에 없다 | ux.md 4절, 7.1절 |
| 줄 주석의 Windows 기본 키가 `ctrl-k ctrl-c`뿐인지 | 8.4 | 사이트의 키 표기에서만 읽었다. 문서의 글은 Windows를 적지 않는다 | ux.md 7.1절 |
| 줄 주석: 선택이 없을 때의 대상, 섞인 선택의 결과, 글머리를 넣는 칸, 빈 줄, 켠 뒤의 캐럿 | 8.4 | 문서에 없다 | ux.md 4절 |
| 줄 옮기기, 복제, 지우기, 잇기의 Windows 키와 여러 줄 선택에서의 동작 | 8.5 | 문서는 macOS 키 하나와 "지금 줄"이라는 설명만 적는다 | ux.md 4절, 7.1절 |
| 선택이 없을 때의 잘라내기와 복사, 여러 줄 붙여넣기의 자리 규칙 | 8.6 | 문서에 없다 | ux.md 4절 |
| 찾기 막대: 다음·이전·바꾸기·닫기의 키, 칸과 단추의 배치, 일치 개수의 표시, 일치가 없을 때의 표시, 바꾸기의 되돌리기 묶음 | 8.7 | 문서에 없다 | ux.md 4절, 7.1절. 모양은 소유자 화면 확인표 |
| 편집기의 되돌리기와 다시 하기의 Windows 키, 되돌리기 한 번의 범위, 저장하거나 다시 연 뒤의 이력 | 8.8 | 문서가 적은 키는 프로젝트 패널의 것과 예시 하나뿐이다 | ux.md 4절, 7.1절 |
| gutter 안의 칸 순서와 폭, 줄 번호를 눌렀을 때의 동작 | 8.9 | 문서에 없다. 폭은 GPL 코드에만 있다(다) | ux.md 9절. 모양은 소유자 화면 확인표 |
| 스크롤 동작의 키, soft wrap이 꺼져 있어도 감는 줄의 길이 | 8.10 | 문서에 없다 | ux.md 4절 |
| IME 조합 중의 동작 | 8.11 | 문서 사이트에 IME를 적은 곳이 없다 | 이미 `hbs_ui.md`와 `quality-rules.md` WU-5·WU-6이 정한다 |
| 새 문서, 탭 닫기, 다음·이전 탭, 닫힌 탭 다시 열기, pane 분할의 Windows 키 | 9.2, 9.3, 9.6, 9.7 | 문서는 Linux 키 하나와 macOS 키만 적는다 | ux.md 7.1절 |
| 저장 안 된 문서의 탭 표시 | 9.4 | 문서에 없다 | ux.md 4절. 모양은 소유자 화면 확인표 |
| 저장 안 된 탭을 닫을 때 확인 창이 뜨는지, 선택지의 문구·순서·기본 단추, 여러 탭을 닫을 때의 처리 | 9.4 | 문서는 확인 창이 있다는 것과 그 설정만 적는다 | ux.md 2.1절. 모양은 소유자 화면 확인표 |
| 탭이 없는 창에서 닫기 동작의 Windows 기본값 | 9.2 | `platform_default`가 무엇인지 문서에 없다 | ux.md 2.1절 |
| 새 탭이 들어가는 자리, 같은 pane 안에서 끌어 순서 바꾸기, 고정한 탭의 모양 | 9.6 | 문서에 없다 | ux.md 2.1절 |
| 탭의 높이와 폭, 긴 제목, 탭이 넘칠 때, 이름이 같은 파일의 구분, 탭 메뉴의 항목 | 9.2, 9.8 | 문서에 없다. 치수는 GPL 코드에만 있다(다) | ux.md 9절. 모양은 소유자 화면 확인표 |
| 팔레트가 검색어를 맞추는 규칙, 이력이 없을 때의 순서, 검색어가 비었을 때와 맞는 것이 없을 때의 목록 | 10.2 | 문서 색인의 한 줄 소개가 "fuzzy"라고만 적는다 | ux.md 2.1절 |
| 팔레트의 항목 줄에서 키가 보이는 자리와 모양, 설명과 아이콘의 유무 | 10.3 | 문서의 글에 없다. 쪽의 그림은 열지 않았다 | 소유자 화면 확인표 |
| 팔레트에서 위·아래·닫기의 키, 여는 키로 닫히는지, 바깥을 누를 때 | 10.4 | 문서에 없다 | ux.md 7.1절 |
| 쓸 수 없는 동작이 팔레트에서 숨는 일반 규칙, 인자가 필요한 동작이 나오는지 | 10.5 | 문서에는 숨는 예가 하나뿐이다 | ux.md 2.1절이 이미 정한다(동작하는 것만 넣는다) |
| 사이트의 키 표기의 둘째 값이 Windows 키맵의 값인지 | 8.1 | 문서의 글이 말하지 않는다. 사이트의 스크립트는 그 값을 Linux 키라고 부른다 | 주도 세션. 키맵 파일을 열지 않고는 확인할 수 없다 |
| 문서 사이트가 어느 Zed 판의 문서인지, v1.28.1의 문서와 다른 곳 | 8.1 | 사이트에 판 표기가 없다. v1.28.1의 문서와 대조하지 않았다 | 주도 세션 |
| 문서 쪽의 그림과 영상이 보이는 것 | 8.1 | 열지 않았다 | 주도 세션 |

### 6.2 검증 기록

조사 에이전트가 낸 핵심 주장마다 별도 검증 에이전트가 출처를 다시 열어 판정했다. 판정은 supported / partly / wrong / unsupported / unreachable이다.

| 주제 | 주장 수 | supported | partly | wrong·unsupported·unreachable | 반영한 정정 |
|---|---|---|---|---|---|
| appearance | 26 + 토큰 표 전체 | 24 | 2 | 0 | 표는 불일치 0. breakpoint 강조는 "hit 불가로 판정된 것"(일부 어댑터). 디버거 하위 영역의 console은 근거가 glossary의 TODO뿐이다 |
| 설정 | 27 | 24 | 3 | 0 | `nightly` 블록의 근거는 configuring-zed.md다. 수동 패널 폭을 따로 저장한다는 근거는 없다(설정이 덮는다는 것만 있음). `restore_on_startup`은 기본값이 아니라 선택지가 문서끼리 다르다 |
| AI 패널 | 26 | 24 | 2 | 0 | Copilot `--stdio`는 생략 가능하고 사전 조건은 "GitHub 인증 또는 BYOK"다. 컨텍스트 banner는 80000 토큰 미만 모델에서만 뜬다. `use_modifier_to_send`는 1409행이다 |
| ACP와 MCP | 28 | 26 | 2 | 0 | `_meta.claudeCode.options.tools`가 있으면 그것이 이기고, `disableBuiltInTools`와 `tools: []`는 내장 도구만 끈다(MCP 도구는 남는다). 레지스트리의 Windows exe는 `CLAUDE_CODE_EXECUTABLE`이 있으면 그것을, 없으면 같은 폴더의 `claude.exe`만 쓰고 없으면 오류다(SDK 패키지로 넘어가지 않는다) |

합계: 주장 107개 중 supported 98, partly 9, wrong·unsupported·unreachable 0. One 테마 값 표는 별도로 전부 대조해 불일치 0이다. 검증 에이전트도 GPL 크레이트 소스와 PR의 코드 diff는 열지 않았다.

8~11절은 위 표의 검증 대상이 아니다. 2026-11-19에 한 번 조사했고, 쓴 뒤에 키, 설정의 기본값, 동작 이름을 받아 둔 쪽의 원문과 다시 대조했다(8.1절). 별도 검증 에이전트는 거치지 않았다.

### 6.3 주요 출처

- Zed v1.28.1 저장소(위 커밋): `docs/src/` (configuring-zed, reference/all-settings, themes, appearance, visual-customization, key-bindings, debugger, windows, troubleshooting, ai/*), `assets/settings/default.json`, `assets/keymaps/default-windows.json`, `assets/themes/one/`, `assets/fonts/*/license`, `assets/icons/LICENSES`, `crates/gpui*`(Apache-2.0)
- https://zed.dev/schema/themes/v0.2.0.json
- https://zed.dev/blog/settings-ui, https://zed.dev/blog/zed-weekly-27, https://zed.dev/blog/debugger, https://zed.dev/blog/zed-for-windows-is-here
- https://zed.dev/releases/stable (1.23.2, 1.24.2, 1.26.2, 1.27.0)
- https://agentclientprotocol.com/protocol/ (initialization, session-setup, session-list, prompt-turn, content, tool-calls, file-system, terminals, session-modes, session-config-options, schema), https://agentclientprotocol.com/get-started/registry
- https://github.com/agentclientprotocol/claude-agent-acp (v0.107.2), https://github.com/agentclientprotocol/codex-acp (v2.6.0)
- https://code.claude.com/docs/en/ (cli-reference, agent-sdk/typescript, agent-sdk/claude-code-features, mcp, managed-mcp, permissions)
- https://learn.chatgpt.com/docs/ (extend/mcp, developer-commands, config-file/*, agent-approvals-security, enterprise/managed-configuration)
- https://docs.github.com/en/copilot/reference/copilot-cli-reference/ (cli-command-reference, cli-config-dir-reference, acp-server)
- https://lucide.dev/license, https://lucide.dev/guide/
- 8~11절: Zed 문서 사이트 https://zed.dev/docs/ (2026-11-19에 읽음, 판 표기 없음). 쪽은 llms.txt(색인), getting-started, command-palette, finding-navigating, key-bindings, all-actions, reference/all-settings, visual-customization, tab-switcher, multibuffers, windows-and-projects, project-panel, terminal, debugger, git, troubleshooting, vim, configuring-languages, extensions/languages, languages/markdown, languages/html, migrate/vs-code, migrate/webstorm, development/glossary다. 키 표기를 고르는 방식은 사이트의 스크립트 theme/plugins.js에서 읽었다

## 7. 조사 뒤에 정해진 것

조사 때(2026-11-17) 이 문서에는 당시 문서와 부딪치는 곳과 소유자에게 물을 것의 목록이 있었다. 그 목록은 닫혔다. 지금 유효한 결과는 아래 문서에 있다. 피벗 전 기록과 지금 기록의 관계는 ADR 0018과 ADR 0022의 "대체하는 기록"에 있다.

| 조사 때 열려 있던 것 | 지금 정한 곳 |
|---|---|
| 설정 목록에 테마 모드와 글꼴 크기 둘을 더하는가 | 더했다. 설정은 여덟이다(`quality-rules.md` 2장, ADR 0022의 6) |
| 에이전트 경로가 어댑터를 가리키는가 CLI를 가리키는가, 경로 하나로 충분한가 | Codex는 경로가 셋이다(ADR 0022의 7). Claude와 Copilot은 [미정]이다(ux.md 10절) |
| 자식 프로세스에 넘기는 고정 인자와 환경 변수가 설정인가 | 아니다(`quality-rules.md` ST-7, ADR 0022의 7) |
| 잘못된 모양 설정을 기본값으로 그려도 되는가 | 된다. 오류가 풀릴 때까지 그 사실을 보인다(`quality-rules.md` 3장의 예외와 ST-6, ADR 0018의 결과) |
| 변경 비교의 "추가"에 success와 값이 같은 `created` 색을 쓰는가 | 쓸 수 있다. 판정은 아이콘 + 문구로 구분한다(ux.md 3절, ADR 0018의 결과) |
| 권한 카드의 "항상" 선택지를 보이는가 | 이유와 함께 꺼 둔다(ux.md 8.1절, ADR 0018의 결과) |
| 디버거 키의 문맥 | step 키는 정지 중에만 동작한다. F10은 세션 밖에서도 앱 메뉴에 쓰지 않는다. 세션 밖의 F5, F6, F11은 [미정]이다(ux.md 7.1절, 10절) |
| 고지문에 Feather 유래분의 MIT를 넣는가 | 넣는다(`quality-rules.md` LC-4, ux.md 9절) |
| 에이전트가 사용자 설정의 MCP 서버를 물려받는 문제 | 격리는 미검증으로 둔다. 실제 에이전트는 알리고 확인한 뒤에만 띄운다(ADR 0022의 5, ux.md 8.1절) |
| Zed의 GPL 코드를 가져오는가 | 가져오지 않는다. Apache-2.0 크레이트만 쓰고 GPL 소스는 열지 않는다(D5, ADR 0018의 결정 4) |
| 대화 기록을 두는가 | 두지 않는다. 창을 닫으면 대화가 끝난다(ADR 0018의 결과) |

## 8. 에디터 기준

### 8.1 근거와 읽는 법

8~10절은 1단계의 문서 편집기 위젯, 문서 탭, 명령 팔레트를 만들기 전에 더한 절이다(ux.md 12절, `interfaces.md` 3.2절의 계약 46). Zed가 하는 것만 적는다. hbstudio가 어떻게 하는지는 ux.md 2.1절과 4절, 설계 10장이 정한다.

- **근거.** Zed 문서 사이트(https://zed.dev/docs/)의 쪽이다. 2026-11-19에 읽었다. `D:이름`은 `https://zed.dev/docs/이름`이고, 그 뒤의 영어는 그 쪽 안의 제목이다. 사이트의 색인(`D:llms.txt`)이 쪽마다 가리키는 Markdown 판으로 읽었다.
  - 동작의 이름과 설명은 `D:all-actions`에서 읽었다. 이 쪽은 동작마다 팔레트에 보이는 이름(`editor: move line up`), 한 줄 설명, 키맵 이름(`editor::MoveLineUp`)을 적는다. 키는 적지 않는다. 아래 표에서 출처를 따로 적지 않은 동작 이름은 이 쪽의 것이다.
  - 설정의 이름과 기본값은 `D:reference/all-settings`에서 읽었다. 아래 표에서 출처를 따로 적지 않은 설정은 이 쪽의 같은 이름의 항목이다. 그 쪽은 적힌 값이 최상위 기본값이고 언어, 플랫폼, 릴리스 채널마다의 덮어쓰기가 값을 바꿀 수 있다고 적는다.
  - 동작 이름, 설정 이름, 기본값은 사실로 참고한다(1.2절). 설명 문장은 뜻만 옮겼다.
- **판.** 문서 사이트는 어느 Zed 판의 문서인지 적지 않는다. 이 문서의 기준 판(v1.28.1)의 문서와 대조하지 않았다. `D:reference/all-settings`에서 글꼴 크기 두 항목의 줄 위치가, 이 문서가 v1.28.1에서 인용한 줄 번호(2.6절)와 일정하지 않게 어긋난다. 그래서 사이트는 v1.28.1과 다른 판으로 보인다(확인 필요, 6.1절).
- **열지 않은 것.** Zed 저장소의 코드와 키맵 파일(`assets/keymaps/`)은 열지 않았다. 문서 쪽이 싣는 그림과 영상도 열지 않았다. Zed를 실행해 보지 않았다.
- **키의 표기.** 문서가 쓴 대로 소문자와 `-`로 적는다(`ctrl-shift-p`). 키 뒤의 표시는 근거의 종류다.

  | 표시 | 뜻 |
  |---|---|
  | [W] | 문서의 글이 Windows를 이름으로 적은 키다("on Windows/Linux", "Linux/Windows") |
  | [표기] | 문서 사이트의 키 표기에서 읽은 키다. 표기에는 값이 둘 있고, 사이트는 macOS가 아닌 독자에게 둘째 값을 보인다. 문서의 글은 둘째 값이 Windows 키맵의 값이라고 적지 않는다 |
  | [예시] | 문서가 사용자 키맵에 넣으라고 든 예시에서 읽은 키다 |
  | [macOS], [Linux] | 문서의 글이 그 OS만 적은 키다. Windows 키가 아니다 |
  | 확인하지 못함 | 문서 사이트에서 Windows 키나 그 동작의 설명을 찾지 못했다. 6.1절에 모았다 |

  - [표기]의 근거: 사이트가 쪽마다 싣는 스크립트(https://zed.dev/docs/theme/plugins.js, 2026-11-19)가 독자의 플랫폼을 보고 두 값 가운데 하나를 고른다. macOS와 iOS에는 첫째 값을, 그 밖(Windows 포함)에는 둘째 값을 보인다. 스크립트는 둘째 값을 Linux 키라고 부른다. 그래서 [표기]의 키는 Linux 키맵의 값일 수 있다(확인 필요).
  - [W]와 [표기]가 함께 붙은 키는 두 근거의 값이 같았다.
  - JetBrains 키맵을 고른 독자를 위한 쪽(`D:migrate/webstorm`)의 키는 기본 키맵의 것이 아니다. 기본 키로 쓰지 않았다.
- **"확인하지 못함".** 0절의 "미확인"과 같다. 사실로 쓰지 않는다. 그 항목은 ux.md가 정하거나 소유자 확인으로 넘어간다(6.1절).
- **확인한 방법.** 한 번 조사했다. 쓴 뒤에 키, 설정의 기본값, 동작 이름을 받아 둔 쪽의 원문과 다시 대조했다. 6.2절의 검증(별도 검증 에이전트)은 거치지 않았다.

### 8.2 캐럿 이동과 선택

동작 이름의 출처는 `D:all-actions`다.

| 단위 | 캐럿을 옮기는 동작 | 선택을 넓히는 동작 | Windows 키(문서) |
|---|---|---|---|
| 글자, 위아래 줄 | `editor: move left`, `editor: move right`, `editor: move up`, `editor: move down` | `editor: select left`, `editor: select right`, `editor: select up`, `editor: select down` | 확인하지 못함 |
| 낱말 | `editor: move to previous word start`, `editor: move to next word end` | `editor: select to previous word start`, `editor: select to next word end` | 확인하지 못함 |
| 낱말 안의 조각(subword) | `editor: move to previous subword start`, `editor: move to next subword end` | `editor: select to previous subword start`, `editor: select to next subword end` | 확인하지 못함. 기본 키맵에 묶여 있는지도 문서에 없다. JetBrains 키맵은 `alt-left`, `alt-right`, `shift-alt-left`, `shift-alt-right`를 쓴다(`D:key-bindings`, Subword Navigation) |
| 줄의 처음과 끝 | `editor: move to beginning of line`, `editor: move to end of line` | `editor: select to beginning of line`, `editor: select to end of line` | 확인하지 못함 |
| 문단 | `editor: move to start of paragraph`, `editor: move to end of paragraph` | `editor: select to start of paragraph`, `editor: select to end of paragraph` | 확인하지 못함 |
| 화면 한 쪽(page) | `editor: move page up`, `editor: move page down` | `editor: select page up`, `editor: select page down` | 확인하지 못함 |
| 문서의 처음과 끝 | `editor: move to beginning`, `editor: move to end` | `editor: select to beginning`, `editor: select to end` | 확인하지 못함 |
| 문서 전체 | 해당 없음 | `editor: select all` | `ctrl-a` [예시] (`D:vim`, Restoring common text editing and Zed keybindings) |
| 줄 하나 | 해당 없음 | `editor: select line` | 확인하지 못함 |

- **낱말의 경계.** 낱말 이동은 공백과 문장 부호의 경계에서 멈춘다. subword 이동은 `camelCase`, `PascalCase`, `snake_case` 같은 식별자의 안에서도 멈춘다(`D:key-bindings`, Subword Navigation).
- **지우기.** `editor: backspace`(캐럿 앞 글자), `editor: delete`(캐럿 뒤 글자), `editor: delete to previous word start`, `editor: delete to next word end`, `editor: delete to beginning of line`, `editor: delete to end of line`. 낱말 지우기의 설명에는 단서가 있다: 공백이 둘 이상 이어진 곳을 만나면 낱말의 끝(뒤로 지울 때는 처음)에 닿기 전에 멈춘다. Windows 키: 확인하지 못함.
- **구문 단위.** `editor: select larger syntax node`, `editor: select smaller syntax node`. macOS에서 선택 넓히기는 `Opt + Up`이고, 구문 단위 선택은 `Opt + Up/Down`이라고 적혀 있다 [macOS] (`D:migrate/vs-code`, Different Keybindings와 Unique to Zed).
- **선택의 이력.** `editor: undo selection`, `editor: redo selection`은 마지막 선택 변경을 되돌리고 다시 한다. 편집의 되돌리기(8.8절)와 따로다.
- **마우스.**
  - 두 번 누르면 낱말 전체를 선택한다. `double_click_in_multibuffer`의 기본값 `select`의 설명이 "보통 버퍼처럼 낱말 전체를 선택한다"다.
  - 선택한 글을 끌어서 옮길 수 있다. `drag_and_drop_selection`의 기본값은 `enabled` true, `delay` 300(ms)이다. 그 시간이 지나기 전에 끌면 새 선택이 된다.
  - 보이는 글 영역의 가장자리 근처를 눌러도 스크롤하지 않는다. `autoscroll_on_clicks`의 기본값이 false다.
  - 세 번 누르기와 Shift를 누른 채 누르기: 확인하지 못함.
- **여러 커서.** hbstudio에는 없다(ux.md 4절).
  - `alt`를 누른 채 누르면 커서를 더한다 [W] (`D:multibuffers`, Editing in a multibuffer). `multi_cursor_modifier`의 기본값이 `alt`다.
  - `ctrl-d`는 커서 아래 낱말의 다음 일치를 선택한다 [W]. 여러 곳을 함께 고치려고 고르는 문맥에서 적은 문장이다. `editor: select all matches`는 `ctrl-shift-l`이다 [W] (같은 곳).
  - `editor: add selection above`, `editor: add selection below`.
- **캐럿과 선택의 모양**(`D:reference/all-settings`).

  | 설정 | 기본값 | 뜻 |
  |---|---|---|
  | `cursor_shape` | `bar` | 세로 막대. 다른 값은 `block`, `underline`, `hollow` |
  | `cursor_blink` | true | 캐럿이 깜빡인다 |
  | `cursor_animation.enabled` | false | 캐럿이 옮겨 갈 때의 움직임 |
  | `rounded_selection` | true | 선택의 모서리를 둥글게 그린다 |
  | `selection_highlight` | true | 선택한 글과 같은 글을 모두 강조한다 |
  | `show_whitespaces` | `selection` | 선택 안의 공백 문자를 그린다. 다른 값은 `all`, `none`, `boundary` |
  | `hide_mouse` | `on_typing_and_action` | 글자를 치거나 키로 동작을 부르면 마우스 포인터를 숨긴다 |

  색은 최상위 토큰이 아니라 `players[0].cursor`와 `players[0].selection`이다(2.3절).
- **위치 표시.** 상태 표시줄에 커서 위치 단추가 있고 누르면 줄과 칸으로 가는 입력이 뜬다(`status_bar.cursor_position_button` 기본 true). 줄 표시의 표기는 `line_indicator_format`(기본 `long`)이 정한다. 문서가 든 `long`의 예는 "2 selections, 15 lines, 32 characters"다(`D:visual-customization`, Status Bar).

### 8.3 들여쓰기와 내어쓰기

| 동작 | 문서의 설명 | Windows 키(문서) | 출처 |
|---|---|---|---|
| `editor: indent` | 선택한 줄들의 들여쓰기를 늘린다 | 확인하지 못함 | `D:all-actions` |
| `editor: outdent` | 선택한 줄들의 들여쓰기를 줄인다 | 확인하지 못함 | `D:all-actions` |
| `editor: tab` | 탭 문자를 넣거나 들여 쓴다 | 확인하지 못함 | `D:all-actions` |
| `editor: backtab` | 탭 문자를 지우거나 내어 쓴다 | 확인하지 못함 | `D:all-actions` |
| `editor: auto indent` | 문맥에 맞게 들여쓰기를 고친다 | 확인하지 못함 | `D:all-actions` |
| `editor: convert indentation to spaces`, `editor: convert indentation to tabs` | 들여쓰기를 공백으로, 탭으로 바꾼다 | 확인하지 못함 | `D:all-actions` |

- `editor: tab`이 어느 때 탭 문자를 넣고 어느 때 줄을 들여 쓰는지는 문서에 없다. 여러 줄을 선택했을 때의 동작도 없다(확인하지 못함).
- `editor: tab`과 `editor: backtab`이 Tab 키와 Shift+Tab 키에 묶여 있는지도 문서 사이트는 적지 않는다(확인하지 못함).
- 문서의 키맵 예시 하나가 `ctrl->`를 `editor::Indent`에 묶는다. 자판 배열을 설명하는 예시이고 기본 키라는 말은 없다(`D:key-bindings`, Non-QWERTY keyboards).
- 설정(`D:reference/all-settings`). 언어마다 따로 정할 수 있다(`D:configuring-languages`).

  | 설정 | 기본값 | 뜻 |
  |---|---|---|
  | `tab_size` | 4 | 탭 문자 하나에 쓰는 공백 수 |
  | `hard_tabs` | false | 탭 문자로 들여 쓸지, 공백 여러 개로 들여 쓸지 |
  | `auto_indent` | `syntax_aware` | 칠 때의 자동 들여쓰기. 구문을 보고 맞춘다. `preserve_indent`는 새 줄이 지금 줄의 들여쓰기를 잇고, `none`은 새 줄이 0열에서 시작한다 |
  | `auto_indent_on_paste` | true | 붙여 넣은 내용의 들여쓰기를 문맥에 맞춘다 |
  | `indent_guides.enabled` | true | 들여쓰기 안내선. `line_width` 1, `active_line_width` 1, `coloring`은 `fixed` |

### 8.4 줄 주석

- **동작.** `editor: toggle comments`는 선택한 줄들의 주석 표시를 켜고 끈다. `editor: toggle block comments`는 선택한 글의 블록 주석 표시를 켜고 끈다(`D:all-actions`).
- **키.** 문서 사이트의 표기는 macOS가 `cmd-/`, 그 밖이 `ctrl-k ctrl-c`다 [표기] (`D:extensions/languages`, Language Metadata). 이것이 Windows의 기본 키인지, 다른 기본 키가 더 있는지는 문서에 없다(확인하지 못함). JetBrains 키맵에서는 `ctrl-/`다(`D:migrate/webstorm`).
- **주석의 글머리.** 언어 설정의 `line_comments`(문자열 배열)에서 온다. 문서의 예시 값은 `["# "]`다(`D:extensions/languages`, Language Metadata).
- **새 줄.** 주석 줄에서 줄을 바꾸면 새 줄도 주석으로 시작한다. `extend_comment_on_newline`의 기본값이 true다.
- **문서에 없는 것(확인하지 못함).** 선택이 없을 때 어느 줄을 바꾸는가. 주석인 줄과 아닌 줄이 섞인 선택의 결과. 글머리를 넣는 칸(줄의 처음인가, 들여쓰기 뒤인가). 빈 줄의 처리. 켠 뒤의 캐럿 위치.

### 8.5 줄 옮기기와 복제

| 동작 | 문서의 설명 | Windows 키(문서) | 출처 |
|---|---|---|---|
| `editor: move line up`, `editor: move line down` | 지금 줄을 위로, 아래로 옮긴다 | 확인하지 못함. macOS는 `Cmd + Ctrl + Up/Down`이다 [macOS] | `D:all-actions`. 키는 `D:migrate/vs-code`, Different Keybindings |
| `editor: duplicate line up`, `editor: duplicate line down` | 지금 줄을 위에, 아래에 복제한다 | 확인하지 못함 | `D:all-actions` |
| `editor: duplicate selection` | 지금 선택을 복제한다 | 확인하지 못함 | `D:all-actions` |
| `editor: delete line` | 지금 줄을 지운다 | 확인하지 못함 | `D:all-actions` |
| `editor: join lines` | 지금 줄을 다음 줄과 잇는다 | 확인하지 못함 | `D:all-actions` |
| `editor: newline` | 새 줄을 넣고 캐럿을 그리로 옮긴다 | 확인하지 못함 | `D:all-actions` |
| `editor: newline above`, `editor: newline below` | 지금 줄의 위에, 아래에 새 줄을 넣는다 | 확인하지 못함 | `D:all-actions` |

- 설명은 "지금 줄"만 말한다. 선택이 여러 줄에 걸쳤을 때 그 줄들이 함께 옮겨지거나 복제되는지는 문서에 없다(확인하지 못함).
- JetBrains 키맵의 줄 복제, 줄 지우기, 줄 옮기기 키가 `D:migrate/webstorm`에 있다. 기본 키맵의 것이 아니다.

### 8.6 클립보드

| 동작 | 문서의 설명 | Windows 키(문서) | 출처 |
|---|---|---|---|
| `editor: cut` | 선택한 글을 클립보드로 잘라낸다 | `ctrl-x` [예시] | `D:all-actions`. 키는 `D:vim`, Restoring common text editing and Zed keybindings |
| `editor: copy` | 선택한 글을 클립보드에 복사한다 | `ctrl-c` [예시] | 위와 같다 |
| `editor: paste` | 클립보드에서 붙여 넣는다 | `ctrl-v` [W] [예시] | 위와 같다. 그 절의 글이 Linux나 Windows에서 `ctrl+v`로 붙여 넣는다고 적는다 |

- **선택이 없을 때.** 잘라내기와 복사가 무엇을 하는지(지금 줄을 다루는지, 아무것도 하지 않는지)는 문서에 없다. 설명은 "선택한 글"만 말한다(확인하지 못함).
- **붙여넣기.** 붙여 넣은 내용의 들여쓰기를 문맥에 맞춘다(`auto_indent_on_paste` 기본 true). 그 밖의 여러 줄 붙여넣기 규칙(줄 단위로 복사한 것을 붙이는 자리)은 문서에 없다(확인하지 못함).
- **그 밖의 동작.** `editor: copy and trim`(앞뒤 공백을 떼고 복사), `editor: cut to end of line`, `editor: diff clipboard with selection`. Emacs 방식의 `editor: kill ring cut`, `editor: kill ring yank`가 따로 있다.
- **가운데 단추.** 가운데 단추 붙여넣기는 Linux 전용이다(`middle_click_paste`, 제목에 "Linux only").
- **다른 문맥의 같은 키.** 프로젝트 패널의 `ctrl-x`, `ctrl-c`, `ctrl-v` [표기]는 파일을 옮기고 복사하는 다른 동작이다(`D:project-panel`, Cut, Copy, and Paste). 터미널의 복사와 붙여넣기는 Linux/Windows에서 `Ctrl+Shift+C`, `Ctrl+Shift+V`다 [W] (`D:terminal`, Copy and Paste).

### 8.7 찾기와 바꾸기

문서는 이 막대를 "search bar"라고 부르고, 동작의 이름공간은 `buffer search`와 `search`다. 터미널의 검색도 같은 막대를 쓴다(`D:terminal`, Search).

| 일 | 동작(`D:all-actions`) | Windows 키(문서) |
|---|---|---|
| 찾기 막대 열기 | `buffer search: deploy` | `ctrl-f` [W] [예시] (`D:vim`, Restoring common text editing and Zed keybindings) |
| 바꾸기와 함께 열기 | `buffer search: deploy replace` | 확인하지 못함 |
| 바꾸기 칸 켜고 끄기 | `search: toggle replace` | 확인하지 못함 |
| 다음 일치, 이전 일치 | `search: select next match`, `search: select previous match` | 확인하지 못함 |
| 일치를 모두 선택 | `search: select all matches` | 확인하지 못함 |
| 하나 바꾸기, 모두 바꾸기 | `search: replace next`, `search: replace all` | 확인하지 못함 |
| 대소문자 구분 | `search: toggle case sensitive` | `alt-c` [표기] (`D:vim`, Regex differences). 그 쪽은 동작 이름 없이 "대소문자 구분을 켜고 끄는 단축키"라고 적는다 |
| 낱말 단위, 정규식, 선택 안에서만 | `search: toggle whole word`, `search: toggle regex`, `search: toggle selection` | 확인하지 못함 |
| 검색 방식 돌리기 | `search: cycle mode` | 확인하지 못함 |
| 앞서 쓴 검색어 | `search: previous history query`, `search: next history query` | 확인하지 못함 |
| 선택이나 커서 아래 낱말을 검색어로 | `buffer search: use selection for find` | 확인하지 못함 |
| 닫기 | `buffer search: dismiss` | 확인하지 못함 |
| 막대에서 편집기로 포커스 | `buffer search: focus editor` | 확인하지 못함 |

- `buffer search: deploy replace`는 찾기 막대가 보이지 않을 때만 동작한다. 보일 때는 같은 키의 다른 묶음으로 넘어간다(`D:key-bindings`, Disabling a binding).
- 기본 옵션(`D:reference/all-settings`의 Search, Search Wrap, Seed Search Query From Cursor, Use Smartcase Search, Editor Scrollbar).

  | 설정 | 기본값 | 뜻 |
  |---|---|---|
  | `search.whole_word`, `search.case_sensitive`, `search.regex` | 모두 false | 새 검색을 열 때 켜 둘 옵션 |
  | `search.center_on_match` | false | 일치 사이를 옮길 때 커서를 가운데에 둘지 |
  | `search_wrap` | true | 끄면 파일의 끝에서 처음으로 돌아가지 않는다 |
  | `seed_search_query_from_cursor` | `always` | 새 검색의 검색어를 커서 아래 낱말로 채운다. `selection`은 선택이 있을 때만 채우고 `never`는 채우지 않는다 |
  | `use_smartcase_search` | false | 켜면 검색어에 대문자가 있을 때만 대소문자를 구분한다 |
  | `scrollbar.search_results` | true | 일치한 자리를 스크롤바에 표시한다 |

- `search.case_sensitive`는 검색뿐 아니라 "다음 일치 선택" 같은 편집기 동작에도 적용된다고 적혀 있다.
- **정규식.** Rust `regex` 크레이트의 문법이다. 묶음은 `(`와 `)`로 쓰고, 바꿀 글에서 묶음은 `$1`, 전체 일치는 `$0`이다. 대소문자 무시는 `(?i)`로 쓴다(`D:vim`, Regex differences).
- **일치의 색.** `search.match_background`, `search.active_match_background`(2.2절).
- **문서에 없는 것(확인하지 못함).** 막대의 자리와 칸·단추의 배치. 일치 개수의 표시. 일치가 없을 때의 표시. 다음, 이전, 바꾸기, 닫기의 키. 모두 바꾸기가 되돌리기 한 번으로 묶이는지.
- 프로젝트 전체 검색(`pane: deploy search`, `ctrl-shift-f` [W], `D:multibuffers`, Project search)은 다른 화면이다. 이 절이 다루지 않는다.

### 8.8 되돌리기와 다시 하기

- **동작.** `editor: undo`는 마지막 편집을 되돌린다. `editor: redo`는 마지막으로 되돌린 편집을 다시 한다(`D:all-actions`).
- **편집기에서의 Windows 키: 확인하지 못함.** 문서 사이트가 적은 것은 아래 둘이고, 어느 것도 편집기의 기본 키를 말하지 않는다.
  - 프로젝트 패널의 파일 작업 되돌리기는 `ctrl-z`, 다시 하기는 `ctrl-shift-z`다 [표기] (`D:project-panel`, Undo and Redo). 패널의 동작(`project panel: undo`, `project panel: redo`)이고 편집기의 동작이 아니다.
  - vim 쪽의 예시 키맵이 `ctrl-y`를 `editor::Undo`에 묶는다 [예시] (`D:vim`, Restoring common text editing and Zed keybindings). 이 줄이 기본 키를 옮긴 것인지 문서의 잘못인지 알 수 없다. 기본 키로 쓰지 않는다(확인 필요).
- **선택의 이력.** `editor: undo selection`, `editor: redo selection`은 따로다(8.2절).
- **문서에 없는 것(확인하지 못함).** 되돌리기 한 번이 묶는 편집의 범위. 저장한 뒤와 탭을 닫았다 다시 연 뒤의 이력. 이력의 상한.

### 8.9 줄 번호와 gutter, 현재 줄 강조

- **gutter의 기본값**(`D:reference/all-settings`, Gutter와 Relative Line Numbers).

  | 설정 | 기본값 | 뜻 |
  |---|---|---|
  | `gutter.line_numbers` | true | 줄 번호 |
  | `gutter.runnables` | true | 실행 단추 |
  | `gutter.bookmarks` | true | 책갈피 |
  | `gutter.breakpoints` | true | breakpoint |
  | `gutter.folds` | true | 접기 단추 |
  | `gutter.min_line_number_digits` | 4 | 줄 번호 자리로 미리 잡아 두는 글자 수 |
  | `gutter.git_gutter_width` | `default` | git 변경 표시의 폭. `default`면 내용 글꼴 크기에 비례한다 |
  | `relative_line_numbers` | `disabled` | 상대 줄 번호 |

- 켜고 끄는 동작: `editor: toggle line numbers`, `editor: toggle relative line numbers`.
- breakpoint는 gutter에서 줄 번호 옆을 눌러 건다(`D:debugger`, Breakpoints. 2.11절).
- git에서 추가, 수정, 삭제한 줄은 gutter의 색 막대로 보인다(`D:git`).
- **현재 줄 강조.** `current_line_highlight`의 기본값은 `all`이다. 값은 `none`(없음), `gutter`(gutter 쪽만), `line`(글 쪽만), `all`(줄 전체)이다.
- **색.** `editor.gutter.background`, `editor.line_number`, `editor.active_line_number`, `editor.hover_line_number`, `editor.active_line.background`(2.2절, 2.4절).
- **문서에 없는 것(확인하지 못함).** gutter 안의 칸 순서와 폭. 줄 번호의 정렬. 줄 번호를 눌렀을 때의 동작. 폭과 간격은 (다)다(1.2절).

### 8.10 스크롤과 soft wrap

설정의 출처는 `D:reference/all-settings`의 Editor Scrollbar, Scroll Beyond Last Line, Scroll Sensitivity, Sticky Scroll, Minimap, Soft Wrap, Soft Wrap Indent, Preferred Line Length, Show Wrap Guides다.

| 설정 | 기본값 | 뜻 |
|---|---|---|
| `scrollbar.show` | `auto` | 중요한 정보가 있으면 보이고, 아니면 시스템 설정을 따른다. 다른 값은 `system`, `always`, `never` |
| `scrollbar.axes.horizontal`, `scrollbar.axes.vertical` | true | false면 그 축의 스크롤바를 끈다 |
| `scrollbar.cursors`, `git_diff`, `search_results`, `selected_text`, `selected_symbol` | true | 스크롤바에 그리는 표시. `scrollbar.diagnostics`는 `all` |
| `scroll_beyond_last_line` | `one_page` | 마지막 줄 뒤로 화면 한 쪽만큼 더 스크롤한다. 다른 값은 `vertical_scroll_margin`, `off` |
| `vertical_scroll_margin` | 3 | 키보드로 스크롤할 때 커서의 위아래에 남기는 줄 수 |
| `horizontal_scroll_margin` | 5 | 마우스로 스크롤할 때 좌우에 남기는 글자 수 |
| `scroll_sensitivity` | 1.0 | 스크롤의 배율. 가로와 세로에 함께 적용된다 |
| `fast_scroll_sensitivity` | 4.0 | `alt`를 누른 채 스크롤할 때의 배율 |
| `mouse_wheel_zoom` | false | Ctrl(macOS에서는 Cmd)을 누른 채 휠을 돌려 편집기의 글꼴 크기를 바꿀지 |
| `sticky_scroll.enabled` | false | 바깥 범위의 줄을 편집기 위쪽에 붙여 둘지 |
| `minimap.show` | `never` | 문서 전체의 축소 보기 |
| `soft_wrap` | `none` | 대체로 줄을 감지 않는다. 설명에 "줄이 너무 길면 예외"라는 단서가 붙어 있다. `editor_width`는 편집기 폭에서, `bounded`는 편집기 폭과 `preferred_line_length` 가운데 작은 쪽에서 감는다 |
| `preferred_line_length` | 80 | soft wrap이 켜진 버퍼에서 감는 칸 |
| `soft_wrap_indent` | `same` | 감긴 줄을 원래 줄의 들여쓰기에 맞춘다. 다른 값은 `none`, `extra_one`, `extra_two` |
| `show_wrap_guides`, `wrap_guides` | true, `[]` | 세로 안내선을 보일지와 그 칸의 목록 |

- **스크롤 동작**(`D:all-actions`). `editor: page up`, `editor: page down`은 화면 한 쪽만큼 스크롤한다. `editor: half page up`, `editor: half page down`, `editor: next screen`, `editor: scroll cursor top`, `editor: scroll cursor center`, `editor: scroll cursor bottom`이 있다. `editor: move page up`, `editor: move page down`은 캐럿을 옮긴다(8.2절). Windows 키: 확인하지 못함.
- **soft wrap 켜고 끄기.** `editor: toggle soft wrap`. macOS는 `Opt + Z`다 [macOS] (`D:migrate/vs-code`, Common Shared Keybindings). Windows 키: 확인하지 못함.
- **soft wrap의 값 목록은 쪽마다 다르다.** `D:reference/all-settings`는 `none`, `prefer_line`(없어질 값이고 `none`과 같다), `editor_width`, `bounded`를 적는다. `D:visual-customization`의 설정 예시는 주석에 `none`, `editor_width`, `preferred_line_length`, `bounded`를 적는다.
- 파일마다의 스크롤 위치는 저장된다(3.3절. `D:troubleshooting`, Startup and Workspace Issues).
- **문서에 없는 것(확인하지 못함).** soft wrap이 `none`이어도 감는 "너무 긴 줄"의 길이. 관성과 부드러운 스크롤. 스크롤바를 끌거나 눌렀을 때의 동작.

### 8.11 입력, 저장할 때의 손질, IME

편집기가 글자를 넣을 때와 저장할 때 Zed가 기본으로 하는 일이다(`D:reference/all-settings`).

| 설정 | 기본값 | Zed가 하는 일 |
|---|---|---|
| `use_autoclose` | true | 여는 괄호나 따옴표를 치면 닫는 짝을 넣는다 |
| `use_auto_surround` | true | 글을 선택한 채 여는 괄호나 따옴표를 치면 선택을 감싼다 |
| `extend_comment_on_newline` | true | 8.4절 |
| `auto_indent`, `auto_indent_on_paste` | `syntax_aware`, true | 8.3절 |
| `ensure_final_newline_on_save` | true | 저장할 때 파일 끝의 공백뿐인 줄을 지우고 줄바꿈 하나로 끝나게 한다 |
| `remove_trailing_whitespace_on_save` | true | 저장할 때 줄 끝의 공백을 지운다 |
| `format_on_save` | `off` | 저장하기 전에 문서를 정리할지. 몇 언어는 언어별 기본값이 `on`이다 |
| `line_ending` | `detect` | 있는 줄바꿈을 따른다. 없으면 플랫폼 기본값을 쓰고 Windows에서는 `crlf`다 |
| `autosave` | `off` | 9.4절 |

- **문서 정리.** `editor: format`은 문서 전체를 정리한다. 키는 `ctrl-shift-i`다 [표기] (`D:languages/markdown`, `D:languages/html`).
- **읽기 전용.** `read_only_files`(glob 목록, 기본 `[]`)에 맞는 파일은 볼 수만 있다. `workspace: toggle read only file`이 활성 항목의 읽기 전용을 켜고 끈다.
- **IME.** Zed 문서 사이트에는 IME 조합의 동작을 적은 곳이 없다(확인하지 못함). 가까운 내용은 자판 배열과 키 묶음의 관계뿐이다(`D:key-bindings`, Non-QWERTY keyboards). gpui가 Windows의 IME를 다루는 방식은 Apache-2.0 소스에서 읽은 근거가 `hbs_ui.md`의 "gpui 근거와 확인 범위"에 있다.
- **hbstudio 쪽.** 편집은 건드린 바이트만 바꾸고 "문서 정리"는 요청했을 때만 돈다(ux.md 4절). 파일의 BOM과 줄바꿈 종류는 그대로 둔다(`quality-rules.md` WU-7). 조합 중인 문자열은 값이 아니다(`quality-rules.md` WU-6).

## 9. 문서 탭 기준 (탭과 pane)

출처 표기와 키의 표시는 8.1절과 같다.

### 9.1 낱말

| 낱말 | Zed의 뜻 | 출처 |
|---|---|---|
| Center | 창의 가운데. 여러 pane으로 나뉜다 | `D:development/glossary`, Zed UI |
| Pane | Center 안에서 항목을 놓는 영역. 항목은 편집기, multibuffer, 터미널 같은 것이다 | 위와 같다 |
| Dock | 열고 숨길 수 있는 영역. left, right, bottom 셋까지 열린다. Panel을 담고 Pane은 담지 않는다 | 위와 같다 |
| Buffer | 파일의 메모리 안 표현 | `D:development/glossary`, Editor |
| 탭 | 열린 버퍼는 위쪽에 탭으로 보인다. 동작 이름은 탭에 놓인 것을 item이라고 부른다(`pane: close active item`) | `D:migrate/vs-code`, Open or Create a Project. `D:all-actions` |

### 9.2 탭 열기와 닫기

| 일 | 동작(`D:all-actions`) | Windows 키(문서) | 키의 출처 |
|---|---|---|---|
| 새 빈 문서 | `workspace: new file` | 확인하지 못함. Linux에서는 `ctrl-n`이 새 탭을 만든다 [Linux] | `D:key-bindings`, Forward keys to terminal |
| 파일이나 폴더 열기 | `workspace: open` | `ctrl-o` [W] [예시] | `D:getting-started`, 1. Open a Project. `D:vim`, Restoring common text editing and Zed keybindings |
| 파일 찾기로 열기 | `file finder: toggle` | `ctrl-p` [W] [표기] | `D:getting-started`, 2. Learn the Essential Commands. `D:finding-navigating`, File Finder |
| 지금 탭 닫기 | `pane: close active item` | 확인하지 못함. macOS는 `Cmd + W`다 [macOS] | `D:migrate/vs-code`, Common Shared Keybindings |
| 여러 탭 닫기 | `pane: close other items`, `pane: close items to the left`, `pane: close items to the right`, `pane: close all items`, `pane: close clean items` | 확인하지 못함 | 문서에 없다 |

- **닫기 단추.** 탭에 포인터를 올리면 보인다(`tabs.show_close_button` 기본 `hover`. 다른 값은 `always`, `hidden`). 탭의 오른쪽에 있다(`tabs.close_position` 기본 `right`).
- **닫은 뒤 활성이 되는 탭.** 바로 전에 열려 있던 탭이다(`tabs.activate_on_close` 기본 `history`). `neighbour`는 오른쪽 이웃, `left_neighbour`는 왼쪽 이웃이다.
- **탭이 없는 창에서 닫기.** `when_closing_with_no_tabs`의 기본값은 `platform_default`다. Windows에서 그것이 창을 닫는 것인지는 문서에 없다(확인하지 못함).
- **탭 수의 상한.** 없다(`max_tabs` 기본 `null`).
- **열린 파일이 디스크에서 지워지면.** 탭은 남고 제목에 취소선이 그어진다(`close_on_file_delete` 기본 false). 그 설정을 켜도 저장 안 된 변경이 있는 탭은 닫지 않는다.
- **이미 열린 파일을 다시 열 때.** `reveal_if_open`의 기본값은 false다. 켜면 활성 pane에 열지 않고 그 파일이 열려 있는 pane을 드러낸다.
- **탭의 메뉴.** 탭을 오른쪽 단추로 누르면 메뉴가 뜬다. `D:git`이 적은 항목은 "View File History"다. 같은 쪽은 탭에서 "Open File Permalink"와 "Copy File Permalink"도 쓸 수 있다고 적는다. 항목 전체는 문서에 없다(확인하지 못함).
- **빈 pane.** 가운데 pane이 비면 환영 쪽이 보이고, 다른 pane이 비면 보통의 빈 상태가 보인다(`D:getting-started`, Welcome Page).
- 파일 찾기 화면의 절은 이 문서에 아직 없다. 설정 창을 닫는 키는 3.2절에 있고 다른 문맥이다.

### 9.3 탭 전환

| 일 | 동작(`D:all-actions`) | Windows 키(문서) | 키의 출처 |
|---|---|---|---|
| 다음 탭, 이전 탭 | `pane: activate next item`, `pane: activate previous item` | 확인하지 못함. macOS는 `Cmd + Opt + Arrow`다 [macOS] | `D:migrate/vs-code`, Common Shared Keybindings |
| 번호로 고르기, 마지막 탭 | `pane: activate item`, `pane: activate last item` | 확인하지 못함 | 문서에 없다 |
| 탭 전환기 | `tab switcher: toggle` | `ctrl-tab` [표기] | `D:tab-switcher` |
| 위치 이력의 앞뒤 | `pane: go back`, `pane: go forward` | 확인하지 못함 | 문서에 없다 |

탭 전환기(`D:tab-switcher`):

- 열린 탭을 최근에 쓴 순서로 보인다.
- `ctrl-tab`으로 열면 `ctrl`을 누르고 있는 동안 떠 있다. `tab`을 누를 때마다 다음 항목으로 가고 `shift`를 더하면 거꾸로 간다. `ctrl`을 떼면 고른 항목이 확정되고 전환기가 닫힌다.
- 열려 있는 동안의 키 [표기]: `down`과 `up`으로 옮긴다. `ctrl-enter`로 확정하고 닫는다. `escape`로 닫고 처음의 탭으로 돌아간다. `ctrl-backspace`로 고른 탭을 닫는다.
- 목록을 옮겨 다니면 pane의 활성 항목이 따라 바뀐다. `tab_switcher.show_file_preview`(기본 true)를 끄면 확정할 때까지 파일을 보이지 않는다.
- `tab switcher: toggle all`은 모든 pane의 탭을 보인다. 기본 키가 없다고 적혀 있다.

탭 막대에는 이력 단추가 있다(`tab_bar.show_nav_history_buttons` 기본 true).

### 9.4 저장, 저장 안 된 문서, 닫을 때의 확인

- **저장.** `workspace: save`는 `ctrl-s`다 [W] [예시] (`D:multibuffers`, Editing in a multibuffer. `D:vim`, Restoring common text editing and Zed keybindings). `workspace: save as`, `workspace: save all`, `workspace: save without format`, `workspace: format and save`가 있다. 이 넷의 Windows 키: 확인하지 못함.
- **자동 저장.** 기본은 꺼져 있다(`autosave` 기본 `off`). 다른 값은 `on_focus_change`, `on_window_change`, `after_delay`다. `after_delay`에서는 저장 안 된 탭을 닫을 때 기한 전이라도 저장한다고 적혀 있다.
- **저장 안 된 표시.** 문서 사이트는 저장 안 된 문서의 탭이 어떻게 보이는지 적지 않는다(확인하지 못함).
  - 문서가 적은 탭 제목의 표시는 둘이다. preview 탭은 기울임꼴이고(9.5절), 디스크에서 지워진 파일은 취소선이다(9.2절).
  - 탭의 다른 표시는 기본으로 꺼져 있다. `tabs.git_status` false, `tabs.file_icons` false, `tabs.show_diagnostics` `off`다.
- **닫을 때의 확인.**
  - Zed에는 저장을 묻는 확인 창이 있다. 문서는 그것을 "confirmation prompts"라고 부르고 문구의 예로 "Do you want to save?"를 든다(`D:visual-customization`, Workspace).
  - 확인 창은 기본으로 시스템 대화상자다(`use_system_prompts` 기본 true). false면 Zed가 직접 그린 창을 쓴다. Linux에서는 이 설정과 무관하게 직접 그린 창을 쓴다.
  - 앱을 닫을 때는 기본으로 묻지 않는다. `session.restore_unsaved_buffers`는 다시 시작할 때 저장 안 된 버퍼를 복원할지를 정하고 기본값이 true다. 그 설명이 "true면 앱을 닫을 때 저장 안 된 파일을 저장할지 버릴지 묻지 않는다"다(`D:reference/all-settings`, Session).
  - 앱을 닫기 전의 확인도 기본으로 없다(`confirm_quit` 기본 false).
  - 저장 안 된 변경이 없는 탭만 닫는 동작이 따로 있다(`pane: close clean items`).
  - 저장 안 된 탭 하나를 닫을 때 확인 창이 뜨는지, 선택지의 문구와 순서와 기본 단추, 여러 탭을 한꺼번에 닫을 때의 처리는 문서에 직접 적혀 있지 않다(확인하지 못함).
  - 프로젝트 패널에서 파일을 지우거나 휴지통에 넣을 때의 확인 창은 저장 안 된 변경이 있으면 경고한다(`D:project-panel`, Trash and Delete).

### 9.5 preview 탭

출처는 `D:reference/all-settings`의 Preview tabs와 `D:project-panel`의 Navigating이다.

- pane 하나에 preview 탭은 많아야 하나다. 다른 파일을 preview로 열면 그 자리를 차지한다. 이미 열린 파일로 옮겨 가는 것은 preview 탭을 닫지 않는다.
- preview 탭의 파일 이름은 기울임꼴이다.
- 보통 탭으로 바뀌는 때: 파일을 두 번 누른다. 탭의 머리를 두 번 누른다. `project panel: open permanent`를 쓴다. 파일을 고친다. 다른 pane으로 끈다. 탭을 고정한다(`pane: toggle pin tab`). `pane: toggle preview tab`을 쓴다.
- 프로젝트 패널에서 가운데 단추로 누르면 preview를 건너뛰고 보통 탭으로 연다.
- 기본값:

  | 설정(`preview_tabs` 아래) | 기본값 | preview로 여는 때 |
  |---|---|---|
  | `enabled` | true | 기능 전체 |
  | `enable_preview_from_project_panel` | true | 프로젝트 패널에서 한 번 누르거나 `project panel: open`(`space` [표기])으로 열 때 |
  | `enable_preview_from_file_finder` | false | 파일 찾기에서 고를 때 |
  | `enable_preview_from_multibuffer` | true | multibuffer에서 열 때 |
  | `enable_preview_multibuffer_from_code_navigation` | false | 코드 이동이 multibuffer를 열 때 |
  | `enable_preview_file_from_code_navigation` | true | 코드 이동이 파일 하나를 열 때 |
  | `enable_keep_preview_on_code_navigation` | false | 코드 이동으로 떠날 때 preview 탭을 그대로 둘지 |

### 9.6 탭의 순서, 고정, 닫힌 탭 다시 열기, 복원

- **순서 바꾸기.** `pane: swap item left`, `pane: swap item right`(`D:all-actions`). Windows 키: 확인하지 못함.
- **끌기.** 문서는 탭을 다른 pane이나 다른 분할로 끄는 것을 적는다(`D:reference/all-settings`, Preview tabs. `D:debugger`, Working with Split Panes). 같은 pane 안에서 끌어 순서를 바꾸는 것은 문서에 없다(확인하지 못함).
- **새 탭이 들어가는 자리.** 활성 탭의 옆인지 끝인지 문서에 없다(확인하지 못함).
- **고정.** `pane: toggle pin tab`, `pane: unpin all tabs`. 고정한 탭도 기본으로 같은 줄에 둔다(`tab_bar.show_pinned_tabs_in_separate_row` 기본 false). 고정한 탭의 모양과, 닫기 동작이 고정한 탭을 어떻게 다루는지는 문서에 없다(확인하지 못함).
- **닫힌 탭 다시 열기.** `pane: reopen closed item`은 가장 최근에 닫은 항목을 다시 연다. Windows 키: 확인하지 못함. `workspace: clear navigation history`는 앞뒤 이력, 최근에 연 파일, 최근에 닫은 탭을 모두 지우고 되돌릴 수 없다고 적혀 있다.
- **복원.**
  - 열린 탭과 pane, 파일마다의 스크롤 위치는 로컬 데이터베이스에 저장된다(3.3절. `D:troubleshooting`, Startup and Workspace Issues).
  - 시작할 때는 닫을 때 열려 있던 작업공간을 모두 복원한다(`restore_on_startup` 기본 `last_session`). 다른 값은 `last_workspace`, `empty_tab`, `launchpad`다.
  - 파일을 다시 열면 앞의 상태를 되살리려고 한다(`restore_on_file_reopen` 기본 true). 상태는 pane마다 저장된다. 어떤 상태인지는 그 항목이 적지 않는다.
  - 저장 안 된 버퍼의 복원은 9.4절에 있다.

### 9.7 pane 분할

| 일 | 동작(`D:all-actions`) | Windows 키(문서) |
|---|---|---|
| 분할 | `pane: split right`, `pane: split left`, `pane: split up`, `pane: split down`, `pane: split horizontal`, `pane: split vertical` | 확인하지 못함. macOS는 `Cmd + K, Arrow Keys`다 [macOS] (`D:migrate/vs-code`, Different Keybindings) |
| 지금 탭을 데리고 분할 | `pane: split and move right`, `pane: split and move left`, `pane: split and move up`, `pane: split and move down` | 확인하지 못함 |
| pane 사이의 이동 | `workspace: activate pane left`, `workspace: activate pane right`, `workspace: activate pane up`, `workspace: activate pane down`, `workspace: activate next pane`, `workspace: activate previous pane` | 확인하지 못함 |
| 탭을 다른 pane으로 | `workspace: move item to pane`, `workspace: move item to pane in direction` | 확인하지 못함 |
| pane 합치기 | `pane: join all`, `pane: join into next` | 확인하지 못함 |
| pane 크게 보기 | `workspace: toggle zoom`, `workspace: toggle editor zoom` | 확인하지 못함 |

- **방향의 기본값.** `pane_split_direction_horizontal`은 `down`, `pane_split_direction_vertical`은 `right`다.
- **끌어 놓아 분할.** 파일을 pane의 가장자리 쪽에 놓으면 분할로 열린다. 가장자리의 크기는 `drop_target_size`(기본 0.2)다.
- **활성 pane의 표시.** `active_pane_modifiers.border_size`의 기본값은 0.0(테두리 없음), `inactive_opacity`의 기본값은 1.0(비활성 pane을 흐리게 하지 않음)이다. 기본값에서는 이 두 설정이 활성 pane을 따로 표시하지 않는다.
- **탭 막대의 단추.** new, split, zoom 단추가 있다(`tab_bar.show_tab_bar_buttons` 기본 true. 단추의 이름은 `D:visual-customization`, Editor Tabs의 주석).
- 분할과 탭의 배치는 프로젝트마다 보존된다(`D:windows-and-projects`, Working with Multiple Projects).
- **hbstudio 쪽.** pane 분할은 첫 릴리스에 없다(ux.md 1절, 2.1절).

### 9.8 탭 막대의 모양

- 탭 막대는 기본으로 보인다(`tab_bar.show` 기본 true). `editor: toggle tab bar`로 켜고 끈다.
- **색.** `tab_bar.background`, `tab.inactive_background`, `tab.active_background`(2.2절). 활성 탭의 바탕은 편집기의 바탕과 같은 값이다(2.4절).
- **창 제목.** `window_title_format`의 기본값은 `${projectName}${separator}${fileName}`이다. 프로젝트 이름과 활성 파일의 이름을 구분자로 잇는다.
- **문서에 없는 것(확인하지 못함).** 탭의 높이와 폭. 긴 제목의 줄임. 탭이 넘칠 때의 동작. 이름이 같은 파일의 구분 표시. 치수는 (다)다(1.2절).

## 10. 명령 팔레트 기준

출처 표기와 키의 표시는 8.1절과 같다.

### 10.1 여는 키

- 동작은 `command palette: toggle`이다(`D:all-actions`).
- Windows 키는 `ctrl-shift-p`다 [W] [표기]. 글로 적은 곳은 `D:troubleshooting`("`ctrl-shift-p` on Windows / Linux")과 `D:getting-started`(2. Learn the Essential Commands의 표, Linux/Windows 칸)이고, 키 표기는 `D:command-palette`에 있다.
- vim 모드에서는 `:`로도 연다(`D:vim`, Command palette). JetBrains 키맵에서는 `shift shift`다(`D:migrate/webstorm`).

### 10.2 검색

- 몇 글자를 치면 명령이 걸러지고 Enter로 실행한다(`D:finding-navigating`, Command Palette).
- 예: `new file`을 치면 목록이 `workspace: new file`로 좁혀진다(`D:command-palette`).
- **맞추는 규칙.** 문서 색인은 이 쪽을 "Fuzzy search commands, key bindings, and editor actions."라고 소개한다(`D:llms.txt`). 쪽의 본문은 규칙을 적지 않는다. 글자가 떨어져 있어도 맞는지, 점수를 어떻게 매기는지는 확인하지 못함.
- **순서.** 명령을 쓴 이력으로 순위를 매긴다(`command_palette.use_command_history` 기본 true). 꺼도 이력은 지워지지 않는다고 적혀 있다. 이력이 없을 때의 순서는 문서에 없다(확인하지 못함).
- **별칭.** `command_aliases`(기본 `{}`)는 검색어가 정확히 맞으면 다른 검색어나 동작 이름으로 바꾼다. 문서의 예시는 `W`를 `workspace::Save`로 바꾸는 것이다.
- `command palette: remove selected`라는 동작이 있다. `D:all-actions`에 설명이 비어 있다.
- 검색어가 비었을 때의 목록과 맞는 것이 없을 때의 표시: 확인하지 못함.

### 10.3 항목에 보이는 것

- **이름.** `이름공간: 동작`의 꼴이고 소문자 낱말이다. 예는 `workspace: new file`, `editor: move line up`, `zed: open settings`다. 문서는 "`zed: ...`나 `editor: ...` 꼴의 명령"이라고 적는다(`D:command-palette`). `D:all-actions`는 이 이름과 키맵 이름(`workspace::NewFile`)을 함께 적는다.
- **키.** 문서는 단축키를 잊으면 팔레트에서 찾으라고 적는다(`D:getting-started`, 2. Learn the Essential Commands). 항목의 줄 어디에 어떤 모양으로 키가 보이는지는 문서의 글에 없다(확인하지 못함). `D:command-palette`에 팔레트의 그림이 있으나 열지 않았다(8.1절).
- **단추.** 팔레트의 왼쪽 아래에 `Change Keybinding`과 `Add Keybinding` 단추가 있다(`D:key-bindings`, Keymap Editor).
- 항목에 설명 글이나 아이콘이 보이는지: 확인하지 못함.

### 10.4 실행과 닫기

- Enter로 고른 명령을 실행한다(`D:finding-navigating`, Command Palette. `D:command-palette`는 Return이라고 적는다).
- 목록 부품에 공통인 동작이 있다: `menu: confirm`, `menu: cancel`, `menu: select next`, `menu: select previous`, `menu: select first`, `menu: select last`, `menu: secondary confirm`(`D:all-actions`). 팔레트에서 이 동작들의 키(위와 아래, 닫기)는 문서에 직접 적혀 있지 않다(확인하지 못함). 같은 종류의 목록인 탭 전환기는 `down`, `up`, `escape`다(9.3절).
- 여는 동작의 이름이 toggle이다. 열린 팔레트에서 같은 키로 닫히는지는 문서에 없다(확인하지 못함).
- 닫은 목록을 다시 여는 동작이 있다(`workspace: reopen last picker`).
- 팔레트의 바깥을 누르면 닫히는지, 실행한 뒤 포커스가 어디로 가는지: 확인하지 못함.

### 10.5 팔레트에 나오는 항목의 범위

- 팔레트는 Zed의 동작에 닿는 주된 길이다(`D:command-palette`).
- 범위를 적은 문장은 쪽마다 조금 다르다. `D:getting-started`는 "every action", `D:finding-navigating`은 "almost everything", `D:key-bindings`(Actions)는 "팔레트에서 찾으면 대부분을 찾을 수 있다"고 적는다. `D:key-bindings`는 동작의 목록이 문서로 없다고도 적는데, `D:all-actions` 쪽이 따로 있다.
- 지금 쓸 수 없는 동작이 숨는 예가 하나 적혀 있다. `editor: format selections`는 쓰는 formatter가 범위 정리를 지원하지 않으면 숨는다(`D:all-actions`). 어떤 동작이 언제 숨는지의 일반 규칙은 문서에 없다(확인하지 못함).
- 인자가 필요한 동작(번호를 받는 `pane: activate item` 같은 것)이 팔레트에 나오는지: 확인하지 못함.
- 개발용 동작(`dev: open key context view`)도 팔레트에서 실행한다(`D:key-bindings`, User Keymaps).
- **hbstudio 쪽.** 목록에는 실제로 동작하는 것만 넣는다(ux.md 2.1절, 설계 10장).

## 11. ux.md와의 대응

ux.md 4절의 "최소 기능" 표에서 위젯의 몫인 묶음 여섯과, 2.1절의 문서 탭 줄과 명령 팔레트 줄이 이 문서의 어느 항목에 기대는지다. "근거 없음" 칸은 Zed 문서 사이트에서 찾지 못한 것이다. 그 항목은 ux.md가 정하거나 소유자 확인으로 넘어간다(6.1절).

| ux.md의 줄 | 기능 | 근거인 절과 항목 | 근거 없음 |
|---|---|---|---|
| 4절 캐럿과 선택 | 자유 캐럿 | 8.2절의 이동 동작, 낱말의 경계, 캐럿의 모양 | 이동의 Windows 키 전부 |
| 4절 캐럿과 선택 | 여러 줄 선택 | 8.2절의 선택 동작, 마우스, 선택의 모양 | 선택 확장의 Windows 키(`ctrl-a`의 예시 말고는 없다). 세 번 누르기와 Shift+누르기 |
| 4절 줄 편집 | 블록 들여쓰기와 내어쓰기 | 8.3절의 동작 표와 설정 표 | Windows 키. Tab 키가 들여쓰기가 되는 조건 |
| 4절 줄 편집 | 주석 켜고 끄기 | 8.4절 | 문서의 키 표기가 Windows의 기본 키인지. 선택이 없을 때와 섞인 선택의 결과 |
| 4절 줄 편집 | 줄 옮기기와 복제 | 8.5절 | Windows 키. 여러 줄 선택에서의 동작 |
| 4절 클립보드 | 잘라내기, 복사, 붙여넣기(여러 줄 포함) | 8.6절 | 선택이 없을 때의 잘라내기와 복사. 여러 줄 붙여넣기의 자리 규칙 |
| 4절 찾기 | 찾기와 바꾸기 | 8.7절 | 다음, 이전, 바꾸기, 닫기의 키. 막대의 배치와 일치 개수의 표시 |
| 4절 이력 | 되돌리기 | 8.8절 | 편집기의 Windows 키. 되돌리기 한 번의 범위 |
| 4절 입력 | IME 조합 | 근거 없음. Zed 문서에 IME의 설명이 없다(8.11절). gpui 쪽 근거는 `hbs_ui.md`에 있다 | 전부 |
| 2.1절 문서 탭과 가운데 영역 | 탭 | 9.1절, 9.2절, 9.3절, 9.5절, 9.6절, 9.8절 | 새 문서, 닫기, 다음·이전 탭의 Windows 키. 탭의 치수와 넘침 |
| 2.1절 문서 탭과 가운데 영역 | 저장 안 된 표시 | 근거 없음(9.4절). 문서가 적은 탭 제목의 표시는 기울임꼴과 취소선뿐이다 | 전부 |
| 2.1절 문서 탭과 가운데 영역 | 닫기 확인 | 9.4절: 확인 창이 있다는 것, 기본이 시스템 대화상자라는 것, 앱을 닫을 때는 기본으로 묻지 않는다는 것 | 탭 하나를 닫을 때 뜨는지. 선택지의 문구, 순서, 기본 단추 |
| 2.1절 문서 탭과 가운데 영역 | pane | 9.1절, 9.7절 | 분할의 Windows 키 |
| 2.1절 명령 팔레트, 파일 찾기 | command palette | 10.1절~10.5절 | 맞추는 규칙. 항목의 줄에서 키가 보이는 자리. 위·아래와 닫기의 키. 동작이 숨는 일반 규칙 |

- 같은 줄의 파일 찾기(file finder)는 이 문서에 절이 없다. 여는 키만 9.2절에 있다.
- ux.md 4절의 "언어 도움" 묶음(완성, 줄 안 진단과 빠른 수정, outline)은 위젯의 몫이 아니고 이 문서에 절이 없다.
- 8.9절과 8.10절(gutter, 현재 줄 강조, 스크롤, soft wrap)은 4절의 표에 줄이 없다. ux.md 9절의 "토큰 대응" 표에서 문서 편집기 줄과 스크롤바 줄, 7.1절의 gutter 줄이 기대는 Zed 쪽 사실이다.
- ux.md 7.1절의 Ctrl-Shift-P(명령 팔레트)와 Ctrl-P(파일 찾기)의 근거는 10.1절과 9.2절이다.
