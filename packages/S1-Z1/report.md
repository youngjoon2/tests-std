# S1-Z1 보고
- rev: 14 | package: S1-Z1 | status: done
- branch: pkg/S1-Z1 | commit: 67bfd62606933dcf5865e8b709fc163a49024840 | gate: PASS

## 변경 요약

고친 파일은 `docs/spec/zed-reference.md` 하나다(+498, -6).

- **새 절.** 8절 에디터 기준(8.1~8.11), 9절 문서 탭 기준(9.1~9.8), 10절 명령 팔레트 기준(10.1~10.5), 11절 ux.md와의 대응. 기존 절 번호(0~7)와 제목은 그대로다.
- **기존 절에서 고친 곳.**
  - 머리 표의 세 줄(기준 버전, 다루는 범위, 내력)
  - 0절의 세 항목(출처 표기에 `D:이름`, 확인 수준, 지킨 경계)
  - 요약의 6번 항목(새로 더함)
  - 1.1절의 두 표(줄 하나, 줄 넷을 더함)
  - 5절의 표(문서 탭과 명령 팔레트 줄을 더함)
  - 6.1절(8~10절에서 확인하지 못한 것의 표, 25줄), 6.2절(8~11절은 검증 대상이 아니라는 문단), 6.3절(출처 한 줄)
- **가장 큰 결과.** Zed 문서 사이트는 동작의 이름과 설정의 기본값은 적지만 편집 키는 거의 적지 않는다. 지시가 키맵 파일을 열지 말라고 했으므로, 캐럿 이동, 선택 확장, 들여쓰기, 줄 옮기기와 복제, 되돌리기, 탭 닫기와 전환, pane 분할의 Windows 키는 전부 "확인하지 못함"이다. 저장 안 된 탭의 표시와 닫을 때의 확인 창의 모양도 문서에 없다. 계약 46이 이 키들을 필요로 하므로 "리드에게 요청" 1번을 먼저 봐 주기 바란다.

문서에서 확인한 Windows 키:

| 근거 | 키 |
|---|---|
| 문서의 글이 Windows를 적음 | 명령 팔레트 `ctrl-shift-p`, 파일 찾기 `ctrl-p`, 열기 `ctrl-o`, 저장 `ctrl-s`, 찾기 `ctrl-f`, 붙여넣기 `ctrl-v`, 커서 더하기 `alt`+누르기, 다음 일치 선택 `ctrl-d`, 일치 모두 선택 `ctrl-shift-l`, 프로젝트 검색 `ctrl-shift-f` |
| 사이트의 키 표기(둘째 값)뿐 | 줄 주석 `ctrl-k ctrl-c`, 검색의 대소문자 구분 `alt-c`, 탭 전환기 `ctrl-tab`과 그 안의 `down`/`up`/`ctrl-enter`/`escape`/`ctrl-backspace`, 문서 정리 `ctrl-shift-i` |
| 문서의 키맵 예시뿐 | 전체 선택 `ctrl-a`, 잘라내기 `ctrl-x`, 복사 `ctrl-c` |

## 수용 기준별 근거

