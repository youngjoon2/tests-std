# Zed 기준 참고서 독립 표본 점검

| 항목 | 내용 |
|---|---|
| 요청 | 매니저 → reviewer-hbstudio-1, 2026-11-17 |
| 대상 | `notes\zed-reference.md` coord a6468bc(쓴 세션: reviewer-hbstudio-2). 2장(Appearance)과 4장(AI 대화)에서 UI 작업이 기대는 주장 |
| 기준 | Zed v1.28.1, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`(참고서와 같다). 웹 자료는 2026-11-17에 읽었다 |
| 결과 | 주장 32개: **맞음 29, 다름 1, 일부 확인 못 함 1, 확인 못 함 1** |

## 방법과 지킨 경계

- **독립성.** 참고서의 결론을 보지 않고 출처를 직접 열어 확인했다. 표의 "참고서" 칸은 대조할 문장이다. 참고서 6.2절의 자체 검증 결과는 보지 않았다.
- **연 것**(고정 커밋의 cargo git 체크아웃. 위 커밋과 같은지 `git rev-parse HEAD`로 확인했다):
  - MIT 파일: `assets/themes/one/one.json`, `assets/themes/one/LICENSE`
  - Apache-2.0 크레이트: `crates/gpui`, `crates/gpui_windows`(`Cargo.toml`의 license 칸으로 확인)
  - 공개 문서: `docs/src/`(zed.dev/docs의 원본)
  - Lucide 라이선스 문서: `assets/icons/LICENSES`
  - 파일 이름 목록: `assets/icons`, `assets/fonts/ibm-plex-sans`
- **웹 자료**: agentclientprotocol.com(Apache-2.0 명세), docs.github.com, code.claude.com, lucide.dev, zed.dev 릴리스 노트.
- **열지 않은 것**:
  - GPL 크레이트의 소스
  - `assets/keymaps/*.json`과 `assets/settings/default.json`. 라이선스가 미확인이고(참고서 1.2절도 "미확인"), 이번 점검의 허용 범위(공개 문서와 Apache-2.0·MIT 파일) 밖이다.
  - 그래서 키 값에 기대는 주장은 "확인 못 함"이다(31번).
  - 설정 기본값은 같은 값을 적은 공개 문서(`docs/src/reference/all-settings.md`)로 확인했다.
- 웹 요청에 이 프로젝트나 사용자의 이름과 경로를 넣지 않았다.
- `Z:경로:줄`은 위 커밋의 Zed 저장소 파일이다.

## 결과

### 2장 Appearance

| # | 참고서 위치 | 주장 | 확인한 출처 | 결과 |
|---|---|---|---|---|
| 1 | 2.2 | `background`: One Dark `#3b414d`(18행), One Light `#dcdcdd`(437행) | `Z:assets/themes/one/one.json` 18, 437행 | 맞음 |
| 2 | 2.2 | `title_bar.inactive_background`: `#2e343e`(42) / `#ebebec`(461) | 같은 파일 42, 461행 | 맞음 |
| 3 | 2.2 | `border.focused`: `#47679e` / `#7d82e8`(border 줄 10~15 / 429~434 안) | 같은 파일 12, 431행 | 맞음 |
| 4 | 2.2 | `tab.active_background`: `#282c33`(46) / `#fafafa`(465) | 같은 파일 46, 465행 | 맞음 |
| 5 | 2.1 | UI 키 Dark 139개, Light 137개. Light에는 `version_control.conflict_marker.*`가 없다. `players` 8개, `syntax` 46키 | 같은 파일을 JSON으로 읽어 셈(`players`·`syntax` 밖의 키) | 맞음 |
| 6 | 1.2 | One 테마는 MIT이고 저작권자는 "2014 GitHub Inc."다 | `Z:assets/themes/one/LICENSE` 1~3행: "The MIT License (MIT)", "Copyright (c) 2014 GitHub Inc." | 맞음 |
| 7 | 2.5 | 색이 겹친다: warning = modified = conflict(Dark `#dec184`), error = deleted(`#d07277`), success = created(`#a1c181`). One Light도 같은 묶음이다 | one.json. Light: `#a48819` 셋, `#d36151` 둘, `#669f59` 둘 | 맞음 |
| 8 | 2.4, 2.11 | `debugger.accent`, `editor.debugger_active_line.background`는 One 테마에 없다. Zed 문서는 이 둘을 디버거 테마 옵션으로 든다(`Z:docs/src/debugger.md:376-381`) | one.json 두 테마 모두 없음. `debugger.md` 376~381행의 "## Theme" 목록 | 맞음 |
| 9 | 2.6 | `.ZedSans` → IBM Plex Sans, `.ZedMono` → Lilex로 바꾸는 곳은 gpui다(`Z:crates/gpui/src/text_system.rs:1268-1269`) | 그 파일 1268~1269행(`".ZedSans" \| "Zed Plex Sans" => "IBM Plex Sans"`, `".ZedMono" \| "Zed Plex Mono" => "Lilex"`) | 맞음 |
| 10 | 2.6 | Windows gpui는 지정한 fallback 뒤에 시스템 fallback을 붙인다(`direct_write.rs:451-452`). 목록이 없으면 지정하지 않는다(628~630). `.SystemUIFont`에 Segoe UI 경로가 있다(2015~2036) | `Z:crates/gpui_windows/src/direct_write.rs` 451~452행 `GetSystemFontFallback` → `AddMappings`, 628~630행 `if let Some(ref fallbacks)`, 2028~2029행 "Segoe UI" | 맞음 |
| 11 | 2.6 | 번들 IBM Plex Sans에는 Bold 파일이 없다(Regular, Italic, SemiBold, SemiBoldItalic) | `Z:assets/fonts/ibm-plex-sans/`의 파일 이름 | 맞음 |
| 12 | 2.6 | `ui_font_size` 기본 16, `buffer_font_size` 기본 15, 크기는 6~100 | `Z:docs/src/reference/all-settings.md` 683~691, 7493~7501행 | 맞음 |
| 13 | 3.4(UI 테마 모드의 근거) | `theme.mode` 기본 system, light = One Light, dark = One Dark | `all-settings.md` 6305~6318행 | 맞음 |
| 14 | 2.8 | gpui의 Windows 사용자 정의 제목 표시줄: `TitlebarOptions.appears_transparent`("macOS and Windows only"), `WindowControlArea`(Drag, Close, Max, Min)가 HTCAPTION 등으로 바뀐다 | `Z:crates/gpui/src/platform.rs` 2823~2831행, `window.rs` 750~761행, `gpui_windows/src/events.rs` 979~987행(Drag→HTCAPTION, Close→HTCLOSE, Max→HTMAXBUTTON, Min→HTMINBUTTON. 움직일 수 없거나 크기를 바꿀 수 없으면 HTCAPTION/HTNOWHERE) | 맞음 |
| 15 | 2.8 | 앱 메뉴가 제목 표시줄에 있고 1.23.2부터 클릭해야 열린다 | https://zed.dev/releases/stable/1.23.2: "Changed title-bar application menus on Linux and Windows to require a click before opening." 덧붙여 "Enable `title_bar.open_menus_on_hover` to restore opening on hover." | 맞음 |
| 16 | 2.8 | `title_bar.show_menus` 기본 false | `all-settings.md` 6418행 `"show_menus": false` | 맞음 |
| 17 | 2.8 | 상태 표시줄에 패널마다 아이콘 버튼이 있고 각 패널의 `button` 키로 숨긴다 | `Z:docs/src/visual-customization.md` 127~136행(`"project_panel": {"button": false}` 등) | 맞음 |
| 18 | 2.8 | 패널 기본값: 디버거는 bottom, 300 / 300. 에이전트 패널은 left | `debugger.md` 181~194행(`dock` 기본 `bottom`, `default_width`·`default_height` 300). `all-settings.md`의 Agent Panel 표(`dock` `"left"`, `button` true, `default_height` 320) | 맞음(에이전트의 flexible·640/320 폭은 확인하지 않음) |
| 19 | 2.9 | gpui에는 스크롤바 위젯이 없다. 레이아웃용 `scrollbar_width`와 목록의 보조 함수만 있다 | `Z:crates/gpui/src/style.rs` 192행 `scrollbar_width`, `elements/list.rs`의 스크롤바 끌기 보조 상태. `elements/` 아래에 스크롤바 요소 파일이 없고 Scrollbar 타입·요소 구현도 없다 | 맞음 |
| 20 | 2.9 | 밝기 모드 관찰(`window.appearance()`, `observe_window_appearance`), 툴팁(`tooltip`, `hoverable_tooltip`), 떠 있는 층(`deferred`, `anchored`)이 있다 | `Z:crates/gpui/src/window.rs` 2537, 3154행. `elements/div.rs` 722, 739행. `elements/deferred.rs` 7행, `anchored.rs` 39행 | 맞음 |
| 21 | 2.10 | Zed의 `assets/icons`에는 SVG가 302개 있다(참고서도 "확인 필요") | 파일 이름으로 셈: 최상위 SVG 299개, `file_icons/` 96개, `knockouts/` 6개, 합계 401개 | **다름.** 302는 어느 셈과도 맞지 않는다. 결론("Lucide와 Zed 전용 그림·벤더 로고가 섞여 있어 쓰지 않는다")에는 영향이 없다 |
| 22 | 1.2, 2.10 | 아이콘은 upstream Lucide이고 ISC다. Feather에서 온 부분은 MIT("Copyright (c) 2013-present Cole Bemis") | https://lucide.dev/license: "ISC License", MIT는 "(for the icons listed above)", "Copyright (c) 2013-present Cole Bemis". `Z:assets/icons/LICENSES`도 Lucide ISC와 Feather MIT를 적는다 | 맞음. 참고: Lucide 쪽 저작권 줄이 다르다. lucide.dev는 "Copyright (c) 2026 Lucide Icons and Contributors", Zed의 사본은 "Lucide Contributors 2022"다. 고지문은 실제로 가져온 Lucide 릴리스의 LICENSE 원문을 옮겨야 한다 |
| 23 | 2.10 | Lucide 기본 24×24, stroke 2px | https://lucide.dev/guide/basics/sizing("By default, the size of all icons is `24px` by `24px`"), …/stroke-width("default stroke width of `2px`") | 맞음(최소 여백 1px·요소 간격 2px은 확인하지 않음) |

### 4장 AI 대화

| # | 참고서 위치 | 주장 | 확인한 출처 | 결과 |
|---|---|---|---|---|
| 24 | 4.1 | 입력란 최소 높이 4줄(`message_editor_min_lines`). 진행 중에 보낸 메시지는 대기열에 들어가고 편집·삭제할 수 있다. "Steer"는 Zed Agent 전용이다(외부 에이전트의 턴 경계를 알 수 없어서) | `all-settings.md` Agent 표(`message_editor_min_lines` `4`). `Z:docs/src/ai/agent-panel.md` 63~70행("Steering is only available for the Zed Agent, since Zed can't detect turn boundaries for external agents.", "You can edit or remove … queued messages", "Send Now") | 맞음 |
| 25 | 4.2 | 편집 카드와 터미널 카드는 기본으로 펼쳐져 있다. `notify_when_agent_waiting` 기본 `primary_screen`, 소리 기본 끔 | `all-settings.md` Agent 표: `expand_edit_card` `true`, `expand_terminal_card` `true`, `notify_when_agent_waiting` `"primary_screen"`, `play_sound_when_agent_done` `"never"` | 맞음 |
| 26 | 4.3 | 에이전트가 프로젝트 파일을 직접 고친다. 입력란 위의 변경 요약(accordion bar)과 `Review Changes`, hunk 단위·전체 수락·거절 | `agent-panel.md` 117~126행("Once the agent has made changes to your project …", "expand the accordion bar that shows up right above the message editor or click the `Review Changes` button", "accept or reject each individual change hunk, or the whole set") | 맞음 |
| 27 | 4.3 | 체크포인트를 1.27.0에서 없앴다. 되돌리려면 거절하거나 Git을 쓰라고 한다 | https://zed.dev/releases/stable/1.27.0: "Removed agent checkpoints and the "Restore Checkpoint" button.", "To undo the agent's changes, reject its edits or use Git." | 맞음 |
| 28 | 4.2, 4.4 | 턴 종료 이유는 `end_turn`, `max_tokens`, `max_turn_requests`, `refusal`, `cancelled`. 모델·모드는 에이전트가 주는 `configOptions`(category `mode`, `model`, `model_config`, `thought_level`)로 고른다. 취소하면 대기 중인 권한 요청에 취소로 답한다(ACP MUST) | https://agentclientprotocol.com/protocol/prompt-turn(다섯 값. "The Client **MUST** respond to all pending `session/request_permission` requests with the `cancelled` outcome."), …/session-config-options(네 category. 모르는 category는 "gracefully" 처리) | 맞음 |
| 29 | 4.5 | ACP: "Agents SHOULD connect to all MCP servers specified by the Client." 허용 목록이라는 말은 없다. fs capability가 false면 그 메서드를 부르지 말아야 하고(MUST NOT), 자체 도구를 막는 규정은 없다. Zed 문서도 외부 에이전트가 자기 MCP 설정을 함께 읽을 수 있다고 적는다 | …/session-setup, …/file-system. `Z:docs/src/ai/external-agents.md` 134~135행("Zed MCP servers: May be forwarded over ACP", "Native MCP config: May also be read by the agent"), 196~200행 | 맞음 |
| 30 | 4.4, 4.5 | Copilot ACP 서버는 `/login` 같은 대화형 명령을 처리하지 않는다. 사전 조건은 "authenticated with GitHub or configured with a BYOK provider", 기본 전송은 stdio. Claude Agent SDK의 `strictMcpConfig`는 boolean, 기본 false이고, 켜면 넘긴 `mcpServers`만 쓴다 | https://docs.github.com/en/copilot/reference/copilot-cli-reference/acp-server(세 문장 모두). https://code.claude.com/docs/en/agent-sdk/typescript(`strictMcpConfig` \| `boolean` \| `false` \| "Use the servers passed in `mcpServers` and ignore project `.mcp.json`, user settings, plugin-provided MCP servers, and claude.ai connectors") | 맞음 |
| 30b | 4.5 | `settingSources: []`라도 관리형 정책과 전역 `~/.claude.json`은 그래도 읽는다("read regardless") | 같은 SDK 문서: "Endpoint-managed policy loads regardless; server-managed settings are fetched when …" | **일부 확인 못 함.** 관리형 정책 부분은 맞다. `~/.claude.json` 부분은 이번에 읽은 범위(문서의 앞 10만 자)에 없었다. 결론("이것만으로는 막는다고 보장되지 않는다")은 관리형 정책만으로도 성립한다 |

### 확인하지 못한 것

| # | 참고서 위치 | 주장 | 이유 |
|---|---|---|---|
| 31 | 2.8, 2.11, 4.2, 4.3 | 키 값: F10 = `app_menu::OpenApplicationMenu`, 디버거 F4/F5/F6/F9/F10/F11 등의 문맥, 권한 `shift-alt-a`/`shift-alt-q`/`shift-alt-x`, 검토 `alt-y`/`ctrl-alt-z`/`shift-alt-y`/`shift-alt-z`, `ctrl-shift-r`, `ctrl-,` | 공개 문서는 키를 `{#kb debugger::Start}`, `{#kb agent::OpenAgentDiff}`처럼 자리표시로만 적는다. 값은 `assets/keymaps/default-windows.json`에 있다. 그 파일은 라이선스 미확인이라 이번 점검에서 열지 않았다. 이 값에 기대는 main 문서: `ux.md` 7.1절(디버거 키 문맥), 8.1절(권한·검토 키, 모두 [출발점]), 11절(`Ctrl+,`) |

## 요약과 권고

- 표본 32개 가운데 UI 작업이 기대는 색 값, 라이선스, gpui의 기능 유무, 설정 기본값, AI 패널의 구성, ACP 규정은 모두 맞았다.
- 다른 것 하나(21번, 아이콘 개수)는 참고서가 스스로 "확인 필요"로 둔 숫자다. 결론에는 영향이 없다. 참고서를 main으로 옮길 때 숫자를 "최상위 299개(하위 폴더 포함 401개)"로 고치거나 지우기를 권한다.
- 22번의 참고: Lucide 쪽 저작권 줄은 시점마다 다르다. `ux.md` 9절과 `quality-rules.md` LC-4는 Feather MIT의 저작권 줄만 적고 Lucide 쪽 줄은 적지 않았으므로 지금 문서와 어긋나지 않는다. 고지문을 만드는 작업(T009, M1 위젯 키트)은 가져온 릴리스의 LICENSE 원문을 쓰면 된다.
- 31번의 키 값은 확인 수단이 두 가지다. 매니저가 고른다.
  1. 키맵 파일을 사실 확인용으로 여는 것을 허용한다. 참고서 1.2절은 "사실로서 참고한다"로 두었다.
  2. 화면 작업에서 키를 정할 때 Zed 앱이나 zed.dev 문서의 렌더된 키로 확인한다. zed.dev는 최신판이라 v1.28.1과 다를 수 있다.

  지금 main 문서에서 이 키들은 모두 [출발점]이라 확정된 요구가 아니다.

## 출처 목록

- Zed 저장소, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`: `assets/themes/one/one.json`, `assets/themes/one/LICENSE`, `assets/icons/LICENSES`, `crates/gpui/src/{text_system.rs, platform.rs, window.rs, style.rs, elements/}`, `crates/gpui_windows/src/{direct_write.rs, events.rs}`, `docs/src/{reference/all-settings.md, debugger.md, visual-customization.md, ai/agent-panel.md, ai/external-agents.md}`
- https://zed.dev/releases/stable/1.23.2, https://zed.dev/releases/stable/1.27.0
- https://agentclientprotocol.com/protocol/session-setup, /protocol/file-system, /protocol/prompt-turn, /protocol/session-config-options
- https://docs.github.com/en/copilot/reference/copilot-cli-reference/acp-server
- https://code.claude.com/docs/en/agent-sdk/typescript
- https://lucide.dev/license, https://lucide.dev/guide/basics/sizing, https://lucide.dev/guide/basics/stroke-width
