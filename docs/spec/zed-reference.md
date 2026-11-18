# Zed 기준 참고서

| 항목 | 내용 |
|---|---|
| 요청 | 매니저 → reviewer-hbstudio-2, 2026-11-16(조율 폴더의 요청 파일) |
| 사용자 지시 | "zed를 많이 참고해줘. 특히 appearance, 설정, AI 대화 관련해서는 필요한 부분 참고해서 가져가도 될 듯. 에디터를 따라하라는 건 아니야. 기능적으로 zed와 방향이 다르니까." (2026-11-16) |
| 기준 버전 | Zed v1.28.1, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`(2026-11-11). hbstudio가 gpui를 고정한 커밋과 같다(`dependencies.md` 1장). 웹 자료는 2026-11-16에 읽었다 |
| 독자 | 매니저, UI 개발자(dev-b, dev-d), AI 연동 개발자 |
| 상태 | 기준 자료. 조사 reviewer-hbstudio-2(자체 검증 107건), 독립 표본 점검 reviewer-hbstudio-1(32건 중 29건 일치, 2026-11-17) |

## 0. 읽는 법

- **출처 표기.** `Z:경로:줄`은 위 커밋의 Zed 저장소 파일이다. (https://github.com/zed-industries/zed/tree/e8bc16acee5ae1937600d571d441c4b5d7b0d288). cargo의 git 체크아웃에서 읽었다. URL은 웹 출처다. hbstudio 문서는 파일 이름과 절로 적는다.
- **라이선스 구분.** (가) 라이선스가 허용해 그대로 가져올 수 있는 값과 자산. (나) 공개된 모양과 동작을 보고 직접 구현할 것. (다) GPL 코드 없이는 얻을 수 없는 것. (다)는 우리가 정한다.
- **확인 수준.** 조사 에이전트 넷이 주제별로 출처를 달았다. 별도 검증 에이전트 넷이 그 핵심 주장 107개를 출처에서 다시 열어 판정했다(6.2절). 본문의 정정은 검증 결과를 반영했다. 일부만 확인됐거나 남은 의문이 있으면 "(확인 필요)"를, 출처에서 찾지 못했으면 "미확인"을 붙였다. 6.2절의 검증 대상이 아닌 세부 사실은 조사 때 한 번만 출처를 확인한 것이다.
- **[출발점]** 표시는 ux.md 0절과 같은 뜻이다. 매니저가 제안하는 시작값이고, 담당 개발자가 근거를 들어 바꿀 수 있다.
- **지킨 경계.** GPL 크레이트의 Rust 소스는 열지 않았다. 로컬 체크아웃에서 연 것은 `docs\`, `assets\settings\`, `assets\keymaps\`, `assets\themes\one\`, `assets\fonts\`·`assets\icons\`의 라이선스 파일과 파일 이름 목록, Apache-2.0인 `crates\gpui`·`gpui_windows`·`gpui_platform`·`gpui_macros`뿐이다. 웹 검색이 GPL 소스의 요약을 돌려준 경우가 세 번 있었다. 그 내용은 쓰지 않았다. ACP 어댑터 두 개(claude-agent-acp, codex-acp)는 LICENSE가 Apache-2.0임을 확인한 뒤 동작 확인용으로 소스를 읽었다. 옮긴 코드는 없다. 실제 에이전트와 CLI는 실행하지 않았다.

## 요약

1. **모양(가).** One Dark와 One Light의 UI 토큰 값을 v1.28.1 `one.json`에서 전부 읽었고, 검증에서 불일치 0건이었다(2.2절). 라이선스는 MIT이고 저작권자는 "2014 GitHub Inc."다. ux.md 9절의 One Dark 값은 v1.28.1과 모두 같다. 다만 토큰 이름과 빠진 토큰을 보완해야 한다(2.3절).
2. **치수(다).** 간격, 요소 높이, 모서리 반경은 공개 자료에 없다. 공개된 원칙은 "1rem = `ui_font_size`(16)"와 4px grid 예시뿐이다. ux.md 9절의 "간격은 우리가 정한다"가 그대로 맞다.
3. **설정.** Zed의 설정 모델은 사람이 고치는 파일과 설정 화면이 같은 파일을 쓰는 방식이다. hbstudio에 의미가 있는 Zed 설정은 **테마 모드**(system/light/dark), **UI 글꼴 크기**, **내용 글꼴 크기** 셋뿐이라고 판단한다. 나머지(글꼴 이름, 밀도, dock 위치, 키맵, 에이전트 인자·환경 변수, 도구 권한 정책, MCP 등록)는 두지 않는 것을 권고한다(3.4절).
4. **AI 대화.** Zed가 외부 에이전트를 붙이는 방식은 hbstudio 계획과 뼈대가 같다(ACP, 벤더 CLI 로그인, 에이전트가 주는 `configOptions`로 모델·모드 선택). 크게 다른 점이 둘 있다.
   - Zed는 에이전트가 사용자 파일을 직접 고치고 나중에 검토한다. 체크포인트는 1.27.0에서 없앴다.
   - Zed는 사용자 MCP 서버를 에이전트에 넘기고, 에이전트가 자기 설정의 MCP를 쓰는 것도 정상으로 본다.

   hbstudio는 두 가지 모두 하지 않는다.
5. **MCP 상속(결정 대기 3번).** ACP 명세에서 `session/new`의 `mcpServers`는 "연결해야 할 목록"이지 허용 목록이 아니다.
   - Claude에는 공개 수단이 있다(`strictMcpConfig`). 어댑터 경로로 넘길 수 있는 구조이지만 실행으로 확인하지 않았다.
   - Codex는 ACP 경로에서 쓸 깔끔한 수단을 찾지 못했다.
   - Copilot은 수단이 일부만 있다(4.5절).

## 1. 적용 원칙

### 1.1 따르는 것과 따르지 않는 것

| 범위 | Zed에서 따르는 것 | 따르지 않는 것 (에디터 기능) |
|---|---|---|
| 모양 | One 테마 토큰과 값, 바탕 3층(background / surface / elevated_surface), element·ghost_element의 상태 단계, 테두리 용도, 상태 색, 아이콘 계열(Lucide), 1rem = UI 글꼴 크기 | 구문 강조 46키, 테마 확장과 테마 마켓, `theme_overrides`, 아이콘 테마, ligature·글꼴 기능 |
| 구성 | 사용자 정의 제목 표시줄과 앱 메뉴, 상태 표시줄의 패널 버튼, 패널 dock 개념, 디버그 패널의 구성, 디버거 키 배치와 문맥 | 패널 재배치(dock 위치 설정), Agentic/Classic 배치 전환, 탭·pane 분할, multi-buffer, 프로젝트 패널, git 패널, 터미널, minimap |
| 설정 | 기본값 + 사용자 설정 한 층, 설정 화면이 파일과 같은 내용을 쓰는 것, 바꾸면 바로 반영·저장, 설정과 UI 상태의 분리, 깨진 설정의 알림 | 프로젝트 설정 층, release channel·OS 블록, 설정 프로필, `base_keymap`, vim/helix 모드, 언어별 설정, LSP·format, 확장 |
| AI 대화 | ACP로 외부 에이전트 연결, 에이전트를 고른 대화, 입력란과 대기열, 모델·모드 선택기를 에이전트가 준 선택지로 그리기, 도구 호출 카드, 권한 카드, 입력란 위 변경 요약 막대와 검토 열기, 전체·개별 수락·거절, 완료·권한 대기 알림 | Zed Agent(자체 에이전트 루프), 프로필(Write/Ask/Minimal), Skills, 규칙 파일, text/terminal thread, parallel agents와 worktree 격리, 에이전트가 사용자 파일을 직접 고치는 것, 사용자 MCP 서버 전달, OS 샌드박스 |

### 1.2 라이선스 경계

| 구분 | 무엇 | 조건과 근거 |
|---|---|---|
| (가) | One Dark / One Light 색 값 | MIT, "Copyright (c) 2014 GitHub Inc." (`Z:assets/themes/one/LICENSE:1-3`). `one.json`의 `author`는 "Zed Industries"지만 고지에는 LICENSE의 저작권자를 적는다. ux.md 9절의 "파일을 읽어 들이지 않고 값을 다시 적는다"는 방식이 이 조건에 맞다 |
| (가) | 아이콘 | upstream Lucide. ISC이고, Feather에서 온 부분은 MIT(Copyright (c) 2013-present Cole Bemis) (https://lucide.dev/license). Zed의 `assets/icons/LICENSES`도 Lucide ISC와 Feather MIT를 적는다. 하지만 그 폴더에는 Zed 전용 그림과 벤더 로고가 섞여 있어 쓰지 않는다(2.10절) |
| (가) | 설정 이름, 기본값, 키 배치, 선택지 문자열 | 사실로서 참고한다. `default.json`과 키맵 파일의 주석 원문은 통째로 옮기지 않는다(그 파일들의 별도 라이선스는 미확인) |
| (가) | ACP 명세의 메서드·필드·값 이름 | ACP 명세와 레지스트리 저장소는 Apache-2.0 (https://github.com/agentclientprotocol/registry) |
| (가) | gpui 예제와 API | Apache-2.0. 고쳐 쓰면 `quality-rules.md` LC-3대로 출처를 남긴다 |
| (가)이지만 보류 | IBM Plex Sans, Lilex | 둘 다 SIL OFL 1.1, Plex는 Reserved Font Name (`Z:assets/fonts/ibm-plex-sans/license.txt:1-3`, `Z:assets/fonts/lilex/OFL.txt:1-3`). OFL은 허용 라이선스 목록 밖이고 한글 글리프가 없다(`dependencies.md`, S2) |
| (나) | 위젯 전부, 설정 화면, AI 패널, 권한 카드, 변경 검토 | 공개된 모양과 동작만 보고 직접 만든다 |
| (다) | 요소 높이·패딩·반경·그림자, 컴포넌트별 상태 표현의 세부, `ui_density`의 배율, 화면 문구, One 테마에 없는 토큰(indent guide, debugger)의 값 | GPL인 `crates/ui`·`theme`에만 있다. 우리가 정하고 근거를 적는다 |

### 1.3 Zed와 hbstudio 규칙이 부딪칠 때

hbstudio 규칙이 이긴다(`AGENTS.md` 2절, `quality-rules.md` FB·ER). 조사에서 확인한 충돌은 다음과 같다.

| Zed의 동작 | hbstudio 규칙 | 근거 |
|---|---|---|
| 잘못된 설정값을 조용히 보정한다: `auto_compact.threshold`는 90%로, 사이드바 폭은 200–800으로 clamp | 오류나 빈 값을 조용히 기본값으로 바꾸지 않는다(FB-1, ER-4) | `Z:docs/src/ai/agent-settings.md:83`, `Z:docs/src/reference/all-settings.md:178` |
| 에이전트가 프로젝트 파일을 직접 고치고, 사용자가 나중에 Keep/Reject한다 | 에이전트는 별도 작업공간에서만 일한다(계획 5.4, ADR 0006) | `Z:docs/src/ai/agent-panel.md:117-126` |
| Zed의 MCP 서버를 외부 에이전트에 넘기고, 에이전트가 자기 설정의 MCP를 읽는 것도 정상으로 본다 | 명령 지식은 조회 전용 통로로만 준다(AI-3, AI-5) | `Z:docs/src/ai/mcp.md`, `Z:docs/src/ai/external-agents.md:134-135, 196-200` |
| 선택기에서 고른 것(모델, 테마, 도구 "Always")을 설정 파일에 쓴다 | 마지막 에이전트 같은 선택은 UI 상태다(ST-1) | `Z:docs/src/themes.md:14`, `Z:docs/src/ai/agent-settings.md:182-186`, `Z:docs/src/ai/tool-permissions.md:188` |
| `assets/icons`에 Lucide와 Zed 전용 그림, 벤더 로고가 섞여 있다 | 아이콘은 upstream Lucide에서만 가져온다(LC-4) | `Z:assets/icons/LICENSES`, 파일 이름 목록 |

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

### 2.3 ux.md 9절과의 대조

**값.** 적힌 One Dark 값은 v1.28.1과 모두 같다. ux.md는 "Zed main에서 읽음"이라고 적었는데, 고정 커밋(v1.28.1)에서 읽은 값과도 같다. 출처를 고정 커밋으로 바꿔 적기를 권한다.

**토큰 이름과 빠진 것.**
- "element / hover / active·selected"는 `element.background / element.hover / element.active, element.selected`다.
- `ghost_element.*`(바탕 투명, hover 이후는 element와 같음)가 없다.
- `element.disabled`, `ghost_element.disabled` #2e343e가 없다.
- 아이콘 줄에 `icon.disabled` #878a98, `icon.placeholder` #a9afbc가 없다. `icon.placeholder`는 `text.placeholder`와 값이 다르다.
- "선택"과 "커서"는 최상위 토큰이 아니라 `players[0].selection`, `players[0].cursor`다.
- "스크롤 막대"는 `scrollbar.thumb.background`다. `.hover_background`, `.thumb.border`, `track.border`가 없다.
- "검색 일치"는 `search.match_background`다. `search.active_match_background`가 없다.
- `title_bar.inactive_background`(비활성 창), `elevated_surface.background`(메뉴·팝업·대화상자)가 없다.
- 상태 색은 error만 `.background`와 `.border`가 있다. `predictive`, `unreachable`, `renamed`, `hidden`, `ignored`, `version_control.word_*`, `version_control.conflict_marker.*`가 없다.
- ux.md 9절의 "One Light 값은 조사 결과에 없다"는 이제 2.2절 표로 채울 수 있다.

### 2.4 hbstudio 화면 요소와 토큰 [출발점]

토큰의 용도는 테마 schema 설명을 따른다. 어느 hbstudio 요소에 대응시키는지는 매니저의 제안이다.

| hbstudio 요소 | 토큰 | 근거 |
|---|---|---|
| 창 바탕, 제목 표시줄, 상태 표시줄 | `background`, `title_bar.background`(비활성 창은 `title_bar.inactive_background`), `status_bar.background` | schema: background = "app background and blank panels or windows". One에서 셋이 같은 값 |
| 좌·우·하단 패널, 탭 막대, 비활성 탭 | `panel.background` = `surface.background`, `tab_bar.background`, `tab.inactive_background` | schema: surface = "grounded surfaces like a panel or tab" |
| 중앙 내용(슬롯 카드 영역, 다이어그램), 활성 탭, 패널의 도구 막대 | `editor.background`, `tab.active_background`, `toolbar.background` | Zed에서 이 셋은 같은 값이고 주 내용 영역의 바탕이다 |
| 원문 줄 목록 | `editor.background`, `editor.active_line.background`, `editor.line_number`, `editor.active_line_number`, `editor.hover_line_number` | 줄 목록은 Zed 버퍼와 같은 성격이다 |
| 메뉴, 콤보 목록, 팝업, 대화상자, 명령 검색, 툴팁 | `elevated_surface.background` + `border` | schema: "elevated surfaces, like a context menu, popup, or dialog" |
| 버튼, 입력란 바탕 | `element.*` | schema: element는 놓인 표면과 바탕이 다르다 |
| 목록 행, 트리 행, 아이콘 버튼 | `ghost_element.*` | schema: ghost_element는 놓인 표면과 바탕이 같다 |
| 키보드 포커스 | `border.focused` | schema: "like keyboard focused list item" |
| 선택된 체크, 켜진 필터 | `border.selected`, `text.accent` | schema |
| 비활성 | `*.disabled`(element, ghost_element, text, icon, border) | schema |
| 영역 구분선 | `border.variant` | schema: "a visual divider between two sections" |
| 상태와 출처 라벨(ux.md 3절) | `error`, `warning`, `success`, `info`, `hint`와 각각의 `.background`, `.border` | ux.md 3절의 [출발점] |
| 변경 검토의 추가·수정·삭제 행 | `created`, `modified`, `deleted`(+ `.background`, `.border`) | 2.5절의 충돌을 먼저 정한다 |
| 검색 일치 | `search.match_background`, `search.active_match_background` | |
| 끌어 놓기 대상 | `drop_target.background` | |
| 글자 선택, 커서 | `players[0].selection`, `players[0].cursor` | |
| 스크롤바 | `scrollbar.thumb.*`, `scrollbar.track.*` | gpui에는 스크롤바 위젯이 없다. 직접 그린다(2.9절) |
| 디버거 현재 위치, breakpoint 표시 | One 테마에 없다 | Zed 문서는 `debugger.accent`, `editor.debugger_active_line.background`를 테마 옵션으로 든다(`Z:docs/src/debugger.md:376-381`). 그러나 One 테마와 schema v0.2.0에는 없다. 값은 우리가 정한다(미정) |

### 2.5 색이 겹치는 상태

One Dark에서는 여러 상태가 같은 색을 쓴다.
- warning = modified = conflict = #dec184
- error = deleted = #d07277
- info = renamed = `text.accent` = #74ade8
- success = created = #a1c181
- hidden = ignored = `text.placeholder` = #878a98

One Light도 같은 묶음이다. 따라서 Zed 색을 그대로 쓰면 색만으로는 상태를 구분할 수 없다. ux.md 3절의 "모든 라벨은 아이콘 + 문구"(NFR-5)가 반드시 지켜져야 하는 이유가 하나 더 생긴다.

부딪치는 곳이 하나 있다. ux.md 3절은 "success 색은 hilbench가 준 PASS에만 쓴다"고 정했다. 그런데 Zed의 `created`(추가) 색은 success와 같은 값이다. 변경 검토에서 추가된 행을 `created`로 칠하면 PASS와 같은 초록이 된다. 매니저가 정할 것이다(7절 M2).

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

**Zed는 글자 역할을 둘로 나눈다.** UI 글자(chrome)와 내용 글자(buffer)다. 내용 영역이 여럿이면 영역마다 키를 따로 둔다: AI 패널(`agent_buffer_font_*`), Markdown 미리보기, git commit(`Z:assets/settings/default.json:72-84`). hbstudio도 둘로 나뉜다. UI 글자는 패널·버튼·라벨이고, 내용 글자는 원문 줄 목록과 셀 값이다. ux.md 9절의 "UI 16px, 원문·셀 15px"가 이 구분과 같다.

**글리프 fallback**
- 사용자 fallback 목록은 플랫폼 기본 fallback과 합쳐지고, macOS와 Windows에서만 동작한다(`Z:assets/settings/default.json:32-33, 60-61`, `Z:docs/src/reference/all-settings.md:666-671`).
- Windows의 gpui는 지정한 목록 뒤에 시스템 fallback을 붙인다. 목록이 없으면 DirectWrite의 기본 시스템 fallback을 쓴다(`Z:crates/gpui_windows/src/direct_write.rs:451-452, 628-630`. Apache-2.0).
- 따라서 한글 글리프가 없는 글꼴을 써도 시스템 fallback이 한글을 그릴 가능성이 높다. 어떤 글꼴이 골라지는지와 섞인 줄의 높이는 미확인이다. S2에서 본다.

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

- **hbstudio에 주는 뜻.** ux.md 9절의 [출발점](4px 배수, 모서리 4px, 테두리 1px)은 Zed의 공개 원칙과 맞는다. UI 글꼴 크기를 설정으로 둔다면(3.4절), Zed처럼 간격도 UI 글꼴 크기에 비례해야 크기를 바꿨을 때 화면이 함께 커진다. 이것을 [출발점]으로 제안한다.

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

**hbstudio에 주는 뜻.** hbstudio의 영역은 고정이다(`interfaces.md` 4.4, ux.md 1절). Zed처럼 사용자가 패널을 다른 dock으로 옮기는 기능과 그 설정은 두지 않는다. 상태 표시줄의 패널 버튼과, 끌어서 바꾼 크기를 UI 상태로 기억하는 것은 Zed를 따른다. Zed의 "설정값 = 처음 크기"라는 구분은 hbstudio에서는 코드 상수다.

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
- **hbstudio에 주는 뜻.** ux.md 9절과 LC-4("upstream Lucide에서 가져온다, Zed의 아이콘 폴더에서 복사하지 않는다")가 맞다. 고지문에 Lucide ISC와 함께 Feather MIT(Cole Bemis)를 적어야 한다. 지금 LC-4에는 ISC만 있다.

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

**ux.md 7절과의 대조.** 키 이름은 같다. 다른 것은 문맥이다.

| 차이 | Zed | ux.md 7절 | 영향 |
|---|---|---|---|
| step 키가 동작하는 때 | 정지 중에만 동작한다 | 진행 중에는 어떻게 할지 적지 않았다 | ux.md는 정지 상태가 없는 "관찰"에서 비활성(이유)이라 같은 방향이다. 진행 중(정지 아님)일 때의 동작은 M3 지시서에서 적는다 |
| 세션이 없을 때 F5 | 마지막 세션 다시 실행(Rerun)이고, 시작은 F4다 | 10절 미정 "세션이 없을 때 F5의 동작"으로 남겨 둠 | 미정 항목의 근거가 된다 |
| 세션 밖의 F6, F10, F11 | 각각 다음 영역 포커스, 앱 메뉴, 전체 화면이다 | 정하지 않았다 | hbstudio가 Zed식 앱 메뉴를 둔다면 세션 밖 F10의 뜻도 같이 정한다 |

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

**hbstudio에 주는 뜻.** 처음에는 "설정이 일곱 개 안팎이면 범주 트리와 검색은 필요 없다"고 보았다. 사용자가 설정 화면을 Zed에 맞추라고 해서(2026-11-18) 범주·검색·컨트롤 종류도 따른다(ADR 0015 결정 5, `ux.md` 11절). 그 밖에 따를 것은 셋이다.
- 한 화면에서 바꾸면 바로 반영되고 저장된다.
- 파일이 깨졌거나 값이 틀리면 화면에 드러난다.
- 키는 `ctrl-,`로 연다([출발점]).

키맵 편집기는 두지 않는다(`interfaces.md` 4.4 "키맵은 고정이다").

### 3.3 설정과 UI 상태

- **상태로 저장되는 것.** 열린 탭·pane, 파일별 스크롤 위치, 최근 프로젝트는 SQLite DB(`%LOCALAPPDATA%\Zed\db\0-<channel>`)에 있다. 그 파일을 옮기면 "factory" 상태로 돌아간다(`Z:docs/src/troubleshooting.md:66-85`). 창 위치·크기, dock 열림, 스레드 기록이 어디에 저장되는지는 문서에 없다.
- **끌어서 바꾼 패널 폭.** 문서는 설정값을 바꾸면 손으로 바꾼 폭이 있어도 즉시 덮는다고만 적는다(`Z:docs/src/reference/all-settings.md:192`). 손으로 바꾼 폭을 어디에 저장하는지는 적지 않았다(미확인).
- **키보드 글꼴 확대·축소.** `ctrl-=`/`ctrl--`/`ctrl-0`은 `{ "persist": false }` 인자로 묶여 있다(`Z:assets/keymaps/default-windows.json:29-32`). 설정 파일에 쓰지 않는 임시 확대로 보이지만 문서 설명은 없다(확인 필요).
- **설정 파일에 쓰는 UI 동작.** 테마 선택, 모드 전환, 모델 선택(`agent.default_model`), 도구 승인 "Always for …", MCP 서버 추가, 외부 에이전트 추가가 있다.

### 3.4 hbstudio 설정 후보

원칙은 유지한다. 불필요한 설정을 만들지 않고, 표에 없는 설정은 결함이다. 후보마다 Zed 근거와 판단을 적는다. T010에서 `quality-rules.md` 2장에 반영됐다.

| 후보 | Zed 근거 | 판단 | 이유 |
|---|---|---|---|
| hilbench 실행 파일 경로 | (Zed에 해당 없음) | 유지 | 지금 규칙 그대로 |
| 에이전트 3종 실행 파일 경로 | `agent_servers.<id>.command` (`Z:docs/src/reference/all-settings.md:7124-7151`) | 유지. 무엇을 가리키는지 정해야 함 | 레지스트리의 Claude 어댑터 exe는 `CLAUDE_CODE_EXECUTABLE`이 있으면 그것을, 없으면 같은 폴더의 `claude.exe`만 쓰고 없으면 오류다(claude-agent-acp v0.107.2 `src/claude-cli.ts`, `src/binary-entry.ts`). codex-acp는 `node.exe` + entry + `@openai/codex` 패키지이고 `CODEX_PATH`로 CLI를 바꾼다(README). "실행 파일 경로 하나"로 충분한지 M5 전에 정한다 |
| **테마 모드** system / light / dark | `theme.mode`, 기본 system (`Z:assets/settings/default.json:5-13`) | **둔다** | 사용자 지시(appearance·설정은 Zed 참고). ux.md 10절의 미정 "One Dark와 One Light 중 무엇"이 풀린다. gpui가 OS 밝기 모드를 알려 준다(`window.appearance()`). 보드의 열린 결정 "M1 전 다크·라이트"도 이 방향이다 |
| 테마 선택(One 밖의 테마) | `theme.light`, `theme.dark`, 테마 확장 | 두지 않음 | 테마가 한 쌍뿐이면 고를 것이 없다. 여러 테마는 확장 체계를 전제한다 |
| **UI 글꼴 크기** | `ui_font_size` 16, 6–100 | **둔다** | Zed에서는 1rem = `ui_font_size`라 화면 전체의 크기 조절이 된다. 화면 종류와 무관하게 의미가 있고(가독성, 고해상도), 한글 가독성에 직접 걸린다 |
| **내용 글꼴 크기** | `buffer_font_size` 15, 6–100 | **둔다**(하나로 합칠지 여쭘) | Zed는 UI와 내용 글자를 따로 둔다. hbstudio도 원문 줄 목록과 셀 값이라는 내용 글자가 있다(ux.md 9절이 이미 16/15로 나눔). 하나로 합치면 줄 목록의 밀도를 따로 조절할 수 없다 |
| 글꼴 이름 | `ui_font_family`, `buffer_font_family` | 지금은 두지 않음, S2 뒤 다시 봄 | 한글 글리프가 있는 조합을 S2가 정한다. 사용자가 한글 없는 글꼴을 고르면 fallback에 맡기게 된다 |
| 글꼴 fallback, 굵기, 기능, 줄 높이 | `*_font_fallbacks`, `*_font_weight`, `*_font_features`, `buffer_line_height` | 두지 않음 | Windows gpui가 시스템 fallback을 붙인다. 굵기와 ligature는 코드 글꼴 취향이다. 줄 높이는 코드 상수로 둔다 |
| 밀도 | `unstable.ui_density`(미완) | 두지 않음 | Zed에서도 안정 설정이 아니다 |
| 패널 dock 위치, 기본 폭 | `*.dock`, `*.default_width` | 두지 않음 | hbstudio의 영역은 고정이다(`interfaces.md` 4.4). 끌어서 바꾼 크기는 UI 상태다(ST-1) |
| 제목·상태 표시줄, 탭 막대 표시 | `title_bar.*`, `status_bar.*`, `tab_bar.*` | 두지 않음 | 항목 대부분이 git·계정·버퍼 전용이다. Zed도 상태 표시줄 숨김이 "major usability problems"를 낳는다고 적는다(`Z:docs/src/reference/all-settings.md:2506`) |
| 키맵 사용자화 | `keymap.json`, `base_keymap` | 두지 않음 | 키맵은 고정이다(`interfaces.md` 4.4). base_keymap은 다른 에디터 습관을 옮기려는 것이라 hbstudio에는 동기가 약하다 |
| 에이전트 인자·환경 변수 | `agent_servers.<id>.args`, `env` | 사용자 설정으로 두지 않음 | MCP 상속을 막으려면 고정 인자·환경 변수가 필요할 수 있다(4.5절). 그 값은 코드 상수와 출처로 두고 사용자가 바꾸지 않는다. `settings-rule-change.md` ST-7 초안 |
| 에이전트 기본 모델·모드 | `default_model`, `agent_servers.<id>.default_mode`, `default_config_options` | 설정이 아니라 UI 상태 | Zed 문서도 외부 에이전트의 모델은 "Usually owned by the External Agent"라고 적는다. 마지막으로 고른 값은 "마지막 에이전트"처럼 UI 상태로 기억한다 |
| 도구 권한 정책 | `agent.tool_permissions` | 두지 않음 | hbstudio의 정책은 고정이다(셸 기본 거부). "항상 허용"의 뜻은 4.2절 |
| 알림·소리 | `notify_when_agent_waiting`, `play_sound_when_agent_done` | 두지 않음. 동작은 고정 | Zed 기본값(OS 알림 켬, 소리 끔)을 고정 동작의 출발점으로 쓴다 |
| MCP 서버 등록 | `context_servers` | 두지 않음 | 에이전트에 주는 것은 Studio의 조회 전용 통로뿐이다(AI-3) |
| 움직임 줄이기 | `reduce_motion` | 지금은 두지 않음 | 접근성 항목이다. Windows의 "애니메이션 효과" 시스템 설정을 따를 수 있는지는 조사하지 않았다 |

**결과.** 설정은 넷에서 일곱이 된다(hilbench 경로, 에이전트 경로 셋, 테마 모드, UI 글꼴 크기, 내용 글꼴 크기).

### 3.5 Zed와 다르게 할 것

| 대상 | hbstudio의 방식 | 근거 |
|---|---|---|
| 잘못된 값, 모르는 키 | 조용히 보정하지 않는다. 원문 값과 이유를 설정 화면에 보이고, 파일을 덮어쓰지 않는다. 모르는 키는 보존해 "이 버전이 모르는 설정"으로 보인다 | FB-1, FB-2, ER-2 |
| 잘못된 값이 들어온 항목의 동작 | 화면을 그리려면 어떤 값이든 필요하다. 문서에 적힌 기본값으로 그리고 그 사실을 계속 보이는 방안을 초안에 적었다. 이것이 FB 규칙의 "예외(문서가 기본값을 정의한 경우)"에 드는지는 매니저가 정한다 | `settings-rule-change.md` |
| 선택기의 결과 | 테마 모드처럼 설정 항목인 것만 설정 파일에 쓴다. 모델·모드·크기 같은 선택은 UI 상태다 | ST-1 |
| 설정 층 | 사용자 설정 한 층만 둔다. 프로젝트, 채널, OS 층은 없다 | 대상이 Windows 하나, 설정이 적다 |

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
- **hbstudio에 주는 뜻.**
  - 권한 카드는 스레드 안에 두고, 확인 대기 상태를 대화 머리에도 보인다(Zed와 같음).
  - "항상 허용"은 에이전트 쪽에 저장된다(ACP). 그래서 hbstudio가 그 결정을 보거나 되돌릴 수 없다. 이 선택지를 보일지는 매니저가 정한다(7절 M3).
  - Zed처럼 "Studio의 정책이 먼저, 에이전트의 권한 체계는 그다음"이 맞다. 다만 Codex workspace-write처럼 권한 요청 없이 실행하는 모드에서는 Studio가 끼어들 기회가 없다(T003 관측, 4.5절).

**오류**
- 문서에 있는 것은 적다: 도구를 못 쓰는 모델의 "No tools", MCP 경고 아이콘, 작은 컨텍스트 창의 banner다.
- ACP의 오류 신호
  - 턴 종료 이유 `stopReason`: `end_turn`, `max_tokens`, `max_turn_requests`, `refusal`, `cancelled`
  - `notice`(`severity` `info`/`warning`/`error`)
  - 인증 필요
- 인증 실패·한도 초과·연결 끊김이 화면에 어떻게 보이는지는 미확인이다.
- **hbstudio에 주는 뜻.** ACP가 정의한 값을 "사용 불가(이유)"와 턴 결과 문구의 근거로 쓴다. 모르는 값은 FB-2로 다룬다.

**사용량.** ACP `usage_update`(`used`, `size` 필수, `cost` 선택)로 온다. 외부 에이전트는 통합에 따라 보내기도 하고 보내지 않기도 한다(`Z:docs/src/ai/agent-panel.md:29`). 오지 않으면 "제공 안 됨"이다(FB-5).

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

**hbstudio와 견주기**

| 항목 | Zed | hbstudio(계획 5.4, ux.md 8절) | 따를 것 |
|---|---|---|---|
| 변경의 자리 | 사용자 파일에 바로 쓰고 나중에 Keep/Reject | 작업공간 복사본에서만. 확정 전에는 사용자 문서가 그대로 | 다르게 한다 |
| 변경 목록의 출처 | 에이전트의 편집 추적 | 턴이 끝난 뒤 기준 revision과 행 단위로 비교 | 다르게 한다. T003에서 셸로 고친 내용은 편집 diff로 보고되지 않았다. 카드의 diff는 "에이전트 보고"이고 제안이 아니다 |
| 단위 | hunk, 전체 | 슬롯, 전체 | 단위만 다르고 모양은 같다 |
| 입력란 위 요약 막대와 "검토 열기" | 있음 | 없음 | 따른다([출발점]: "변경 제안: 슬롯 N개, 행 M개" + 변경 검토 패널 열기) |
| 수락·거절 키 | Keep `alt-y`, Reject `ctrl-alt-z`, 전체 `shift-alt-y`/`shift-alt-z` | 정하지 않음 | 따르는 것을 [출발점]으로 제안한다(키맵 고정 원칙 안에서 Zed 배치를 고른다) |
| 되돌리기 | 거절하거나 Git으로 | 확정한 것은 한 번에 되돌릴 수 있는 편집 하나 | 지금 계획이 Zed보다 강하다. 그대로 둔다 |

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
- **hbstudio에 주는 뜻.** Copilot은 미리 로그인되어 있지 않으면 "사용 불가(Copilot CLI에서 로그인 필요)"다. ADR 0006의 "로그인은 각 벤더 CLI가 한다"와 맞는다.

**모델·모드**
- ACP의 권장 방식은 `configOptions`(category `mode`, `model`, `model_config`, `thought_level`)와 `session/set_config_option`이다. 세션 모드 API는 "will be removed in a future version"이다(https://agentclientprotocol.com/protocol/session-config-options, https://agentclientprotocol.com/protocol/session-modes).
- T003에서 두 어댑터가 둘 다 보냈다.
- **hbstudio에 주는 뜻.** 선택지는 에이전트가 준 것만 그린다. 모르는 category는 FB-2로 다룬다.

**외부 에이전트 스레드의 제한** (Zed 문서): Steer가 안 된다. Zed 프로필·Skills가 적용되지 않는다. 샌드박스가 적용되지 않는다. 기록 복원과 사용량 표시는 통합마다 다르다.

**세션 이어 하기.** ACP 명세에서
- `session/load`는 `loadSession` capability가 있을 때만 쓰고, 기록을 `session/update`로 재생한 뒤 응답한다.
- `session/resume`은 재생하지 않는다.
- `session/list`·`close`·`delete`는 `sessionCapabilities`에 있을 때만 쓴다(https://agentclientprotocol.com/protocol/session-setup).

hbstudio 요구사항에는 대화 기록과 이어 하기가 없다(8절 Q4).

### 4.5 MCP 서버의 전달과 상속 (결정 대기 3번의 재료)

**명세와 Zed**
- ACP 명세: "Agents SHOULD connect to all MCP servers specified by the Client." `mcpServers`는 연결할 목록이다. 허용 목록이라는 말이나, 에이전트가 자기 설정의 MCP를 쓰는 것을 제한하는 규정은 없다(https://agentclientprotocol.com/protocol/session-setup).
- fs·terminal capability가 false면 에이전트는 그 클라이언트 메서드를 부르지 말아야 한다(MUST NOT). 에이전트가 자체 도구를 쓰는 것을 막는 규정은 없다(https://agentclientprotocol.com/protocol/file-system, https://agentclientprotocol.com/protocol/terminals). T003의 관측(fs·terminal false인데 자체 도구로 파일을 바꿈)은 명세 위반이 아니다.
- Zed 문서도 외부 에이전트가 자기 설정의 MCP를 함께 읽는 것을 정상 동작으로 적는다(`Z:docs/src/ai/mcp.md`, `Z:docs/src/ai/external-agents.md:134-135`). 막는 수단은 Zed 문서에 없다.

**에이전트별 공개 수단** (ACP 검증 결과를 반영해 적는다. 6.2절)

| 에이전트 | 수단 | 무엇을 막고 무엇은 못 막는가 | 판정 |
|---|---|---|---|
| Claude | Agent SDK `strictMcpConfig: true`(기본 false). CLI는 `--strict-mcp-config` | 넘긴 `mcpServers`만 쓰고 프로젝트 `.mcp.json`, 사용자 설정, 플러그인 MCP, claude.ai 커넥터를 무시한다(https://code.claude.com/docs/en/agent-sdk/typescript). 관리형 `managed-mcp.json`이 있으면 strict와 함께 쓸 때 시작이 실패한다. 관리형 allow/deny 목록은 strict로 우회되지 않는다(https://code.claude.com/docs/en/managed-mcp) | 공개 수단 있음 |
| Claude(어댑터 경로) | claude-agent-acp v0.107.2(Apache-2.0)는 SDK에 `settingSources: ["user","project","local"]`를 주고 `strictMcpConfig`는 주지 않는다. `params._meta.claudeCode.options`를 거르지 않고 SDK 옵션에 펼친다. 펼치는 자리는 `settingSources` 뒤, `cwd`·`mcpServers`·`permissionMode` 앞이다. `mcpServers`는 `_meta` 쪽과 ACP 쪽을 합치고, 이름이 같으면 ACP 쪽이 이긴다 | `session/new`의 `_meta`로 `strictMcpConfig: true`와 `settingSources`를 줄 수 있는 구조다. T003에서 사용자 MCP가 함께 뜬 이유도 이것으로 설명된다. **소스를 읽고 내린 결론이고 실행으로 확인하지 않았다.** 어댑터 고유의 `_meta`라 버전마다 바뀔 수 있다 | 일부(확인 필요) |
| Claude(`settingSources: []`) | 설정 원천 끄기 | 관리형 정책과 전역 `~/.claude.json`은 그래도 읽는다("read regardless"). 사용자 범위 MCP는 `~/.claude.json`에 저장된다. 이것만으로는 막는다고 보장되지 않는다 | 부족 |
| Codex | 서버별 `mcp_servers.<id>.enabled = false` | 서버 이름을 알아야 한다. 이름을 알려면 사용자 설정을 읽어야 하므로 사용자 환경 정보 금지와 부딪친다. 설정된 서버 전체를 건너뛰는 플래그나 환경 변수는 문서에 없다(https://learn.chatgpt.com/docs/extend/mcp?surface=cli) | 일부 |
| Codex | `--ignore-user-config` | `codex exec` 전용으로만 문서화돼 있다. 어댑터가 쓰는 app-server에는 없다 | 쓸 수 없음 |
| Codex | `CODEX_HOME`을 별도 폴더로 | 설정과 함께 인증·기록도 그 폴더로 옮겨 간다. 그 폴더에서 따로 로그인해야 한다. 폴더는 미리 있어야 한다 | 가능, 비용 있음 |
| Codex | codex-acp v2.6.0의 MCP 처리 | ACP 서버를 `thread/start` config의 `mcp_servers`에 넣는다. 같은 이름이 Codex 설정에 있으면 ACP 쪽을 뺀다. 사용자 config.toml의 서버를 끄는 코드는 없다(T003 관측과 같다) | 어댑터 경로 없음 |
| Copilot | `--disable-builtin-mcps`, `--disable-mcp-server=NAME`, `COPILOT_HOME` | `--disable-builtin-mcps`는 github-mcp-server, WorkIQ, browser-use, github-copilot-browser를 끈다. computer-use와 일부 플러그인 서버는 끄지 않는다. 사용자 서버는 이름마다 끈다. `COPILOT_HOME`은 `~/.copilot` 전체(인증, 플러그인, 신뢰 폴더, mcp-config.json)를 옮긴다. ACP 모드에서 이 플래그가 듣는지, `mcpServers`를 어떻게 합치는지는 문서에 없다 | 일부(미확인 많음) |

**셸과 파일 도구를 줄이는 공개 수단**

| 에이전트 | 수단 | 한계 |
|---|---|---|
| Claude | `--tools ""`, `--disallowedTools`, 어댑터의 `_meta.claudeCode.options.tools`(없으면 `_meta.disableBuiltInTools`) | `tools: []`와 `disableBuiltInTools`는 내장 도구만 끄고 MCP 도구는 남긴다. MCP 도구까지 빼려면 `--disallowedTools "mcp__*"`다. `--allowedTools`는 자동 승인일 뿐 제한이 아니다 |
| Codex | 모드 `read-only` | workspace-write + on-request는 작업 폴더 안의 편집과 명령을 묻지 않고 실행한다(https://learn.chatgpt.com/docs/agent-approvals-security). codex-acp의 기본 초기 모드는 `agent`다 |
| Copilot | `--available-tools`, `--excluded-tools` | 시작할 때 고정되는 서버 수준 설정이다 |

**판단 재료.** 위 수단은 모두 벤더가 정의한 옵션이다. hbstudio가 새 설정이나 환경 변수 읽기를 만드는 것은 아니다. 다만 자식 프로세스에 고정 인자·환경 변수를 넣거나 어댑터 `_meta` 가정에 기대게 된다. 그 규칙화는 `settings-rule-change.md` ST-7 초안에 적었다.

**결정 대기 3번에 더할 사실**
- (가)의 "물려받지 않고 띄우는 방법"이 Claude에는 있을 가능성이 높다. Codex와 Copilot은 별도 설정 폴더(그리고 별도 로그인) 말고는 깔끔한 길이 없다.
- 어느 쪽이든 실제로 확인하려면 에이전트를 띄워야 한다.

8절 Q2로 여쭌다.

### 4.6 hbstudio 계획과 견주기

| 주제 | Zed | hbstudio | 판단 |
|---|---|---|---|
| 연결 | ACP, 에이전트가 런타임·인증·모델을 가짐 | ACP(ADR 0006) | 같다 |
| 에이전트 선택 | 새 스레드 메뉴, 스레드마다 고정 | 대화를 시작할 때 Claude/Codex/Copilot 중 고름 | 같다. 에이전트를 바꾸면 새 대화다([출발점]) |
| 붙이는 문맥 | @-mention, 에이전트가 코드베이스 전체를 검색 | 고른 TC/슬롯 범위만, 기준 revision을 보임 | 다르다. Zed의 mention 칩 모양만 참고한다 |
| 작업 위치 | 사용자 파일 | 작업공간 복사본 | 다르다 |
| 진행 중 추가 입력 | 대기열, 외부 에이전트는 Steer 없음 | 정하지 않음 | 따른다: 대기열 하나, 편집·삭제, "지금 보내기" = 지금 턴 취소(한 번) 뒤 전송([출발점]) |
| 모델·모드 | 에이전트가 준 `configOptions`를 picker로 | 정하지 않음 | 따른다 |
| 권한 | 카드 메뉴, 확인 대기 표시, Studio 정책이 먼저 | 권한 카드, 셸 기본 거부 | 따른다. "항상 허용"은 매니저가 정한다 |
| 도구 카드 | 편집·터미널 카드 기본 펼침 | 정하지 않음 | 따르되 카드의 diff는 "에이전트 보고"로 표시하고 변경 제안과 구분한다 |
| 변경 검토 | 입력란 위 막대 + 검토 탭, hunk 단위 | 변경 검토 패널, 슬롯 단위 | 막대와 키를 따른다 |
| 알림 | OS 알림 켬, 소리 끔 | 정하지 않음 | 고정 동작으로 따른다([출발점]) |
| 사용량 | 입력란 근처 | 정하지 않음 | 오면 보이고 안 오면 "제공 안 됨" |
| 기록 | 사이드바, 보관, 가져오기 | 요구사항에 없음 | 여쭌다(Q4) |
| MCP | Zed MCP 전달 + 에이전트 자체 MCP | 조회 전용 통로만 | 다르다. 4.5절 |
| 패널 자리 | 기본 왼쪽 | 보조 영역(우측)(문서 01 §6) | hbstudio 배치를 유지한다 |

## 5. Zed와 다른 점: 에디터가 아니라서 따르지 않는 것

- 텍스트 버퍼 편집 전체: 멀티 커서, multi-buffer, LSP, 진단, format, 언어별 설정, vim/helix, 스니펫, inline assistant, edit prediction.
- 작업공간 관리: 프로젝트 패널의 파일 조작, git 패널, 터미널, 원격 개발, worktree 신뢰, 협업.
- 확장 체계: 테마·아이콘 테마·언어·에이전트 확장, 테마 마켓, `theme_overrides`.
- 설정의 다층 구조: 프로젝트 설정, channel/OS 블록, 설정 프로필, `base_keymap`, 키맵 편집기.
- AI의 Zed 고유 기능: Zed Agent, 프로필, Skills, 규칙 파일, parallel agents, terminal thread, 샌드박스.
- 배치의 자유도: 패널을 다른 dock으로 옮기기, pane 분할, Agentic/Classic 전환.

hbstudio의 원문 뷰는 줄 목록이다(계획 5.4, ux.md 4절). Zed의 버퍼에서 가져오는 것은 줄 목록의 색 토큰(활성 줄, 줄 번호, 선택, 검색 일치)뿐이다.

## 6. 확인하지 못한 것과 검증 기록

### 6.1 확인하지 못한 것

| 항목 | 이유 |
|---|---|
| Windows 창 버튼의 위치·모양, 상태 표시줄 버튼의 좌우 배치, 디버그 패널 도구 막대의 버튼 구성 | 공개 문서에 없다. 실제 Zed를 띄워 보지 않았다(이 세션은 창을 띄우지 않는다) |
| 요소 높이·패딩·반경·그림자, 아이콘을 그리는 크기, `ui_density`의 현재 동작 | GPL 코드에만 있다(다) |
| 검토 화면 버튼의 실제 문구, 파일 단위 수락, 접힌 도구 카드의 내용, 오류(인증·한도·끊김)의 화면 문구 | 문서에 없다 |
| 끌어서 바꾼 패널 폭과 창 위치의 저장 위치, `{ "persist": false }`의 정확한 뜻, 모르는 설정 키의 처리 | 문서에 없다 |
| 번들 IBM Plex Sans·Lilex에 한글 글리프가 없는지 | 글꼴 파일을 검사하지 않았다. 별도 KR 패밀리가 있다는 것에서 추정했다 |
| Windows 시스템 fallback이 한글에 고르는 글꼴과 섞인 줄의 높이 | S2에서 본다 |
| claude-agent-acp에 `_meta.claudeCode.options.strictMcpConfig: true`를 줬을 때 사용자 MCP가 실제로 뜨지 않는지, load·resume에도 다시 줘야 하는지, 내장 서버도 건너뛰는지 | 실행하지 않았다. 소스 구조에서 추론했다 |
| Copilot ACP 모드에서 MCP 병합과 `--disable-*` 플래그가 듣는지 | 문서에 없다. Copilot CLI가 이 PC에 없다 |
| Codex app-server에서 사용자 설정을 무시하는 수단, `thread/start` config의 병합 방식 | 문서에서 찾지 못했다 |
| `default.json`·키맵 파일, theme schema, `assets/sounds`의 라이선스 | 별도 표기를 찾지 못했다. 그래서 값만 사실로 쓰고 파일을 옮기지 않는다 |
| zed.dev 최신판과 v1.28.1 문서의 차이 | 일부 페이지만 비교했다. 기준은 v1.28.1이다 |

### 6.2 검증 기록

조사 에이전트가 낸 핵심 주장마다 별도 검증 에이전트가 출처를 다시 열어 판정했다. 판정은 supported / partly / wrong / unsupported / unreachable이다.

| 주제 | 주장 수 | supported | partly | wrong·unsupported·unreachable | 반영한 정정 |
|---|---|---|---|---|---|
| appearance | 26 + 토큰 표 전체 | 24 | 2 | 0 | 표는 불일치 0. breakpoint 강조는 "hit 불가로 판정된 것"(일부 어댑터). 디버거 하위 영역의 console은 근거가 glossary의 TODO뿐이다 |
| 설정 | 27 | 24 | 3 | 0 | `nightly` 블록의 근거는 configuring-zed.md다. 수동 패널 폭을 따로 저장한다는 근거는 없다(설정이 덮는다는 것만 있음). `restore_on_startup`은 기본값이 아니라 선택지가 문서끼리 다르다 |
| AI 패널 | 26 | 24 | 2 | 0 | Copilot `--stdio`는 생략 가능하고 사전 조건은 "GitHub 인증 또는 BYOK"다. 컨텍스트 banner는 80000 토큰 미만 모델에서만 뜬다. `use_modifier_to_send`는 1409행이다 |
| ACP와 MCP | 28 | 26 | 2 | 0 | `_meta.claudeCode.options.tools`가 있으면 그것이 이기고, `disableBuiltInTools`와 `tools: []`는 내장 도구만 끈다(MCP 도구는 남는다). 레지스트리의 Windows exe는 `CLAUDE_CODE_EXECUTABLE`이 있으면 그것을, 없으면 같은 폴더의 `claude.exe`만 쓰고 없으면 오류다(SDK 패키지로 넘어가지 않는다) |

합계: 주장 107개 중 supported 98, partly 9, wrong·unsupported·unreachable 0. One 테마 값 표는 별도로 전부 대조해 불일치 0이다. 검증 에이전트도 GPL 크레이트 소스와 PR의 코드 diff는 열지 않았다.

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

## 7. 현재 문서와 충돌하는 곳

작성 당시(2026-11-17)의 기록이다. T010(ADR 0009, main 9258e98)으로 반영됐다. M1은 미정, M2·M3·M4는 T010 지시서의 매니저 결정이다.

| # | 문서 | 지금의 규칙 | Zed 기준으로 바뀌는 것 | 권고 |
|---|---|---|---|---|
| C1 | `AGENTS.md` 3절 | "설정은 넷뿐이다: hilbench 실행 파일 경로와 AI 에이전트 3종의 실행 파일 경로" | 설정이 일곱이 된다(3.4절) | 문장을 "설정은 `quality-rules.md` 2장의 표에 있는 것뿐이다"로 바꾸고 Instruction-Rev를 올린다 |
| C2 | `plan.md` 5.5 | "설정은 네 개뿐 … 테마·글꼴·키맵·타임아웃·기능 플래그 설정은 두지 않는다" | 테마 모드와 글꼴 크기 둘이 생긴다 | 계획은 승인된 원본이므로 고치지 않는다. ADR 0009가 바뀐 부분을 기록하고 파생 문서가 ADR 0009를 인용한다(매니저 확인) |
| C3 | `quality-rules.md` 2장 ST 표, ST-3 | "설정은 정확히 네 개", "테마, 글꼴, 키맵 … 설정을 두지 않는다" | 표가 일곱 항목이 된다. ST-3은 "글꼴 이름, 테마 선택(One 밖), 밀도, 패널 위치, 키맵, 타임아웃, 기능 플래그"로 좁혀진다 | `settings-rule-change.md` |
| C4 | `requirements.md` 1.10 NFR 수용 기준(245행), 3장 범위 밖(328행) | "설정은 네 개뿐이다 … 테마·글꼴·키맵 … 설정이 없다", "설정 네 개 밖의 설정(테마·글꼴·키맵 …)" | 같다 | `settings-rule-change.md`에 바꿀 문장 |
| C5 | `ux.md` 9절 | "테마·글꼴 설정은 두지 않는다(계획 5.5)", "One Light 값은 조사 결과에 없다", 토큰 표가 일부만 있음 | 테마 모드와 글꼴 크기 설정, One Light 값, 토큰 이름 보완, 화면 요소 대응 | `ux-additions.md` |
| C6 | `ux.md` 10절 | 미정 "One Dark와 One Light 중 무엇을 쓰는지", "세션이 없을 때 F5의 동작" | 앞의 것은 테마 모드로 풀린다. 뒤의 것은 Zed의 사실(F4 시작, F5 = Rerun)이 근거로 생긴다 | `ux-additions.md` |
| C7 | `ux.md` 7절 | 디버거 키 표(방식별 동작) | Zed는 step 키가 정지 중에만 동작하고, 세션 밖에서는 F6/F10/F11이 다른 뜻이다 | 표에 "문맥" 줄을 더한다(`ux-additions.md`) |
| C8 | `ux.md` 3절 | "success 색은 hilbench가 준 PASS에만 쓴다" | Zed의 `created`(추가) 색이 success와 같은 값이다 | **M2.** 변경 검토의 "추가"에 `created`를 쓰면 PASS와 같은 초록이 된다. 허용할지, "추가"에 다른 색을 쓸지 매니저가 정한다 |
| C9 | `quality-rules.md` LC-4, ux.md 9절 아이콘 | "아이콘은 Lucide(ISC)", "MIT 고지" | Lucide에는 Feather 유래분의 MIT가 함께 있다. One 테마 MIT의 저작권자는 GitHub Inc.다 | 고지 대상을 정확히 적는다(`ux-additions.md`) |
| C10 | `ADR 0005` 결과 | "가져오는 것은 룩앤필뿐이다: One 색 값, Lucide, Zed 디버거 단축키" | 설정 모델과 AI 대화의 동작까지 Zed를 따른다. 코드는 여전히 가져오지 않는다 | ADR 0005를 대체하지 않고 ADR 0009가 범위를 넓힌다(`adr-0009-zed-as-reference.md`) |
| C11 | `ADR 0006` 결과 | "이 결정이 더하는 설정은 에이전트 3종의 실행 파일 경로뿐이다(제품의 설정은 … 네 개)" | 제품의 설정 수가 바뀐다 | ADR은 고치지 않는다. ADR 0009가 설정 수를 바꾼다고 적는다 |
| C12 | `reviewer.md` 4절 3번 줄 | "설정은 네 개뿐이다(계획 5.5)" | 같다 | "설정은 `quality-rules.md` 2장의 표에 있는 것뿐이다"로 바꾼다 |
| C13 | `quality-rules.md` ST 표 2~4 | "에이전트 3종 각각의 실행 파일 경로" | Claude 어댑터 exe는 같은 폴더의 `claude.exe`나 `CLAUDE_CODE_EXECUTABLE`이 가리키는 CLI가 있어야 한다. codex-acp는 node + entry + codex 패키지다(3.4절) | **M1.** 설정 값이 어댑터를 가리키는지 CLI를 가리키는지, 하나로 충분한지 M5 전에 정한다(보드의 "M5 전: 에이전트 경로가 비었을 때의 동작"과 함께) |
| C14 | `quality-rules.md` ST-4, `AGENTS.md` 3절 | "동작을 바꾸는 환경 변수, 명령줄 옵션 … 을 만들지 않는다", "환경 변수 읽기 … 를 만들지 않는다" | MCP 상속을 막으려면 자식 프로세스에 고정 인자·환경 변수·`_meta`를 넣어야 할 수 있다 | 자식에게 넘기는 고정 값은 설정이 아니라는 것과, 그 값을 어디에 어떻게 둘지 ST-7로 적는다(`settings-rule-change.md`) |
| C15 | `ux.md` 8절 4번 | "권한 요청은 권한 카드로 보인다. 셸 실행 요청은 기본 거부다" | ACP의 `allow_always`/`reject_always`는 에이전트가 기억한다. hbstudio가 보거나 되돌릴 수 없다 | **M3.** "항상" 선택지를 보이지 않을지, 이유와 함께 비활성으로 둘지 정한다(초안은 비활성 + 이유) |
| C16 | `quality-rules.md` FB 예외 | "예외는 인계 문서가 기본값을 정의한 경우뿐이다" | 설정값이 잘못됐을 때 화면을 그리려면 어떤 값이 필요하다 | **M4.** 잘못된 설정값이면 문서에 적힌 기본값으로 그리고 오류를 계속 보이는 것을 예외로 둘지 정한다 |

## 8. 사용자에게 여쭐 것

작성 당시의 질문이다. Q1·Q4는 매니저가 정했다(ADR 0009 결정 4·5). Q2는 제품 책임자가 정했다(ADR 0012: 상속은 미검증으로 두고, 실제 에이전트는 알리고 확인한 뒤에만 띄우며, 격리 옵션은 미검증으로 넘긴다). Q3은 사용자 결정 대기다(보드 결정 대기 5번).

1. **Q1. 설정 목록.** 테마 모드(system/light/dark, 기본 system), UI 글꼴 크기(기본 16), 내용 글꼴 크기(기본 15)를 더해 설정을 넷에서 일곱으로 늘려도 될까요? 테마는 One Dark/One Light 한 쌍만 두고 다른 테마는 고르지 않습니다. 글꼴 크기는 Zed처럼 둘로 두기를 권합니다. 하나로 합치면 원문 줄 목록의 밀도를 따로 조절할 수 없습니다.
2. **Q2. 에이전트가 사용자 MCP 서버를 물려받는 문제(결정 대기 3번).** 공개 자료로 확인한 것은 다음과 같습니다.
   - Claude는 "넘긴 서버만 쓰기" 옵션이 있습니다. 어댑터로 넘길 수 있어 보이지만 실행 확인이 필요합니다.
   - Codex와 Copilot은 hbstudio 전용 설정 폴더로 띄우는 것 말고는 깔끔한 길이 없습니다. 그 폴더에서 각 CLI에 한 번 따로 로그인해야 합니다.

   이 방향으로 확인용 스파이크를 돌려도 될까요? 스파이크는 실제 에이전트를 띄웁니다. Claude 확인이 실패하면 지금처럼 사용자 MCP 서버가 함께 뜰 수 있습니다.
3. **Q3. Zed 코드 가져오기(결정 대기 5번).** 이 참고서는 "모양, 구성, 동작만 따르고 코드는 직접 쓴다"를 전제로 썼습니다. 답이 달라지면 1.2절과 ADR 0009 초안을 다시 씁니다.
4. **Q4. 대화 기록.** Zed에는 대화 목록, 보관, 이어 하기가 있지만 hbstudio 요구사항에는 없습니다. M5에서는 대화 기록을 두지 않고 창을 닫으면 대화가 끝나는 것으로 두기를 권합니다. 필요하시면 범위에 넣겠습니다.