1. **에디터 절.** 8절. 캐럿 이동과 선택 확장 8.2, 들여쓰기와 내어쓰기 8.3, 줄 주석 8.4, 줄 옮기기와 복제 8.5, 클립보드(선택이 없을 때 포함) 8.6, 찾기와 바꾸기 8.7, 되돌리기와 다시 하기 8.8, 줄 번호와 gutter와 현재 줄 강조 8.9, 스크롤과 soft wrap 8.10. 항목마다 표의 "Windows 키(문서)" 칸과 출처가 있다. 문서가 키를 적지 않은 항목은 "확인하지 못함"이다. 계약 46의 계획이 요구한 IME 메모는 8.11에 있다(Zed 문서에 없음).
2. **문서 탭 절.** 9절. 열고 닫는 키 9.2, 탭 전환 9.3, 저장 안 된 표시와 닫을 때의 확인 9.4, preview 탭 9.5, 순서와 닫힌 탭 다시 열기 9.6, pane 분할 9.7. 항목마다 출처가 있다.
3. **명령 팔레트 절.** 10절. 여는 키 10.1, 검색 방식 10.2, 항목에 보이는 것 10.3, 실행과 닫기 10.4, 항목의 범위 10.5. 항목마다 출처가 있다.
4. **확인하지 못한 것.** 본문에 "확인하지 못함"으로 적고 6.1절의 새 표에 25줄로 모았다. 표의 "넘어가는 곳" 칸이 ux.md의 절이나 소유자 화면 확인표를 적는다. 출처의 경계에 관한 세 줄(키 표기의 둘째 값, 사이트의 판, 그림)은 주도 세션으로 적었다.
5. **대응 표.** 11절. ux.md 4절의 묶음 여섯(캐럿과 선택, 줄 편집, 클립보드, 찾기, 이력, 입력)과 2.1절의 문서 탭 줄, 명령 팔레트 줄을 14줄로 나눠 근거인 절과 "근거 없음"을 적었다. 근거가 전혀 없는 줄은 둘이다: IME 조합, 저장 안 된 표시.
6. **인용과 링크와 gate.**
   - 절 번호: base와 지금의 제목 줄(`## `, `### `)을 견줬다. 0~7절의 37줄이 같다. 다른 문서가 인용하는 절(2.2, 2.4, 2.5, 2.6, 2.7, 2.8, 2.10, 2.11, 3.2, 3.4, 3.5, 4, 4.1, 4.5, 6.1)은 번호와 제목이 그대로다. 인용하는 곳은 `git grep`으로 찾았다(ux.md, quality-rules.md, hbs_ui.md, 설계 10장과 12장, ADR 0018과 0024, interfaces.md, dependencies.md).
   - 상대 링크: `git ls-files '*.md'`에서 `legacy/`를 뺀 49개 파일의 `[글](대상)`을 임시 스크립트로 검사했다. 코드 블록과 코드 글은 뺐다. 상대 링크 350개 가운데 없는 파일을 가리키는 것 0, 파일 안 제목을 가리키는 11개 가운데 맞는 제목이 없는 것 0. `zed-reference.md`의 상대 링크는 5개이고 모두 유효하다. `legacy/` 아래는 검사하지 않았다.
   - gate: 커밋 `67bfd62`에서 `[gate] PASS`. `scans` 단계가 포함돼 있다.
7. **hbstudio의 동작을 새로 정하는 문장.** 없다. 새로 쓴 hbstudio 문장은 모두 현재 문서의 요약이고 근거를 붙였다: 8.2(멀티 커서 없음, ux.md 4절), 8.11(ux.md 4절, WU-6, WU-7), 9.7(분할 없음, ux.md 1절과 2.1절), 10.5(동작하는 것만, ux.md 2.1절과 설계 10장), 5절의 새 줄, 6.1절의 "넘어가는 곳".

## 설계 결정과 이유

- **절 번호.** 새 절을 7절 뒤에 8~11로 더했다. 지시가 기존 번호를 바꾸지 말라고 했다.
- **출처 표기 `D:이름`.** `https://zed.dev/docs/이름`의 줄임이고 0절과 8.1절에 정의했다. 기존의 `Z:경로:줄`과 같은 방식이다. 문서 쪽의 Markdown 판은 줄 번호가 안정적이지 않아서 줄 대신 쪽 안의 제목을 적었다.
- **키마다 근거의 종류를 표시했다([W], [표기], [예시], [macOS], [Linux]).** 문서 사이트의 키 표기는 값이 둘(macOS와 그 밖)이고 둘째 값은 Linux 키맵의 값으로 보인다. 그것을 "Windows 기본 키"라고 적으면 지어내는 것이 된다. 문서의 글이 Windows를 이름으로 적은 키만 [W]다.
- **"확인하지 못함"은 0절의 "미확인"과 같은 뜻으로 정의했다.** 지시의 낱말을 쓰되 ADR 0018의 결정 6(미확인을 사실로 올리지 않는다)이 그대로 적용되게 했다.
- **색인의 190쪽을 모두 받았다.** 편집 키가 어느 쪽에 흩어져 있는지 알 수 없어서 전부 받아 키 표기와 글 속의 키를 훑었다. 인용한 쪽은 24개다.
- **JetBrains 키맵 쪽의 키는 쓰지 않았다.** `migrate/webstorm` 등은 "JetBrains 키맵을 켰을 때"의 키다. 기본 키맵이 아니다.
- **8.11을 넣었다.** 자동 닫기와 저장할 때의 손질은 ux.md 4절의 "건드린 바이트만"과 맞닿는 Zed의 기본 동작이라, 위젯 계약을 쓰는 쪽이 알아야 한다고 판단했다.
- **요약, 1.1절, 5절도 고쳤다.** 다루는 범위가 넓어졌는데 이 세 곳을 그대로 두면 문서가 자기 범위를 틀리게 말한다. 5절에는 현재 문서(ux.md 2.1절)가 이미 적은 차이만 옮겼다.
- **1.3절(충돌 표)은 고치지 않았다.** 저장할 때의 손질과 ux.md 4절이 부딪치지만, 이것을 충돌로 올릴지는 주도 세션이 정할 일이라 아래 요청에 적었다.

## gate 출력

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S1-Z1\scope.txt base=93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc; 1 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 1 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
> cargo fmt --all -- --check
[gate] START layers
> cargo metadata --format-version 1 --all-features --locked
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s)
[gate] START scans
[gate] Scans: 159 files outside legacy/ (159 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names; stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
> cargo deny --manifest-path D:\hbstudio-wt\n3\Cargo.toml --metadata-path D:\hbstudio-wt\n3\target\gate-dependencies-1f9970f0434e4b728b81cf08ad4719f9.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\n3\deny.toml check licenses sources
licenses ok, sources ok
[gate] Selection: owners of changed files []; crate entries []
[gate] START clippy
[gate] Clippy: no crate selected
[gate] START tests
[gate] Tests: no crate selected
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

커밋하기 전의 작업 트리에서 한 번, 커밋 `67bfd62`에서 한 번 돌렸고 둘 다 PASS다. 위는 커밋 뒤의 출력이다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

**보고 파일.** `report.md`를 쓰지 못했다(맨 위에 적은 대로). 이 글이 보고의 전부다.

**확인한 방법과 한계**

- 조사는 한 번 했다. 별도 검증 에이전트는 거치지 않았다(참고서 6.2절에 적었다).
- 쓴 뒤에 받아 둔 쪽의 원문과 다시 대조했다.
  - 동작 이름: 문서 전체의 `이름공간: 동작` 꼴 177개와 키맵 이름 22개가 모두 `all-actions` 쪽에 있다.
  - 설정의 기본값: 최상위 설정 60개를 `reference/all-settings`의 "Default" 줄과 견줬고 모두 같다. 묶인 설정(`gutter.*`, `scrollbar.*`, `search.*`, `tabs.*`, `tab_bar.*`, `preview_tabs.*`, `session.*` 등)은 기본값 JSON 블록을 읽어 견줬다.
  - 키와 인용문: 문자열 96개를 쪽의 원문에서 찾았고 모두 있다.
- 문서 사이트는 어느 Zed 판의 문서인지 적지 않는다. 받은 Markdown 판의 `reference/all-settings`는 참고서 2.6절이 v1.28.1에서 인용한 줄 번호와 일정하지 않게 어긋난다(글꼴 크기 두 곳: 한 곳은 3줄 앞, 한 곳은 34줄 뒤). 그래서 사이트는 v1.28.1과 다른 판으로 보인다. 8~10절의 사실이 v1.28.1에서도 같은지는 확인하지 않았다.

**연 주소.** 모두 `https://zed.dev/docs/` 아래다. 요청에는 프로젝트의 이름, 경로, 사용자 정보를 넣지 않았다(User-Agent는 일반 문자열). 열지 못한 주소는 없다(모두 200).

- 색인: `https://zed.dev/docs/`, `https://zed.dev/docs/llms.txt`
- 색인이 가리키는 Markdown 판 190쪽 전부(`https://zed.dev/docs/<이름>.md`). 이름은 아래와 같다.

  account/billing, account/plans-and-pricing, account/zed-hosted-models, ai/agent-panel, ai/agent-profiles, ai/agent-settings, ai/agents, ai/ai-improvement, ai/by-company, ai/edit-prediction, ai/external-agents, ai/inline-assistant, ai/instructions, ai/llm-providers, ai/mcp, ai/overview, ai/parallel-agents, ai/privacy-and-security, ai/quick-start, ai/sandboxing, ai/skills, ai/terminal-threads, ai/tool-permissions, ai/tools, ai/use-a-gateway, ai/use-a-local-model, ai/use-an-existing-subscription, ai/use-api-access, ai/zed-agent, all-actions, appearance, authentication, business/admin-controls, business/business-support, business/organizations, business/overview, business/privacy, collaboration/channels, collaboration/contacts-and-private-calls, collaboration/overview, command-palette, completions, configuring-languages, debugger, dev-containers, development, development/debuggers, development/debugging-crashes, development/freebsd, development/glossary, development/linux, development/macos, development/release-notes, development/ui-checklist, development/windows, diagnostics, editing-code, environment, extensions, extensions/agent-servers, extensions/capabilities, extensions/debugger-extensions, extensions/developing-extensions, extensions/icon-themes, extensions/installing-extensions, extensions/languages, extensions/mcp-extensions, extensions/publishing/faq, extensions/publishing/license-requirements, extensions/publishing/overview, extensions/publishing/prerequisites, extensions/publishing/publishing-guide, extensions/publishing/updating-and-maintenance, extensions/snippets, extensions/themes, finding-navigating, getting-started, git, helix, icon-themes, installation, key-bindings, languages, languages/ansible, languages/asciidoc, languages/astro, languages/bash, languages/biome, languages/c, languages/clojure, languages/cpp, languages/csharp, languages/css, languages/dart, languages/deno, languages/diff, languages/docker, languages/elixir, languages/elm, languages/emmet, languages/env, languages/erlang, languages/fish, languages/gdscript, languages/gleam, languages/glsl, languages/go, languages/groovy, languages/haskell, languages/helm, languages/html, languages/java, languages/javascript, languages/json, languages/jsonnet, languages/julia, languages/kotlin, languages/lua, languages/luau, languages/makefile, languages/markdown, languages/nim, languages/ocaml, languages/opentofu, languages/php, languages/powershell, languages/prisma, languages/proto, languages/purescript, languages/python, languages/r, languages/racket, languages/rego, languages/roc, languages/rst, languages/ruby, languages/rust, languages/scala, languages/scheme, languages/sh, languages/sml, languages/sql, languages/svelte, languages/swift, languages/tailwindcss, languages/terraform, languages/toml, languages/typescript, languages/uiua, languages/vue, languages/xml, languages/yaml, languages/yara, languages/yarn, languages/zig, linux, macos, migrate/intellij, migrate/pycharm, migrate/rustrover, migrate/vs-code, migrate/webstorm, modelines, multibuffers, outline-panel, performance, project-panel, reference/all-settings, reference/cli, remote-development, repl, roles, running-testing, semantic-tokens, snippets, soc2, tab-switcher, tasks, telemetry, terminal, themes, toolchains, troubleshooting, uninstall, update, vim, visual-customization, windows-and-projects, windows, worktree-trust

- HTML 판(처음에 형식을 보려고 받았다): command-palette, editing-code, finding-navigating, key-bindings, all-actions, visual-customization, tab-switcher, windows-and-projects, reference/all-settings, windows, multibuffers, migrate/vs-code, appearance, development/glossary, getting-started
- 사이트의 스크립트: `https://zed.dev/docs/theme/plugins.js`
- 참고서가 인용한 24개 주소(`https://zed.dev/docs/<이름>`, 확장자 없음)가 열리는지 확인하는 요청

**열지 않은 것.** Zed 저장소(GitHub)의 코드와 키맵 파일, 로컬 cargo 체크아웃, 문서 쪽이 싣는 그림과 영상(`zed.dev/img`, `images.zed.dev` 등), 문서가 링크한 바깥 주소(zed.dev의 블로그와 릴리스 노트, docs.rs). Zed를 설치하거나 실행하지 않았다. 웹 검색을 쓰지 않았다. 화면을 읽는 도구를 쓰지 않았다.

**경계에 관해 알릴 것**

- `theme/plugins.js`는 문서 사이트가 쪽마다 싣는 스크립트다. 주소는 문서 사이트 아래지만 글이 아니라 코드다. 키 표기 두 값 가운데 어느 것을 Windows 독자에게 보이는지 알려고 플랫폼을 고르는 부분만 읽었다. 옮긴 코드는 없다. 참고서 8.1절에 이 사실과 주소를 적었다. 이것이 지시의 경계 안인지는 주도 세션이 판정해 주기 바란다.
- `git stash list`를 한 번 실행했다(읽기만 한다). stash를 만들거나 바꾸지 않았다.
- 받은 쪽과 임시 스크립트는 `D:\hbstudio-wt\n3\target\s1-z1\`에 있다(3.8 MB, git이 무시하는 폴더). 스크립트 셋은 처음에 세션의 임시 폴더에 만들었다가 이 폴더로 옮겼다.

**남은 것**

- 6.1절의 새 표 25줄이 남은 것의 전부다. 그 가운데 계약 46에 바로 걸리는 것은 편집 키 전부, 저장 안 된 탭의 표시, 닫을 때의 확인 창이다.

## 의존성과 lock 변경

없음

## 리드에게 요청

1. **편집 키의 근거를 어디서 얻을지 정해 달라.** 기존 절(2.11, 3.2, 4.1~4.3)의 키 표는 `assets/keymaps/default-windows.json`을 인용한다. 이 꾸러미의 지시는 그 파일을 열지 말라고 했고, 문서 사이트만으로는 위 표의 키밖에 얻지 못했다. ux.md 7.1절은 "키 배치는 Zed의 Windows 기본값과 같다"고 하고 12절의 기계 검사는 "키가 참고서의 표와 같다"인데, 에디터와 탭의 키는 참고서에 표가 없는 상태다. 길은 셋으로 보인다.
   - 키맵 파일을 여는 것을 허용하는 후속 문서 꾸러미를 낸다(기존 절과 같은 경계. 그 파일의 라이선스는 참고서 1.2절이 미확인으로 적고 있다).
   - ux.md가 에디터와 탭의 키를 직접 정하고 "Zed와 같은지는 확인하지 못함"으로 둔다.
   - 소유자가 Zed에서 직접 확인한다.
2. **문서 사이트의 판.** 8~10절은 판 표기가 없는 문서 사이트(2026-11-19)에 기댄다. ADR 0018의 결정 6은 기준을 v1.28.1로 둔다. 기존 조사는 로컬 체크아웃의 `docs\src`를 열었다(참고서 0절). 이 꾸러미는 지시가 문서 사이트만 열라고 해서 그 폴더를 열지 않았다. v1.28.1의 `docs\src`와 8~10절을 대조할지 정해 달라. 그 폴더의 글에서 키가 나올지는 모른다. 내 기억으로는 문서 원본이 키를 매크로로 적지만, 확인하지 않은 추정이다.
3. **문서의 그림.** `command-palette` 쪽에 팔레트의 그림이, `tab-switcher` 쪽에 전환기의 그림이 있다. 주소가 `zed.dev/docs/` 밖(`zed.dev/img/`)이라 열지 않았다. 팔레트의 항목 줄에 키가 어떻게 보이는지는 이 그림에서 읽을 수 있을 것이다. 열어도 되는지 정해 달라.
4. **다른 문서에서 본 Zed와의 차이.** 고치지 않았다. ux.md 0절은 "다른 점은 2절에 적혀 있어야 한다"고 한다.
   - **Tab 키.** ux.md 7.1절과 `hbs_shell.md`는 Tab / Shift+Tab을 "현재 영역 안의 순환"으로 고정한다. Zed에는 `editor: tab`(탭 문자를 넣거나 들여 쓴다)과 `editor: backtab`(내어 쓴다)이라는 동작이 있다. 문서는 이 동작의 키를 적지 않는다. 편집기 위젯 안에서 Tab을 들여쓰기에 쓸지 포커스 순환에 쓸지는 지금 어느 문서도 정하지 않았고, ux.md 2절에 차이로 적혀 있지도 않다.
   - **저장할 때의 손질과 자동 입력.** Zed는 기본으로 저장할 때 줄 끝 공백을 지우고 파일 끝을 줄바꿈 하나로 맞춘다. 여는 괄호의 짝을 넣고, 선택을 감싸고, 붙여 넣은 내용의 들여쓰기를 고친다(참고서 8.11절, 8.3절). ux.md 4절은 "편집은 건드린 바이트만 바꾼다"고 정했지만 2.1절의 "다른 점" 칸은 이것을 Zed와의 차이로 적지 않는다. 참고서 1.3절의 충돌 표에 올릴지도 정해 달라.
   - **닫기 확인.** ux.md 2.1절은 본보기로 "탭 막대와 pane(탭, 저장 안 된 표시, 닫기 확인)"을 든다. Zed의 기본값에서는 앱을 닫을 때 저장을 묻지 않는다(`session.restore_unsaved_buffers`의 설명). 탭 하나를 닫을 때의 확인 창은 있다는 것만 문서에 있고 모양은 없다. 저장 안 된 문서가 있는 창을 닫을 때 hbstudio가 어떻게 하는지는 ux.md에 없다(1절은 실장비가 연결된 창만 다룬다).
   - **다시 하기.** ux.md 4절의 이력 묶음은 "되돌리기"만 적는다. Zed에는 `editor: redo`와, 편집과 따로 도는 선택의 이력(`editor: undo selection`)이 있다.
   - **팔레트의 범위.** ux.md 2.1절은 "목록에는 실제로 동작하는 것만 넣는다"를 Zed와 다른 점으로 적는다. Zed 문서에는 쓸 수 없는 동작이 팔레트에서 숨는 예가 하나 있다(`editor: format selections`). 일반 규칙은 문서에 없어서 차이의 크기는 확인하지 못했다.
5. **Zed 문서 안의 어긋남.** 참고서에 그대로 적었다. 판정이 필요하면 알려 달라.
   - vim 쪽의 예시 키맵이 `ctrl-y`를 `editor::Undo`에 묶는다. 기본 키로 쓰지 않았다(8.8절).
   - `soft_wrap`의 값 목록이 `reference/all-settings`와 `visual-customization`에서 다르다(8.10절).
   - `key-bindings`는 동작의 목록이 문서로 없다고 적는데 `all-actions` 쪽이 있다(10.5절).
6. **검증.** 8~11절은 6.2절과 같은 별도 검증을 거치지 않았다. 검토 에이전트가 표본을 다시 열어 볼 수 있게 출처를 쪽과 제목으로 적었다.
