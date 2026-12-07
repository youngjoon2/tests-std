# Zed 기준 참고서

결정 D5("모양, 배치, 키, 상호작용은 Zed를 따른다")의 근거 자료다. Zed가 무엇을 하는지를 공개 출처와 함께 적는다. hbstudio가 무엇을 하는지는 이 문서가 정하지 않는다. 정하는 곳은 [ux.md](ux.md), [설계 10장](../design/10-ui.md), [ADR 0018](../adr/0018-zed-as-reference-revised.md), [ADR 0022](../adr/0022-carried-over-decisions.md), [quality-rules.md](../architecture/quality-rules.md)이고, 이 문서는 그곳을 가리킨다. 이 문서는 주도 세션이 고친다.

| 항목 | 내용 |
|---|---|
| 기준 버전 | Zed v1.28.1, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`(2026-11-11). hbstudio가 gpui를 고정한 커밋과 같다(`dependencies.md` 1장). 웹 자료는 2026-11-16에 읽었다. 8~10절은 이 커밋의 Windows 기본 키맵과 문서를 2026-11-20에 읽어 썼다. Zed 문서 사이트(2026-11-19에 읽음)에서만 나온 것은 그렇게 표시했다. 사이트는 판을 적지 않고 이 커밋의 문서와 다른 곳이 있다(8.1절). 고정 커밋을 올리면 그 커밋의 자료와 이 문서를 다시 대조한다. 그 전에는 새 Zed 버전을 따라가지 않는다(ADR 0018의 결정 6). 12~17절은 고정 커밋의 자료를 열지 않고 Zed 문서 사이트(2026-11-20에 읽음)만으로 썼다. 그래서 그 절들이 v1.28.1과 같은지는 확인하지 못했다(12.1절). 19~24절은 다시 이 커밋의 Windows 기본 키맵, 설정 파일, 문서를 2026-11-22에 읽어 썼다. 이 커밋의 자료에 없는 동작의 설명과 블로그의 글만 문서 사이트와 zed.dev 블로그(2026-11-22에 읽음)에서 왔다(19.1절) |
| 다루는 범위 | appearance(2절), 디버거(2.11절), 설정(3절), AI 대화(4절), 에디터(8절), 문서 탭(탭과 pane, 9절), 명령 팔레트와 그것이 쓰는 picker(10절), 완성(12절), 편집기 안의 진단(13절), outline(14절), 프로젝트 패널의 트리(15절), 파일 찾기(16절), 세션 복원과 경로 창(17절), 프로젝트 진단 보기(19절), 디버거 패널의 배치와 도구 막대(20절), 설정 컨트롤(21절), 서명 도움(22절), 에이전트 스레드 이력(23절), 하위 보기 전환의 본보기(24절). 8~10절이 ux.md의 어느 줄의 근거인지는 11절에, 12~17절이 2단계 G 차선의 열린 결정과 ux.md의 어느 줄의 근거인지는 18절에, 19~24절이 3단계 G 차선의 열린 결정과 ux.md의 어느 줄의 근거인지는 25절에 있다. 그 밖의 화면의 절은 그 화면을 만드는 단계의 앞 단계에서 더한다. Extensions 쪽, 환영 쪽, picker는 4단계 전에 쓴다(ux.md 12절, 설계 10장). 이 절들은 아직 없다. 같은 줄이 4단계 전이라 적는 디버거 패널 배치는 3단계의 실행 패널이 쓰므로 3단계 앞에 20절로 더했다(ux.md 12절 끝의 "가장 늦은 때"). picker는 명령 팔레트가 쓰는 만큼(10.6절)과 파일 찾기(16절), 모달 outline이 있다는 것(14.1절)만 있고, picker 일반의 절은 아직 없다, Extensions·환영 쪽·picker·디버거 패널의 공개 문서(26절), 사용자 키 파일과 키맵 편집기(27절), 탐색·작업대·실행 입구의 본보기와 키(28절) |
| 독자 | 화면을 만드는 구현 에이전트와 그것을 보는 검토 에이전트. 새 화면을 만드는 꾸러미는 ux.md 2절의 표를 읽은 다음 이 문서의 해당 절을 읽는다(ux.md 0절) |
| 내력 | 피벗 전인 2026-11-16~17에 조사하고 검증했다. 핵심 주장 107건을 출처에서 다시 열어 판정했고(6.2절), 독립 표본 점검에서 32건 중 29건이 일치했다(2026-11-17). 피벗(2026-11-19) 뒤에 hbstudio 쪽 문장을 현재 문서에 맞췄다. 7절까지의 Zed의 사실은 조사 때 그대로다. 2026-11-19에 8~11절(에디터, 문서 탭, 명령 팔레트, ux.md와의 대응)을 더했다. 2026-11-20에 8~11절의 근거를 고정 커밋의 Windows 기본 키맵과 문서로 바꾸고, 절마다 "Windows 기본 키" 표를, 10절에 팔레트가 쓰는 picker의 사실을 더했다. 8~11절은 위의 검증을 거치지 않았고, 확인한 방법은 8.1절에 있다. 같은 날 2단계의 G 차선 앞에 12~18절(완성, 편집기 안의 진단, outline, 프로젝트 패널의 트리, 파일 찾기, 세션 복원과 경로 창, 2단계 G 차선과의 대응)을 더했다. 근거는 Zed 문서 사이트뿐이고 위의 검증을 거치지 않았다. 확인한 방법은 12.1절에 있다. 2026-11-22에 3단계의 G 차선 앞에 19~25절(프로젝트 진단 보기, 디버거 패널의 배치와 도구 막대, 설정 컨트롤, 서명 도움, 에이전트 스레드 이력, 하위 보기 전환의 본보기, 3단계 G 차선과의 대응)을 더했다. 근거는 고정 커밋의 키맵, 설정 파일, 문서이고, 그 밖에는 문서 사이트와 블로그다. 위의 검증을 거치지 않았다. 확인한 방법은 19.1절에 있다. 2026-12-06에 UI/UX 리뷰의 물결 2 앞에 28절(탐색, 작업대, 실행의 입구)을 더했다. 근거는 고정 커밋의 키맵과 문서뿐이고 위의 검증을 거치지 않았다. 확인한 방법은 28.1절에 있다 |

## 0. 읽는 법

- **출처 표기.** `Z:경로:줄`은 위 커밋의 Zed 저장소 파일이다. (https://github.com/zed-industries/zed/tree/e8bc16acee5ae1937600d571d441c4b5d7b0d288). cargo의 git 체크아웃에서 읽었다. URL은 웹 출처다. hbstudio 문서는 파일 이름과 절로 적는다. `D:이름`은 Zed 문서 사이트의 쪽 `https://zed.dev/docs/이름`이다. 8~11절이 고정 커밋의 자료에 없는 것에만 쓰고, 2026-11-19에 읽었다(8.1절). 12~18절은 Zed의 자료로는 `D:`만 쓰고, 2026-11-20에 읽었다(12.1절). 19~25절은 `Z:`를 먼저 쓰고 `Z:`에 없는 것만 `D:`와 블로그의 URL로 적는다. 셋 다 2026-11-22에 읽었다(19.1절).
- **라이선스 구분.** (가) 라이선스가 허용해 그대로 가져올 수 있는 값과 자산. (나) 공개된 모양과 동작을 보고 직접 구현할 것. (다) GPL 코드 없이는 얻을 수 없는 것. (다)는 우리가 정한다.
- **확인 수준.** 조사 에이전트 넷이 주제별로 출처를 달았다. 별도 검증 에이전트 넷이 그 핵심 주장 107개를 출처에서 다시 열어 판정했다(6.2절). 본문의 정정은 검증 결과를 반영했다. 일부만 확인됐거나 남은 의문이 있으면 "(확인 필요)"를, 출처에서 찾지 못했으면 "미확인"을 붙였다. 6.2절의 검증 대상이 아닌 세부 사실은 조사 때 한 번만 출처를 확인한 것이다. "미확인"은 확인하기 전에는 사실로 쓰지 않는다(ADR 0018의 결정 6). 8~11절은 이 조사와 검증의 대상이 아니다. 2026-11-19와 20에 조사하고 원문과 다시 대조했다(8.1절). 12~18절도 대상이 아니다. 2026-11-20에 조사하고 내려받은 원문과 다시 대조했다(12.1절). 19~25절도 대상이 아니다. 2026-11-22에 조사하고 고정 커밋의 원문과 다시 대조했다(19.1절). 8~25절의 "확인하지 못함"은 "미확인"과 같은 뜻이다.
- **hbstudio를 말하는 문장.** "hbstudio 쪽"으로 시작하는 문단과 표의 hbstudio 칸처럼 hbstudio를 말하는 문장은 현재 문서를 요약한 것이다. 근거가 되는 문서와 절을 함께 적는다. 이 문서와 그 문서가 다르면 그 문서가 맞다. 예외는 3.4절의 이유 칸이다. 두지 않는 Zed 설정의 이유는 이 문서가 원문이다(`quality-rules.md` 2장). [요구], [출발점], [미정]은 ux.md 0절의 표기다.
- **피벗 전 관측.** 본문의 "피벗 전 관측"은 피벗 전의 ACP 스파이크(옛 작업 번호 T003)에서 Claude와 Codex의 어댑터를 실제로 띄워 본 결과다. 이 문서의 조사와는 별개이고, 그 뒤로 다시 확인하지 않았다.
- **지킨 경계.** GPL 크레이트의 Rust 소스는 열지 않았다. 로컬 체크아웃에서 연 것은 `docs\`, `assets\settings\`, `assets\keymaps\`, `assets\themes\one\`, `assets\fonts\`·`assets\icons\`의 라이선스 파일과 파일 이름 목록, Apache-2.0인 `crates\gpui`·`gpui_windows`·`gpui_platform`·`gpui_macros`뿐이다. 웹 검색이 GPL 소스의 요약을 돌려준 경우가 세 번 있었다. 그 내용은 쓰지 않았다. ACP 어댑터 두 개(claude-agent-acp, codex-acp)는 LICENSE가 Apache-2.0임을 확인한 뒤 동작 확인용으로 소스를 읽었다. 옮긴 코드는 없다. 실제 에이전트와 CLI는 실행하지 않았다. 8~11절을 쓸 때(2026-11-19와 20)는 로컬 체크아웃에서 `docs\`의 Markdown과 `assets\keymaps\default-windows.json`을, 웹에서 Zed 문서 사이트의 쪽을 열었다. 다른 키맵 파일과 문서가 싣는 그림은 열지 않았다(8.1절). 12~18절을 쓸 때(2026-11-20)는 Zed 문서 사이트(https://zed.dev/docs/)의 쪽과 그 사이트의 `llms.txt`, `theme/plugins.js`만 열었다. 로컬 체크아웃, 키맵 파일, 문서가 싣는 그림은 열지 않았다(12.1절). 19~25절을 쓸 때(2026-11-22)는 로컬 체크아웃에서 `docs\src\`의 Markdown, `assets\keymaps\default-windows.json`, `assets\settings\default.json`을, 웹에서 문서 사이트의 `all-actions`와 `languages/markdown` 쪽, zed.dev 블로그의 글 둘(debugger, settings-ui)을 열었다. 다른 키맵 파일, 문서가 싣는 그림, GPL 크레이트의 소스는 열지 않았다(19.1절).

## 요약

1. **모양(가).** One Dark와 One Light의 UI 토큰 값을 v1.28.1 `one.json`에서 전부 읽었고, 검증에서 불일치 0건이었다(2.2절). 라이선스는 MIT이고 저작권자는 "2014 GitHub Inc."다. ux.md 9절의 값 표는 2.2절을 옮긴 것이다(2.3절).
2. **치수(다).** 간격, 요소 높이, 모서리 반경은 공개 자료에 없다. 공개된 원칙은 "1rem = `ui_font_size`(16)"와 4px grid 예시뿐이다. 그래서 hbstudio가 정한다(ux.md 9절).
3. **설정.** Zed의 설정 모델은 사람이 고치는 파일과 설정 화면이 같은 파일을 쓰는 방식이다. hbstudio의 설정은 열한 개다. 화면 언어, 에이전트 경로 다섯, 테마 모드, UI 글꼴 크기, 내용 글꼴 크기, 단추 입체감, AI 조작 승인이 있다(`quality-rules.md` 2장). 두지 않는 Zed 설정(글꼴 이름, 밀도, dock 위치, 키맵, 에이전트 인자·환경 변수, 도구 권한 정책, MCP 등록)과 이유는 3.4절에 있다.
4. **AI 대화.** Zed가 외부 에이전트를 붙이는 방식은 hbstudio와 뼈대가 같다(ACP, 벤더 CLI 로그인, 에이전트가 주는 `configOptions`로 모델·모드 선택). 크게 다른 점이 둘 있다.
   - Zed는 에이전트가 사용자 파일을 직접 고치고 나중에 검토한다. 체크포인트는 1.27.0에서 없앴다.
   - Zed는 사용자 MCP 서버를 에이전트에 넘기고, 에이전트가 자기 설정의 MCP를 쓰는 것도 정상으로 본다.

   hbstudio에서는 에이전트가 사본을 고치고, 넘기는 MCP 서버는 Studio의 둘이다: 조회 전용 지식 통로와, 앱의 동작을 사람의 길로 시키는 AI 조작 통로(ux.md 8절, 8.1절, ADR 0045).
5. **MCP 상속.** ACP 명세에서 `session/new`의 `mcpServers`는 "연결해야 할 목록"이지 허용 목록이 아니다.
   - Claude에는 공개 수단이 있다(`strictMcpConfig`). 어댑터 경로로 넘길 수 있는 구조이지만 실행으로 확인하지 않았다.
   - Codex는 ACP 경로에서 쓸 깔끔한 수단을 찾지 못했다.
   - Copilot은 수단이 일부만 있다(4.5절).

   그래서 hbstudio는 격리를 미검증으로 두고, 실제 에이전트는 알리고 확인한 뒤에만 띄운다(ADR 0022의 5).
6. **에디터, 문서 탭, 명령 팔레트(8~10절).** 키의 근거는 고정 커밋의 Windows 기본 키맵이다. 절마다 "Windows 기본 키" 표가 하나 있고(8.12절, 9.9절, 10.7절), 8~10절에서 키의 기준은 그 표뿐이다.
   - 동작이 하는 일과 설정의 기본값은 고정 커밋의 문서에서 읽었다. 동작의 목록(팔레트에 보이는 이름과 한 줄 설명)은 Zed 문서 사이트에만 있다.
   - 문서 사이트가 Windows 독자에게 보이는 키는 Windows 키맵과 다른 곳이 있다. 예: 문서 정리, 목록에서의 확정(8.1절).
   - 확인하지 못한 것은 키맵과 문서 어디에도 없는 것이다: 저장 안 된 탭의 표시, 닫을 때의 확인 창의 모양, 찾기 막대의 배치, 되돌리기 한 번의 범위, 묶음에 붙은 인자의 뜻, 같은 키가 여러 묶음에 있을 때 실제로 도는 동작 같은 것이다(6.1절).

   ux.md의 어느 줄이 어느 항목에 기대는지는 11절에 있다.
7. **완성, 편집기 안의 진단, outline, 프로젝트 패널의 트리, 파일 찾기, 세션 복원과 경로 창(12~17절).** 근거는 Zed 문서 사이트뿐이다. 절마다 "Windows 기본 키" 표가 하나 있고, 줄마다 그 키를 어디서 읽었는지 표시가 있다. 이 문서의 8~10절이 키맵에서 이미 읽은 줄([키맵]) 말고는 Windows 키맵과 견주지 않았다(12.1절).
   - 문서가 적은 것의 예: 완성은 칠 때 뜨고 `tab`이나 `enter`로 받는다. 진단은 기본으로 밑줄과 스크롤바의 표시로 보이고, 줄 끝에 글로 보이는 기능(error lens)은 기본으로 꺼져 있다. outline 패널의 기본 자리는 오른쪽이다. 프로젝트 패널에서 한 번 누르기와 `space`는 파일을 preview로 연다. 시작할 때 지난 세션을 복원한다. 열기와 다른 이름으로 저장에는 기본으로 시스템 대화상자를 쓴다.
   - 문서에 없는 것이 많다: 다음 진단과 이전 진단의 키, 완성 메뉴를 닫는 키, 프로젝트 패널의 `enter`, 파일 찾기의 맞추기 규칙과 빈 검색어의 목록, 앱 안의 경로 picker의 모양과 키(6.1절).

   2단계 G 차선의 열린 결정과 ux.md 4절의 "언어 도움" 줄이 어느 항목에 기대는지는 18절에 있다.
8. **프로젝트 진단 보기, 디버거 패널의 배치와 도구 막대, 설정 컨트롤, 서명 도움, 에이전트 스레드 이력, 하위 보기 전환의 본보기(19~24절).** 13.6절, 2.11절, 3.2절, 12.4절, 4절을 넓힌다. 근거는 다시 고정 커밋의 Windows 기본 키맵, 설정 파일, 문서다. 동작의 한 줄 설명과 블로그의 글만 고정 커밋 밖에서 왔다. 절마다 "Windows 기본 키" 표가 하나 있다(19.5절, 20.6절, 21.4절, 22.5절, 23.4절, 24.5절).
   - 문서와 키맵이 적은 것의 예: 프로젝트 진단 보기는 multibuffer이고 `ctrl-shift-m`(문맥 `Workspace`)이 연다. 디버거의 새 세션 대화상자는 미리 구성된 디버그 작업의 목록을 보이고, 키맵에 그 탭 넷(Task, Debug, Attach, Launch)을 고르는 동작이 있다. 세션과 스레드는 패널의 picker로 고른다. 서명 도움은 `ctrl-i`로 손으로 띄우고 저절로 뜨는 것은 기본으로 꺼져 있다. 스레드 이력은 Threads Sidebar의 시계 아이콘이나 `ctrl-g`로 스레드 목록과 오간다. 같은 파일의 다른 보기(Markdown 미리보기 같은 것)는 미리보기를 여는 동작으로 열고, Markdown에서는 같은 키 `ctrl-shift-v`로 원문과 오간다.
   - 문서에 없는 것이 많다: 디버그 패널 도구 막대의 단추, 설정 창의 숫자 칸과 잘못된 값의 표시, 서명 도움의 자리와 지금 인자의 표시, 이력 행에 보이는 것, 한 탭 안에서 보기를 바꾸는 컨트롤(6.1절).
   - 13.7절과 12.4절이 문서 사이트만 읽어 확인하지 못했던 키 셋이 고정 커밋의 키맵에 있다: `f8`과 `shift-f8`(다음·이전 진단), `ctrl-i`(서명 도움). 19.4절과 22.1절에 적었고 13.7절과 12.6절의 표는 고치지 않았다.

   3단계 G 차선의 열린 결정과 ux.md 2.1절의 줄이 어느 항목에 기대는지는 25절에 있다.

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
| 완성, 편집기 안의 진단, outline, 탐색(프로젝트 패널의 트리), 파일 찾기, 세션 복원과 경로 창이 Zed의 무엇에 기대는가 | 정하는 곳은 ux.md와 2단계의 계약이다. 2단계 G 차선의 열린 결정과 ux.md 4절의 "언어 도움" 줄마다의 Zed 쪽 근거는 이 문서 18절의 대응 표에 있다 |
| 문제 패널, 실행 패널과 실행 설정 화면, 인자 폼과 명령 도움말, 결과와 실행 이력, 문서의 하위 보기가 Zed의 무엇(프로젝트 진단 보기, 디버거 패널, 설정 컨트롤, 서명 도움, 에이전트 스레드 이력, 미리보기)에 기대는가 | 정하는 곳은 ux.md와 3단계의 계약이다. 3단계 G 차선의 열린 결정과 ux.md 2.1절의 줄마다의 Zed 쪽 근거는 이 문서 25절의 대응 표에 있다 |

다른 문서가 인용하는 이 문서의 절은 아래와 같다(2026-11-19 기준).

| 이 문서의 절 | Zed의 무엇 | 인용하는 곳 |
|---|---|---|
| 2.2절 | One 테마의 토큰 값 | ux.md 9절 |
| 2.4절 | 토큰의 용도, One 테마에 없는 디버거 토큰 | ux.md 7.1절, 9절, 10절 |
| 2.5절 | 색이 겹치는 상태 | ux.md 3절 |
| 2.6절, 6.1절 | 번들 글꼴과 한글 글리프 | [ux.md 9절](ux.md#9-스타일-기준) |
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
| 키 표(2.11절, 3.2절, 4.1~4.3절, 8.12절, 9.9절, 10.7절) | Windows 기본 키. 8~10절에서는 "Windows 기본 키" 표(8.12절, 9.9절, 10.7절)만이 기준이다. 그 절들의 다른 표와 글에 나오는 키는 기준이 아니다(8.1절) | 설계 10장, ADR 0018의 결과, ux.md 12절 |
| 8절 | 에디터의 동작, 기본 설정값, Windows 기본 키(8.12절) | ux.md 4절(4.1~4.7절), 7.1절, 10절, 12절. 계약 46의 `hbs_ui.md`(문서 편집기의 절) |
| 9절 | 탭과 pane, Windows 기본 키(9.9절) | ux.md 2.1절, 2.1.1절, 3절, 4.1절, 7.1절, 12절. 계약 46의 `hbs_shell.md`와 `hbs_ui.md`(탭 막대의 넓힘) |
| 10절 | 명령 팔레트와 그것이 쓰는 picker, Windows 기본 키(10.7절) | ux.md 2.1.2절, 7.1절, 12절. 계약 46의 `hbs_shell.md`(명령 팔레트)와 `hbs_ui.md`(고르기 목록) |
| 11절 | ux.md 4절과 2.1절의 줄마다의 근거 | ux.md 4절, 12절. 계약 46의 `hbs_ui.md` |

12~18절은 2026-11-20에 더했고 아직 인용하는 곳이 없다. 그 절들의 "Windows 기본 키" 표(12.6절, 13.7절, 14.5절, 15.5절, 16.6절, 17.4절)는 근거가 문서 사이트라서 위 표의 키 표와 근거가 다르다(12.1절). 그 표들이 ux.md 12절의 "참고서의 표"에 드는지는 이 문서가 정하지 않는다. ux.md와 설계 10장이 정한다.

19~25절은 2026-11-22에 더했고 아직 인용하는 곳이 없다. 그 절들의 "Windows 기본 키" 표(19.5절, 20.6절, 21.4절, 22.5절, 23.4절, 24.5절)는 12~17절의 표와 칸이 같고, 근거는 8~10절처럼 고정 커밋의 키맵이다(19.1절). 그 표들이 ux.md 12절의 "참고서의 표"에 드는지도 ux.md와 설계 10장이 정한다.

### 1.2 라이선스 경계

| 구분 | 무엇 | 조건과 근거 |
|---|---|---|
| (가) | One Dark / One Light 색 값 | MIT, "Copyright (c) 2014 GitHub Inc." (`Z:assets/themes/one/LICENSE:1-3`). `one.json`의 `author`는 "Zed Industries"지만 고지에는 LICENSE의 저작권자를 적는다. hbstudio는 파일을 읽어 들이지 않고 값을 다시 적어 넣는다(ux.md 9절). 이 조건에 맞다 |
| (가) | 아이콘 | upstream Lucide. ISC이고, Feather에서 온 부분은 MIT(Copyright (c) 2013-present Cole Bemis) (https://lucide.dev/license). Zed의 `assets/icons/LICENSES`도 Lucide ISC와 Feather MIT를 적는다. 하지만 그 폴더에는 Zed 전용 그림과 벤더 로고가 섞여 있어 쓰지 않는다(2.10절) |
| (가) | 설정 이름, 기본값, 키 배치, 선택지 문자열 | 사실로서 참고한다. `default.json`과 키맵 파일의 주석 원문은 통째로 옮기지 않는다(그 파일들의 별도 라이선스는 미확인) |
| (가) | ACP 명세의 메서드·필드·값 이름 | ACP 명세와 레지스트리 저장소는 Apache-2.0 (https://github.com/agentclientprotocol/registry) |
| (가) | gpui 예제와 API | Apache-2.0. 고쳐 쓰면 `quality-rules.md` LC-3대로 출처를 남긴다 |
| (가)이지만 보류 | IBM Plex Sans, Lilex | 둘 다 SIL OFL 1.1, Plex는 Reserved Font Name (`Z:assets/fonts/ibm-plex-sans/license.txt:1-3`, `Z:assets/fonts/lilex/OFL.txt:1-3`). 이 둘은 참조 대상이다. hbstudio에 허용한 OFL 1.1 자산은 IBM Plex Sans KR와 D2Coding이다([의존성 문서](../architecture/dependencies.md), ADR 0052) |
| (나) | 위젯 전부, 설정 화면, AI 패널, 권한 카드, 변경 검토 | 공개된 모양과 동작만 보고 직접 만든다 |
| (다) | 요소 높이·패딩·반경·그림자, 컴포넌트별 상태 표현의 세부, `ui_density`의 배율, 화면 문구, One 테마에 없는 토큰(indent guide, debugger)의 값 | GPL인 `crates/ui`·`theme`에만 있다. 우리가 정한다(ux.md 9절, 10절) |

### 1.3 Zed와 hbstudio 규칙이 부딪칠 때

hbstudio의 규칙이 앞선다(ADR 0018의 결정 5, ux.md 0절). 규칙의 ID는 `quality-rules.md`의 것이다. 조사에서 확인한 충돌은 다음과 같다.

| Zed의 동작 | hbstudio 규칙 | 근거 |
|---|---|---|
| 잘못된 설정값을 조용히 보정한다: `auto_compact.threshold`는 90%로, 사이드바 폭은 200–800으로 clamp | 오류나 빈 값을 조용히 기본값으로 바꾸지 않는다(FB-1, ER-4). 설정에서는 3.5절대로 한다 | `Z:docs/src/ai/agent-settings.md:83`, `Z:docs/src/reference/all-settings.md:178` |
| 에이전트가 프로젝트 파일을 직접 고치고, 사용자가 나중에 Keep/Reject한다 | 에이전트는 사본에서만 일한다. 사용자가 수락한 부분만 문서에 반영한다(ADR 0022의 3, ux.md 8절) | `Z:docs/src/ai/agent-panel.md:117-126` |
| Zed의 MCP 서버를 외부 에이전트에 넘기고, 에이전트가 자기 설정의 MCP를 읽는 것도 정상으로 본다 | 지식은 조회 전용 통로로만 준다. 에이전트에 넘기는 MCP 서버는 그것과 AI 조작 통로(`hbstudio-operate`, 앱의 동작을 사람의 명령과 같은 길로 시킨다) 둘뿐이다(ADR 0022의 3, ADR 0045, ux.md 8.1절) | `Z:docs/src/ai/mcp.md`, `Z:docs/src/ai/external-agents.md:134-135, 196-200` |
| 선택기에서 고른 것(모델, 테마, 도구 "Always")을 설정 파일에 쓴다 | 마지막 에이전트와 에이전트별 마지막 모델·모드는 설정이 아니라 UI 상태다(ST-1). "항상" 선택지는 이유와 함께 꺼 둔다(ux.md 8.1절) | `Z:docs/src/themes.md:14`, `Z:docs/src/ai/agent-settings.md:182-186`, `Z:docs/src/ai/tool-permissions.md:188` |
| `assets/icons`에 Lucide와 Zed 전용 그림, 벤더 로고가 섞여 있다 | 아이콘은 upstream Lucide 원본에서 가져온다(LC-4) | `Z:assets/icons/LICENSES`, 파일 이름 목록 |

## 2. Appearance 기준

### 2.1 테마 파일

- `one.json`은 `$schema: https://zed.dev/schema/themes/v0.2.0.json`, `name: "One"`, `themes[]` 두 개로 되어 있다. 두 테마는 One Dark(`appearance: "dark"`, `:7-8`)와 One Light(`appearance: "light"`, `:426-427`)다 (`Z:assets/themes/one/one.json:2-8`).
- 각 테마의 `style`은 점으로 구분한 평면 키다. UI 키는 Dark 139개, Light 137개다(Light에는 `version_control.conflict_marker.*`가 없다). 그 밖에 `players[8]`(`cursor`, `background`, `selection`)와 `syntax`(46키)가 있다.
- 색은 대부분 `#rrggbbaa`다. 줄 번호 계열 네 개는 6자리다.
- 테마 schema(https://zed.dev/schema/themes/v0.2.0.json)에는 각 토큰의 용도 설명이 있다. 2.4절의 대응표는 이 설명을 근거로 삼았다. schema 파일의 라이선스는 미확인이다. 설명은 인용만 하고 옮겨 적지 않는다.

### 2.2 UI 토큰 값 (가, MIT)

출처는 `Z:assets/themes/one/one.json`이다. 괄호 안은 줄 번호(Dark / Light)다. 검증 에이전트가 파일을 다시 읽어 표의 모든 칸을 대조했고 불일치는 0건이었다(6.2절). `syntax.`로 시작하는 여섯 행은 그 검증 뒤에 더했다(표 아래의 "구문 색 여섯 행"). `ff`(불투명) 접미는 생략했다.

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
| syntax.keyword | #b477cf (253) | #a449ab (670) |
| syntax.variable | #acb2be (393) | #242529 (810) |
| syntax.function | #73ade9 (243) | #5b79e3 (660) |
| syntax.number | #bf956a (278) | #ad6e25 (695) |
| syntax.string | #a1c181 (348) | #649f57 (765) |
| syntax.comment | #5d636f (203) | #a2a3a7 (620) |
| editor.indent_guide(_active), pane_group.border, debugger.accent, editor.debugger_active_line.background | 없음 | 없음 |

**구문 색 여섯 행.** ux.md 9절의 "구문 색"이 고른 `syntax`의 여섯 키(`keyword`, `variable`, `function`, `number`, `string`, `comment`)다. 테마마다 `style.syntax` 아래에서 키마다 `color`, `font_style`, `font_weight`를 가진 객체이고, 표의 값은 `color`다. 괄호 안은 `color`가 있는 줄의 번호이고 키의 이름은 그 바로 앞 줄에 있다(Dark의 `syntax`는 `:191`, Light의 것은 `:608`에서 시작한다). 여섯 키 모두 두 테마에서 `font_style`과 `font_weight`가 `null`이다.

- `syntax.variable`은 두 테마에서 `editor.foreground`와 값이 같다(Dark #acb2be, Light #242529).
- 꾸러미 S2-CGa2가 위 커밋의 cargo git 체크아웃에서 이 파일을 읽어 더했다(그 파일의 git blob이 커밋의 것과 같은 `698b8febceaf53daa45fb98eda61b1c35a8d59c6`인 것을 확인했다). 6.2절의 검증 대상이 아니다. 더한 뒤에 여섯 행의 값과 줄 번호를 그 파일과 기계로 다시 대조했고 불일치는 0건이었다.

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

**hbstudio 쪽.** UI 기준 크기는 14px, 내용 글꼴 크기는 15px가 기본이다. UI와 목록·표·트리 등의 내용에는 IBM Plex Sans KR, 원문·코드에는 D2Coding을 번들한다. 글꼴 이름은 키트의 코드 상수다. [ux.md 9절](ux.md#9-스타일-기준)과 [설정 표](../architecture/quality-rules.md)를 따른다.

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

- **hbstudio 쪽.** 간격, 요소 높이, 모서리 반경은 우리가 정한다. [출발점]은 4px의 배수, 테두리 1px다. 모서리는 [요구]다: 상자의 모서리는 각지고 반경 치수가 없다(소유자 지시 2026-11-28, ux.md 9절, [ADR 0046](../adr/0046-square-corners.md)). Zed처럼 간격과 요소 크기가 UI 글꼴 크기에 비례해서, 글꼴 크기를 바꾸면 화면 전체가 함께 커진다(ux.md 9절).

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
- 패널의 자리와 하위 영역, 도구 막대, 새 세션 대화상자, 세션 목록은 20절이 고정 커밋의 문서와 키맵으로 넓혔다. 도구 막대 단추의 구성과 순서는 거기서도 확인하지 못했다(20.3절).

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
- 따르지 않는 것: 사용자·프로젝트 파일 전환(층이 하나다).
- 키맵 편집기는 따른다(계약 변경 KEY-C, ADR 0064): 설정 창의 셋째 범주 「키보드」이고 `ctrl-k ctrl-s`로도 연다. 파일은 TOML `keymap.toml`이다. Zed 문서의 키 파일과 편집기의 사실은 27절, 다른 점은 ux.md 11절의 「키보드 범주」와 `hbs_keymap.md`에 있다.
- Zed와 다르게 하는 것은 3.5절에 있다.

설정 창의 컨트롤(숫자 칸, 고르기, 켜고 끄기, 글 칸), 잘못된 값, 창 안의 이동은 21절이 넓혔다.

### 3.3 설정과 UI 상태

- **상태로 저장되는 것.** 열린 탭·pane, 파일별 스크롤 위치, 최근 프로젝트는 SQLite DB(`%LOCALAPPDATA%\Zed\db\0-<channel>`)에 있다. 그 파일을 옮기면 "factory" 상태로 돌아간다(`Z:docs/src/troubleshooting.md:66-85`). 창 위치·크기, dock 열림, 스레드 기록이 어디에 저장되는지는 문서에 없다.
- **끌어서 바꾼 패널 폭.** 문서는 설정값을 바꾸면 손으로 바꾼 폭이 있어도 즉시 덮는다고만 적는다(`Z:docs/src/reference/all-settings.md:192`). 손으로 바꾼 폭을 어디에 저장하는지는 적지 않았다(미확인).
- **키보드 글꼴 확대·축소.** `ctrl-=`/`ctrl--`/`ctrl-0`은 `{ "persist": false }` 인자로 묶여 있다(`Z:assets/keymaps/default-windows.json:29-32`). 설정 파일에 쓰지 않는 임시 확대로 보이지만 문서 설명은 없다(확인 필요).
- **설정 파일에 쓰는 UI 동작.** 테마 선택, 모드 전환, 모델 선택(`agent.default_model`), 도구 승인 "Always for …", MCP 서버 추가, 외부 에이전트 추가가 있다.

### 3.4 Zed 설정 가운데 두는 것과 두지 않는 것

hbstudio의 설정은 `quality-rules.md` 2장의 표에 있는 열한 개다. 화면 언어, 에이전트 경로 다섯, 테마 모드, UI·내용 글꼴 크기, AI 조작 승인, 단추 입체감이다. 표에 없는 설정은 결함이다(ST-8). 아래는 Zed의 설정마다 hbstudio가 두는지와 그 이유다. "설정 N"은 그 표의 번호다.

| Zed 설정 | Zed 근거 | hbstudio | 이유 |
|---|---|---|---|
| 에이전트 실행 파일 경로 | `agent_servers.<id>.command` (`Z:docs/src/reference/all-settings.md:7124-7151`) | 둔다. 경로는 다섯이다: Claude, Codex의 `node.exe`·진입 파일·CLI, Copilot(설정 2~5, 9) | 레지스트리의 Claude 어댑터 exe는 `CLAUDE_CODE_EXECUTABLE`이 있으면 그것을, 없으면 같은 폴더의 `claude.exe`만 쓰고 없으면 오류다(claude-agent-acp v0.107.2 `src/claude-cli.ts`, `src/binary-entry.ts`). codex-acp는 `node.exe` + entry + `@openai/codex` 패키지이고 `CODEX_PATH`로 CLI를 바꾼다(README). 그래서 Codex는 경로가 셋이다(ADR 0022의 7). Claude는 ACP 어댑터 exe, Copilot은 네이티브 CLI exe를 지정한다(ux.md 10절) |
| 테마 모드 system / light / dark | `theme.mode`, 기본 system (`Z:assets/settings/default.json:5-13`) | 둔다(설정 6) | gpui가 OS 밝기 모드를 알려 준다(`window.appearance()`). system은 OS를 따르고, 바뀌면 재시작 없이 따라간다(ux.md 9절) |
| 테마 선택(One 밖의 테마) | `theme.light`, `theme.dark`, 테마 확장 | 두지 않는다 | 테마가 한 쌍뿐이면 고를 것이 없다(ux.md 9절, ST-3). 여러 테마는 확장 체계를 전제한다 |
| UI 글꼴 크기 | `ui_font_size` 16, 6–100 | 둔다(설정 7) | Zed에서는 1rem = `ui_font_size`라 화면 전체의 크기 조절이 된다. 화면 종류와 무관하게 의미가 있고(가독성, 고해상도), 한글 가독성에 직접 걸린다 |
| 내용 글꼴 크기 | `buffer_font_size` 15, 6–100 | 둔다(설정 8) | Zed는 UI와 내용 글자를 따로 둔다. hbstudio의 내용 글자는 문서 편집기와 폼의 값 칸이다(ux.md 9절) |
| 글꼴 이름 | `ui_font_family`, `buffer_font_family` | 두지 않는다 | 키트의 글꼴은 코드 상수다(ux.md 9절, ST-3). 화면은 IBM Plex Sans KR, 원문·코드는 D2Coding을 쓴다 |
| 글꼴 fallback, 굵기, 기능, 줄 높이 | `*_font_fallbacks`, `*_font_weight`, `*_font_features`, `buffer_line_height` | 두지 않는다 | Windows gpui가 시스템 fallback을 붙인다(2.6절). 굵기와 ligature는 코드 글꼴 취향이다. 줄 높이는 키트가 정한다(`hbs_ui.md`) |
| 밀도 | `unstable.ui_density`(미완) | 두지 않는다 | Zed에서도 안정 설정이 아니다(2.7절). 두지 않는 설정으로 ST-3에 적혀 있다 |
| 패널 dock 위치, 기본 폭 | `*.dock`, `*.default_width` | 두지 않는다 | hbstudio의 영역은 고정이다(ux.md 1절, `interfaces.md` 4.4). 끌어서 바꾼 크기는 UI 상태다(ST-1) |
| 제목·상태 표시줄, 탭 막대 표시 | `title_bar.*`, `status_bar.*`, `tab_bar.*` | 두지 않는다 | 항목 대부분이 git·계정·버퍼 전용이다. Zed도 상태 표시줄 숨김이 "major usability problems"를 낳는다고 적는다(`Z:docs/src/reference/all-settings.md:2506`) |
| 키맵 사용자화 | `keymap.json`, `base_keymap` | 키 파일은 둔다(설정이 아니다). `base_keymap`은 두지 않는다 | 계약 변경 KEY-C(ADR 0064): 사람이 고치는 키 파일은 로밍 앱 폴더의 TOML `keymap.toml`이고 설정 표 밖의 파일이다(`quality-rules.md` ST-9). base_keymap은 다른 에디터 습관을 옮기려는 것이라 hbstudio에는 동기가 약하고, 다른 에디터의 키 표를 들이는 일이 따라온다(27.4절) |
| 에이전트 인자·환경 변수 | `agent_servers.<id>.args`, `env` | 설정으로 두지 않는다 | 자식 프로세스에 넘기는 고정 인자, 환경 변수, 요청의 고정 값은 설정이 아니다. 값마다 출처와 확인한 버전을 붙여 한 곳에 두고 사용자가 바꾸지 않는다(ST-7, ADR 0022의 7). 그 값이 필요한 까닭은 4.5절에 있다 |
| 에이전트 기본 모델·모드 | `default_model`, `agent_servers.<id>.default_mode`, `default_config_options` | 설정이 아니라 UI 상태다 | Zed 문서도 외부 에이전트의 모델은 "Usually owned by the External Agent"라고 적는다. 마지막 에이전트와 에이전트별 마지막 모델·모드는 UI 상태로 기억한다(ST-1) |
| 도구 권한 정책 | `agent.tool_permissions` | 두지 않는다 | hbstudio의 정책은 고정이다. 셸 실행 요청은 기본 거부다(ux.md 8.1절). "항상" 선택지의 뜻은 4.2절에 있다 |
| 알림·소리 | `notify_when_agent_waiting`, `play_sound_when_agent_done` | 두지 않는다. 동작은 고정이다 | 소리는 Zed 기본값(끔)과 같다. OS 알림은 쓰지 않고 작업 표시줄을 깜박인다([ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md)) |
| MCP 서버 등록 | `context_servers` | 두지 않는다 | 에이전트에 넘기는 MCP 서버는 Studio의 둘(조회 전용 지식 통로와 AI 조작 통로)뿐이다(ux.md 8.1절, ADR 0022의 3, ADR 0045) |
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
- 기록(Thread History)의 목록, 여는 동작, 항목에 보이는 것, 키는 23절이 넓혔다.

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

**사용량.** ACP `usage_update`(`used`, `size` 필수, `cost` 선택)로 온다. 외부 에이전트는 통합에 따라 보내기도 하고 보내지 않기도 한다(`Z:docs/src/ai/agent-panel.md:29`). hbstudio 쪽: 오지 않으면 "알 수 없음"으로 보인다(ux.md 8.1절, FB-5).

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

6단계에서 Windows 설정 대상과 실행 인자를 다시 대조했다. Claude 어댑터 0.107.2의 릴리스 진입점은 함께 배포된 CLI의 디렉터리를 등록한다. Copilot은 네이티브 CLI에 `--acp`를 주면 기본 전송이 stdio다. 사용자 설정의 MCP 상속과 실제 로그인에 대한 확인은 4.5절과 소유자 점검에 남는다. [Claude 릴리스 진입점](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.107.2/src/binary-entry.ts) · [같은 판의 CLI 선택](https://github.com/agentclientprotocol/claude-agent-acp/blob/v0.107.2/src/claude-cli.ts) · [GitHub CLI의 ACP 참조](https://docs.github.com/en/copilot/reference/copilot-cli-reference/acp-server)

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
| 알림 | OS 알림 켬, 소리 끔 | 주 창이 활성이 아닐 때 실행이 끝났거나 사람의 답을 기다리기 시작하면 작업 표시줄을 깜박인다. OS 알림과 소리는 없다. 설정은 없다 | 작업 표시줄의 깜박임 하나다([ADR 0070](../adr/0070-ui-review-owner-answers-and-language-rule.md), `ux.md` 8.1절) |
| 사용량 | 입력란 근처 | 에이전트가 보내면 입력란 근처에 보인다. 보내지 않으면 "알 수 없음"이다 | 같다([출발점]) |
| 기록 | 사이드바, 보관, 가져오기 | 두지 않는다. 창을 닫으면 대화가 끝난다(ADR 0018의 결과) | 다르다 |
| MCP | Zed MCP 전달 + 에이전트 자체 MCP | 넘기는 MCP 서버는 Studio의 둘이다: 조회 전용 지식 통로와 AI 조작 통로(ADR 0045, 계약 59). 에이전트가 자기 설정의 MCP 서버를 함께 띄우는 것은 막는다고 확인되지 않았다 | 다르다. 4.5절 |
| 패널 자리 | 기본 왼쪽 | 오른쪽 영역에서 명령 패널과 자리를 나누고 가운데의 검토를 함께 본다. ux.md 1절 | 다르다 |

## 5. Zed와 다른 점

화면마다의 차이는 이 문서가 정하지 않는다. 원문은 설계 10장의 표이고 ux.md 2.1절이 그것을 옮겼다. Zed와 ux.md가 다르면 ux.md가 앞서고, 다른 점은 ux.md 2절에 적혀 있어야 한다(ux.md 0절).

이 문서가 다루는 범위에서 현재 문서가 적은 차이는 아래에 있다.

| 범위 | 차이 | 적힌 곳 |
|---|---|---|
| 편집기 | `.hbt`와 TOML 전용이다. 범용 코드 에디터가 아니다: 언어 확장, LSP, 멀티 커서, vim 모드가 없다 | ux.md 4절, ADR 0018의 결정 2 |
| 배치 | 영역은 고정이다. pane 분할은 첫 릴리스에 없다. 패널을 다른 영역으로 옮기는 기능이 없다 | ux.md 1절 |
| 문서 탭과 명령 팔레트 | 분할이 없다. 문서마다 원문 / 단계 / 다이어그램 하위 보기가 있다. 팔레트의 목록에는 실제로 동작하는 것만 넣는다 | ux.md 2.1절, 설계 10장 |
| 키 | 키 파일은 TOML이고(Zed는 JSON), 문맥은 닫힌 이름 하나이며 술어 식이 없고, 프로젝트 키 층과 `base_keymap`이 없다. 대기 표시는 남은 시간을 세지 않고 숨기는 설정이 없다. `ctrl-shift-f12`(안전 상태로)는 잠겨 있다. F10은 세션 밖에서도 앱 메뉴에 쓰지 않는다 | ux.md 7.1절, 11절, ADR 0064, ADR 0065, 27절 |
| 설정 | 앱의 모양, 에이전트 경로, AI 조작의 승인(설정 11)만 있다. 층이 하나다. 잘못된 값을 조용히 보정하지 않는다 | ux.md 2.1절, 11절. 이 문서 3.4절, 3.5절 |
| AI 대화 | 에이전트는 사본을 고친다. 넘기는 MCP 서버는 Studio의 둘(조회 전용 지식 통로와 AI 조작 통로)이다. "항상" 선택지는 꺼 둔다. AI 조작의 "이 대화에서 늘 허용"은 Studio가 기억하고 보이며 사람이 거둔다. 대화의 목록, 보관, 이어 하기가 없다 | ux.md 8절, 8.1절. ADR 0018의 결과. ADR 0022의 3, 5. ADR 0045 |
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
| Windows 시스템 fallback이 한글에 고르는 글꼴과 섞인 줄의 높이 | Zed의 시스템 선택은 확인하지 않았다. hbstudio가 번들하는 글꼴은 [ux.md 9절](ux.md#9-스타일-기준)에 있다 |
| claude-agent-acp에 `_meta.claudeCode.options.strictMcpConfig: true`를 줬을 때 사용자 MCP가 실제로 뜨지 않는지, load·resume에도 다시 줘야 하는지, 내장 서버도 건너뛰는지 | 실행하지 않았다. 소스 구조에서 추론했다 |
| Copilot ACP 모드에서 MCP 병합과 `--disable-*` 플래그가 듣는지 | 문서에 없다. 조사한 PC에 Copilot CLI가 없었다 |
| Codex app-server에서 사용자 설정을 무시하는 수단, `thread/start` config의 병합 방식 | 문서에서 찾지 못했다 |
| `default.json`·키맵 파일, theme schema, `assets/sounds`의 라이선스 | 별도 표기를 찾지 못했다. 그래서 값만 사실로 쓰고 파일을 옮기지 않는다 |
| zed.dev 최신판과 v1.28.1 문서의 차이 | 일부 페이지만 비교했다. 기준은 v1.28.1이다 |

**8~10절(에디터, 문서 탭, 명령 팔레트)에서 확인하지 못한 것.** 고정 커밋의 Windows 기본 키맵과 문서(2026-11-20), Zed 문서 사이트(2026-11-19) 어디에서도 찾지 못한 것이다. 사실로 쓰지 않는다. hbstudio에 그 동작이나 키가 필요하면 ux.md가 정한다. 눈으로 봐야 하는 것은 소유자 화면 확인표로 넘어간다(ux.md 12절). "넘어가는 곳" 칸의 ux.md 절은 지금 그 주제를 다루는 절이다. 본문에서는 절마다 끝의 "확인하지 못한 것" 항목에 같은 것이 있다.

| 항목 | 절 | 이유 | 넘어가는 곳 |
|---|---|---|---|
| 다른 키맵 파일(`specific-overrides.json` 등)이 8~10절의 표에 있는 키를 바꾸는지 | 8.1 | Windows 키맵 파일이 그 파일을 가리키지만 열지 않았다 | 주도 세션 |
| 같은 키가 함께 켜진 여러 묶음에 있을 때 실제로 도는 동작. 팔레트의 검색 칸에서 편집 키와 겹치는 키가 그 예다 | 8.1, 10.6 | 문서의 우선순위 규칙을 옮겼을 뿐이고 Zed를 실행하지 않았다 | ux.md 7.1절. Zed의 실제 동작은 소유자 확인 |
| 문서 사이트가 어느 Zed 판의 문서인지, `D:all-actions`의 설명이 v1.28.1의 것과 같은지 | 8.1 | 사이트에 판 표기가 없다. 고정 커밋의 문서에는 동작의 목록이 없다 | 주도 세션 |
| 세 번 누르기와 Shift를 누른 채 누르기의 선택 | 8.2 | 문서에 없다 | ux.md 4절 |
| `editor::LineUp`·`editor::LineDown`이 `editor::MoveUp`·`editor::MoveDown`과 어떻게 다른지 | 8.2 | 설명이 구별하지 않는다 | ux.md 4절, 7.1절 |
| `editor::Cancel`이 취소하는 것 | 8.2 | 설명이 "지금 하던 일"이라고만 적는다 | ux.md 4절 |
| `editor::Tab`이 어느 때 탭 문자를 넣고 어느 때 줄을 들여 쓰는지, 여러 줄을 선택했을 때 무엇을 하는지 | 8.3 | 설명이 "탭 문자를 넣거나 들여 쓴다"뿐이다 | ux.md 4절 |
| 줄 주석: 주석인 줄과 아닌 줄이 섞인 선택의 결과, 글머리를 넣는 칸, 빈 줄의 처리, 켠 뒤의 캐럿 | 8.4 | 문서에 없다. 묶음에 인자가 있지만 뜻이 문서에 없다 | ux.md 4절 |
| 선택이 여러 줄에 걸쳤을 때의 줄 옮기기, 복제, 지우기 | 8.5 | 설명은 "지금 줄"만 말한다 | ux.md 4절 |
| `mode == auto_height`인 편집기가 어느 것인지 | 8.5 | 문서는 `mode == full`만 설명한다 | ux.md 4절 |
| 선택이 없을 때의 잘라내기와 복사, 여러 줄 붙여넣기의 자리 규칙 | 8.6 | 설명은 "선택한 글"만 말한다 | ux.md 4절 |
| 찾기 막대: 자리와 칸·단추의 배치, 일치 개수의 표시, 일치가 없을 때의 표시 | 8.7 | 문서에 없다 | ux.md 4절. 모양은 소유자 화면 확인표 |
| 찾기 막대: 모두 바꾸기가 되돌리기 한 번으로 묶이는지, 칠 때마다 찾는지, `search::CycleMode`가 도는 방식들, 문맥 속성 `in_replace`가 참인 때 | 8.7 | 문서에 없다 | ux.md 4절 |
| 되돌리기 한 번이 묶는 편집의 범위, 저장한 뒤와 탭을 닫았다 다시 연 뒤의 이력, 이력의 상한 | 8.8 | 문서에 없다 | ux.md 4절 |
| gutter 안의 칸 순서와 폭, 줄 번호의 정렬, 줄 번호를 눌렀을 때의 동작 | 8.9 | 문서에 없다. 폭은 GPL 코드에만 있다(다) | ux.md 9절. 모양은 소유자 화면 확인표 |
| soft wrap이 `none`이어도 감는 줄의 길이, 관성과 부드러운 스크롤, 스크롤바를 끌거나 눌렀을 때의 동작, `soft_wrap`의 값 목록 가운데 어느 것이 맞는지 | 8.10 | 문서에 없다. 값 목록은 문서 안에서 곳마다 다르다 | ux.md 4절 |
| IME 조합 중의 동작 | 8.11 | 고정 커밋의 문서와 문서 사이트에 IME 조합을 적은 곳이 없다 | 이미 `hbs_ui.md`와 `quality-rules.md` WU-5·WU-6이 정한다 |
| 키 묶음에 붙은 인자의 뜻(`stop_at_soft_wraps`, `stop_at_indent`, `ignore_newlines`, `ignore_brackets`, `skip_soft_wrap`, `replace_newest`, `advance_downwards`, `comment_empty_lines`, `close_pinned`) | 8.12, 9.6 | 문서는 인자가 있는 동작을 묶는 문법만 적는다 | ux.md 4절, 2.1절 |
| `ctrl-o`(`workspace::OpenFiles`)로 폴더를 열 수 있는지 | 9.2 | 문서의 글과 키맵이 다르다. 설명은 "파일 여럿을 연다"다 | ux.md 7.1절 |
| 탭이 없는 창에서 닫기 동작의 Windows 기본값 | 9.2 | `platform_default`가 무엇인지 문서에 없다 | ux.md 2.1절 |
| 탭 메뉴의 항목 전체 | 9.2 | 문서는 세 항목만 적는다 | ux.md 2.1절. 모양은 소유자 화면 확인표 |
| 저장 안 된 문서의 탭 표시 | 9.4 | 문서에 없다 | ux.md 4절. 모양은 소유자 화면 확인표 |
| 저장 안 된 탭 하나를 닫을 때 확인 창이 뜨는지, 선택지의 문구·순서·기본 단추, 여러 탭을 한꺼번에 닫을 때의 처리 | 9.4 | 문서는 확인 창이 있다는 것과 그 설정만 적는다 | ux.md 2.1절. 모양은 소유자 화면 확인표 |
| 같은 pane 안에서 탭을 끌어 순서 바꾸기, 새 탭이 들어가는 자리, 고정한 탭의 모양과 닫기 동작이 고정한 탭을 다루는 방식, 파일을 다시 열 때 되살리는 상태 | 9.6 | 문서에 없다 | ux.md 2.1절 |
| 탭의 높이와 폭, 긴 제목의 줄임, 탭이 넘칠 때의 동작, 이름이 같은 파일의 구분 표시 | 9.8 | 문서에 없다. 치수는 GPL 코드에만 있다(다) | ux.md 9절. 모양은 소유자 화면 확인표 |
| 팔레트가 검색어를 맞추는 규칙과 점수, 이력이 없을 때의 순서, 검색어가 비었을 때의 목록과 맞는 것이 없을 때의 표시 | 10.2 | 쪽의 소개 글이 "Fuzzy"라고만 적는다 | ux.md 2.1절 |
| `command_palette::RemoveSelected`가 무엇을 지우는지 | 10.2 | 설명이 비어 있다 | ux.md 2.1절 |
| 팔레트의 항목 줄에서 키가 보이는 자리와 모양, 설명 글과 아이콘의 유무 | 10.3 | 문서의 글에 없다. 그림은 근거로 쓰지 않는다 | 소유자 화면 확인표 |
| 열린 팔레트에서 여는 키로 닫히는지, 바깥을 누르면 닫히는지, 실행한 뒤의 포커스, 팔레트에서 `ctrl-enter`(`menu::SecondaryConfirm`)가 하는 일 | 10.4 | 문서에 없다 | ux.md 2.1절, 7.1절 |
| 쓸 수 없는 동작이 팔레트에서 숨는 일반 규칙, 인자가 필요한 동작이 나오는지 | 10.5 | 문서에는 숨는 예가 하나뿐이다 | ux.md 2.1절이 이미 정한다(동작하는 것만 넣는다) |
| 목록의 끝에서 다음으로 가면 처음으로 도는지, 목록이 바뀔 때 선택이 놓이는 자리, 팔레트에서 `tab`·`alt-enter`·`ctrl-alt-enter`·`shift-alt-enter`가 하는 일 | 10.6 | 문서에 없다 | ux.md 2.1절, 7.1절 |

**12~17절(완성, 편집기 안의 진단, outline, 프로젝트 패널의 트리, 파일 찾기, 세션 복원과 경로 창)에서 확인하지 못한 것.** Zed 문서 사이트(2026-11-20) 어디에서도 찾지 못한 것이다. 사실로 쓰지 않는다. hbstudio에 그 동작이나 키가 필요하면 ux.md와 2단계의 계약이 정한다. 눈으로 봐야 하는 것은 소유자 화면 확인표로 넘어간다(ux.md 12절). "넘어가는 곳" 칸의 ux.md 절은 지금 그 주제를 다루는 절이다. 18절의 대응 표의 "근거 없음" 칸이 같은 것을 줄마다 모은다.

| 항목 | 절 | 이유 | 넘어가는 곳 |
|---|---|---|---|
| 사이트가 어느 Zed 판의 문서인지. 12~17절의 사실이 v1.28.1과 같은지 | 12.1 | 사이트에 판 표기가 없고, 고정 커밋의 자료를 열지 않았다 | 주도 세션 |
| [W]·[사이트 표기]·[OS 없음]의 키가 Windows 키맵의 키와 같은지. [키맵]이 아닌 줄의 문맥 | 12.1 | 키맵을 열지 않았다 | 주도 세션 |
| 완성 메뉴를 띄우는 글자, 더 칠 때 목록을 거르는지 다시 묻는지, 목록의 차례 | 12.3 | 문서는 "칠 때"라고만 적는다 | ux.md 4절 |
| 완성 메뉴의 자리, 크기, 보이는 항목 수, 항목 줄의 구성. 옆 설명의 자리와 "안"과 "옆"의 갈림. 끝에서 도는지 | 12.4 | 문서에 없다. 그림은 근거로 쓰지 않는다 | ux.md 4절. 모양은 소유자 화면 확인표 |
| 완성 메뉴를 닫는 키와 누르기, 메뉴가 열린 채 다른 글자를 칠 때, 받은 뒤의 캐럿, 받기가 되돌리기 한 번인지, `editor::ComposeCompletion`이 하는 일, 문맥 속성 `showing_completions`·`showing_code_actions`·`edit_prediction`이 참인 때 | 12.4, 12.5 | 문서에 없다. `tab`에 묶인 동작의 설명이 문서의 글과 다르게 읽힌다 | ux.md 4절 |
| 진단의 심각도마다의 색 토큰, 밑줄의 모양과 굵기, 여러 줄·겹친·빈 범위 진단의 그리기 | 13.1, 13.2 | 문서에 없다 | ux.md 4절, 9절. 모양은 소유자 화면 확인표 |
| 다음 진단과 이전 진단의 키, 끝에서 도는지, 떠 있는 창의 자리·크기·닫는 키 | 13.3 | 문서는 동작 이름만 적는다 | ux.md 4절 |
| 줄 끝의 글(error lens)에서 한 줄에 진단이 여럿일 때, 긴 메시지와 줄바꿈이 든 메시지 | 13.4 | 문서에 없다 | ux.md 4절 |
| 코드 동작 메뉴의 자리와 모양, 닫는 키, 진단과 코드 동작의 연결, 적용이 되돌리기 한 번인지 | 13.5 | 문서에 없다 | ux.md 4절 |
| 모달 outline의 동작 이름과 키의 짝, 모달 안에서 맞추는 규칙과 키 | 14.1 | 문서의 글이 동작 이름을 적지 않는다 | ux.md 4절 |
| outline이 없거나 빈 파일, 해석하지 못한 파일에서 패널이 보이는 것. 커서의 항목을 표시하는 모양 | 14.2 | 문서에 없다 | ux.md 4절. 모양은 소유자 화면 확인표 |
| outline 패널 안의 키, 키보드로 옮길 때 편집기가 따라 스크롤하는지 | 14.3 | 문서는 동작 이름만 적는다 | ux.md 4절 |
| outline 패널이 처음부터 열려 있는지 | 14.4 | 기본값 목록에 그런 설정이 없다 | ux.md 1절 |
| 프로젝트 패널의 `enter`, 폴더 행을 한 번과 두 번 누를 때, 화살표가 끝에서 도는지, 화살표로 고를 때 파일이 열리는지 | 15.2 | 문서에 없다 | ux.md 2.1절 |
| 바깥의 변경이 트리에 반영되는지와 그 시점, 손으로 다시 읽는 동작, 읽지 못한 폴더의 표시 | 15.3 | 문서에 없다 | ux.md 2.1절 |
| 파일 조작의 확인 창 문구와 단추, 쓸 수 없는 이름을 넣었을 때의 표시 | 15.4 | 문서에 없다 | ux.md 2.1절 |
| 파일 찾기의 맞추는 규칙과 점수, 이름과 경로의 차례, 일치의 표시, 결과 수의 상한, 맞는 것이 없을 때의 표시 | 16.2 | 문서는 "이름이나 경로의 일부"와 "fuzzy"만 적는다 | ux.md 2.1.2절 |
| 빈 검색어의 목록과 차례 | 16.3 | 문서에 없다. "파일 찾기 이력"이라는 말만 있다 | ux.md 2.1.2절 |
| 파일 찾기 안의 키, 열린 채 `ctrl-p`, 고른 뒤의 포커스, 이미 열린 파일, 분할로 열기, 닫히는 방식 | 16.5 | 문서에 없다 | ux.md 2.1.2절 |
| 복원 실패의 표시, 복원하는 동안의 화면, 창의 자리·크기와 dock의 열림의 저장, `on_last_window_closed`의 `platform_default`가 Windows에서 하는 일 | 17.1 | 문서에 없다 | ux.md 1절, 2.1.1절 |
| 앱 안의 경로 picker의 모양·키·맞추기, 시스템 대화상자가 떠 있는 동안 Zed 창이 키를 받는지 | 17.2 | 문서에 없다 | 주도 세션. ux.md에 경로 창을 다루는 절이 없다 |
| 경로 창이 폴더와 파일을 나누는 방식, `workspace::Open`과 `workspace::OpenFiles`가 같은 경로 창을 쓰는지 | 17.3 | 문서에 없다 | 주도 세션 |

**19~24절(프로젝트 진단 보기, 디버거 패널의 배치와 도구 막대, 설정 컨트롤, 서명 도움, 에이전트 스레드 이력, 하위 보기 전환의 본보기)에서 확인하지 못한 것.** 고정 커밋의 키맵, 설정 파일, 문서와 문서 사이트, 블로그(2026-11-22) 어디에서도 찾지 못한 것이다. 사실로 쓰지 않는다. hbstudio에 그 동작이나 키가 필요하면 ux.md와 3단계의 계약이 정한다. 눈으로 봐야 하는 것은 소유자 화면 확인표로 넘어간다(ux.md 12절). "넘어가는 곳" 칸의 ux.md 절은 지금 그 주제를 다루는 절이다. 25절의 대응 표의 "근거 없음" 칸이 같은 것을 줄마다 모은다.

| 항목 | 절 | 이유 | 넘어가는 곳 |
|---|---|---|---|
| 블로그와 문서 사이트가 어느 판의 글인지. `D:all-actions`의 설명이 v1.28.1의 것과 같은지 | 19.1 | 판 표기가 없다. 고정 커밋의 문서에는 동작의 목록이 없다 | 주도 세션 |
| 문서 사이트와 블로그의 글을 원문 그대로 대조하는 일 | 19.1 | 그 쪽들은 내려받지 않고 읽기 도구로 읽었다. 그 도구는 글을 요약해 돌려준다 | 주도 세션 |
| `default-windows.json` 밖의 키맵 파일이 19~24절의 표에 있는 키를 바꾸는지 | 19.1 | 열지 않았다(8.1절과 같다) | 주도 세션 |
| 진단 보기의 상태 표시줄 단추에 보이는 것, 보기가 탭인지 패널인지와 `editor::ToggleDiagnostics`와의 관계, 이미 열렸을 때 여는 동작, 언어 서버가 없거나 답하지 않을 때와 진단이 없을 때의 보기, 모으는 파일의 범위 | 19.2 | 문서에 없다 | ux.md 2.1절의 문제 행 |
| 진단 보기에서 파일마다의 묶음과 머리의 모양, 발췌의 차례, 발췌 안의 진단 표시, 자동 새로 고침의 기본값과 꺼졌을 때, 경고를 끈 상태의 표시, 보기의 도구 막대 | 19.3 | 문서에 없다. 그림은 근거로 쓰지 않는다 | ux.md 2.1절. 모양은 소유자 화면 확인표 |
| 진단 보기의 행에서 `enter`와 누르기가 하는 일, 원본으로 갈 때의 캐럿과 포커스, 보기 안에서 `f8`과 `shift-f8`이 하는 일, 그 묶음의 인자 `severity`의 뜻 | 19.4 | 문서에 없다 | ux.md 2.1절 |
| 세션이 없을 때 디버그 패널이 보이는 것 | 20.1 | 문서에 없다 | ux.md 7절 |
| 디버그 패널의 하위 영역이 처음에 놓이는 꼴과 차례, 블로그가 든 threads 영역과 포커스 동작 일곱의 짝, 메모리 보기가 이 커밋에 있는지 | 20.2 | 문서에 없다. 블로그는 메모리 보기를 앞으로의 일로 적는다 | ux.md 7절. 모양은 소유자 화면 확인표 |
| 디버그 패널 도구 막대 단추의 구성, 차례, 자리, 세션의 상태에 따른 바뀜. `debugger::Restart`와 `debugger::RerunSession`의 차이 | 20.3 | 문서와 블로그에 없다. 아이콘 이름만 있다(2.10절) | ux.md 7절, 2.1절의 실행·디버그 패널 행 |
| 새 세션 대화상자의 탭이 보이는 차례와 이름, Launch 탭과 Attach 탭의 칸, 확정과 취소의 단추와 키, 모달의 자리와 크기, 닫는 키, 시작하지 못했을 때의 표시 | 20.4 | 문서는 Debug 탭의 이름과 목록의 원천만 적는다. 키맵은 탭 넷의 동작 이름만 준다 | ux.md 7절. 모양은 소유자 화면 확인표 |
| 세션 picker의 항목에 보이는 것과 차례, 세션이 여럿일 때 패널이 보이는 것, 끝난 세션이 목록에 남는지 | 20.5 | 문서에 없다 | ux.md 7절 |
| 설정 창의 숫자 칸(stepper의 한 걸음, 범위 끝, 단위, 칠 수 있는지), 고르기의 항목, 켜고 끄기의 모양, 글 칸의 확정 때, 설명 글의 자리, 기본값과 다른 값의 표시 | 21.1 | 문서와 블로그에 없다 | ux.md 5절, 11절. 모양은 소유자 화면 확인표 |
| 컨트롤에 범위 밖이나 꼴이 틀린 값을 넣을 때의 표시, 파일에 잘못된 값이 있을 때 컨트롤이 보이는 것, 파일 밖에서 고친 값을 창이 따라가는 때 | 21.2 | 문서는 파일의 값을 자르는 설정만 적는다 | ux.md 5절, 11절 |
| 설정 창의 내용 쪽에서 컨트롤 사이를 옮기는 키, 컨트롤 안의 키 | 21.3 | 키맵에서 그 문맥을 찾지 못했다. 문서에 없다 | ux.md 5절, 11절 |
| 서명 도움의 원천, 괄호를 나가면 닫히는지, 함수 밖에서 `ctrl-i`를 누를 때 | 22.1 | 문서에 없다 | ux.md 5절 |
| 서명 도움 창의 자리, 크기, 구성, 지금 인자의 표시, 서명 수의 표시, 끝에서 도는지 | 22.2, 22.3 | 문서에 없다 | ux.md 5절. 모양은 소유자 화면 확인표 |
| 서명 도움을 닫는 키와 누르기, `editor::Cancel`이 그것을 닫는지, 문맥 속성 `showing_signature_help`가 참인 때 | 22.3, 22.4 | 문서에 없다 | ux.md 5절 |
| 이력 보기의 자리, 이력 행에 보이는 것, 시간 차례의 기준, 날짜 묶음, 빈 이력의 표시, 상한 | 23.1, 23.2 | 문서는 "시간 차례"와 제목의 fuzzy 찾기만 적는다 | ux.md 2.1절의 결과와 실행 이력 행 |
| 사이드바의 `enter`와 `space`(`menu::Confirm`)가 스레드를 여는지, 키맵의 문맥 `ThreadHistory`와 `ThreadsArchiveView` 가운데 문서의 Thread History가 어느 것인지, 이력 보기에서 `shift-backspace`가 하는 일, 지울 때의 확인 창 | 23.1, 23.3 | 문서에 없다 | ux.md 2.1절 |
| 한 탭 안에서 보기를 바꾸는 컨트롤, `markdown::OpenPreview`가 원문 탭을 바꾸는지 새 탭을 여는지, 도구 막대에 미리보기 단추가 있는지와 빠른 동작 단추가 무엇인지, 따라 움직이는 미리보기와 그냥 미리보기의 차이 | 24.2~24.4 | 문서, 키맵, 설정 파일에 없다 | ux.md 2.1절, 10절의 하위 보기를 바꾸는 컨트롤 |

### 6.2 검증 기록

조사 에이전트가 낸 핵심 주장마다 별도 검증 에이전트가 출처를 다시 열어 판정했다. 판정은 supported / partly / wrong / unsupported / unreachable이다.

| 주제 | 주장 수 | supported | partly | wrong·unsupported·unreachable | 반영한 정정 |
|---|---|---|---|---|---|
| appearance | 26 + 토큰 표 전체 | 24 | 2 | 0 | 표는 불일치 0. breakpoint 강조는 "hit 불가로 판정된 것"(일부 어댑터). 디버거 하위 영역의 console은 근거가 glossary의 TODO뿐이다 |
| 설정 | 27 | 24 | 3 | 0 | `nightly` 블록의 근거는 configuring-zed.md다. 수동 패널 폭을 따로 저장한다는 근거는 없다(설정이 덮는다는 것만 있음). `restore_on_startup`은 기본값이 아니라 선택지가 문서끼리 다르다 |
| AI 패널 | 26 | 24 | 2 | 0 | Copilot `--stdio`는 생략 가능하고 사전 조건은 "GitHub 인증 또는 BYOK"다. 컨텍스트 banner는 80000 토큰 미만 모델에서만 뜬다. `use_modifier_to_send`는 1409행이다 |
| ACP와 MCP | 28 | 26 | 2 | 0 | `_meta.claudeCode.options.tools`가 있으면 그것이 이기고, `disableBuiltInTools`와 `tools: []`는 내장 도구만 끈다(MCP 도구는 남는다). 레지스트리의 Windows exe는 `CLAUDE_CODE_EXECUTABLE`이 있으면 그것을, 없으면 같은 폴더의 `claude.exe`만 쓰고 없으면 오류다(SDK 패키지로 넘어가지 않는다) |

합계: 주장 107개 중 supported 98, partly 9, wrong·unsupported·unreachable 0. One 테마 값 표는 별도로 전부 대조해 불일치 0이다. 검증 에이전트도 GPL 크레이트 소스와 PR의 코드 diff는 열지 않았다.

8~11절은 위 표의 검증 대상이 아니다. 2026-11-19와 20에 조사했다. 쓴 뒤에 "Windows 기본 키" 표의 모든 묶음을 키맵 파일과 기계로 대조했고, 글에 적은 줄 번호, 설정의 기본값, 동작 이름을 원문과 다시 대조했다(8.1절). 별도 검증 에이전트는 거치지 않았다.

12~18절도 위 표의 검증 대상이 아니다. 2026-11-20에 조사했다. 쓴 뒤에 동작 이름, 설정 이름과 기본값, 키, 인용한 글을 내려받은 문서 사이트의 Markdown 판과 다시 대조했고, [키맵] 줄은 그 줄이 가리키는 8~10절의 글과 대조했다(12.1절). 별도 검증 에이전트는 거치지 않았다.

19~25절도 위 표의 검증 대상이 아니다. 2026-11-22에 조사했다. 쓴 뒤에 "Windows 기본 키" 표의 [키맵] 줄마다 줄, 키, 동작, 문맥을 키맵 파일과 기계로 대조했고, "묶음이 없다"고 적은 동작이 키맵 파일에 없는 것도 기계로 확인했다. 글에 적은 문서와 설정 파일의 줄, 설정의 기본값, 동작 이름도 원문과 다시 대조했다(19.1절). 문서 사이트와 블로그의 글은 원문과 기계로 대조하지 않았다. 별도 검증 에이전트는 거치지 않았다.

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
- 8~11절: 위 커밋의 `assets/keymaps/default-windows.json`, `docs/README.md`, `docs/src/`의 all-actions(자리 표시뿐), command-palette, configuring-languages, debugger, development/glossary, extensions/languages, finding-navigating, getting-started, git, key-bindings, languages/html, languages/json, languages/markdown, migrate/vs-code, multibuffers, project-panel, reference/all-settings, tab-switcher, terminal, troubleshooting, vim, visual-customization, windows-and-projects (2026-11-20에 읽음)
- 8~11절: Zed 문서 사이트 https://zed.dev/docs/ (2026-11-19에 읽음, 판 표기 없음). 근거로 쓴 것은 all-actions 쪽과, 고정 커밋의 문서와 견준 위 22쪽의 Markdown 판이다. 키 표기를 고르는 방식은 사이트의 스크립트 theme/plugins.js에서 읽었다
- 12~18절: Zed 문서 사이트 https://zed.dev/docs/ (2026-11-20에 읽음, 판 표기 없음). 근거로 쓴 쪽: completions, diagnostics, outline-panel, project-panel, finding-navigating, getting-started, windows-and-projects, configuring-languages, reference/all-settings, all-actions, visual-customization, multibuffers, troubleshooting, key-bindings, tasks, ai/edit-prediction, extensions/languages, development/glossary, migrate/vs-code. 쪽마다 Markdown 판을 읽고 키 표시는 HTML 판과 견줬다. 낱말로 찾으려고 `llms.txt`가 나열한 190쪽의 Markdown 판을 모두 내려받았다. 키 표기를 고르는 방식은 theme/plugins.js를 다시 읽어 확인했다
- 19~25절: 위 커밋의 `assets/keymaps/default-windows.json`, `assets/settings/default.json`, `docs/src/`의 diagnostics, multibuffers, configuring-languages, outline-panel, reference/all-settings, debugger, development/debuggers, development/glossary, extensions/languages, running-testing, migrate/intellij, migrate/vs-code, visual-customization, configuring-zed, git, repl, ai/parallel-agents, ai/agent-panel, ai/external-agents, ai/skills, languages/json, languages/markdown (2026-11-22에 읽음)
- 19~25절: Zed 문서 사이트의 all-actions와 languages/markdown 쪽, https://zed.dev/blog/debugger (2025-06-18), https://zed.dev/blog/settings-ui (2025-12-12) (2026-11-22에 읽음, 판 표기 없음)

## 7. 조사 뒤에 정해진 것

조사 때(2026-11-17) 이 문서에는 당시 문서와 부딪치는 곳과 소유자에게 물을 것의 목록이 있었다. 그 목록은 닫혔다. 지금 유효한 결과는 아래 문서에 있다. 피벗 전 기록과 지금 기록의 관계는 ADR 0018과 ADR 0022의 "대체하는 기록"에 있다.

| 조사 때 열려 있던 것 | 지금 정한 곳 |
|---|---|
| 설정 목록에 테마 모드와 글꼴 크기 둘을 더하는가 | 더했다. 화면 언어, AI 조작 승인과 단추 입체감까지 포함한 현재 설정은 열한 개다(`quality-rules.md` 2장) |
| 에이전트 경로가 어댑터를 가리키는가 CLI를 가리키는가, 경로 하나로 충분한가 | Codex는 경로가 셋이다(ADR 0022의 7). Claude는 어댑터, Copilot은 CLI를 지정한다(ux.md 10절) |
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

- **기준은 고정 커밋이다.** 이 문서의 기준 커밋(v1.28.1)의 자료를 cargo의 git 체크아웃에서 2026-11-20에 읽었다(ADR 0018의 결정 6).

  | 무엇을 | 어디서 | 출처 표기 |
  |---|---|---|
  | 키: 어느 키가 어느 문맥에서 어느 동작에 묶여 있는가 | Windows 기본 키맵 `assets/keymaps/default-windows.json` | "Windows 기본 키" 표의 "줄" 칸. 글에서 "키맵 N행"은 `Z:assets/keymaps/default-windows.json:N`이다 |
  | 동작이 하는 일, 설정의 이름과 기본값 | 문서 `docs/src/`의 Markdown | `Z:docs/src/쪽.md:줄`. 설정 표의 "줄" 칸과 글의 "설정 문서 N행"은 `Z:docs/src/reference/all-settings.md:N`이다 |

  - 그 설정 문서는 적힌 값이 최상위 기본값이고 언어, 플랫폼, 릴리스 채널마다의 덮어쓰기가 값을 바꿀 수 있다고 적는다(설정 문서 16행).
  - 설정 이름, 기본값, 키 배치는 사실로 참고한다(1.2절). 설명 문장은 뜻만 옮겼다. 키맵 파일의 주석은 옮기지 않았다.
- **문서 사이트에서만 읽은 것.** 출처가 `D:`로 시작하면 Zed 문서 사이트(https://zed.dev/docs/)에서만 읽은 것이다. `D:이름`은 `https://zed.dev/docs/이름`이고 2026-11-19에 읽었다. 사이트는 어느 판의 문서인지 적지 않는다.
  - 8~10절에서 사이트에만 기대는 것은 동작의 목록 `D:all-actions`다. 이 쪽은 동작마다 팔레트에 보이는 이름(`editor: move line up`), 한 줄 설명, 키맵 이름(`editor::MoveLineUp`)을 적는다. 고정 커밋의 문서에서 이 쪽은 자리 표시 한 줄뿐이다(`Z:docs/src/all-actions.md:8`).
  - 8~10절의 표에서 "설명" 칸과 글의 "설명:"은 `D:all-actions`의 한 줄 설명을 옮긴 것이다.
  - 사이트는 고정 커밋의 문서와 같은 판이 아니다. 8~10절이 인용하는 고정 커밋의 문서 22쪽을 같은 쪽의 사이트 Markdown 판과 견줬다(키 자리, 동작 이름 자리, 코드 블록의 꼬리표는 뺐다). 19쪽은 글이 같았고 세 쪽이 달랐다.

    | 쪽 | 다른 곳 |
    |---|---|
    | `reference/all-settings` | `file_finder.prefill_query_from_selection`의 기본값이 고정 커밋에서는 true이고(설정 문서 4663행) 사이트에서는 false다. 사이트에만 있는 것: Git Dates 절, `title_bar.show`, `preferred_line_length`의 설명에 붙은 한 문장 |
    | `finding-navigating` | 사이트에만 Project Bookmarks 절이 있다 |
    | `visual-customization` | 사이트에만 title bar의 `show` 줄이 있다 |

    8~10절이 적은 설정의 기본값은 이 다른 곳에 걸리지 않는다.
- **동작 이름.** 키맵 이름(`editor::MoveLineUp`)으로 적는다. 키맵 파일이 쓰는 이름이다. 팔레트에 보이는 이름은 `editor: move line up` 꼴이다(10.3절).
- **Windows 기본 키 표.** 8~10절마다 하나다(8.12절, 9.9절, 10.7절). 칸은 묶음(절), 동작, 키, 문맥, 줄이다.
  - 8~10절에서 Windows 기본 키의 기준은 이 표뿐이다. 설계 10장, ADR 0018, ux.md 12절이 말하는 "참고서의 표"가 8~10절에서 가리키는 것이 이 표다(1.1절).
  - 문서의 글이 적은 키, 문서 사이트의 키 표기, 문서의 예시 키맵의 키는 표 밖에 적었고 기준이 아니다.
  - 표는 그 절이 다루는 동작의 묶음만 싣는다. 표에 없는 키가 Zed에서 비어 있다는 뜻이 아니다.
  - "묶음이 없다"는 그 동작이 `default-windows.json`에 묶여 있지 않다는 뜻이다.
- **문맥 읽는 법**(`Z:docs/src/key-bindings.md`).
  - 문맥이 없는 묶음은 언제나 켜져 있다. 문맥이 있으면 그 문맥이 맞을 때만 켜진다(`:50-51`).
  - 문맥은 나무다. 뿌리는 `Workspace`이고 그 안에 Pane과 Panel이, Pane 안에 Editor가 있다(`:124`).
  - 식의 문법: `X && Y`, `X || Y`, `!X`, `(X)`. `X > Y`는 조상 가운데 X가 있고 이 층이 Y일 때 맞는다(`:142-145`).
  - `Editor`는 모든 편집기에 맞는다(문서의 말로는 "including inline inputs"). `Editor && mode == full`은 코드를 편집하는 주 편집기에 맞는다(`:149-150`).
  - 같은 키가 함께 켜진 여러 묶음에 있을 때의 규칙은 둘이다. 문맥 나무에서 더 아래 층에 맞는 묶음이 이긴다. 같은 층이면 뒤에 정의된 묶음이 이긴다. 문서는 문맥이 없는 묶음이 "나무의 가장 낮은 층에서 맞는다"고 적는다(`:169-172`).
  - 동작이 조건에 맞지 않으면 넘겨서(propagate) 그 키의 다른 묶음이 돈다. 문서의 예는 `buffer_search::DeployReplace`다(`:282`, 8.7절).
  - 키 하나는 수식키와 키를 `-`로 잇고, 차례로 누르는 키는 빈칸으로 나눈다(`ctrl-k ctrl-c`)(`:88-97`).
- **표 밖에 적은 키의 표시.**

  | 표시 | 뜻 |
  |---|---|
  | [W] | 문서의 글이 Windows를 이름으로 적은 키다("on Windows/Linux", "Linux/Windows") |
  | [Linux] | 문서의 글이 Linux를 이름으로 적고 Windows는 적지 않은 키다 |
  | [예시] | 문서가 사용자 키맵에 넣으라고 든 예시의 키다 |
  | [사이트 표기] | 문서의 `{#kb 동작}` 자리에 문서 사이트가 macOS가 아닌 독자에게 보이는 키다 |

  - [사이트 표기]의 근거: 고정 커밋의 문서는 키를 `{#kb 동작}`으로 적는 곳이 많다. 문서를 빌드하면 그 자리가 값 둘이 되고 쪽의 스크립트가 독자의 플랫폼에 맞는 값을 보인다(`Z:docs/README.md:64-66`). 사이트의 스크립트(https://zed.dev/docs/theme/plugins.js, 2026-11-19)는 macOS와 iOS가 아니면 둘째 값을 보이고 그 값을 Linux 키라고 부른다. 그래서 Windows 독자가 사이트에서 보는 키는 Windows 키맵의 키가 아닐 수 있다.
  - 8~10절의 동작 가운데 사이트의 둘째 값이 Windows 키맵과 다른 것은 아래 넷이다. 기준은 키맵이다.

    | 동작 | 사이트의 둘째 값 | Windows 키맵 | 문서의 자리 |
    |---|---|---|---|
    | `editor::Format` | `ctrl-shift-i` | `shift-alt-f`(키맵 108행). 키맵에서 `ctrl-shift-i`는 `edit_prediction::ToggleMenu`다(키맵 36행) | `Z:docs/src/languages/markdown.md:31`, `Z:docs/src/languages/html.md:37` |
    | `editor::FormatSelections` | 묶음 없음 | `ctrl-k ctrl-f`(키맵 561행) | `Z:docs/src/configuring-languages.md:368` |
    | `menu::Confirm` | `ctrl-enter` | `enter`(키맵 18행). 키맵에서 문맥 없는 `ctrl-enter`는 `menu::SecondaryConfirm`이다(키맵 19행) | `Z:docs/src/tab-switcher.md:35` |
    | `editor::ToggleComments` | `ctrl-k ctrl-c` | `ctrl-/`와 `ctrl-k ctrl-c` 둘(키맵 562~563행) | `Z:docs/src/extensions/languages.md:31` |

  - 사이트가 키를 보인 나머지 동작(`command_palette::Toggle`, `file_finder::Toggle`, `tab_switcher::Toggle`, `tab_switcher::CloseSelectedItem`, `menu::SelectNext`, `menu::SelectPrevious`, `menu::Cancel`, `search::ToggleCaseSensitive`, `pane::DeploySearch`, `editor::Cancel`)은 둘째 값이 Windows 키맵의 키 가운데 하나와 같았다.
- **VS Code 이전 안내의 키 표.** `Z:docs/src/migrate/vs-code.md:207-242`의 표 셋은 OS를 적지 않고 `Cmd`, `Opt` 같은 수식키 이름으로 키를 적는다. 예: 탭 닫기 `Cmd + W`, 탭 사이 이동 `Cmd + Opt + Arrow`, 줄 옮기기 `Cmd + Ctrl + Up/Down`, pane 분할 `Cmd + K, Arrow Keys`. 어느 OS의 키인지 표가 말하지 않으므로 이 문서는 그 표의 키를 쓰지 않는다. Windows 키맵의 키와 다른 것이 있다(줄 옮기기는 8.12절, 탭 사이 이동은 9.9절).
- **열지 않은 것.** 크레이트의 Rust 소스(gpui 계열 밖). `default-windows.json` 밖의 키맵 파일. 고정 커밋의 `docs/theme/`. 문서가 싣는 그림과 영상(근거로 쓰지 않는다). Zed를 실행해 보지 않았다.
- **"확인하지 못함".** 0절의 "미확인"과 같다. 고정 커밋의 키맵과 문서, 문서 사이트 어디에서도 찾지 못한 것이다. 사실로 쓰지 않는다. 절마다 끝의 "확인하지 못한 것" 항목에 모았고, 같은 것이 6.1절의 표에 있다. 그 항목은 ux.md가 정하거나 소유자 확인으로 넘어간다.
- **확인한 방법.** 쓴 뒤에 "Windows 기본 키" 표의 모든 묶음(222개)을 키맵 파일과 기계로 대조했다: 줄, 키, 동작, 인자, 문맥. 글에 적은 키맵의 줄, 문서의 줄, 설정의 기본값, 동작 이름도 원문과 다시 대조했다. 6.2절의 검증(별도 검증 에이전트)은 거치지 않았다.
- **확인하지 못한 것.**
  - 다른 키맵 파일이 이 문서의 표에 있는 키를 바꾸는지. Windows 키맵 파일은 picker의 미리보기와 동작 메뉴의 묶음이 다른 키맵 파일(`specific-overrides.json`)에 있고, 그 파일이 기본 키맵 뒤에 읽혀 겹치는 묶음을 이긴다고 적는다(키맵 1261~1264행). 그 파일은 열지 않았다.
  - 같은 키가 함께 켜진 여러 묶음에 있을 때 실제로 도는 동작. 이 문서는 문서의 규칙을 옮겼을 뿐이고 Zed를 실행해 확인하지 않았다.
  - 문서 사이트가 어느 Zed 판의 문서인지, `D:all-actions`의 설명이 v1.28.1의 것과 같은지.

### 8.2 캐럿 이동과 선택

키는 8.12절의 "캐럿 이동", "선택", "여러 커서", "지우기" 묶음에 있다.

| 단위 | 캐럿을 옮기는 동작 | 선택을 넓히는 동작 |
|---|---|---|
| 글자, 위아래 줄 | `editor::MoveLeft`, `editor::MoveRight`, `editor::MoveUp`, `editor::MoveDown` | `editor::SelectLeft`, `editor::SelectRight`, `editor::SelectUp`, `editor::SelectDown` |
| 낱말 | `editor::MoveToPreviousWordStart`, `editor::MoveToNextWordEnd` | `editor::SelectToPreviousWordStart`, `editor::SelectToNextWordEnd` |
| 낱말 안의 조각(subword) | `editor::MoveToPreviousSubwordStart`, `editor::MoveToNextSubwordEnd` | `editor::SelectToPreviousSubwordStart`, `editor::SelectToNextSubwordEnd` |
| 줄의 처음과 끝 | `editor::MoveToBeginningOfLine`, `editor::MoveToEndOfLine` | `editor::SelectToBeginningOfLine`, `editor::SelectToEndOfLine` |
| 문단 | `editor::MoveToStartOfParagraph`, `editor::MoveToEndOfParagraph` | `editor::SelectToStartOfParagraph`, `editor::SelectToEndOfParagraph` |
| 화면 한 쪽(page) | `editor::MovePageUp`, `editor::MovePageDown` | `editor::SelectPageUp`, `editor::SelectPageDown` |
| 문서의 처음과 끝 | `editor::MoveToBeginning`, `editor::MoveToEnd` | `editor::SelectToBeginning`, `editor::SelectToEnd` |
| 문서 전체 | 해당 없음 | `editor::SelectAll` |
| 줄 하나 | 해당 없음 | `editor::SelectLine` |

- 문단 단위의 네 동작은 묶음이 없다.
- **한 줄 위아래.** `ctrl-up`과 `ctrl-down`은 `editor::LineUp`과 `editor::LineDown`에 묶여 있다. 설명은 "커서를 한 줄 위로(아래로) 옮긴다"이고, `editor::MoveUp`과 `editor::MoveDown`의 설명은 "커서를 위로(아래로) 옮긴다"다.
- **낱말의 경계.** 낱말 이동은 공백과 문장 부호의 경계에서 멈춘다. subword 이동은 `camelCase`, `PascalCase`, `snake_case` 같은 식별자의 안에서도 멈춘다(`Z:docs/src/key-bindings.md:360`).
- **지우기.** `editor::Backspace`(캐럿 앞 글자), `editor::Delete`(캐럿 뒤 글자), `editor::DeleteToPreviousWordStart`, `editor::DeleteToNextWordEnd`, `editor::DeleteToPreviousSubwordStart`, `editor::DeleteToNextSubwordEnd`, `editor::DeleteToBeginningOfLine`, `editor::DeleteToEndOfLine`.
  - 낱말과 subword 지우기의 설명에는 단서가 있다: 공백이 둘 이상 이어진 곳을 만나면 낱말의 끝(뒤로 지울 때는 처음)에 닿기 전에 멈춘다.
  - 줄의 처음까지, 끝까지 지우는 두 동작은 묶음이 없다.
- **구문 단위.** `editor::SelectLargerSyntaxNode`, `editor::SelectSmallerSyntaxNode`(다음으로 큰, 작은 구문 마디를 선택한다), `editor::SelectEnclosingSymbol`(둘러싼 심볼을 선택한다), `editor::MoveToEnclosingBracket`(둘러싼 괄호로 커서를 옮긴다).
- **선택의 이력.** `editor::UndoSelection`, `editor::RedoSelection`은 마지막 선택 변경을 되돌리고 다시 한다. 편집의 되돌리기(8.8절)와 다른 동작이다.
- **취소.** `escape`는 `editor::Cancel`에 묶여 있다. 설명: 지금 하던 일을 취소한다.
- **마우스.**
  - 두 번 누르면 낱말 전체를 선택한다. `double_click_in_multibuffer`의 기본값 `select`의 설명이 "보통 버퍼처럼 낱말 전체를 선택한다"다(설정 문서 966, 970행).
  - 낱말에 들어가는 문자는 언어마다 정한다. 언어 설정 `word_characters`가 글자가 아닌 어떤 문자를 낱말의 일부로 볼지 정하고, 문서는 그 예로 두 번 눌러 변수를 선택할 때를 든다(`Z:docs/src/extensions/languages.md:334`).
  - 선택한 글을 끌어서 옮길 수 있다. `drag_and_drop_selection`의 기본값은 `enabled` true, `delay` 300(ms)이다. 그 시간이 지나기 전에 끌면 새 선택이 된다(설정 문서 2272~2280행).
  - 보이는 글 영역의 가장자리 근처를 눌러도 스크롤하지 않는다. `autoscroll_on_clicks`의 기본값이 false다(설정 문서 507~509행).
- **여러 커서.** hbstudio에는 없다(ux.md 4절).
  - `alt`를 누른 채 누르면 커서를 더한다 [W] (`Z:docs/src/multibuffers.md:23`). `multi_cursor_modifier`의 기본값이 `alt`다(설정 문서 4260행).
  - 문서의 글은 Windows/Linux에서 `ctrl-d`가 커서 아래 낱말의 다음 일치를 선택하고(`Z:docs/src/multibuffers.md:23`) `ctrl-shift-l`이 `editor::SelectAllMatches`라고 적는다(`:25`) [W]. 둘 다 Windows 키맵과 같다.
  - `editor::AddSelectionAbove`, `editor::AddSelectionBelow`는 지금 선택의 위, 아래에 커서를 더한다.
- **캐럿과 선택의 모양.**

  | 설정 | 기본값 | 뜻 | 줄 |
  |---|---|---|---|
  | `cursor_shape` | `bar` | 세로 막대. 다른 값은 `block`, `underline`, `hollow` | 1347 |
  | `cursor_blink` | true | 캐럿이 깜빡인다 | 1337 |
  | `cursor_animation.enabled` | false | 막대와 블록 캐럿이 옮겨 갈 때의 움직임 | 1392 |
  | `rounded_selection` | true | 선택의 모서리를 둥글게 그린다 | 1321 |
  | `selection_highlight` | true | 선택한 글과 같은 글을 모두 강조한다 | 1315 |
  | `show_whitespaces` | `selection` | 공백 문자를 그릴지. 값은 `all`, `selection`, `none`, `boundary`다 | 5333 |
  | `hide_mouse` | `on_typing_and_action` | 글자를 치거나 키로 동작을 부르면 마우스 포인터를 숨긴다 | 1430 |

  색은 최상위 토큰이 아니라 `players[0].cursor`와 `players[0].selection`이다(2.3절).
- **위치 표시.** 상태 표시줄에 커서 위치 단추가 있고 누르면 줄과 칸으로 가는 입력이 뜬다(`status_bar.cursor_position_button` 기본 true, 설정 문서 2489, 2501행). 줄 표시의 표기는 `line_indicator_format`(기본 `long`, 설정 문서 4108행)이 정한다. 문서가 든 `long`의 예는 "2 selections, 15 lines, 32 characters"다(`Z:docs/src/visual-customization.md:124`).
- **확인하지 못한 것.**
  - 세 번 누르기와 Shift를 누른 채 누르기의 선택.
  - `editor::LineUp`·`editor::LineDown`이 `editor::MoveUp`·`editor::MoveDown`과 어떻게 다른지.
  - `editor::Cancel`이 취소하는 것(선택이 접히는지 등).

### 8.3 들여쓰기와 내어쓰기

키는 8.12절의 "들여쓰기" 묶음에 있다.

| 동작 | 설명 |
|---|---|
| `editor::Indent` | 선택한 줄들의 들여쓰기를 늘린다 |
| `editor::Outdent` | 선택한 줄들의 들여쓰기를 줄인다 |
| `editor::Tab` | 탭 문자를 넣거나 들여 쓴다 |
| `editor::Backtab` | 탭 문자를 지우거나 내어 쓴다 |
| `editor::AutoIndent` | 문맥에 맞게 들여쓰기를 고친다. 묶음이 없다 |
| `editor::ConvertIndentationToSpaces`, `editor::ConvertIndentationToTabs` | 들여쓰기를 공백으로, 탭으로 바꾼다. 묶음이 없다 |

- Tab 키와 Shift+Tab 키는 `Editor` 문맥에서 `editor::Tab`과 `editor::Backtab`에 묶여 있다. 같은 두 키가 더 좁은 문맥에서 완성, 스니펫, 편집 예측의 동작에도 묶여 있다(8.12절의 "같은 키의 다른 묶음").
- 문서의 키맵 예시 하나가 `ctrl->`를 `editor::Indent`에 묶는다 [예시]. 자판 배열을 설명하는 예시다(`Z:docs/src/key-bindings.md:248`). Windows 키맵의 키와 다르다.
- 설정. 언어마다 따로 정할 수 있다(`Z:docs/src/configuring-languages.md:17-48`).

  | 설정 | 기본값 | 뜻 | 줄 |
  |---|---|---|---|
  | `tab_size` | 4 | 탭 문자 하나에 쓰는 공백 수 | 5447 |
  | `hard_tabs` | false | 탭 문자로 들여 쓸지, 공백 여러 개로 들여 쓸지 | 3539 |
  | `auto_indent` | `syntax_aware` | 칠 때의 자동 들여쓰기. 구문을 보고 맞춘다. `preserve_indent`는 새 줄이 지금 줄의 들여쓰기를 잇고, `none`은 새 줄이 0열에서 시작한다 | 298 |
  | `auto_indent_on_paste` | true | 붙여 넣은 내용의 들여쓰기를 문맥에 맞춘다 | 330 |
  | `indent_guides.enabled` | true | 들여쓰기 안내선. `line_width` 1, `active_line_width` 1, `coloring`은 `fixed` | 3589~3592 |

- **확인하지 못한 것.** `editor::Tab`이 어느 때 탭 문자를 넣고 어느 때 줄을 들여 쓰는지, 여러 줄을 선택했을 때 무엇을 하는지.

### 8.4 줄 주석

- **동작.** `editor::ToggleComments`는 선택한 줄들의 주석 표시를 켜고 끈다. `editor::ToggleBlockComments`는 선택한 글의 블록 주석 표시를 켜고 끈다(설명).
- **키.** 8.12절의 "주석" 묶음에 있다. Windows 키맵에서 `editor::ToggleComments`는 `ctrl-/`와 `ctrl-k ctrl-c` 두 키에 묶여 있다.
- **문서의 글.** JSONC를 설명하는 곳이 이렇게 적는다: `cmd-/`(macOS)나 `ctrl-/`(Linux)로 지금 줄이나 선택의 주석을 켜고 끌 수 있다 [Linux] (`Z:docs/src/languages/json.md:24`).
  - 대상: 이 문장은 대상을 "지금 줄이나 선택"이라고 적는다. 선택이 없을 때의 대상은 지금 줄이다.
  - 키: 이 문장의 Linux 키 `ctrl-/`는 Windows 키맵의 두 키 가운데 하나다.
  - 같은 동작에 대해 문서 사이트가 `{#kb editor::ToggleComments}` 자리(`Z:docs/src/extensions/languages.md:31`)에 보인 둘째 값은 `ctrl-k ctrl-c`다 [사이트 표기]. 문서의 글과 사이트의 표기가 적는 키가 서로 다르고, Windows 키맵에는 둘 다 있다.
- **주석의 글머리.** 언어 설정의 `line_comments`(문자열 배열)에서 온다. 문서의 예시 값은 `["# "]`다(`Z:docs/src/extensions/languages.md:25, 31`).
- **새 줄.** 주석 줄에서 줄을 바꾸면 새 줄도 주석으로 시작한다. `extend_comment_on_newline`의 기본값이 true다(설정 문서 2435행).
- **확인하지 못한 것.**
  - 주석인 줄과 아닌 줄이 섞인 선택의 결과.
  - 글머리를 넣는 칸(줄의 처음인가, 들여쓰기 뒤인가).
  - 빈 줄의 처리와 켠 뒤의 캐럿 위치. 두 묶음에 인자 `comment_empty_lines: true`와 `advance_downwards: false`가 붙어 있지만 인자의 뜻은 문서에 없다(8.12절).

### 8.5 줄 옮기기와 복제

키는 8.12절의 "줄" 묶음에 있다.

| 동작 | 설명 |
|---|---|
| `editor::MoveLineUp`, `editor::MoveLineDown` | 지금 줄을 위로, 아래로 옮긴다 |
| `editor::DuplicateLineUp`, `editor::DuplicateLineDown` | 지금 줄을 위에, 아래에 복제한다 |
| `editor::DuplicateSelection` | 지금 선택을 복제한다. 묶음이 없다 |
| `editor::DeleteLine` | 지금 줄을 지운다 |
| `editor::JoinLines` | 지금 줄을 다음 줄과 잇는다 |
| `editor::Newline` | 새 줄을 넣고 캐럿을 그리로 옮긴다 |
| `editor::NewlineAbove`, `editor::NewlineBelow` | 지금 줄의 위에, 아래에 새 줄을 넣는다 |

- 새 줄의 키는 문맥 `Editor && mode == full`과 `Editor && mode == auto_height`에 서로 다르게 묶여 있다(8.12절).
- `ctrl-enter`와 `shift-enter`는 뒤쪽의 다른 묶음에도 있다(8.12절의 "같은 키의 다른 묶음").
- **확인하지 못한 것.**
  - 선택이 여러 줄에 걸쳤을 때 줄 옮기기, 복제, 지우기가 그 줄들을 함께 다루는지. 설명은 "지금 줄"만 말한다.
  - `mode == auto_height`인 편집기가 어느 것인지. 문서는 `mode == full`만 설명한다(8.1절).

### 8.6 클립보드

키는 8.12절의 "클립보드" 묶음에 있다. 동작마다 키가 둘씩 묶여 있다.

| 동작 | 설명 |
|---|---|
| `editor::Cut` | 선택한 글을 클립보드로 잘라낸다 |
| `editor::Copy` | 선택한 글을 클립보드에 복사한다 |
| `editor::Paste` | 클립보드에서 붙여 넣는다 |

- **문서의 글.** vim 모드를 설명하는 곳이 Linux나 Windows에서 `ctrl+v`로 붙여 넣고 `ctrl+f`로 찾는다고 적는다 [W] (`Z:docs/src/vim.md:568`). Windows 키맵과 같다.
- **문서의 예시 키맵.** 같은 곳의 예시(`Z:docs/src/vim.md:574-583`)에서 `ctrl-c`, `ctrl-x`, `ctrl-v`, `ctrl-a`, `ctrl-f`, `ctrl-s`의 줄은 Windows 키맵과 같다 [예시]. `ctrl-y`와 `ctrl-o`의 줄은 다르다(8.8절, 9.2절).
- **붙여넣기.** 붙여 넣은 내용의 들여쓰기를 문맥에 맞춘다(`auto_indent_on_paste` 기본 true, 설정 문서 330행).
- **그 밖의 동작.** `editor::CopyAndTrim`(앞뒤 공백을 떼고 복사), `editor::CutToEndOfLine`, `editor::DiffClipboardWithSelection`, Emacs 방식의 `editor::KillRingCut`, `editor::KillRingYank`. 모두 묶음이 없다.
- **가운데 단추.** 가운데 단추 붙여넣기는 Linux 전용이다(`middle_click_paste`, 설정 문서 4236~4240행).
- **다른 문맥의 같은 키.**
  - 프로젝트 패널(문맥 `ProjectPanel`)에서 `ctrl-x`, `ctrl-c`, `ctrl-v`는 `project_panel::Cut`, `project_panel::Copy`, `project_panel::Paste`다(키맵 1017, 1019, 1021행). 파일을 옮기고 복사하는 동작이다(`Z:docs/src/project-panel.md:92-99`).
  - 터미널(문맥 `Terminal`)에서 복사는 `ctrl-shift-c`와 `ctrl-insert`, 붙여넣기는 `ctrl-v`, `ctrl-shift-v`, `shift-insert`다(키맵 1337~1341행). 문서의 글은 Linux/Windows에서 `Ctrl+Shift+C`, `Ctrl+Shift+V`라고 적는다 [W] (`Z:docs/src/terminal.md:205-208`).
- **확인하지 못한 것.**
  - 선택이 없을 때 잘라내기와 복사가 무엇을 하는지(지금 줄을 다루는지, 아무것도 하지 않는지). 설명은 "선택한 글"만 말한다.
  - 여러 줄 붙여넣기의 자리 규칙(줄 단위로 복사한 것을 붙이는 자리).

### 8.7 찾기와 바꾸기

문서는 이 막대를 "search bar"라고 부른다(`Z:docs/src/key-bindings.md:282`). 키맵의 문맥 이름은 `BufferSearchBar`이고 동작의 이름공간은 `buffer_search`와 `search`다. 터미널의 검색도 같은 막대를 쓴다(`Z:docs/src/terminal.md:236`). 키는 8.12절의 "찾기" 묶음에 있다.

| 일 | 동작 | 설명 |
|---|---|---|
| 찾기 막대 열기 | `buffer_search::Deploy` | 주어진 구성으로 찾기 화면을 연다 |
| 바꾸기와 함께 열기 | `buffer_search::DeployReplace` | 찾기와 바꾸기 화면을 연다 |
| 바꾸기 칸 켜고 끄기 | `search::ToggleReplace` | 바꾸기 화면을 켜고 끈다 |
| 다음 일치, 이전 일치 | `search::SelectNextMatch`, `search::SelectPreviousMatch` | 다음, 이전 일치를 선택한다 |
| 일치를 모두 선택 | `search::SelectAllMatches` | 일치를 모두 선택한다 |
| 하나 바꾸기, 모두 바꾸기 | `search::ReplaceNext`, `search::ReplaceAll` | 다음 일치를, 모든 일치를 바꾼다 |
| 옵션 켜고 끄기 | `search::ToggleCaseSensitive`, `search::ToggleWholeWord`, `search::ToggleRegex`, `search::ToggleSelection` | 대소문자 구분, 낱말 단위, 정규식, 선택 안에서만 찾기 |
| 검색 방식 돌리기 | `search::CycleMode` | 검색 방식을 차례로 바꾼다. 묶음이 없다 |
| 앞서 쓴 검색어 | `search::PreviousHistoryQuery`, `search::NextHistoryQuery` | 검색 이력의 이전, 다음 검색어로 간다 |
| 선택이나 커서 아래 낱말을 검색어로 | `buffer_search::UseSelectionForFind` | 선택이나 커서 아래 낱말을 검색어로 삼는다. 묶음이 없다 |
| 검색 칸으로 포커스 | `search::FocusSearch` | 검색 입력 칸에 포커스를 둔다 |
| 막대에서 편집기로 포커스 | `buffer_search::FocusEditor` | 편집기로 포커스를 돌린다 |
| 닫기 | `buffer_search::Dismiss` | 찾기 막대를 닫는다 |

- **키가 묶인 문맥은 셋이다.**
  - 편집기(`Editor && mode == full`): 막대를 여는 두 키.
  - 막대(`BufferSearchBar`): 다음과 이전, 모두 선택, 닫기, 바꾸기 칸, 선택 안에서만, 포커스. 바꾸기의 두 키는 `BufferSearchBar && in_replace > Editor`에, 검색 이력의 두 키는 `BufferSearchBar && !in_replace > Editor`에 있다.
  - pane(`Pane`): 다음과 이전 일치, 옵션 켜고 끄기, 바꾸기 칸, 모두 선택.
- `buffer_search::DeployReplace`는 찾기 막대가 보이지 않을 때만 돈다. 보일 때는 넘겨서 그 키의 다른 묶음이 돈다(`Z:docs/src/key-bindings.md:282`). Windows 키맵에서 같은 키가 막대 문맥에서는 `search::ToggleReplace`에 묶여 있다.
- 문서의 글은 Linux나 Windows에서 `ctrl+f`로 찾는다고 적는다 [W] (`Z:docs/src/vim.md:568`). Windows 키맵과 같다.
- 기본 옵션.

  | 설정 | 기본값 | 뜻 | 줄 |
  |---|---|---|---|
  | `search.whole_word`, `search.case_sensitive`, `search.regex` | 모두 false | 새 검색을 열 때 켜 둘 옵션 | 5031, 5032, 5034 |
  | `search.center_on_match` | false | 일치 사이를 옮길 때 커서를 가운데에 둘지 | 5035 |
  | `search_wrap` | true | 끄면 파일의 끝에서 처음으로 돌아가지 않는다 | 5089 |
  | `seed_search_query_from_cursor` | `always` | 새 검색의 검색어를 커서 아래 낱말로 채운다. `selection`은 선택이 있을 때만 채우고 `never`는 채우지 않는다 | 5095 |
  | `use_smartcase_search` | false | 켜면 검색어에 대문자가 있을 때만 대소문자를 구분한다 | 5204 |
  | `scrollbar.search_results` | true | 일치한 자리를 스크롤바에 표시한다 | 1534 |

- `search.case_sensitive`는 검색뿐 아니라 "다음 일치 선택" 같은 편집기 동작에도 적용된다(설정 문서 5055~5057행).
- **정규식.** 묶음은 `(`와 `)`로 쓰고, 바꿀 글에서 묶음은 `$1`, 전체 일치는 `$0`이다. 대소문자 무시는 `(?i)`로 쓴다. 문법은 Rust `regex` 크레이트의 것이다(`Z:docs/src/vim.md:681-688`).
- **일치의 색.** `search.match_background`, `search.active_match_background`(2.2절).
- 프로젝트 전체 검색(`pane::DeploySearch`, `ctrl-shift-f`, 문맥 `Workspace`, 키맵 683행)은 다른 화면이다. 이 절이 다루지 않는다.
- **확인하지 못한 것.**
  - 막대의 자리와 칸·단추의 배치, 일치 개수의 표시, 일치가 없을 때의 표시.
  - 모두 바꾸기가 되돌리기 한 번으로 묶이는지.
  - 검색어를 칠 때마다 찾는지. 문서가 적은 것은 프로젝트 검색의 `search.search_on_type`뿐이다(설정 문서 5081행).
  - `search::CycleMode`가 도는 방식들.
  - 문맥 속성 `in_replace`가 참인 때.

### 8.8 되돌리기와 다시 하기

- **동작.** `editor::Undo`는 마지막 편집을 되돌린다. `editor::Redo`는 마지막으로 되돌린 편집을 다시 한다(설명).
- **키.** 8.12절의 "이력" 묶음에 있다. Windows 키맵에서 되돌리기는 키가 하나이고 다시 하기는 둘이다.
- **문서의 예시와 다른 곳.** vim 쪽의 예시 키맵은 `ctrl-y`를 `editor::Undo`에 묶는다 [예시] (`Z:docs/src/vim.md:579`). Windows 키맵에서 `ctrl-y`는 `editor::Redo`다. 기준은 키맵이다.
- **프로젝트 패널의 되돌리기는 다른 동작이다.** 파일 작업을 되돌리고 다시 하는 `project_panel::Undo`, `project_panel::Redo`가 문맥 `ProjectPanel`에서 `ctrl-z`, `ctrl-shift-z`에 묶여 있다(키맵 1024~1025행, `Z:docs/src/project-panel.md:199-204`). 그 이력은 세션을 넘겨 남지 않는다(`:257`).
- **선택의 이력.** `editor::UndoSelection`, `editor::RedoSelection`은 다른 동작이다(8.2절).
- **확인하지 못한 것.**
  - 되돌리기 한 번이 묶는 편집의 범위.
  - 저장한 뒤와 탭을 닫았다 다시 연 뒤의 이력.
  - 이력의 상한.

### 8.9 줄 번호와 gutter, 현재 줄 강조

- **gutter의 기본값.**

  | 설정 | 기본값 | 뜻 | 줄 |
  |---|---|---|---|
  | `gutter.line_numbers` | true | 줄 번호 | 1406 |
  | `gutter.runnables` | true | 실행 단추 | 1407 |
  | `gutter.bookmarks` | true | 책갈피 | 1408 |
  | `gutter.breakpoints` | true | breakpoint | 1409 |
  | `gutter.folds` | true | 접기 단추 | 1410 |
  | `gutter.min_line_number_digits` | 4 | 줄 번호 자리로 미리 잡아 두는 글자 수 | 1411 |
  | `gutter.git_gutter_width` | `default` | git 변경 표시의 폭. `default`면 내용 글꼴 크기에 비례한다 | 1412 |
  | `relative_line_numbers` | `disabled` | 상대 줄 번호 | 4807 |

- 켜고 끄는 동작: `editor::ToggleLineNumbers`(키는 8.12절의 "gutter" 묶음), `editor::ToggleRelativeLineNumbers`(묶음이 없다).
- breakpoint는 gutter에서 줄 번호 옆을 눌러 건다(`Z:docs/src/debugger.md:152`. 2.11절).
- git에서 추가, 수정, 삭제한 줄은 gutter의 색 막대로 보인다(`Z:docs/src/git.md:56`).
- **현재 줄 강조.** `current_line_highlight`의 기본값은 `all`이다(설정 문서 1275행). 값은 `none`(없음), `gutter`(gutter 쪽만), `line`(글 쪽만), `all`(줄 전체)이다(설정 문서 1279~1307행).
- **색.** `editor.gutter.background`, `editor.line_number`, `editor.active_line_number`, `editor.hover_line_number`, `editor.active_line.background`(2.2절, 2.4절).
- **확인하지 못한 것.**
  - gutter 안의 칸 순서와 폭, 줄 번호의 정렬. 폭과 간격은 (다)다(1.2절).
  - 줄 번호를 눌렀을 때의 동작.

### 8.10 스크롤과 soft wrap

| 설정 | 기본값 | 뜻 | 줄 |
|---|---|---|---|
| `scrollbar.show` | `auto` | 중요한 정보가 있으면 보이고, 아니면 시스템 설정을 따른다. 다른 값은 `system`, `always`, `never` | 1531 |
| `scrollbar.axes.horizontal`, `scrollbar.axes.vertical` | true | false면 그 축의 스크롤바를 끈다 | 1539, 1540 |
| `scrollbar.cursors`, `git_diff`, `search_results`, `selected_text`, `selected_symbol` | true | 스크롤바에 그리는 표시. `scrollbar.diagnostics`는 `all` | 1532~1537 |
| `scroll_beyond_last_line` | `one_page` | 마지막 줄 뒤로 화면 한 쪽만큼 더 스크롤한다. 다른 값은 `vertical_scroll_margin`, `off` | 4923 |
| `vertical_scroll_margin` | 3 | 키보드로 스크롤할 때 커서의 위아래에 남기는 줄 수 | 4999 |
| `horizontal_scroll_margin` | 5 | 마우스로 스크롤할 때 좌우에 남기는 글자 수 | 4989 |
| `scroll_sensitivity` | 1.0 | 스크롤의 배율. 가로와 세로에 함께 적용된다 | 4959 |
| `fast_scroll_sensitivity` | 4.0 | `alt`를 누른 채 스크롤할 때의 배율 | 4979 |
| `mouse_wheel_zoom` | false | Ctrl(macOS에서는 Cmd)을 누른 채 휠을 돌려 편집기의 글꼴 크기를 바꿀지 | 4969 |
| `sticky_scroll.enabled` | false | 바깥 범위의 줄을 편집기 위쪽에 붙여 둘지 | 5014 |
| `minimap.show` | `never` | 문서 전체의 축소 보기 | 1760 |
| `soft_wrap` | `none` | 대체로 줄을 감지 않는다. 설명에 "줄이 너무 길면 예외"라는 단서가 붙어 있다. `editor_width`는 편집기 폭에서, `bounded`는 편집기 폭과 `preferred_line_length` 가운데 작은 쪽에서 감는다 | 5361 |
| `preferred_line_length` | 80 | soft wrap이 켜진 버퍼에서 감는 칸 | 4721 |
| `soft_wrap_indent` | `same` | 감긴 줄을 원래 줄의 들여쓰기에 맞춘다. 다른 값은 `none`, `extra_one`, `extra_two` | 5374 |
| `show_wrap_guides`, `wrap_guides` | true, `[]` | 세로 안내선을 보일지와 그 칸의 목록 | 5387, 5437 |

- **스크롤 동작.** `editor::PageUp`, `editor::PageDown`은 화면 한 쪽만큼 스크롤한다(키는 8.12절의 "스크롤과 soft wrap" 묶음). `editor::HalfPageUp`, `editor::HalfPageDown`, `editor::NextScreen`, `editor::ScrollCursorTop`, `editor::ScrollCursorCenter`, `editor::ScrollCursorBottom`은 묶음이 없다. `editor::MovePageUp`, `editor::MovePageDown`은 캐럿을 옮긴다(8.2절).
- **soft wrap 켜고 끄기.** `editor::ToggleSoftWrap`(키는 8.12절, 문맥 `Editor && mode == full`).
- **soft wrap의 값 목록은 곳마다 다르다.** 설정 문서의 Soft Wrap 항목은 `none`, `prefer_line`(없어질 값이고 `none`과 같다), `editor_width`, `bounded`를 적는다(설정 문서 5365~5368행). 같은 문서의 Show Wrap Guides 항목(설정 문서 5385행)과 `Z:docs/src/visual-customization.md:231`의 주석은 `preferred_line_length`를 값으로 든다.
- 파일마다의 스크롤 위치는 저장된다(3.3절. `Z:docs/src/troubleshooting.md:66`).
- **확인하지 못한 것.**
  - soft wrap이 `none`이어도 감는 "너무 긴 줄"의 길이.
  - 관성과 부드러운 스크롤, 스크롤바를 끌거나 눌렀을 때의 동작.
  - `soft_wrap`의 값 목록 가운데 어느 것이 맞는지.

### 8.11 입력, 저장할 때의 손질, IME

편집기가 글자를 넣을 때와 저장할 때 Zed가 기본으로 하는 일이다.

| 설정 | 기본값 | Zed가 하는 일 | 줄 |
|---|---|---|---|
| `use_autoclose` | true | 여는 괄호나 따옴표를 치면 닫는 짝을 넣는다 | 2858 |
| `use_auto_surround` | true | 글을 선택한 채 여는 괄호나 따옴표를 치면 선택을 감싼다 | 5407 |
| `extend_comment_on_newline` | true | 8.4절 | 2435 |
| `auto_indent`, `auto_indent_on_paste` | `syntax_aware`, true | 8.3절 | 298, 330 |
| `ensure_final_newline_on_save` | true | 저장할 때 파일 끝의 공백뿐인 줄을 지우고 줄바꿈 하나로 끝나게 한다 | 2355 |
| `remove_trailing_whitespace_on_save` | true | 저장할 때 줄 끝의 공백을 지운다 | 4839 |
| `format_on_save` | `off` | 저장하기 전에 문서를 정리할지. 몇 언어는 언어별 기본값이 `on`이다 | 2683, 2685 |
| `line_ending` | `detect` | 있는 줄바꿈을 따른다. 없으면 플랫폼 기본값을 쓰고 Windows에서는 `crlf`다 | 2365, 2369 |
| `autosave` | `off` | 9.4절 | 463 |

- **문서 정리.** `editor::Format`은 문서 전체를 정리한다. `editor::FormatSelections`는 선택한 글만 정리한다(설명). 키는 8.12절의 "문서 정리" 묶음에 있다. 문서 사이트가 이 두 동작에 보이는 키는 Windows 키맵과 다르다(8.1절).
- **읽기 전용.** `read_only_files`(glob 목록, 기본 `[]`)에 맞는 파일은 볼 수만 있다(설정 문서 4739~4745행). `workspace::ToggleReadOnlyFile`이 활성 항목의 읽기 전용을 켜고 끈다(설명). 묶음이 없다.
- **IME.** 가까운 내용은 자판 배열과 키 묶음의 관계뿐이다(`Z:docs/src/key-bindings.md:227-258`). gpui가 Windows의 IME를 다루는 방식은 Apache-2.0 소스에서 읽은 근거가 `hbs_ui.md`의 "gpui 근거와 확인 범위"에 있다.
- **hbstudio 쪽.** 편집은 건드린 바이트만 바꾸고 "문서 정리"는 요청했을 때만 돈다(ux.md 4절). 파일의 BOM과 줄바꿈 종류는 그대로 둔다(`quality-rules.md` WU-7). 조합 중인 문자열은 값이 아니다(`quality-rules.md` WU-6).
- **확인하지 못한 것.** IME 조합 중의 동작. 고정 커밋의 문서와 문서 사이트에 IME 조합을 적은 곳이 없다.

### 8.12 Windows 기본 키

`Z:assets/keymaps/default-windows.json`에서 읽었다. 읽는 법은 8.1절에 있다.

- "줄"은 그 파일의 줄이고 "키" 칸과 같은 차례다.
- 문맥 "없음"은 문맥 없이 정의된 묶음이다.
- 인자가 붙은 묶음은 동작 뒤에 인자를 적었다.
- 이 표는 8.2~8.11절이 다루는 동작의 묶음만 싣는다.

| 묶음(절) | 동작 | 키 | 문맥 | 줄 |
|---|---|---|---|---|
| 캐럿 이동(8.2) | `editor::MoveLeft` | `left` | `Editor` | 92 |
| 캐럿 이동(8.2) | `editor::MoveRight` | `right` | `Editor` | 93 |
| 캐럿 이동(8.2) | `editor::MoveUp` | `up` | `Editor` | 80 |
| 캐럿 이동(8.2) | `editor::MoveDown` | `down` | `Editor` | 87 |
| 캐럿 이동(8.2) | `editor::MoveToPreviousWordStart` | `ctrl-left` | `Editor` | 94 |
| 캐럿 이동(8.2) | `editor::MoveToNextWordEnd` | `ctrl-right` | `Editor` | 95 |
| 캐럿 이동(8.2) | `editor::MoveToPreviousSubwordStart` | `ctrl-alt-left` | `Editor` | 806 |
| 캐럿 이동(8.2) | `editor::MoveToNextSubwordEnd` | `ctrl-alt-right` | `Editor` | 807 |
| 캐럿 이동(8.2) | `editor::MoveToBeginningOfLine`, 인자 `stop_at_soft_wraps: true`, `stop_at_indent: true` | `home` | `Editor` | 86 |
| 캐럿 이동(8.2) | `editor::MoveToEndOfLine`, 인자 `stop_at_soft_wraps: true` | `end` | `Editor` | 91 |
| 캐럿 이동(8.2) | `editor::MovePageUp` | `pageup` | `Editor` | 83 |
| 캐럿 이동(8.2) | `editor::MovePageDown` | `pagedown` | `Editor` | 88 |
| 캐럿 이동(8.2) | `editor::MoveToBeginning` | `ctrl-home` | `Editor` | 96 |
| 캐럿 이동(8.2) | `editor::MoveToEnd` | `ctrl-end` | `Editor` | 97 |
| 캐럿 이동(8.2) | `editor::LineUp` | `ctrl-up` | `Editor` | 81 |
| 캐럿 이동(8.2) | `editor::LineDown` | `ctrl-down` | `Editor` | 82 |
| 캐럿 이동(8.2) | `editor::MoveToEnclosingBracket` | `ctrl-shift-\` | `Editor` | 574 |
| 선택(8.2) | `editor::SelectLeft` | `shift-left` | `Editor` | 100 |
| 선택(8.2) | `editor::SelectRight` | `shift-right` | `Editor` | 101 |
| 선택(8.2) | `editor::SelectUp` | `shift-up` | `Editor` | 98 |
| 선택(8.2) | `editor::SelectDown` | `shift-down` | `Editor` | 99 |
| 선택(8.2) | `editor::SelectToPreviousWordStart` | `ctrl-shift-left` | `Editor` | 102 |
| 선택(8.2) | `editor::SelectToNextWordEnd` | `ctrl-shift-right` | `Editor` | 103 |
| 선택(8.2) | `editor::SelectToPreviousSubwordStart` | `ctrl-shift-alt-left` | `Editor` | 808 |
| 선택(8.2) | `editor::SelectToNextSubwordEnd` | `ctrl-shift-alt-right` | `Editor` | 809 |
| 선택(8.2) | `editor::SelectToBeginningOfLine`, 인자 `stop_at_soft_wraps: true`, `stop_at_indent: true` | `shift-home` | `Editor` | 110 |
| 선택(8.2) | `editor::SelectToEndOfLine`, 인자 `stop_at_soft_wraps: true` | `shift-end` | `Editor` | 111 |
| 선택(8.2) | `editor::SelectPageUp` | `shift-pageup` | `Editor` | 85 |
| 선택(8.2) | `editor::SelectPageDown` | `shift-pagedown` | `Editor` | 90 |
| 선택(8.2) | `editor::SelectToBeginning` | `ctrl-shift-home` | `Editor` | 104 |
| 선택(8.2) | `editor::SelectToEnd` | `ctrl-shift-end` | `Editor` | 105 |
| 선택(8.2) | `editor::SelectAll` | `ctrl-a` | `Editor` | 106 |
| 선택(8.2) | `editor::SelectLine` | `ctrl-l` | `Editor` | 107 |
| 선택(8.2) | `editor::SelectLargerSyntaxNode` | `shift-alt-right` | `Editor` | 551 |
| 선택(8.2) | `editor::SelectSmallerSyntaxNode` | `shift-alt-left` | `Editor` | 552 |
| 선택(8.2) | `editor::SelectEnclosingSymbol` | `shift-alt-e` | `Editor && mode == full` | 140 |
| 선택(8.2) | `editor::UndoSelection` | `ctrl-u` | `Editor` | 799 |
| 선택(8.2) | `editor::RedoSelection` | `ctrl-shift-u` | `Editor` | 800 |
| 선택(8.2) | `editor::Cancel` | `escape` | `Editor` | 61 |
| 여러 커서(8.2) | `editor::AddSelectionAbove`, 인자 `skip_soft_wrap: true` | `ctrl-alt-up` | `Editor` | 544 |
| 여러 커서(8.2) | `editor::AddSelectionBelow`, 인자 `skip_soft_wrap: true` | `ctrl-alt-down` | `Editor` | 545 |
| 여러 커서(8.2) | `editor::SelectNext`, 인자 `replace_newest: false` | `ctrl-d`, `ctrl-f3` | `Editor` | 555, 556 |
| 여러 커서(8.2) | `editor::SelectNext`, 인자 `replace_newest: true` | `ctrl-k ctrl-d` | `Editor` | 557 |
| 여러 커서(8.2) | `editor::SelectPrevious`, 인자 `replace_newest: false` | `ctrl-shift-f3` | `Editor` | 558 |
| 여러 커서(8.2) | `editor::SelectAllMatches` | `ctrl-shift-l`, `ctrl-f2` | `Editor` | 553, 554 |
| 지우기(8.2) | `editor::Backspace` | `backspace`, `shift-backspace` | `Editor` | 63, 62 |
| 지우기(8.2) | `editor::Delete` | `delete` | `Editor` | 64 |
| 지우기(8.2) | `editor::DeleteToPreviousWordStart`, 인자 `ignore_newlines: false`, `ignore_brackets: false` | `ctrl-backspace` | `Editor` | 69 |
| 지우기(8.2) | `editor::DeleteToNextWordEnd`, 인자 `ignore_newlines: false`, `ignore_brackets: false` | `ctrl-delete` | `Editor` | 70 |
| 지우기(8.2) | `editor::DeleteToPreviousSubwordStart` | `ctrl-alt-backspace`, `shift-alt-h` | `Editor` | 802, 803 |
| 지우기(8.2) | `editor::DeleteToNextSubwordEnd` | `ctrl-alt-delete`, `shift-alt-d` | `Editor` | 804, 805 |
| 들여쓰기(8.3) | `editor::Tab` | `tab` | `Editor` | 65 |
| 들여쓰기(8.3) | `editor::Backtab` | `shift-tab` | `Editor` | 66 |
| 들여쓰기(8.3) | `editor::Indent` | `ctrl-]` | `Editor` | 543 |
| 들여쓰기(8.3) | `editor::Outdent` | `ctrl-[` | `Editor` | 542 |
| 주석(8.4) | `editor::ToggleComments`, 인자 `advance_downwards: false`, `comment_empty_lines: true` | `ctrl-/`, `ctrl-k ctrl-c` | `Editor` | 562, 563 |
| 주석(8.4) | `editor::ToggleBlockComments` | `ctrl-k ctrl-/`, `shift-alt-a` | `Editor` | 564, 565 |
| 줄(8.5) | `editor::MoveLineUp` | `alt-up` | `Editor` | 547 |
| 줄(8.5) | `editor::MoveLineDown` | `alt-down` | `Editor` | 548 |
| 줄(8.5) | `editor::DuplicateLineUp` | `shift-alt-up` | `Editor` | 549 |
| 줄(8.5) | `editor::DuplicateLineDown` | `shift-alt-down` | `Editor` | 550 |
| 줄(8.5) | `editor::DeleteLine` | `ctrl-shift-k` | `Editor` | 546 |
| 줄(8.5) | `editor::JoinLines` | `ctrl-shift-j` | `Editor` | 801 |
| 줄(8.5) | `editor::Newline` | `enter`, `shift-enter` | `Editor && mode == full` | 132, 131 |
| 줄(8.5) | `editor::NewlineBelow` | `ctrl-enter` | `Editor && mode == full` | 133 |
| 줄(8.5) | `editor::NewlineAbove` | `ctrl-shift-enter` | `Editor && mode == full` | 134 |
| 줄(8.5) | `editor::Newline` | `ctrl-enter`, `shift-enter` | `Editor && mode == auto_height` | 166, 167 |
| 줄(8.5) | `editor::NewlineBelow` | `ctrl-shift-enter` | `Editor && mode == auto_height` | 168 |
| 클립보드(8.6) | `editor::Cut` | `ctrl-x`, `shift-delete` | `Editor` | 72, 71 |
| 클립보드(8.6) | `editor::Copy` | `ctrl-c`, `ctrl-insert` | `Editor` | 74, 73 |
| 클립보드(8.6) | `editor::Paste` | `ctrl-v`, `shift-insert` | `Editor` | 76, 75 |
| 찾기(8.7) | `buffer_search::Deploy` | `ctrl-f` | `Editor && mode == full` | 137 |
| 찾기(8.7) | `buffer_search::DeployReplace` | `ctrl-h` | `Editor && mode == full` | 138 |
| 찾기(8.7) | `buffer_search::Dismiss` | `escape` | `BufferSearchBar` | 412 |
| 찾기(8.7) | `buffer_search::FocusEditor` | `tab` | `BufferSearchBar` | 413 |
| 찾기(8.7) | `search::SelectNextMatch` | `enter` | `BufferSearchBar` | 414 |
| 찾기(8.7) | `search::SelectPreviousMatch` | `shift-enter` | `BufferSearchBar` | 415 |
| 찾기(8.7) | `editor::ToggleFoldAll` | `ctrl-shift-enter` | `BufferSearchBar` | 416 |
| 찾기(8.7) | `search::SelectAllMatches` | `alt-enter` | `BufferSearchBar` | 417 |
| 찾기(8.7) | `search::FocusSearch` | `ctrl-f` | `BufferSearchBar` | 418 |
| 찾기(8.7) | `search::ToggleReplace` | `ctrl-h` | `BufferSearchBar` | 419 |
| 찾기(8.7) | `search::ToggleSelection` | `ctrl-l` | `BufferSearchBar` | 420 |
| 찾기(8.7) | `text_finder::Toggle` | `ctrl-alt-f` | `BufferSearchBar` | 421 |
| 찾기(8.7) | `search::ReplaceNext` | `enter` | `BufferSearchBar && in_replace > Editor` | 428 |
| 찾기(8.7) | `search::ReplaceAll` | `ctrl-enter` | `BufferSearchBar && in_replace > Editor` | 429 |
| 찾기(8.7) | `editor::Newline` | `ctrl-enter` | `BufferSearchBar && !in_replace > Editor` | 436 |
| 찾기(8.7) | `search::SelectPreviousMatch` | `shift-enter` | `BufferSearchBar && !in_replace > Editor` | 437 |
| 찾기(8.7) | `search::PreviousHistoryQuery` | `up` | `BufferSearchBar && !in_replace > Editor` | 443 |
| 찾기(8.7) | `search::NextHistoryQuery` | `down` | `BufferSearchBar && !in_replace > Editor` | 444 |
| 찾기(8.7) | `search::SelectNextMatch` | `f3` | `Pane` | 522 |
| 찾기(8.7) | `search::SelectPreviousMatch` | `shift-f3` | `Pane` | 523 |
| 찾기(8.7) | `search::ToggleReplace` | `shift-alt-h` | `Pane` | 525 |
| 찾기(8.7) | `search::ToggleSelection` | `alt-l` | `Pane` | 526 |
| 찾기(8.7) | `search::SelectAllMatches` | `alt-enter` | `Pane` | 527 |
| 찾기(8.7) | `search::ToggleCaseSensitive` | `alt-c` | `Pane` | 528 |
| 찾기(8.7) | `search::ToggleWholeWord` | `alt-w` | `Pane` | 529 |
| 찾기(8.7) | `search::ToggleRegex` | `alt-r` | `Pane` | 532 |
| 이력(8.8) | `editor::Undo` | `ctrl-z` | `Editor` | 77 |
| 이력(8.8) | `editor::Redo` | `ctrl-y`, `ctrl-shift-z` | `Editor` | 78, 79 |
| gutter(8.9) | `editor::ToggleLineNumbers` | `ctrl-;` | `Editor` | 113 |
| 스크롤과 soft wrap(8.10) | `editor::PageUp` | `alt-pageup` | `Editor` | 84 |
| 스크롤과 soft wrap(8.10) | `editor::PageDown` | `alt-pagedown` | `Editor` | 89 |
| 스크롤과 soft wrap(8.10) | `editor::ToggleSoftWrap` | `ctrl-k ctrl-z`, `ctrl-k z` | `Editor && mode == full` | 135, 136 |
| 문서 정리(8.11) | `editor::Format` | `shift-alt-f` | `Editor` | 108 |
| 문서 정리(8.11) | `editor::FormatSelections` | `ctrl-k ctrl-f` | `Editor` | 561 |

- **같은 키의 다른 묶음.** 표의 키 가운데 다른 동작에도 묶인 것이다. 어느 것이 도는지는 8.1절의 규칙을 따른다.
  - 표 안에서 둘 이상의 문맥에 있는 키: `enter`, `shift-enter`, `ctrl-enter`, `ctrl-shift-enter`, `alt-enter`, `escape`, `tab`, `up`, `down`, `ctrl-f`, `ctrl-h`, `ctrl-l`, `shift-alt-h`.
  - 문맥 없는 묶음: `up`, `down`, `home`, `end`, `pageup`, `pagedown`, `shift-pageup`, `shift-pagedown`, `tab`, `shift-tab`, `enter`, `ctrl-enter`, `alt-enter`, `escape`, `ctrl-c`는 목록 동작(`menu::…`, `picker::…`)에도 묶여 있다(10.7절).
  - `tab`: `editor::ComposeCompletion`(문맥 `Editor && showing_completions`, 키맵 844행), `editor::NextSnippetTabstop`(`Editor && in_snippet && has_next_tabstop && !showing_completions`, 키맵 851행), `editor::AcceptEditPrediction`(`Editor && edit_prediction && edit_prediction_mode == eager && !showing_completions`, 키맵 879행).
  - `shift-tab`: `editor::PreviousSnippetTabstop`(`Editor && in_snippet && has_previous_tabstop && !showing_completions`, 키맵 858행).
  - `enter`: `editor::ConfirmRename`(`Editor && renaming`, 키맵 828행), `menu::Confirm`(`Editor && inline_input`, 키맵 835행), `editor::ConfirmCompletion`(`Editor && showing_completions`, 키맵 842행), `editor::ConfirmCodeAction`(`Editor && showing_code_actions`, 키맵 886행).
  - `up`, `down`, `pageup`, `pagedown`: `editor::ContextMenuPrevious`, `editor::ContextMenuNext`, `editor::ContextMenuFirst`, `editor::ContextMenuLast`(`Editor && (showing_code_actions || showing_completions)`, 키맵 894, 896, 897, 898행).
  - `ctrl-enter`, `shift-enter`, `alt-enter`: `assistant::InlineAssist`, `editor::ExpandExcerpts`, `editor::OpenExcerpts`(`!AcpThread > Editor && mode == full`, 키맵 960, 955, 954행). `alt-enter`는 `editor::OpenSelectionsInMultibuffer`에도 묶여 있다(`Editor && mode == full`, 키맵 143행).
- **이 표에 없는 `Editor` 문맥의 묶음.** 접기, 완성과 코드 동작, 정의로 가기 같은 언어 서버 동작, 진단, git, 편집 예측과 AI, 디버거(2.11절), `editor::Rewrap`, 문맥 메뉴(`editor::OpenContextMenu`)의 묶음은 8절이 다루지 않아 싣지 않았다. 키맵 58~161, 539~632, 796~963행에 있다.
- **확인하지 못한 것.** 묶음에 붙은 인자의 뜻: `stop_at_soft_wraps`, `stop_at_indent`, `ignore_newlines`, `ignore_brackets`, `skip_soft_wrap`, `replace_newest`, `advance_downwards`, `comment_empty_lines`. 문서는 인자가 있는 동작을 묶는 문법만 적는다(`Z:docs/src/key-bindings.md:165`).

## 9. 문서 탭 기준 (탭과 pane)

근거, 출처 표기, 키의 표시는 8.1절과 같다.

### 9.1 낱말

| 낱말 | Zed의 뜻 | 출처 |
|---|---|---|
| Center | 창의 가운데. 여러 pane으로 나뉜다 | `Z:docs/src/development/glossary.md:82` |
| Pane | Center 안에서 항목을 놓는 영역. 항목은 편집기, multibuffer, 터미널 같은 것이다 | `:83` |
| Dock | 열고 숨길 수 있는 영역. left, right, bottom 셋까지 열린다. Panel을 담고 Pane은 담지 않는다 | `:85` |
| Editor | 글을 편집하는 부품. 한 줄 입력을 포함해 Zed의 편집할 수 있는 면 대부분이 Editor다 | `:100` |
| Buffer | 파일의 메모리 안 표현 | `:103` |
| 탭 | 열린 버퍼는 위쪽에 탭으로 보인다. 동작 이름은 탭에 놓인 것을 item이라고 부른다(`pane::CloseActiveItem`) | `Z:docs/src/migrate/vs-code.md:200` |
| dirty | 저장 안 된 변경이 있는 파일 | 설정 문서 745행 |

키맵의 문맥 이름은 `Workspace`, `Pane`, `TabSwitcher`다(9.9절).

### 9.2 탭 열기와 닫기

키는 9.9절의 "열기", "닫기" 묶음에 있다.

| 일 | 동작 | 설명 |
|---|---|---|
| 새 빈 문서 | `workspace::NewFile` | 새 파일을 만든다 |
| 파일이나 폴더 열기 | `workspace::Open`, `workspace::OpenFiles` | 파일이나 폴더를 연다. 파일 여럿을 연다 |
| 파일 찾기로 열기 | `file_finder::Toggle` | 파일 찾기를 켜고 끈다 |
| 지금 탭 닫기 | `pane::CloseActiveItem` | pane의 활성 항목을 닫는다 |
| 여러 탭 닫기 | `pane::CloseOtherItems`, `pane::CloseItemsToTheLeft`, `pane::CloseItemsToTheRight`, `pane::CloseAllItems`, `pane::CloseCleanItems` | 활성이 아닌 항목 모두, 왼쪽 모두, 오른쪽 모두, 모두, 저장 안 된 변경이 없는 항목 모두를 닫는다 |
| pane까지 닫기 | `workspace::CloseInactiveTabsAndPanes`, `workspace::CloseAllItemsAndPanes` | 활성이 아닌 탭과 pane을 모두 닫는다. 모든 항목과 pane을 닫는다 |
| 창 닫기, 끝내기 | `workspace::CloseWindow`, `zed::Quit` | 지금 창을 닫는다. 앱을 끝낸다 |

- **열기의 키가 문서의 글과 다르다.** 문서의 글은 Linux/Windows에서 `Ctrl+O`로 폴더를 연다고 적는다 [W] (`Z:docs/src/getting-started.md:28`). vim 쪽의 예시 키맵도 `ctrl-o`를 `workspace::Open`에 묶는다 [예시] (`Z:docs/src/vim.md:581`). Windows 키맵에서는 `ctrl-o`가 `workspace::OpenFiles`이고 `workspace::Open`은 `ctrl-k ctrl-o`다. 기준은 키맵이다.
- **새 문서.** 문서의 글은 Linux에서 `ctrl-n`이 새 탭을 만든다고 적는다 [Linux] (`Z:docs/src/key-bindings.md:342`). Windows 키맵도 `ctrl-n`을 `workspace::NewFile`에 묶는다. 같은 키가 다른 문맥에서는 다른 동작이다: 프로젝트 패널에서 `project_panel::NewFile`(키맵 1015행), 터미널에서 `workspace::NewTerminal`(키맵 1348행), 에이전트 패널에서 `agent::NewThread`(키맵 222행), 문맥 없는 묶음에서 `menu::SelectNext`(10.7절).
- **파일 찾기.** 문서의 글도 Linux/Windows에서 `Ctrl+P`라고 적는다 [W] (`Z:docs/src/getting-started.md:37`).
- **닫기 단추.** 탭에 포인터를 올리면 보인다(`tabs.show_close_button` 기본 `hover`. 다른 값은 `always`, `hidden`. 설정 문서 2059, 2151~2176행). 탭의 오른쪽에 있다(`tabs.close_position` 기본 `right`, 설정 문서 2055행).
- **닫은 뒤 활성이 되는 탭.** 바로 전에 열려 있던 탭이다(`tabs.activate_on_close` 기본 `history`, 설정 문서 2058행). `neighbour`는 오른쪽 이웃, `left_neighbour`는 왼쪽 이웃이다(설정 문서 2113~2138행).
- **탭이 없는 창에서 닫기.** `when_closing_with_no_tabs`의 기본값은 `platform_default`다(설정 문서 6572행). 다른 값은 `close_window`, `keep_window_open`이다(설정 문서 6584~6596행).
- **탭 수의 상한.** 없다(`max_tabs` 기본 `null`, 설정 문서 4230행).
- **열린 파일이 디스크에서 지워지면.** 탭은 남고 제목에 취소선이 그어진다(`close_on_file_delete` 기본 false, 설정 문서 737, 743행). 그 설정을 켜도 저장 안 된 변경이 있는 탭은 닫지 않는다(설정 문서 745행).
- **이미 열린 파일을 다시 열 때.** `reveal_if_open`의 기본값은 false다(설정 문서 4863행). 켜면 활성 pane에 열지 않고 그 파일이 열려 있는 pane을 드러낸다(설정 문서 4861행).
- **탭의 메뉴.** 탭을 오른쪽 단추로 누르면 메뉴가 뜬다. 문서가 적은 항목은 "View File History"다(`Z:docs/src/git.md:119`). 탭에서 "Open File Permalink"와 "Copy File Permalink"도 쓸 수 있다(`:383`).
- **빈 pane.** 가운데 pane이 비면 환영 쪽이 보이고, 다른 pane이 비면 보통의 빈 상태가 보인다(`Z:docs/src/getting-started.md:16`).
- 파일 찾기 화면은 16절에 있다. 설정 창을 닫는 키는 3.2절에 있고 다른 문맥이다.
- **확인하지 못한 것.**
  - `ctrl-o`(`workspace::OpenFiles`)로 폴더를 열 수 있는지. 설명은 "파일 여럿을 연다"다.
  - `when_closing_with_no_tabs`의 `platform_default`가 Windows에서 창을 닫는 것인지.
  - 탭 메뉴의 항목 전체.

### 9.3 탭 전환

키는 9.9절의 "전환" 묶음에 있다.

| 일 | 동작 | 설명 |
|---|---|---|
| 다음 탭, 이전 탭 | `pane::ActivateNextItem`, `pane::ActivatePreviousItem` | pane의 다음, 이전 항목을 활성으로 한다 |
| 번호로 고르기, 마지막 탭 | `pane::ActivateItem`, `pane::ActivateLastItem` | 번호로 정한 항목을, 마지막 항목을 활성으로 한다 |
| 탭 전환기 | `tab_switcher::Toggle` | 탭 전환기를 켜고 끈다 |
| 위치 이력의 앞뒤 | `pane::GoBack`, `pane::GoForward` | 이력에서 뒤로, 앞으로 간다 |

- `alt-1`~`alt-9`는 두 문맥에 묶여 있다. `Pane`에서는 탭을 번호로 고르고(`pane::ActivateItem`), `Workspace`에서는 pane을 번호로 고른다(`workspace::ActivatePane`, 9.7절).
- 탭 막대에는 이력 단추가 있다(`tab_bar.show_nav_history_buttons` 기본 true, 설정 문서 1982행).

탭 전환기(`Z:docs/src/tab-switcher.md`):

- 열린 탭을 최근에 쓴 순서로 보인다(`:8-10`).
- 키로 열면 `ctrl`을 누르고 있는 동안 떠 있다. `tab`을 누를 때마다 다음 항목으로 가고 `shift`를 더하면 거꾸로 간다. `ctrl`을 떼면 고른 항목이 확정되고 전환기가 닫힌다(`:16-24`).
- 열려 있는 동안 쓰는 동작으로 문서가 드는 것은 다섯이다(`:33-38`): `menu::SelectNext`, `menu::SelectPrevious`, `menu::Confirm`(확정하고 닫는다), `menu::Cancel`(닫고 처음의 탭으로 돌아간다), `tab_switcher::CloseSelectedItem`(고른 탭을 닫는다). 앞의 넷의 키는 10.7절에, 전환기 문맥(`TabSwitcher`)의 키는 9.9절에 있다.
- 문서 사이트가 `menu::Confirm` 자리에 보인 키는 Windows 키맵과 다르다(8.1절).
- 목록을 옮겨 다니면 pane의 활성 항목이 따라 바뀐다(`:40-41`). `tab_switcher.show_file_preview`(기본 true)를 끄면 확정할 때까지 파일을 보이지 않는다(설정 문서 2038, 2043행).
- `tab_switcher::ToggleAll`은 모든 pane의 탭을 보인다(`:48`). 묶음이 없다.

### 9.4 저장, 저장 안 된 문서, 닫을 때의 확인

- **저장.** 키는 9.9절의 "저장" 묶음에 있다.

  | 동작 | 설명 |
  |---|---|
  | `workspace::Save` | 주어진 옵션으로 지금 파일을 저장한다 |
  | `workspace::SaveAs` | 지금 파일을 새 이름으로 저장한다 |
  | `workspace::SaveAll` | 작업공간의 열린 파일을 모두 저장한다 |
  | `workspace::SaveWithoutFormat` | 정리하지 않고 저장한다 |
  | `workspace::FormatAndSave` | `format_on_save` 설정과 무관하게 정리하고 저장한다. 묶음이 없다 |

  문서의 글도 저장을 Windows/Linux에서 `ctrl-s`라고 적는다 [W] (`Z:docs/src/multibuffers.md:21`).
- **자동 저장.** 기본은 꺼져 있다(`autosave` 기본 `off`, 설정 문서 463행). 다른 값은 `on_focus_change`, `on_window_change`, `after_delay`다(설정 문서 475~501행). `after_delay`에서는 저장 안 된 탭을 닫을 때 기한 전이라도 저장한다(설정 문서 503행).
- **탭의 표시.**
  - 문서가 적은 탭 제목의 표시는 둘이다. preview 탭은 기울임꼴이고(9.5절), 디스크에서 지워진 파일은 취소선이다(9.2절).
  - 탭의 다른 표시는 기본으로 꺼져 있다. `tabs.git_status` false, `tabs.file_icons` false, `tabs.show_diagnostics` `off`다(설정 문서 2056, 2057, 2060행).
- **닫을 때의 확인.**
  - Zed에는 저장을 묻는 확인 창이 있다. 문서는 그것을 "confirmation prompts"라고 부르고 문구의 예로 "Do you want to save?"를 든다(`Z:docs/src/visual-customization.md:165`).
  - 확인 창은 기본으로 시스템 대화상자다(`use_system_prompts` 기본 true, 설정 문서 5427행). false면 Zed가 직접 그린 창을 쓴다. Linux에서는 이 설정과 무관하게 직접 그린 창을 쓴다(설정 문서 5425행).
  - 앱을 닫을 때는 기본으로 묻지 않는다. `session.restore_unsaved_buffers`는 다시 시작할 때 저장 안 된 버퍼를 복원할지를 정하고 기본값이 true다(설정 문서 2238행). 그 설명이 "true면 앱을 닫을 때 저장 안 된 파일을 저장할지 버릴지 묻지 않는다"다(설정 문서 2256행).
  - 앱을 닫기 전의 확인도 기본으로 없다(`confirm_quit` 기본 false, 설정 문서 827행).
  - 저장 안 된 변경이 없는 탭만 닫는 동작이 따로 있다(`pane::CloseCleanItems`, 9.2절).
  - 프로젝트 패널에서 파일을 지우거나 휴지통에 넣을 때의 확인 창은 저장 안 된 변경이 있으면 경고한다(`Z:docs/src/project-panel.md:117-118`).
- **확인하지 못한 것.**
  - 저장 안 된 문서의 탭이 어떻게 보이는지.
  - 저장 안 된 탭 하나를 닫을 때 확인 창이 뜨는지, 선택지의 문구와 순서와 기본 단추.
  - 여러 탭을 한꺼번에 닫을 때의 처리.

### 9.5 preview 탭

출처는 설정 문서 4514~4599행(Preview tabs 항목)과 `Z:docs/src/project-panel.md:21-25`다.

- pane 하나에 preview 탭은 많아야 하나다. 다른 파일을 preview로 열면 그 자리를 차지한다. 이미 열린 파일로 옮겨 가는 것은 preview 탭을 닫지 않는다(설정 문서 4517행).
- preview 탭의 파일 이름은 기울임꼴이다(설정 문서 4517행).
- 보통 탭으로 바뀌는 때(설정 문서 4520~4526행): 파일을 두 번 누른다. 탭의 머리를 두 번 누른다. `project_panel::OpenPermanent`를 쓴다. 파일을 고친다. 다른 pane으로 끈다. 탭을 고정한다(`pane::TogglePinTab`). `pane::TogglePreviewTab`을 쓴다.
- 프로젝트 패널에서 가운데 단추로 누르면 preview를 건너뛰고 보통 탭으로 연다(`Z:docs/src/project-panel.md:24-25`).
- `project_panel::OpenPermanent`와 `pane::TogglePreviewTab`은 묶음이 없다.
- 기본값:

  | 설정(`preview_tabs` 아래) | 기본값 | preview로 여는 때 | 줄 |
  |---|---|---|---|
  | `enabled` | true | 기능 전체 | 4534 |
  | `enable_preview_from_project_panel` | true | 프로젝트 패널에서 한 번 누르거나 `project_panel::Open`으로 열 때. 그 동작의 키는 `space`다(문맥 `ProjectPanel && not_editing`, 키맵 1048행) | 4535 |
  | `enable_preview_from_file_finder` | false | 파일 찾기에서 고를 때 | 4536 |
  | `enable_preview_from_multibuffer` | true | multibuffer에서 열 때 | 4537 |
  | `enable_preview_multibuffer_from_code_navigation` | false | 코드 이동이 multibuffer를 열 때 | 4538 |
  | `enable_preview_file_from_code_navigation` | true | 코드 이동이 파일 하나를 열 때 | 4539 |
  | `enable_keep_preview_on_code_navigation` | false | 코드 이동으로 떠날 때 preview 탭을 그대로 둘지 | 4540 |

### 9.6 탭의 순서, 고정, 닫힌 탭 다시 열기, 복원

키는 9.9절의 "순서, 고정, 다시 열기" 묶음에 있다.

- **순서 바꾸기.** `pane::SwapItemLeft`, `pane::SwapItemRight`는 지금 항목을 왼쪽, 오른쪽 항목과 바꾼다(설명).
- **끌기.** 문서는 탭을 다른 pane이나 다른 분할로 끄는 것을 적는다(설정 문서 4524행, `Z:docs/src/debugger.md:170`).
- **고정.** `pane::TogglePinTab`은 지금 탭의 고정을 켜고 끈다. `pane::UnpinAllTabs`는 pane의 모든 탭의 고정을 푼다(묶음이 없다). 고정한 탭도 기본으로 같은 줄에 둔다(`tab_bar.show_pinned_tabs_in_separate_row` 기본 false, 설정 문서 1984, 2021행).
- **닫힌 탭 다시 열기.** `pane::ReopenClosedItem`은 가장 최근에 닫은 항목을 다시 연다. `workspace::ClearNavigationHistory`는 앞뒤 이력, 최근에 연 파일, 최근에 닫은 탭을 모두 지우고 되돌릴 수 없다(설명. 묶음이 없다).
- **복원.**
  - 열린 탭과 pane, 파일마다의 스크롤 위치는 로컬 데이터베이스에 저장된다(3.3절. `Z:docs/src/troubleshooting.md:66`).
  - 시작할 때는 닫을 때 열려 있던 작업공간을 모두 복원한다(`restore_on_startup` 기본 `last_session`, 설정 문서 4883행). 다른 값은 `last_workspace`, `empty_tab`, `launchpad`다(설정 문서 4895~4915행).
  - 파일을 다시 열면 앞의 상태를 되살리려고 한다(`restore_on_file_reopen` 기본 true, 설정 문서 4873행). 상태는 pane마다 저장된다(설정 문서 4871행).
  - 저장 안 된 버퍼의 복원은 9.4절에 있다.
- **확인하지 못한 것.**
  - 같은 pane 안에서 탭을 끌어 순서를 바꾸는 것.
  - 새 탭이 들어가는 자리(활성 탭의 옆인지 끝인지).
  - 고정한 탭의 모양과, 닫기 동작이 고정한 탭을 다루는 방식. 닫기의 묶음에 인자 `close_pinned: false`가 붙어 있지만 인자의 뜻은 문서에 없다(9.9절).
  - 파일을 다시 열 때 되살리는 상태가 무엇인지.

### 9.7 pane 분할

키는 9.9절의 "pane" 묶음에 있다.

| 일 | 동작 | 설명 |
|---|---|---|
| 분할 | `pane::SplitRight`, `pane::SplitLeft`, `pane::SplitUp`, `pane::SplitDown`, `pane::SplitHorizontal`, `pane::SplitVertical` | pane을 오른쪽, 왼쪽, 위, 아래로, 가로로, 세로로 나눈다 |
| 지금 탭을 데리고 분할 | `pane::SplitAndMoveRight`, `pane::SplitAndMoveLeft`, `pane::SplitAndMoveUp`, `pane::SplitAndMoveDown` | 지금 항목을 옮기며 그 방향으로 나눈다 |
| pane 사이의 이동 | `workspace::ActivatePaneLeft`, `workspace::ActivatePaneRight`, `workspace::ActivatePaneUp`, `workspace::ActivatePaneDown`, `workspace::ActivatePane`, `workspace::ActivateNextPane`, `workspace::ActivatePreviousPane` | 그쪽 pane을, 번호로 정한 pane을, 다음과 이전 pane을 활성으로 한다 |
| pane 자리 바꾸기 | `workspace::SwapPaneLeft`, `workspace::SwapPaneRight`, `workspace::SwapPaneUp`, `workspace::SwapPaneDown` | 지금 pane을 그쪽 pane과 바꾼다 |
| 탭을 다른 pane으로 | `workspace::MoveItemToPane`, `workspace::MoveItemToPaneInDirection` | 항목을 번호로 정한 pane으로, 그 방향의 pane으로 옮긴다 |
| pane 합치기 | `pane::JoinAll`, `pane::JoinIntoNext` | 모든 pane을 하나로 합친다. 이 pane을 다음 pane에 합친다 |
| pane 크게 보기 | `workspace::ToggleZoom`, `workspace::ToggleEditorZoom` | 활성 pane의 확대를 켜고 끈다. 가운데 영역 안에서 활성 편집기 pane을 가장 크게 하는 것을 켜고 끈다(다른 분할은 숨고 dock은 그대로다) |

- 묶음이 없는 것: `pane::SplitHorizontal`, `pane::SplitVertical`, 데리고 분할하는 넷, `workspace::ActivateNextPane`, `workspace::ActivatePreviousPane`, 탭을 다른 pane으로 옮기는 둘, 합치는 둘, `workspace::ToggleEditorZoom`.
- **방향의 기본값.** `pane_split_direction_horizontal`은 `down`, `pane_split_direction_vertical`은 `right`다(설정 문서 4673, 4697행).
- **끌어 놓아 분할.** 파일을 pane의 가장자리 쪽에 놓으면 분할로 열린다. 가장자리의 크기는 `drop_target_size`(기본 0.2)다(설정 문서 990~992행).
- **활성 pane의 표시.** `active_pane_modifiers.border_size`의 기본값은 0.0(테두리 없음), `inactive_opacity`의 기본값은 1.0(비활성 pane을 흐리게 하지 않음)이다(설정 문서 39, 40, 47, 57행). 기본값에서는 이 두 설정이 활성 pane을 따로 표시하지 않는다.
- **탭 막대의 단추.** new, split, zoom 단추가 있다(`tab_bar.show_tab_bar_buttons` 기본 true, 설정 문서 1983행. 단추의 이름은 `Z:docs/src/visual-customization.md:340`의 주석).
- 분할과 탭의 배치는 프로젝트마다 보존된다(`Z:docs/src/windows-and-projects.md:30`).
- **hbstudio 쪽.** pane 분할은 첫 릴리스에 없다(ux.md 1절, 2.1절).

### 9.8 탭 막대의 모양

- 탭 막대는 기본으로 보인다(`tab_bar.show` 기본 true, 설정 문서 1981행). `editor::ToggleTabBar`로 켜고 끈다(설명. 묶음이 없다).
- **색.** `tab_bar.background`, `tab.inactive_background`, `tab.active_background`(2.2절). 활성 탭의 바탕은 편집기의 바탕과 같은 값이다(2.4절).
- **창 제목.** `window_title_format`의 기본값은 `${projectName}${separator}${fileName}`이다(설정 문서 6447행). 프로젝트 이름과 활성 파일의 이름을 구분자로 잇는다(설정 문서 6451~6462행).
- **확인하지 못한 것.** 탭의 높이와 폭, 긴 제목의 줄임, 탭이 넘칠 때의 동작, 이름이 같은 파일의 구분 표시. 치수는 (다)다(1.2절).

### 9.9 Windows 기본 키

`Z:assets/keymaps/default-windows.json`에서 읽었다. 읽는 법은 8.1절과 8.12절에 있다. 이 표는 9.2~9.7절이 다루는 동작의 묶음만 싣는다.

| 묶음(절) | 동작 | 키 | 문맥 | 줄 |
|---|---|---|---|---|
| 열기(9.2) | `workspace::OpenFiles` | `ctrl-o` | 없음 | 27 |
| 열기(9.2) | `workspace::Open` | `ctrl-k ctrl-o` | 없음 | 28 |
| 열기(9.2) | `workspace::NewFile` | `ctrl-n` | `Workspace` | 659 |
| 열기(9.2) | `file_finder::Toggle` | `ctrl-p`, `ctrl-e` | `Workspace` | 692, 695 |
| 닫기(9.2) | `pane::CloseActiveItem`, 인자 `close_pinned: false` | `ctrl-w`, `ctrl-f4` | `Pane` | 508, 507 |
| 닫기(9.2) | `pane::CloseActiveItem`, 인자 `close_pinned: false` | `ctrl-w`, `ctrl-f4` | `Workspace` | 730, 729 |
| 닫기(9.2) | `pane::CloseOtherItems`, 인자 `close_pinned: false` | `ctrl-shift-alt-t` | `Pane` | 509 |
| 닫기(9.2) | `pane::CloseItemsToTheLeft`, 인자 `close_pinned: false` | `ctrl-k e` | `Pane` | 511 |
| 닫기(9.2) | `pane::CloseItemsToTheRight`, 인자 `close_pinned: false` | `ctrl-k t` | `Pane` | 512 |
| 닫기(9.2) | `pane::CloseCleanItems`, 인자 `close_pinned: false` | `ctrl-k u` | `Pane` | 513 |
| 닫기(9.2) | `pane::CloseAllItems`, 인자 `close_pinned: false` | `ctrl-k w` | `Pane` | 514 |
| 닫기(9.2) | `workspace::CloseInactiveTabsAndPanes` | `ctrl-shift-alt-w` | `Pane` | 510 |
| 닫기(9.2) | `workspace::CloseAllItemsAndPanes` | `ctrl-k ctrl-w` | `Pane` | 515 |
| 닫기(9.2) | `workspace::CloseWindow` | `ctrl-shift-w` | 없음 | 25 |
| 닫기(9.2) | `zed::Quit` | `ctrl-q` | 없음 | 34 |
| 전환(9.3) | `pane::ActivateNextItem` | `ctrl-pagedown` | `Pane` | 504 |
| 전환(9.3) | `pane::ActivatePreviousItem` | `ctrl-pageup` | `Pane` | 503 |
| 전환(9.3) | `pane::ActivateItem`, 인자 `0`~`8` | `alt-1`~`alt-9` | `Pane` | 493~501 |
| 전환(9.3) | `pane::ActivateLastItem` | `alt-0` | `Pane` | 502 |
| 전환(9.3) | `tab_switcher::Toggle` | `ctrl-tab` | `Workspace` | 694 |
| 전환(9.3) | `tab_switcher::Toggle`, 인자 `select_last: true` | `ctrl-shift-tab` | `Workspace` | 693 |
| 전환(9.3) | `menu::SelectPrevious` | `ctrl-shift-tab`, `ctrl-up` | `TabSwitcher` | 1318, 1319 |
| 전환(9.3) | `menu::SelectNext` | `ctrl-down` | `TabSwitcher` | 1320 |
| 전환(9.3) | `tab_switcher::CloseSelectedItem` | `ctrl-backspace` | `TabSwitcher` | 1321 |
| 전환(9.3) | `pane::GoBack` | `alt-left`, `alt--`, `back` | `Pane` | 518, 517, 516 |
| 전환(9.3) | `pane::GoForward` | `alt-right`, `alt-=`, `forward` | `Pane` | 521, 520, 519 |
| 저장(9.4) | `workspace::Save` | `ctrl-s` | `Workspace` | 656 |
| 저장(9.4) | `workspace::SaveAs` | `ctrl-shift-s` | `Workspace` | 658 |
| 저장(9.4) | `workspace::SaveAll` | `ctrl-k s` | `Workspace` | 704 |
| 저장(9.4) | `workspace::SaveWithoutFormat` | `ctrl-k ctrl-shift-s` | `Workspace` | 657 |
| 순서, 고정, 다시 열기(9.6) | `pane::SwapItemLeft` | `ctrl-shift-pageup` | `Pane` | 505 |
| 순서, 고정, 다시 열기(9.6) | `pane::SwapItemRight` | `ctrl-shift-pagedown` | `Pane` | 506 |
| 순서, 고정, 다시 열기(9.6) | `pane::TogglePinTab` | `ctrl-k shift-enter` | `Pane` | 534 |
| 순서, 고정, 다시 열기(9.6) | `pane::ReopenClosedItem` | `ctrl-shift-t` | `Workspace` | 685 |
| pane(9.7) | `pane::SplitUp` | `ctrl-k up` | `Pane` | 817 |
| pane(9.7) | `pane::SplitDown` | `ctrl-k down` | `Pane` | 818 |
| pane(9.7) | `pane::SplitLeft` | `ctrl-k left` | `Pane` | 819 |
| pane(9.7) | `pane::SplitRight` | `ctrl-k right` | `Pane` | 820 |
| pane(9.7) | `pane::SplitRight` | `ctrl-\` | `Editor` | 596 |
| pane(9.7) | `workspace::ActivatePaneLeft` | `ctrl-k ctrl-left` | `Workspace` | 709 |
| pane(9.7) | `workspace::ActivatePaneRight` | `ctrl-k ctrl-right` | `Workspace` | 710 |
| pane(9.7) | `workspace::ActivatePaneUp` | `ctrl-k ctrl-up` | `Workspace` | 711 |
| pane(9.7) | `workspace::ActivatePaneDown` | `ctrl-k ctrl-down` | `Workspace` | 712 |
| pane(9.7) | `workspace::SwapPaneLeft` | `ctrl-k shift-left` | `Workspace` | 713 |
| pane(9.7) | `workspace::SwapPaneRight` | `ctrl-k shift-right` | `Workspace` | 714 |
| pane(9.7) | `workspace::SwapPaneUp` | `ctrl-k shift-up` | `Workspace` | 715 |
| pane(9.7) | `workspace::SwapPaneDown` | `ctrl-k shift-down` | `Workspace` | 716 |
| pane(9.7) | `workspace::ActivatePane`, 인자 `0`~`8` | `alt-1`~`alt-9` | `Workspace` | 663~671 |
| pane(9.7) | `workspace::ToggleZoom` | `shift-escape` | 없음 | 26 |

- **같은 키의 다른 묶음.**
  - 지금 탭을 닫는 두 키는 `Pane`과 `Workspace` 두 문맥에 같은 동작으로 묶여 있다.
  - `alt-1`~`alt-9`는 `Pane`과 `Workspace`에서 다른 동작이다(9.3절).
  - `ctrl-shift-tab`은 `Workspace`에서 전환기를 열고 `TabSwitcher`에서 이전 항목으로 간다.
  - 터미널 문맥(`Terminal`)에서는 `ctrl-o`, `ctrl-w`가 그 키를 터미널로 보내는 동작(`terminal::SendKeystroke`)에 묶여 있고(키맵 1354, 1355행) `ctrl-n`은 `workspace::NewTerminal`이다(키맵 1348행).
- **이 표에 없는 묶음.** 다른 화면의 문맥에도 탭과 pane의 동작이 묶여 있다: 터미널의 `pane::CloseActiveItem`과 `pane::SplitRight`(키맵 1362, 1379행), 실행 창(`RunModal`)의 `pane::ActivateNextItem`과 `pane::ActivatePreviousItem`(키맵 1439~1440행), 환영 쪽의 `workspace::NewFile`(키맵 1518행). 설정 창을 닫는 키는 3.2절에 있다.

## 10. 명령 팔레트 기준

근거, 출처 표기, 키의 표시는 8.1절과 같다.

### 10.1 여는 키

- 동작은 `command_palette::Toggle`이다. 설명: 명령 팔레트를 켜고 끈다.
- Windows 키맵에서 이 동작은 문맥 `Workspace`에서 두 키에 묶여 있다(10.7절의 "열기" 묶음).
- 문서의 글도 Windows에서 `ctrl-shift-p`라고 적는다 [W] (`Z:docs/src/troubleshooting.md:12`, `Z:docs/src/getting-started.md:36`). 키맵의 다른 한 키(`f1`)는 문서의 글에 없다.

### 10.2 검색

- 몇 글자를 치면 명령이 걸러지고 Enter로 실행한다(`Z:docs/src/finding-navigating.md:12`).
- 예: `new file`을 치면 목록이 `workspace: new file`로 좁혀진다(`Z:docs/src/command-palette.md:12`).
- **맞추는 규칙.** 쪽의 소개 글(`description`)이 "Fuzzy search commands, key bindings, and editor actions."라고 적는다(`Z:docs/src/command-palette.md:3`). 본문은 규칙을 적지 않는다.
- **순서.** 명령을 쓴 이력으로 순위를 매긴다(`command_palette.use_command_history` 기본 true, 설정 문서 779~781행). 꺼도 이력은 지워지지 않는다(설정 문서 783행).
- **별칭.** `command_aliases`(기본 `{}`)는 검색어가 정확히 맞으면 다른 검색어나 동작 이름으로 바꾼다(설정 문서 795~797행). 문서의 예시는 `W`를 `workspace::Save`로 바꾸는 것이다(설정 문서 804행).
- **`command_palette::RemoveSelected`.** 팔레트의 문맥에서 `shift-backspace`에 묶여 있다(10.7절). `D:all-actions`에 설명이 비어 있다.
- **확인하지 못한 것.**
  - 글자가 떨어져 있어도 맞는지, 점수를 어떻게 매기는지.
  - 이력이 없을 때의 순서.
  - 검색어가 비었을 때의 목록과 맞는 것이 없을 때의 표시.
  - `command_palette::RemoveSelected`가 무엇을 지우는지.

### 10.3 항목에 보이는 것

- **이름.** `이름공간: 동작`의 꼴이고 소문자 낱말이다. 예는 `workspace: new file`, `editor: move line up`, `zed: open settings`다.
  - 문서는 "`zed: ...`나 `editor: ...` 꼴의 명령"은 팔레트에서 실행하라는 뜻이라고 적는다(`Z:docs/src/command-palette.md:14`).
  - 문서의 `{#action zed::OpenSettings}` 자리는 "zed: open settings"로 바뀐다(`Z:docs/README.md:80-82`).
  - `D:all-actions`는 동작마다 이 이름과 키맵 이름(`workspace::NewFile`)을 함께 적는다.
- **키.** 문서는 단축키를 잊으면 팔레트에서 찾으라고 적는다(`Z:docs/src/getting-started.md:43`).
- **단추.** 팔레트의 왼쪽 아래에 `Change Keybinding`과 `Add Keybinding` 단추가 있다(`Z:docs/src/key-bindings.md:32`).
- **확인하지 못한 것.**
  - 항목의 줄 어디에 어떤 모양으로 키가 보이는지. 쪽에 팔레트의 그림이 있지만(`Z:docs/src/command-palette.md:10`) 그림은 근거로 쓰지 않는다(8.1절).
  - 항목에 설명 글이나 아이콘이 보이는지.

### 10.4 실행과 닫기

- Enter로 고른 명령을 실행한다(`Z:docs/src/finding-navigating.md:12`. `Z:docs/src/command-palette.md:12`는 Return이라고 적는다).
- 고르기와 닫기의 키는 10.7절의 "고르기", "닫기" 묶음에 있다. Windows 키맵에서 `enter`는 `menu::Confirm`(설명: 고른 메뉴 항목을 확정한다)이고 `escape`는 `menu::Cancel`(설명: 지금의 메뉴 조작을 취소한다)이다.
- 여는 동작의 이름이 toggle이다(10.1절).
- 닫은 목록을 다시 여는 동작이 있다. `workspace::ReopenLastPicker`는 이 창에서 가장 최근에 닫은 picker를 다시 연다(설명. 키는 10.7절의 "열기" 묶음).
- **확인하지 못한 것.**
  - 열린 팔레트에서 여는 키를 다시 누르면 닫히는지, 팔레트의 바깥을 누르면 닫히는지.
  - 실행한 뒤 포커스가 어디로 가는지.
  - `ctrl-enter`(`menu::SecondaryConfirm`, 설명: 둘째 확정 동작을 한다)가 팔레트에서 하는 일.

### 10.5 팔레트에 나오는 항목의 범위

- 팔레트는 Zed의 동작에 닿는 주된 길이다(`Z:docs/src/command-palette.md:8`).
- 범위를 적은 문장은 쪽마다 조금 다르다. `Z:docs/src/getting-started.md:43`은 "every action", `Z:docs/src/finding-navigating.md:12`는 "almost everything"이라고 적는다. `Z:docs/src/key-bindings.md:162-163`은 Zed의 기능 거의 모두가 동작으로 드러나 있고 팔레트에서 찾으면 대부분을 찾을 수 있다고 적는다.
- `Z:docs/src/key-bindings.md:163`은 동작의 목록이 문서로 없다고도 적는다. 문서 사이트에는 `D:all-actions` 쪽이 따로 있다(8.1절).
- 지금 쓸 수 없는 동작이 숨는 예가 하나 적혀 있다. `editor::FormatSelections`는 쓰는 formatter가 범위 정리를 할 수 있을 때만 보인다(`Z:docs/src/configuring-languages.md:371-372`).
- 개발용 동작(`dev::OpenKeyContextView`)도 팔레트에서 실행한다(`Z:docs/src/key-bindings.md:83`).
- **hbstudio 쪽.** 목록에는 실제로 동작하는 것만 넣는다(ux.md 2.1절, 설계 10장).
- **확인하지 못한 것.**
  - 어떤 동작이 언제 숨는지의 일반 규칙.
  - 인자가 필요한 동작(번호를 받는 `pane::ActivateItem` 같은 것)이 팔레트에 나오는지.

### 10.6 팔레트가 쓰는 picker

팔레트의 목록 부품에 관한 사실만 적는다. 파일 찾기는 16절에, 모달 outline이 있다는 것은 14.1절에 있다. picker 일반의 절은 이 문서에 아직 없다.

- **낱말.** Picker는 UI 위에 뜨는 항목의 목록이다. 항목 하나를 고르고 확정할 수 있고, 고르거나 확정할 때 일어나는 일은 picker마다의 delegate가 정한다(`Z:docs/src/development/glossary.md:80-81`). 위에 뜨는 UI 요소를 Modal이라고 부른다(`:79`).
- **팔레트의 문맥.** 키맵에서 팔레트의 묶음은 문맥 `CommandPalette || (CommandPalette > Picker > Editor)`에 있다(키맵 1297행). 뒤쪽 식은 `CommandPalette` 아래 `Picker` 아래의 `Editor`에 맞는다(8.1절의 문법). 한 줄 입력도 Editor다(`Z:docs/src/development/glossary.md:100`).
- **목록 안의 이동, 고르기, 닫기의 키.** 10.7절의 표에 있다. 세 겹으로 묶여 있다.
  - 문맥 없는 묶음: 다음과 이전, 처음과 끝, 확정, 둘째 확정, 취소, `picker::ConfirmInput`.
  - `Picker || menu`: 위와 아래.
  - `Picker > Editor`: 위와 아래, 취소, `picker::ConfirmCompletion`, `picker::ConfirmInput`.
- **검색 글자와 목록.**
  - 글자를 치면 목록이 걸러진다(10.2절). 순서와 별칭도 10.2절에 있다.
  - `picker::ConfirmInput`의 설명: 고른 항목을 확정하는 대신 검색 칸에 친 글을 글자 그대로 받아 그것으로 어떤 일을 한다.
  - `picker::ConfirmCompletion`의 설명: picker에서 고른 완성을 확정한다.
- **검색 칸의 키는 편집기의 키와 겹친다.** 검색 칸이 `Editor`라서 `Editor` 문맥의 묶음(8.12절)도 함께 켜진다.
  - `up`, `down`, `escape`, `tab`은 `Editor` 문맥에서 캐럿 이동, 취소, 탭 입력이고(키맵 80, 87, 61, 65행) `Picker > Editor` 문맥에서 목록 동작이다(키맵 1256~1259행). 두 문맥은 같은 층(Editor)에 맞고 `Picker > Editor`의 묶음이 뒤에 정의되어 있다. 문서의 규칙(같은 층이면 뒤에 정의된 묶음이 이긴다, 8.1절)을 적용하면 목록 동작이 이긴다(확인 필요: 실행으로 확인하지 않았다).
  - `enter`, `home`, `end`, `pageup`, `pagedown`은 `Picker > Editor`에 묶음이 없다. 이 키들은 문맥 없는 묶음에서 목록 동작이고(키맵 18, 6, 9, 8, 11행), `home`, `end`, `pageup`, `pagedown`은 `Editor` 문맥에서 캐럿 이동이다(키맵 86, 91, 83, 88행). `enter`는 `Editor` 문맥 자체에는 묶음이 없고 `Editor && mode == full`에서 새 줄이다(키맵 132행).
- **확인하지 못한 것.**
  - 검색 칸에서 겹치는 키(`up`, `down`, `escape`, `tab`, `enter`, `home`, `end`, `pageup`, `pagedown`)가 실제로 어느 동작이 되는지.
  - 목록의 끝에서 다음으로 가면 처음으로 도는지.
  - 글자를 쳐서 목록이 바뀔 때 선택이 어디에 놓이는지.
  - `tab`(`picker::ConfirmCompletion`), `alt-enter`와 `ctrl-alt-enter`(`picker::ConfirmInput`), `shift-alt-enter`(`menu::Restart`, 설명: 메뉴를 처음부터 다시 시작한다)가 팔레트에서 하는 일.

### 10.7 Windows 기본 키

`Z:assets/keymaps/default-windows.json`에서 읽었다. 읽는 법은 8.1절과 8.12절에 있다. 이 표는 팔레트를 여는 키와, 팔레트가 쓰는 목록 동작(`menu::…`, `picker::…`)의 묶음을 싣는다.

| 묶음(절) | 동작 | 키 | 문맥 | 줄 |
|---|---|---|---|---|
| 열기(10.1) | `command_palette::Toggle` | `ctrl-shift-p`, `f1` | `Workspace` | 697, 696 |
| 열기(10.1) | `workspace::ReopenLastPicker` | `ctrl-k ctrl-p` | `Workspace` | 686 |
| 목록 안의 이동(10.6) | `menu::SelectNext` | `down`, `ctrl-n`, `tab` | 없음 | 14, 12, 13 |
| 목록 안의 이동(10.6) | `menu::SelectPrevious` | `up`, `ctrl-p`, `shift-tab` | 없음 | 17, 15, 16 |
| 목록 안의 이동(10.6) | `menu::SelectFirst` | `home`, `pageup`, `shift-pageup` | 없음 | 6, 8, 7 |
| 목록 안의 이동(10.6) | `menu::SelectLast` | `end`, `pagedown`, `shift-pagedown` | 없음 | 9, 11, 10 |
| 목록 안의 이동(10.6) | `menu::SelectNext` | `down` | `Picker \|\| menu` | 47 |
| 목록 안의 이동(10.6) | `menu::SelectPrevious` | `up` | `Picker \|\| menu` | 46 |
| 목록 안의 이동(10.6) | `menu::SelectNext` | `down` | `Picker > Editor` | 1258 |
| 목록 안의 이동(10.6) | `menu::SelectPrevious` | `up` | `Picker > Editor` | 1257 |
| 고르기(10.4) | `menu::Confirm` | `enter` | 없음 | 18 |
| 고르기(10.4) | `menu::SecondaryConfirm` | `ctrl-enter` | 없음 | 19 |
| 고르기(10.4) | `picker::ConfirmInput`, 인자 `secondary: false` | `alt-enter` | 없음 | 23 |
| 고르기(10.4) | `picker::ConfirmInput`, 인자 `secondary: true` | `ctrl-alt-enter` | 없음 | 24 |
| 고르기(10.4) | `picker::ConfirmInput`, 인자 `secondary: false` | `alt-enter` | `Picker > Editor` | 1260 |
| 고르기(10.4) | `picker::ConfirmCompletion` | `tab` | `Picker > Editor` | 1259 |
| 닫기(10.4) | `menu::Cancel` | `escape`, `ctrl-c` | 없음 | 21, 20 |
| 닫기(10.4) | `menu::Cancel` | `escape` | `Picker > Editor` | 1256 |
| 그 밖(10.6) | `menu::Restart` | `shift-alt-enter` | 없음 | 22 |
| 그 밖(10.2) | `command_palette::RemoveSelected` | `shift-backspace` | `CommandPalette \|\| (CommandPalette > Picker > Editor)` | 1300 |

- **같은 키의 다른 묶음.**
  - 문맥 없는 목록 동작의 키는 `Editor` 문맥의 편집 키와 겹친다(8.12절, 10.6절).
  - `ctrl-n`과 `ctrl-p`는 문맥 없는 묶음에서 다음과 이전이고, `Workspace` 문맥에서 `workspace::NewFile`과 `file_finder::Toggle`이다(9.9절).
  - `ctrl-c`는 문맥 없는 묶음에서 `menu::Cancel`이고 `Editor` 문맥에서 `editor::Copy`다(8.12절).
- **이 표에 없는 묶음.** 문맥 `menu`의 `menu::SelectChild`, `menu::SelectParent`(키맵 53~54행)와 다른 picker의 묶음(파일 찾기, 최근 프로젝트, 가지 고르기 등)은 싣지 않았다. picker의 미리보기와 동작 메뉴의 묶음은 열지 않은 다른 키맵 파일에 있다(8.1절).

## 11. ux.md와의 대응

ux.md 4절의 "최소 기능" 표에서 위젯의 몫인 묶음 여섯과, 2.1절의 문서 탭 줄과 명령 팔레트 줄이 이 문서의 어느 항목에 기대는지다. "근거 없음" 칸은 고정 커밋의 키맵과 문서, 문서 사이트에서 찾지 못한 것이다. 그 항목은 ux.md가 정하거나 소유자 확인으로 넘어간다(6.1절).

| ux.md의 줄 | 기능 | 근거인 절과 항목 | 근거 없음 |
|---|---|---|---|
| 4절 캐럿과 선택 | 자유 캐럿 | 8.2절의 이동 동작, 낱말의 경계, 지우기, 캐럿의 모양. 키는 8.12절의 "캐럿 이동", "지우기" 묶음 | `editor::LineUp`과 `editor::MoveUp`의 차이 |
| 4절 캐럿과 선택 | 여러 줄 선택 | 8.2절의 선택 동작, 마우스, 선택의 모양. 키는 8.12절의 "선택" 묶음 | 세 번 누르기와 Shift+누르기. `editor::Cancel`이 취소하는 것 |
| 4절 줄 편집 | 블록 들여쓰기와 내어쓰기 | 8.3절의 동작 표와 설정 표. 키는 8.12절의 "들여쓰기" 묶음 | `editor::Tab`이 들여쓰기가 되는 조건 |
| 4절 줄 편집 | 주석 켜고 끄기 | 8.4절: 동작, 선택이 없을 때의 대상(문서의 글), 글머리. 키는 8.12절의 "주석" 묶음 | 섞인 선택의 결과. 글머리를 넣는 칸. 빈 줄과 캐럿 |
| 4절 줄 편집 | 줄 옮기기와 복제 | 8.5절. 키는 8.12절의 "줄" 묶음 | 여러 줄 선택에서의 동작 |
| 4절 클립보드 | 잘라내기, 복사, 붙여넣기(여러 줄 포함) | 8.6절. 키는 8.12절의 "클립보드" 묶음 | 선택이 없을 때의 잘라내기와 복사. 여러 줄 붙여넣기의 자리 규칙 |
| 4절 찾기 | 찾기와 바꾸기 | 8.7절의 동작 표, 문맥, 기본 옵션. 키는 8.12절의 "찾기" 묶음 | 막대의 배치, 일치 개수의 표시, 일치가 없을 때. 모두 바꾸기의 되돌리기 묶음. 칠 때마다 찾는지 |
| 4절 이력 | 되돌리기 | 8.8절. 키는 8.12절의 "이력" 묶음 | 되돌리기 한 번의 범위. 저장하거나 다시 연 뒤의 이력. 이력의 상한 |
| 4절 입력 | IME 조합 | 근거 없음. Zed 문서에 IME 조합의 설명이 없다(8.11절). gpui 쪽 근거는 `hbs_ui.md`에 있다 | 전부 |
| 2.1절 문서 탭과 가운데 영역 | 탭 | 9.1절, 9.2절, 9.3절, 9.5절, 9.6절, 9.8절. 키는 9.9절의 "열기", "닫기", "전환", "순서, 고정, 다시 열기" 묶음 | 새 탭이 들어가는 자리. 같은 pane 안에서 끌기. 탭의 치수와 넘침 |
| 2.1절 문서 탭과 가운데 영역 | 저장 안 된 표시 | 근거 없음(9.4절). 문서가 적은 것은 낱말 "dirty"(9.1절)와 탭 제목의 다른 표시 둘(기울임꼴, 취소선)뿐이다 | 전부 |
| 2.1절 문서 탭과 가운데 영역 | 닫기 확인 | 9.4절: 확인 창이 있다는 것, 기본이 시스템 대화상자라는 것, 앱을 닫을 때는 기본으로 묻지 않는다는 것 | 탭 하나를 닫을 때 뜨는지. 선택지의 문구, 순서, 기본 단추. 여러 탭을 닫을 때 |
| 2.1절 문서 탭과 가운데 영역 | pane | 9.1절, 9.7절. 키는 9.9절의 "pane" 묶음 | 없음 |
| 2.1절 명령 팔레트, 파일 찾기 | command palette | 10.1절~10.6절. 키는 10.7절 | 맞추는 규칙. 항목의 줄에서 키가 보이는 자리. 검색 칸에서 겹치는 키가 실제로 도는 동작. 동작이 숨는 일반 규칙 |

- 모든 줄에 걸리는 "근거 없음"이 둘 있다: 묶음에 붙은 인자의 뜻(8.12절)과, 같은 키가 여러 묶음에 있을 때 실제로 도는 동작(8.1절).
- 같은 줄의 파일 찾기(file finder)는 16절에 있고 그 대응은 18절에 있다. 여는 키는 9.9절의 표에도 있다.
- ux.md 4절의 "언어 도움" 묶음(완성, 줄 안 진단과 빠른 수정, outline)은 위젯의 몫이 아니다. 그 근거는 12~14절에 있고 대응은 18절에 있다.
- 8.9절과 8.10절(gutter, 현재 줄 강조, 스크롤, soft wrap)은 4절의 표에 줄이 없다. ux.md 9절의 "토큰 대응" 표에서 문서 편집기 줄과 스크롤바 줄, 7.1절의 gutter 줄이 기대는 Zed 쪽 사실이다.
- ux.md 7.1절의 Ctrl-Shift-P(명령 팔레트)와 Ctrl-P(파일 찾기)의 근거는 10.7절과 9.9절의 표다.

## 12. 완성 기준

### 12.1 근거와 읽는 법

12~17절은 2단계의 G 차선이 완성, 편집기 안의 진단, outline, 탐색(프로젝트 패널의 트리), 파일 찾기, 세션 복원과 경로 창을 만들기 전에 더한 절이다(ux.md 0절과 12절). Zed가 하는 것만 적는다. hbstudio가 어떻게 하는지는 ux.md, 설계 10장, 2단계의 계약이 정한다. 18절은 이 절들이 2단계 G 차선의 열린 결정과 ux.md의 어느 줄의 근거인지를 적는다. 이 절의 읽는 법은 13~18절에도 그대로다.

- **근거는 Zed 문서 사이트뿐이다.** 2026-11-20에 https://zed.dev/docs/ 의 쪽을 읽었다.
  - 쪽마다 사이트가 주는 Markdown 판(`https://zed.dev/docs/이름.md`)을 읽고, 키의 표시는 같은 쪽의 HTML 판과 견줬다. 출처 `D:이름`은 0절과 같이 `https://zed.dev/docs/이름`이다. 괄호 안은 그 쪽의 절 제목이다.
  - 문서가 키나 설정을 적었을 법한 곳을 놓치지 않으려고, 사이트의 색인 `https://zed.dev/docs/llms.txt`가 나열한 190쪽의 Markdown 판을 모두 내려받아 동작 이름, 설정 이름, 키로 찾았다.
  - 사이트는 어느 판의 문서인지 적지 않는다. 8~11절과 달리 고정 커밋의 자료(문서와 키맵)는 열지 않았다. 그래서 12~17절의 사실이 v1.28.1과 같은지는 확인하지 못했다. 8.1절의 비교에서 사이트는 고정 커밋과 다른 판이었다(예: `file_finder.prefill_query_from_selection`의 기본값).
- **기본값.** 설정의 기본값은 `D:reference/all-settings`에서 읽었다. `D:visual-customization`의 설정 덩어리는 예시이고 기본값과 다른 곳이 있다(2.8절). 둘이 다르면 all-settings의 값을 적고 다른 것을 함께 적는다.
- **동작 이름.** 키맵 이름(`editor::ShowCompletions`)으로 적는다. 문서의 글은 동작을 팔레트에 보이는 이름(`editor: show completions`)으로 적는 곳이 많다. 두 이름은 `D:all-actions`가 짝지어 적는다. 문서의 글이 동작 이름 없이 키만 적은 곳은 그 키가 하는 일만 적고 동작 이름을 짐작해 넣지 않는다. "설명"은 `D:all-actions`의 한 줄 설명을 뜻만 옮긴 것이다.
- **Windows 기본 키 표.** 12~17절마다 하나다(12.6절, 13.7절, 14.5절, 15.5절, 16.6절, 17.4절). 칸은 묶음(절), 동작, 키, 문맥, 출처다. 8.12절, 9.9절, 10.7절의 표와 칸 하나가 다르다. "줄" 대신 "출처"다. 키맵을 열지 않아 키맵의 줄을 적을 수 없기 때문이다.
  - 키 칸의 값마다 출처 칸에 아래 표시 가운데 하나를 단다.

    | 표시 | 뜻 |
    |---|---|
    | [키맵] | 이 문서의 8~10절이 고정 커밋의 Windows 기본 키맵에서 읽어 이미 적은 묶음이다. 그 절과 그 절이 적은 키맵의 줄을 적는다. 이번에 키맵을 다시 열지 않았다 |
    | [W] | 문서의 글이 Windows를 이름으로 적은 키다("on Windows/Linux", 표의 "Linux/Windows" 열 같은 것) |
    | [사이트 표기] | 문서 사이트가 키 자리(`<kbd>`)에 macOS가 아닌 독자에게 보이는 값이다. 사이트의 스크립트는 그 값을 Linux 키라고 부른다(8.1절. 2026-11-20에 다시 읽은 https://zed.dev/docs/theme/plugins.js 도 같다) |
    | [OS 없음] | 문서의 글이 OS를 적지 않고 적은 키다. `cmd-.`/`ctrl-.`처럼 macOS 키와 나란히 적은 둘째 키도 이것이다 |

  - [W], [사이트 표기], [OS 없음]의 키가 Windows 키맵의 키와 같은지는 확인하지 못했다. 8~10절에서는 사이트의 둘째 값이 키맵과 다른 동작이 넷 있었다(8.1절). [W]는 문서의 글이 Windows의 키라고 적은 것이고, [사이트 표기]와 [OS 없음]은 Windows의 키라고 적힌 것이 아니다.
  - 문서의 글이 macOS의 키만 적은 것(`cmd-shift-b` 같은 것)은 표에 넣지 않는다. 글에 [macOS]를 달아 적는다.
  - 문서에 키가 없는 동작도 표에 넣고 키 칸에 "확인하지 못함"이라고 적는다. 문서 사이트에서 그 키를 찾지 못했다는 뜻이고, Zed에서 그 동작에 묶음이 없다는 뜻이 아니다.
  - 문맥은 [키맵] 줄만 안다. 그 밖의 줄의 문맥 칸은 "확인하지 못함"이다. 문맥 "없음"은 9.9절처럼 문맥 없이 정의된 묶음이다.
  - 문서의 글이 `Ctrl+Shift+O`처럼 적은 키는 이 문서의 표기(`ctrl-shift-o`)로 옮겨 적었다.
- **문맥과 우선순위.** 8.1절의 "문맥 읽는 법"이 그대로다. 사이트의 같은 쪽(`D:key-bindings`의 Contexts, Precedence)도 같은 규칙을 적는다.
- **열지 않은 것.** 고정 커밋의 체크아웃(문서, 키맵, 소스). `D:key-bindings`가 링크를 건 GitHub의 키맵 파일. 문서가 싣는 그림과 영상. Zed를 실행해 보지 않았다.
- **확인한 방법.** 쓴 뒤에 12~17절에 적은 동작 이름, 설정 이름과 기본값, 키, 인용한 글을 내려받은 Markdown 판과 다시 대조했다. [키맵] 줄은 그 줄이 가리키는 8.6절, 8.8절, 8.12절, 9.2절, 9.5절, 9.9절의 글과 다시 대조했다. 6.2절의 검증(별도 검증 에이전트)은 거치지 않았다.
- **"확인하지 못함".** 8.1절과 같다. 문서 사이트 어디에서도 찾지 못한 것이다. 사실로 쓰지 않는다. 절마다 끝의 "확인하지 못한 것" 항목에 모았고, 같은 것이 6.1절의 표에 있다.

### 12.2 완성의 원천

- Zed의 완성은 둘이다. 언어 서버(LSP)가 주는 코드 완성과, Zed의 Zeta 모델이나 외부 공급자가 주는 편집 예측이다(`D:completions`).
- 코드 완성은 맞는 언어 서버가 있을 때 지금 파일의 변수, 함수, 그 밖의 심볼 이름을 준다(`D:completions`의 Language Server Code Completions). 언어 서버는 의미에 기대는 기능(코드 완성, 진단, 정의로 가기, 리팩터링)을 맡는다(`D:configuring-languages`).
- **낱말 완성.** `completions.words`의 기본값은 `fallback`이다. 언어 서버의 답이 오류이거나 시간을 넘길 때만 문서의 낱말로 완성한다. `enabled`는 언어 서버 완성과 늘 함께, `disabled`는 낱말 완성을 하지 않는다. `disabled`여도 따로 있는 동작으로는 부를 수 있다고 적는다(`D:reference/all-settings`의 Completions). 그 글은 동작 이름을 적지 않는다. `D:all-actions`에는 `editor::ShowWordCompletions`(설명: 낱말 완성을 보인다)가 있다.
- **언어 서버를 묻는 방식.** `completions.lsp`는 true(언어 서버 완성을 받는다), `completions.lsp_fetch_timeout_ms`는 0(서버마다의 답을 끝없이 기다린다)이다.
- **스니펫.** 스니펫도 완성 목록에 든다. `snippet_sort_order`의 기본값 `inline`은 스니펫을 다른 항목과 따로 우대하지 않는다. `top`은 목록의 위에, `bottom`은 아래에 두고, `none`은 목록에 넣지 않는다(`D:reference/all-settings`의 Snippet Sort Order).
- **편집 예측.** 기본 방식 `eager`에서는 언어 서버 완성과 부딪치지 않는 동안 예측을 줄 안에 보인다. `subtle`에서는 수식키(기본 `alt`)를 누르고 있는 동안만 보인다(`D:ai/edit-prediction`의 Switching Modes). 받는 키는 12.5절에 있다.

### 12.3 무엇이 메뉴를 띄우는가

- **칠 때.** `show_completions_on_input`의 기본값은 true다. 칠 때 완성을 보인다(`D:reference/all-settings`의 Show Completions On Input). false로 하면 칠 때 뜨지 않는다(`D:completions`).
- **손으로.** `editor::ShowCompletions`(설명: 커서 자리에 코드 완성 제안을 보인다). 문서의 글은 `ctrl-space`나 명령 팔레트의 그 동작으로 부른다고 적는다 [OS 없음]. 같은 글이 macOS에서 `ctrl-space`를 쓰려면 시스템의 단축키를 꺼야 한다고 덧붙인다(`D:completions`). `D:configuring-languages`의 Code Completion도 `editor: show completions` 명령으로 손으로 부른다고 적는다.
- **낱말 완성의 길이.** `completions.words_min_length`(기본 3)는 낱말 완성이 저절로 뜨는 데 필요한 글자 수다. 그보다 짧아도 편집기 명령으로는 부를 수 있다(`D:reference/all-settings`의 Min Words Query Length).
- VS Code 이전 안내의 설정 표는 VS Code의 `editor.suggestOnTriggerCharacters`를 Zed의 `show_completions_on_input`에 맞세운다(`D:migrate/vs-code`).
- **확인하지 못한 것.**
  - 칠 때 어느 글자가 메뉴를 띄우는지. 문서는 "칠 때"라고만 적는다.
  - 메뉴가 뜬 뒤 더 치면 목록을 거르는지 언어 서버에 다시 묻는지. 목록의 차례.

### 12.4 메뉴와 옆의 설명

- **메뉴의 설정.** `D:reference/all-settings`의 Completion Menu.

  | 설정 | 기본값 | 뜻 |
  |---|---|---|
  | `completion_menu_scrollbar` | `never` | 메뉴의 스크롤바. 다른 값은 `auto`, `system`, `always`다 |
  | `completion_detail_alignment` | `left` | 항목의 세부를 놓는 쪽. 다른 값은 `right`다 |
  | `completion_menu_item_kind` | `off` | `symbol`이면 항목의 종류를 구문 색의 한 글자 배지로 보인다 |

- **옆의 설명.** `show_completion_documentation`의 기본값은 true다. 메뉴 항목의 설명을 메뉴 안과 옆에 보인다(`D:reference/all-settings`의 Show Completion Documentation. 원문은 "inline and alongside").
- **메뉴 안의 이동.** `editor::ContextMenuNext`, `editor::ContextMenuPrevious`, `editor::ContextMenuFirst`, `editor::ContextMenuLast`(설명: 문맥 메뉴의 다음, 이전, 처음, 끝 항목으로 간다). 키는 12.6절의 "메뉴 안의 이동" 묶음에 있다. 그 묶음의 문맥 식에는 `showing_code_actions`와 `showing_completions`가 함께 든다. 코드 동작은 13.5절에 있다.
- **문맥 속성.** `showing_completions`, `showing_code_actions`, `edit_prediction` 같은 문맥 속성이 참인 때는 문서가 적지 않는다. 이 문서는 속성의 이름에서 뜻을 읽지 않는다(8.7절의 `in_replace`와 같다). 문서의 글이 적는 것은 완성 메뉴가 열려 있으면 `tab`이 언어 서버 완성을 받는다는 것까지다(12.5절).
- **서명 도움.** 괄호 안에서 함수의 서명을 보이는 것(`auto_signature_help`)과 완성이나 괄호 짝을 넣은 뒤 서명을 보이는 것(`show_signature_help_after_edits`)은 둘 다 기본으로 꺼져 있다(`D:reference/all-settings`의 Auto Signature Help). `D:all-actions`에는 `editor::ShowSignatureHelp`(설명: 지금 함수의 서명 도움을 보인다)가 있다. 서명 도움은 22절이 고정 커밋의 문서와 키맵으로 넓혔다.
- **확인하지 못한 것.**
  - 메뉴의 자리(커서의 아래인지 위인지), 크기, 한 번에 보이는 항목 수, 항목 줄의 구성.
  - 옆 설명의 자리와 크기. 설명이 "안"에 보일 때와 "옆"에 보일 때의 갈림.
  - 메뉴의 끝에서 다음으로 가면 처음으로 도는지.

### 12.5 받기와 닫기

- **받기.** 문서의 글은 `tab`이나 `enter`로 제안을 받는다고 적는다 [사이트 표기](`D:configuring-languages`의 Code Completion).
- **키맵의 묶음.** 8.12절이 키맵에서 읽은 묶음으로는 `enter`가 `editor::ConfirmCompletion`(설명: 고른 완성 제안을 확정해 받는다)이고 `tab`이 `editor::ComposeCompletion`(설명: 여러 완성 제안을 하나의 완성으로 합친다)이다. 둘 다 문맥 `Editor && showing_completions`다. `tab`의 동작 설명은 문서의 글("받는다")과 다르게 읽힌다. 그 동작이 실제로 무엇을 하는지는 확인하지 못했다.
- **바꾸는 범위.** `completions.lsp_insert_mode`의 기본값은 `replace_suffix`다. 커서 뒤의 글이 완성의 꼬리이면 `replace`처럼 커서의 앞뒤를 바꾸고, 아니면 `insert`처럼 커서 앞만 바꾼다. `insert`, `replace`, `replace_subsequence`도 있다(`D:reference/all-settings`의 LSP Insert Mode). `D:all-actions`에는 `editor::ConfirmCompletionInsert`(설명: 커서 자리에 넣어 완성을 확정한다)와 `editor::ConfirmCompletionReplace`(설명: 있는 글을 바꿔 완성을 확정한다)도 있다.
- **편집 예측과 `tab`.** `eager` 방식에서는 `tab`도 편집 예측을 받는다. 다만 완성 메뉴가 열려 있으면 `tab`은 언어 서버 완성을 받는다. 예측을 두고 `tab`으로 공백을 넣으려면 먼저 `escape`[사이트 표기]로 예측을 버린다(`D:ai/edit-prediction`의 Default Key Bindings). 편집 예측은 모든 플랫폼에서 `alt-tab`으로 받고, Linux와 Windows에서는 `alt-tab`을 시스템이 창 전환에 쓰는 일이 많아 `alt-l`도 기본으로 묶여 있다 [W](같은 절).
- **닫기.** 문서에 없다. `escape`는 문맥 `Editor`에서 `editor::Cancel`(설명: 지금 하던 일을 취소한다)이다(8.12절). 그 동작이 완성 메뉴를 닫는지는 확인하지 못했다(8.2절).
- **확인하지 못한 것.**
  - 완성 메뉴를 닫는 키와 누르기. 메뉴 밖을 누르면 닫히는지.
  - 메뉴가 열린 채 다른 글자를 치면 받는지, 닫는지, 거르기만 하는지.
  - 받은 뒤 캐럿의 자리. 받기가 되돌리기 한 번으로 묶이는지.
  - `editor::ComposeCompletion`이 하는 일.
  - 문맥 속성 `showing_completions`, `showing_code_actions`, `edit_prediction`이 참인 때.

### 12.6 Windows 기본 키

읽는 법은 12.1절에 있다. 이 표는 12.2~12.5절이 다루는 동작만 싣는다.

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 띄우기(12.3) | `editor::ShowCompletions` | `ctrl-space` | 확인하지 못함 | D:completions(Language Server Code Completions) [OS 없음] |
| 띄우기(12.2) | `editor::ShowWordCompletions` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |
| 메뉴 안의 이동(12.4) | `editor::ContextMenuPrevious` | `up` | `Editor && (showing_code_actions \|\| showing_completions)` | 8.12절, 키맵 894행 [키맵] |
| 메뉴 안의 이동(12.4) | `editor::ContextMenuNext` | `down` | `Editor && (showing_code_actions \|\| showing_completions)` | 8.12절, 키맵 896행 [키맵] |
| 메뉴 안의 이동(12.4) | `editor::ContextMenuFirst` | `pageup` | `Editor && (showing_code_actions \|\| showing_completions)` | 8.12절, 키맵 897행 [키맵] |
| 메뉴 안의 이동(12.4) | `editor::ContextMenuLast` | `pagedown` | `Editor && (showing_code_actions \|\| showing_completions)` | 8.12절, 키맵 898행 [키맵] |
| 받기(12.5) | `editor::ConfirmCompletion` | `enter` | `Editor && showing_completions` | 8.12절, 키맵 842행 [키맵] |
| 받기(12.5) | `editor::ComposeCompletion` | `tab` | `Editor && showing_completions` | 8.12절, 키맵 844행 [키맵] |
| 받기(12.5) | 제안 받기(그 글은 동작 이름을 적지 않는다) | `tab`, `enter` | 확인하지 못함 | D:configuring-languages(Code Completion) [사이트 표기] |
| 받기(12.5) | `editor::ConfirmCompletionInsert` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |
| 받기(12.5) | `editor::ConfirmCompletionReplace` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |
| 닫기(12.5) | 완성 메뉴 닫기 | 확인하지 못함 | 확인하지 못함 | 문서에 없다 |
| 편집 예측(12.5) | `editor::AcceptEditPrediction` | `tab` | `Editor && edit_prediction && edit_prediction_mode == eager && !showing_completions` | 8.12절, 키맵 879행 [키맵] |
| 편집 예측(12.5) | `editor::AcceptEditPrediction` | `alt-tab`, `alt-l` | 확인하지 못함 | D:ai/edit-prediction(Default Key Bindings) [W]. 동작 이름은 같은 쪽의 키맵 예시가 적는다 |

- **같은 키의 다른 묶음.** `up`, `down`, `pageup`, `pagedown`, `enter`, `tab`은 문맥 `Editor`나 `Editor && mode == full`에서 캐럿 이동, 새 줄, 들여쓰기에도 묶여 있다(8.12절). `escape`는 `Editor`에서 `editor::Cancel`이다. 어느 것이 도는지는 8.1절의 규칙을 따른다.
- `D:ai/edit-prediction`은 편집 예측의 문맥 이름 `edit_prediction_conflict`가 `edit_prediction && (showing_completions || in_leading_whitespace)`로 바뀌었다고 적는다(Cleaning Up Older Keymap Entries). 위 [키맵] 줄의 문맥과 다르다. 사이트가 고정 커밋과 다른 판이라는 표시로 읽을 수 있지만 확인하지 못했다.

## 13. 편집기 안의 진단 기준

근거, 출처 표기, 키의 표시는 12.1절과 같다.

### 13.1 원천과 심각도

- Zed는 진단을 언어 서버에서 받는다. LSP의 push 방식과 pull 방식을 둘 다 쓴다(`D:diagnostics`). pull 요청은 `diagnostics.lsp_pull_diagnostics.enabled` true, `debounce_ms` 50이다(`D:reference/all-settings`의 LSP Pull Diagnostics).
- 언어 서버가 주는 진단의 종류로 문서는 오류, 경고, 힌트를 든다(`D:configuring-languages`의 Diagnostics).
- **심각도로 거르기.** `diagnostics_max_severity`가 편집기에 보일 진단의 심각도를 정한다. 값은 `off`, `error`, `warning`, `info`, `hint`와 모든 진단이다. 모든 진단을 뜻하는 기본값을 `D:diagnostics`와 `D:visual-customization`은 `null`로 적고, `D:reference/all-settings`의 Diagnostics Max Severity는 `all`로 적는다. 뜻은 같다.
- **확인하지 못한 것.** 심각도마다 쓰는 테마 토큰. 2.4절은 상태 색 `error`, `warning`, `info`, `hint`가 있다는 것까지만 안다.

### 13.2 밑줄과 스크롤바

- 기본으로 모든 진단을 편집기에서는 밑줄 친 글로, 스크롤바에서는 표시로 보인다(`D:diagnostics`의 Regular diagnostics).
- 스크롤바의 표시는 `scrollbar.diagnostics`(기본 `all`)가 정한다. 값은 `none`, `error`, `warning`, `information`, `all`이다. 표시는 진단이 있는 줄의 자리에 놓이는 색 표시다(`D:reference/all-settings`의 Scrollbar의 Diagnostics). 8.10절의 표와 같다.
- **확인하지 못한 것.** 밑줄의 모양(물결인지 곧은 선인지), 굵기, 색 토큰. 여러 줄에 걸친 진단, 겹친 진단, 범위가 빈 진단을 그리는 방식.

### 13.3 떠 있는 창과 다음·이전 진단

- **포인터.** 진단 위에 포인터를 올리면 진단 메시지 전체를 그린 툴팁이 뜬다(`D:diagnostics`).
  - 포인터 창의 설정(`D:reference/all-settings`): `hover_popover_enabled` true, `hover_popover_delay` 300(ms), `hover_popover_sticky` true(포인터를 창 쪽으로 옮기면 창이 남아 안의 것을 다룰 수 있다), `hover_popover_hiding_delay` 300(ms). 2.7절의 두 지연과 같은 값이다.
- **키보드.** `editor::GoToDiagnostic`과 `editor::GoToPreviousDiagnostic`으로 편집기 안의 진단 사이를 옮길 수 있고, 그때 활성인 진단을 떠 있는 창으로 보인다(`D:diagnostics`).
  - 설명: 커서 아래에 진단이 있고 진단이 아직 활성이 아니면 그 진단을 펼친다. 아니면 파일의 다음(이전) 진단으로 간다(`D:all-actions`).
  - 문서는 이 두 동작의 키를 적지 않는다(13.7절).
- `editor::Hover`(설명: 커서의 심볼에 대한 포인터 정보를 보인다)는 커서 아래 심볼의 정보를 보이는 명령이다(`D:configuring-languages`의 Hover Information). 그 창에 진단이 드는지는 문서에 없다.
- **확인하지 못한 것.**
  - 다음 진단과 이전 진단의 키. 파일의 끝에서 처음으로 도는지.
  - 떠 있는 창의 자리, 크기, 닫는 키. 툴팁과 떠 있는 창의 구성.

### 13.4 줄 끝의 글 (error lens)

- 진단을 코드의 오른쪽에 글로 보이는 기능이 있다. 문서는 그것을 "Inline diagnostics (Error lens)"라고 부른다. 기본으로 꺼져 있다(`diagnostics.inline.enabled` false). 편집기 메뉴에서 잠시 켜거나 끄고, 설정으로 늘 켠다(`D:diagnostics`의 Inline diagnostics (Error lens)).
- 그 글은 켜고 끄는 동작의 이름을 적지 않는다. `D:all-actions`에는 `editor::ToggleInlineDiagnostics`(설명: 줄 안 진단 표시를 켜고 끈다)가 있다.
- 설정(`D:reference/all-settings`의 Inline Diagnostics).

  | 설정(`diagnostics.inline` 아래) | 기본값 | 뜻 |
  |---|---|---|
  | `enabled` | false | 켜고 끄기 |
  | `update_debounce_ms` | 150 | 마지막 진단 갱신 뒤 이만큼 기다려 갱신한다 |
  | `padding` | 4 | 줄 끝과 진단 글 사이 |
  | `min_column` | 0 | 진단 글을 이 칸에 맞춰 놓는다 |
  | `max_severity` | null | `diagnostics_max_severity`와 같은 값으로 거른다 |

- **확인하지 못한 것.** 한 줄에 진단이 여럿일 때 보이는 것. 긴 메시지와 줄바꿈이 든 메시지를 줄이는 방식.

### 13.5 코드 동작 (빠른 수정)

- 코드 동작은 빠른 수정과 리팩터링 선택지를 준다. `editor: toggle code actions` 명령으로 열거나, 쓸 수 있는 동작이 있을 때 커서 옆에 나타나는 전구 아이콘을 눌러 연다(`D:configuring-languages`의 Code Actions). 그 동작은 `editor::ToggleCodeActions`다(설명: 커서 자리에서 쓸 수 있는 코드 동작의 표시를 켜고 끈다).
- **키.** 작업(tasks) 쪽이 코드 동작을 `editor: toggle code actions` 명령이나 `cmd-.`/`ctrl-.` 단축키로 부른다고 적는다 [OS 없음](`D:tasks`의 Keybindings to run tasks bound to runnables). 같은 글은 실행할 수 있는 작업이 목록의 첫 항목이고, 그 줄에 다른 코드 동작이 없으면 작업이 바로 돈다고 적는다.
- **단추.** `inline_code_actions`의 기본값은 true다. 버퍼 줄의 처음에 코드 동작 단추를 보인다(`D:reference/all-settings`의 Show Inline Code Actions). 편집기 도구 막대의 코드 동작 단추(`toolbar.code_actions`)는 기본으로 꺼져 있다(`D:reference/all-settings`의 Editor Toolbar).
- **확정.** `editor::ConfirmCodeAction`(설명: 고른 코드 동작을 확정해 적용한다). 키는 13.7절에 있다. 메뉴 안의 이동은 완성 메뉴와 같은 묶음이다(12.6절).
- **확인하지 못한 것.**
  - 코드 동작 메뉴의 자리와 항목의 모양. 메뉴를 닫는 키.
  - 진단과 코드 동작의 연결. 진단 위에서 열면 그 진단의 수정만 나오는지.
  - 적용이 되돌리기 한 번으로 묶이는지.

### 13.6 다른 자리의 진단

- **프로젝트 패널.** `project_panel.show_diagnostics`의 기본값은 `all`이다. 파일과 폴더의 아이콘에 오류와 경고 표시를 붙이고, 깊은 파일의 표시는 조상 폴더에도 올라간다. `errors`는 오류만 보이고 `off`는 끈다. `project_panel.diagnostic_badges`(기본 false)를 켜면 오류와 경고의 개수를 이름 옆에 보인다(`D:project-panel`의 Diagnostics, `D:diagnostics`).
- **탭.** `tabs.show_diagnostics`의 기본값은 `off`다(9.4절. `D:diagnostics`의 Editor tabs).
- **프로젝트 진단 보기.** `diagnostics::Deploy`(설명: 프로젝트 진단 보기를 연다). 언어 서버가 있으면 프로젝트 전체의 오류를 보인다. 상태 표시줄의 아이콘이나 그 명령으로 연다. 문서의 글은 그 키를 Windows/Linux에서 `ctrl-shift-m`이라고 적는다 [W](`D:multibuffers`의 Diagnostics). 결과는 multibuffer다.
  - 설정(`D:reference/all-settings`의 Diagnostics): `diagnostics.button` true(상태 표시줄의 단추), `diagnostics.include_warnings` true(경고를 기본으로 보인다).
  - 다른 동작: `diagnostics::DeployCurrentFile`(지금 파일의 진단 보기), `diagnostics::ToggleWarnings`(경고 표시를 켜고 끈다), `editor::ToggleDiagnostics`(설명: 진단 패널을 켜고 끈다).
  - 이 보기는 19절이 고정 커밋의 문서와 키맵으로 넓혔다. 키맵에서 `ctrl-shift-m`은 문맥 `Workspace`의 `diagnostics::Deploy`다(19.5절).
- outline 패널은 프로젝트 진단 multibuffer의 요약을 보인다(14.2절).

### 13.7 Windows 기본 키

읽는 법은 12.1절에 있다. 이 표는 13.3~13.6절이 다루는 동작만 싣는다.

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 다음과 이전(13.3) | `editor::GoToDiagnostic` | 확인하지 못함 | 확인하지 못함 | D:diagnostics는 동작 이름만 적는다 |
| 다음과 이전(13.3) | `editor::GoToPreviousDiagnostic` | 확인하지 못함 | 확인하지 못함 | D:diagnostics는 동작 이름만 적는다 |
| 떠 있는 창(13.3) | `editor::Hover` | 확인하지 못함 | 확인하지 못함 | D:configuring-languages(Hover Information)는 명령 이름만 적는다 |
| 줄 끝의 글(13.4) | `editor::ToggleInlineDiagnostics` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |
| 코드 동작(13.5) | `editor::ToggleCodeActions` | `ctrl-.` | 확인하지 못함 | D:tasks(Keybindings to run tasks bound to runnables) [OS 없음] |
| 코드 동작(13.5) | `editor::ConfirmCodeAction` | `enter` | `Editor && showing_code_actions` | 8.12절, 키맵 886행 [키맵] |
| 프로젝트 진단(13.6) | `diagnostics::Deploy` | `ctrl-shift-m` | 확인하지 못함 | D:multibuffers(Diagnostics) [W] |
| 프로젝트 진단(13.6) | `diagnostics::DeployCurrentFile` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |

- 코드 동작 메뉴 안의 이동은 12.6절의 "메뉴 안의 이동" 묶음이다. 그 문맥에 `showing_code_actions`가 든다.
- **같은 키의 다른 묶음.** `enter`는 `Editor && mode == full`에서 `editor::Newline`이다(8.12절).

## 14. outline 기준

근거, 출처 표기, 키의 표시는 12.1절과 같다.

### 14.1 모달과 패널

- Zed에는 outline 모달과 outline 패널이 있다(`D:outline-panel`).
- **모달.**
  - 문서의 글은 그것을 "modal outline"이라고 부르고 키를 [macOS] `cmd-shift-o`로 적는다(`D:outline-panel`).
  - `D:finding-navigating`의 Go to Symbol은 [사이트 표기] `ctrl-shift-o`가 활성 파일의 심볼 outline을 연다고 적는다.
  - `D:getting-started`의 키 표는 "Go to symbol"을 Linux/Windows에서 `Ctrl+Shift+O`라고 적는다 [W].
  - 이 글들은 동작 이름을 적지 않는다. `D:all-actions`에는 설명이 빈 `outline::Toggle`이 있다. 그 동작과 이 키의 짝은 확인하지 못했다.
  - 모달 outline도 picker다(10.6절의 낱말). 모달 안에서 맞추는 규칙과 키는 문서에 없다.
- **패널.** `outline panel: toggle focus` 명령(`outline_panel::ToggleFocus`, 설명: outline 패널의 포커스를 켜고 끈다)으로 열거나, 상태 표시줄의 Outline Panel 단추를 눌러 연다. 문서의 글은 그 키를 [macOS] `cmd-shift-b`로 적고(`D:outline-panel`), `D:finding-navigating`의 Outline Panel은 [사이트 표기] `ctrl-shift-b`로 보인다. `outline_panel::Toggle`(설명: outline 패널을 켜고 끈다)도 있다.
- **항목의 원천.** outline의 항목은 언어마다의 `outline.scm` 질의가 정한다. 질의는 `@item`, `@name`, `@context`, `@context.extra`, `@annotation`을 잡는다. 문서의 예는 JSON의 키를 항목으로 잡는다(`D:extensions/languages`의 Code outline/structure). 구문 트리(Tree-sitter)가 outline 패널 같은 구조 기능을 맡는다(`D:configuring-languages`).

### 14.2 패널이 보이는 것

- 파일 하나의 탭("singleton" 버퍼)에서는 모달과 비슷하게 지금 버퍼의 심볼 outline을 보인다. 항목마다 종류 머리말("struct", "fn", "mod", "impl" 같은 것)과 심볼 이름을 보인다(`D:outline-panel`).
- 커서가 옮겨 가면 패널이 커서 자리에 해당하는 항목으로 저절로 스크롤한다(같은 쪽).
- multibuffer에서는 파일, 폴더, 발췌(excerpt) 행이 더 있다. 파일 행은 multibuffer 안의 파일 순서를 따른다. 문서는 프로젝트 검색 결과, 프로젝트 진단, 참조 찾기의 결과를 요약하는 쓰임을 든다(같은 쪽의 Usage with multibuffers).
- 접힘: `expand_outlines_with_depth`(기본 100) 이상의 깊이에 있는 자식 있는 항목을 접는다. 0이면 모두 접는다(`D:reference/all-settings`의 Outline Panel).
- **확인하지 못한 것.** outline이 없거나 빈 파일, 해석하지 못한 파일에서 패널이 보이는 것. 패널이 커서의 항목을 표시하는 모양.

### 14.3 누르기와 키

`D:outline-panel`의 Navigation:

- 한 번 누르면 그 행을 고르고 편집기를 그 자리로 스크롤한다. 펼치거나 접지 않는다. 접힌 파일과 심볼도 같다.
- 두 번 누르면 그 자리로 가고 편집기에 포커스를 준다. 폴더 행과 발췌 행은 포커스를 패널에 둔다.
- 펼침 화살표를 누르면 그 자리로 가지 않고 접거나 편다. 파일과 폴더의 아이콘을 누르는 것은 이름을 누르는 것과 같고 펼침을 바꾸지 않는다.
- 같은 쪽의 첫 단락은 항목을 누르면 파일의 그 자리로 간다고 적는다. 포커스를 어디에 두는지는 위의 Navigation 절만 적는다.
- **키보드.** 패널 안의 동작이 있다(`D:all-actions`): `outline_panel::OpenSelectedEntry`(고른 항목을 편집기에서 연다), `outline_panel::ExpandSelectedEntry`, `outline_panel::CollapseSelectedEntry`, `outline_panel::ExpandAllEntries`, `outline_panel::CollapseAllEntries`, `outline_panel::SelectParent`(지금 항목의 부모를 고른다). 문서는 `folder_indicator`가 `icon`이어서 폴더 화살표가 없어도 펼치고 접는 두 동작을 쓸 수 있다고 적는다. 키는 적지 않는다.
- **확인하지 못한 것.** 패널 안의 키(위아래, `enter`, 왼쪽과 오른쪽). 키보드로 항목을 옮길 때 편집기가 따라 스크롤하는지.

### 14.4 기본 자리

- `D:reference/all-settings`의 Outline Panel: `dock` `right`, `default_width` 300, `button` true. 2.8절의 표(고정 커밋의 `default.json`)와 같다.
- `D:visual-customization`의 예시는 `dock`을 `"left"`로 적는다. 예시이고 기본값이 아니다(2.8절).
- 그 밖의 기본값: `file_icons` true, `folder_indicator` `icon`, `git_status` true, `indent_size` 20, `auto_reveal_entries` true, `auto_fold_dirs` true, `indent_guides.show` `always`, `multi_buffer_hide_symbols` false.
- **확인하지 못한 것.** 패널이 처음부터 열려 있는지. 프로젝트 패널에는 `starts_open`(기본 true)이 있지만 outline 패널의 기본값 목록에는 그런 설정이 없다.

### 14.5 Windows 기본 키

읽는 법은 12.1절에 있다.

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 모달(14.1) | 모달 outline 열기(그 글들은 동작 이름을 적지 않는다) | `ctrl-shift-o` | 확인하지 못함 | D:getting-started(2. Learn the Essential Commands의 Go to symbol) [W]. D:finding-navigating(Go to Symbol) [사이트 표기] |
| 패널(14.1) | `outline_panel::ToggleFocus` | `ctrl-shift-b` | 확인하지 못함 | D:finding-navigating(Outline Panel) [사이트 표기]. 동작 이름은 D:outline-panel이 같은 키의 macOS 값과 함께 적는다 |
| 패널(14.1) | `outline_panel::Toggle` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |
| 패널 안(14.3) | `outline_panel::OpenSelectedEntry` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |
| 패널 안(14.3) | `outline_panel::ExpandSelectedEntry` | 확인하지 못함 | 확인하지 못함 | D:outline-panel(Navigation)은 명령 이름만 적는다 |
| 패널 안(14.3) | `outline_panel::CollapseSelectedEntry` | 확인하지 못함 | 확인하지 못함 | D:outline-panel(Navigation)은 명령 이름만 적는다 |
| 패널 안(14.3) | `outline_panel::SelectParent` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |

- **같은 키의 다른 묶음.** 문서 사이트는 `ctrl-shift-o`와 `ctrl-shift-b`의 다른 묶음을 적지 않는다.

## 15. 프로젝트 패널의 트리 기준

근거, 출처 표기, 키의 표시는 12.1절과 같다.

### 15.1 열기와 자리

- `project panel: toggle focus` 명령(`project_panel::ToggleFocus`, 설명: 프로젝트 패널의 포커스를 켜고 끈다)으로 열고 닫는다. 키는 [사이트 표기] `ctrl-shift-e`다. 상태 표시줄의 Project Panel 단추로도 연다(`D:project-panel`).
- `pane: reveal in project panel`(`pane::RevealInProjectPanel`, 설명: 지금 항목을 프로젝트 패널에서 드러낸다)도 [사이트 표기] `ctrl-shift-e`로 보인다(`D:visual-customization`의 Project Panel).
- **기본값.** `D:reference/all-settings`의 Project Panel.
  - 자리: `dock` `right`, `default_width` 240, `starts_open` true, `button` true. 2.8절의 표와 같다.
  - 모양: `entry_spacing` `comfortable`, `indent_size` 20, `folder_indicator` `icon`, `file_icons` true, `indent_guides.show` `always`, `bold_folder_labels` false, `scrollbar.horizontal_scroll` true(false면 왼쪽 끝에 고정하고 긴 이름을 자른다), `title_tooltip_delay` `default`(1500ms. 2.7절).
  - `sticky_scroll` true: 스크롤할 때 조상 폴더가 패널 위에 붙어 지금 어느 폴더에 있는지 보인다.
  - `auto_fold_dirs` true: 하위 폴더 하나만 든 폴더의 사슬을 한 행으로 접는다(예: `src/utils/helpers`). 오른쪽 단추 메뉴의 Unfold Directory와 Fold Directory가 그 사슬을 펴고 접는다(`D:project-panel`의 Directory Folding).
- **차례.** `sort_mode` `directories_first`(층마다 폴더가 파일보다 먼저. 다른 값 `files_first`, `mixed`). `sort_order` `default`(대소문자를 가리지 않는 자연 정렬로, `file2`가 `file10`보다 먼저 오고 대소문자만 다른 이름은 소문자가 먼저다. 다른 값 `upper`, `lower`, `unicode`, `extension`).
- **자동 드러내기.** `auto_reveal_entries` true. 편집기에서 파일로 옮겨 가면 패널이 그 파일을 강조하고 보이게 스크롤한다(`D:project-panel`의 Auto-reveal). git이 무시하는 항목은 저절로 드러내지 않는다(`D:reference/all-settings`의 Auto Reveal Entries).
- 열린 폴더가 없을 때 패널이 보이는 것은 문서에 없다. 폴더 없이 열면 가운데에 환영 쪽이 보인다(17.1절).

### 15.2 누르기와 키

`D:project-panel`의 Navigating:

- 화살표 키로 항목 사이를 옮긴다. `right`는 폴더를 펼치고 `left`는 접는다. `ctrl-left`는 모든 폴더를 한꺼번에 접고 `ctrl-right`는 모든 폴더를 한꺼번에 편다 [사이트 표기]. 이 키들의 동작 이름은 그 글에 없다.
- `space`를 누르거나 한 번 누르면 고른 파일을 preview로 연다. 고정 탭을 주지 않는다. 파일을 고치거나 두 번 누르면 고정 탭이 된다. 가운데 단추로 누르면 preview를 건너뛰고 고정 탭으로 열고 포커스를 준다. 9.5절과 같다.
- `space`의 동작은 `project_panel::Open`(설명: 고른 파일을 편집기에서 연다)이다. `preview_tabs.enable_preview_from_project_panel`을 false로 하면 한 번 누르기와 그 동작이 고정 탭으로 연다(같은 쪽, `D:reference/all-settings`의 Enable preview from project panel).
- `project_panel::OpenPermanent`(고른 파일을 고정 탭으로 연다), `project_panel::OpenSplitHorizontal`, `project_panel::OpenSplitVertical`(가로로, 세로로 나눠 연다)이 있다(`D:all-actions`). 키는 문서에 없다. 9.5절은 고정 커밋의 키맵에서 `project_panel::OpenPermanent`가 묶음이 없다고 적는다.
- **여러 항목.** `shift`를 누른 채 위아래 화살표를 누르면 항목을 더 표시한다. 자르기, 복사, 휴지통, 지우기, 끌기 같은 파일 조작 대부분은 표시한 항목 전체에 적용된다. 정확히 두 파일을 표시하면 `project_panel::CompareMarkedFiles`(두 파일을 견주는 diff를 연다)를 쓸 수 있다(`D:project-panel`의 Selecting Multiple Entries).
- **문서의 키맵 예시.** `D:key-bindings`의 예시 하나는 문맥 `ProjectPanel && not_editing`에서 `o`를 `project_panel::Open`에 묶는다 [예시](8.1절의 표시).
- **확인하지 못한 것.**
  - 프로젝트 패널에서 `enter`가 하는 일. 사이트의 쪽 어디에도 없다. 이름 칸의 `enter`(15.4절)만 있다.
  - 폴더 행을 한 번, 두 번 누를 때 하는 일.
  - 위아래 화살표가 목록의 끝에서 도는지. 화살표로 고를 때 파일이 열리는지.

### 15.3 기본으로 빼거나 숨기는 것

- **트리에서 빼는 것.** `file_scan_exclusions`에 맞는 파일과 폴더는 파일 스캔, 파일 검색, 프로젝트 파일 트리에서 빠진다. 기본값은 `**/.git`, `**/.svn`, `**/.hg`, `**/.jj`, `**/.sl`, `**/.repo`, `**/CVS`, `**/.DS_Store`, `**/Thumbs.db`, `**/.classpath`, `**/.settings`다. `file_scan_inclusions`보다 앞선다(`D:reference/all-settings`의 File Scan Exclusions).
- **숨김 파일.** `hidden_files`(기본 `["**/.*"]`, 점으로 시작하는 파일과 폴더)는 숨김으로 다룰 항목의 목록이다. 실제로 숨기는 것은 `project_panel.hide_hidden`을 켜거나 `project panel: toggle hide hidden`을 쓸 때다(`D:reference/all-settings`의 Hidden Files, `D:project-panel`의 Hiding Files). `hide_hidden`의 기본값은 false다. 그래서 기본으로는 점 파일과 점 폴더도 트리에 보인다.
- **git이 무시하는 것.** `project_panel.hide_gitignore`의 기본값은 false다. 기본으로 보인다. `project panel: toggle hide git ignore`로 켜고 끈다.
- **무시돼도 스캔하는 것.** `file_scan_inclusions`의 기본값은 `[".env*"]`다.
- **깊이.** `file_scan_depth`의 기본값은 5다. git 저장소 밖에서 이 깊이 이상의 폴더는 미리 색인하지 않고, 트리에서 펼치거나 그 안의 파일을 열 때 색인한다. 색인하지 않은 내용은 파일 찾기와 프로젝트 검색에 보이지 않는다. 미룬 폴더가 생기면 그 창의 상태 표시줄에 잠깐 "Partial file index"가 보인다. git 저장소 안과 git이 무시하는 폴더의 경우는 그 쪽의 표가 따로 적는다(`D:reference/all-settings`의 File Scan Depth).
- **링크.** `scan_symlinks`의 기본값은 `expanded`다. 링크한 폴더는 펼쳤을 때만 스캔한다. `always`는 늘 스캔한다(같은 쪽의 Scan Symbolic Links).
- **root.** `project_panel.hide_root`의 기본값은 false다. 창에 폴더가 하나뿐일 때 root 항목을 숨길지다(`D:visual-customization`의 Project Panel).
- **확인하지 못한 것.**
  - 바깥에서 파일이 생기거나 바뀌거나 지워졌을 때 트리가 저절로 바뀌는지와 그 시점. 손으로 다시 읽는 동작. 문서가 적은 다시 스캔은 설정이 바뀌어 worktree를 다시 스캔하는 경우뿐이다(File Scan Depth).
  - 읽지 못한 폴더와 스캔이 실패한 폴더의 표시.

### 15.4 파일 조작과 키

`D:project-panel`의 File Operations. 항목을 오른쪽 단추로 누르면 쓸 수 있는 조작 전체가 메뉴로 뜬다. `D:all-actions`에는 `project_panel::OpenContextMenu`(설명: 고른 항목의 문맥 메뉴를 연다)가 있다.

- **만들기.** `project_panel::NewFile`은 고른 폴더 안에 새 파일을, `project_panel::NewDirectory`는 새 폴더를 만든다. 그 자리에 이름 칸이 뜨고 `enter`로 확정, `escape`로 취소한다. 만든 파일은 저절로 연다(`project_panel.auto_open.on_create` true, `D:reference/all-settings`의 Auto Open).
- **이름 바꾸기.** [사이트 표기] `f2`로 고른 항목의 이름을 바꾼다. 파일 이름의 줄기가 미리 선택되어 확장자를 바꾸지 않고 새 이름을 칠 수 있다. `enter`로 확정, `escape`로 취소한다(같은 쪽의 Renaming). 그 절은 동작 이름을 적지 않는다. 같은 쪽의 Undo and Redo는 기록하는 조작으로 `project panel: rename`(`project_panel::Rename`)을 든다.
- **자르기, 복사, 붙여넣기.** `project_panel::Cut`은 옮길 항목을, `project_panel::Copy`는 복사할 항목을 표시하고, `project_panel::Paste`는 고른 폴더에 놓는다. 이름이 겹치면 " copy" 꼬리를 붙인다(`file copy.txt`, `file copy 2.txt`). 파일 하나에 꼬리가 붙으면 이름 칸이 저절로 열린다. 붙여 넣은 파일을 저절로 연다(`auto_open.on_paste` true).
- **복제.** `project_panel::Duplicate`는 클립보드를 바꾸지 않고 고른 항목을 복제한다. 사이트가 macOS가 아닌 독자에게 보이는 키는 비어 있다.
- **휴지통과 지우기.** `project_panel::Trash`는 시스템 휴지통으로 옮기고, `project_panel::Delete`는 영구히 지운다. 둘 다 대상 파일을 나열한 확인 창을 띄우고, 저장 안 된 변경이 있는 파일이 있으면 경고한다(9.4절).
- **끌어 놓기.** 패널 안에서 끌면 옮기고, `alt`를 누른 채 놓으면 복사한다. 운영체제의 파일 관리자에서 끌어 오면 프로젝트로 복사해 들인다. `project_panel.drag_and_drop`(기본 true)으로 끈다. 끌어 들인 파일을 저절로 연다(`auto_open.on_drop` true).
- **되돌리기와 다시 하기.** `project_panel::Undo`, `project_panel::Redo`(같은 쪽의 Undo and Redo). 새 파일, 새 폴더, 이름 바꾸기, 휴지통, 붙여넣기, 복제, 패널 안의 끌기, 바깥에서 끌어 들이기를 기록한다. 여러 항목을 한꺼번에 한 조작은 한 단계로 되돌린다. 만든 항목을 되돌리면 지우지 않고 시스템 휴지통으로 옮긴다. 영구 지우기는 기록하지 않아 되돌릴 수 없다. 이력은 세션을 넘겨 남지 않는다(8.8절).
- **그 밖.** `project_panel::RevealInFileManager`(시스템 파일 관리자에서 드러낸다), `project_panel::NewSearchInDirectory`(고른 폴더로 범위를 좁힌 프로젝트 검색을 연다), `project_panel::RemoveFromProject`(작업공간의 root 폴더를 프로젝트에서 뺀다), `project_panel::SelectNextGitEntry`와 `project_panel::SelectPrevGitEntry`, `project_panel::SelectNextDiagnostic`과 `project_panel::SelectPrevDiagnostic`(13.6절).
- **git 표시.** `project_panel.git_status` true(이름에 git 상태의 색을 입힌다), `git_status_indicator` false(켜면 M, A, D, U, ! 글자 배지)(`D:project-panel`의 Git Integration).
- **확인하지 못한 것.** 확인 창의 문구와 단추. 이름 칸에 쓸 수 없는 이름을 넣었을 때의 표시.

### 15.5 Windows 기본 키

읽는 법은 12.1절에 있다. 이 표는 15.1~15.4절이 다루는 동작만 싣는다. 동작 칸이 글로 된 줄은 문서가 키만 적고 동작 이름을 적지 않은 것이다.

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 열기(15.1) | `project_panel::ToggleFocus` | `ctrl-shift-e` | 확인하지 못함 | D:project-panel [사이트 표기] |
| 열기(15.1) | `pane::RevealInProjectPanel` | `ctrl-shift-e` | 확인하지 못함 | D:visual-customization(Project Panel) [사이트 표기] |
| 이동(15.2) | 폴더 펼치기 | `right` | 확인하지 못함 | D:project-panel(Navigating) [사이트 표기] |
| 이동(15.2) | 폴더 접기 | `left` | 확인하지 못함 | D:project-panel(Navigating) [사이트 표기] |
| 이동(15.2) | 모든 폴더 접기 | `ctrl-left` | 확인하지 못함 | D:project-panel(Navigating) [사이트 표기] |
| 이동(15.2) | 모든 폴더 펴기 | `ctrl-right` | 확인하지 못함 | D:project-panel(Navigating) [사이트 표기] |
| 열기(15.2) | `project_panel::Open` | `space` | `ProjectPanel && not_editing` | 9.5절, 키맵 1048행 [키맵]. D:project-panel(Navigating) [사이트 표기] |
| 열기(15.2) | `project_panel::OpenPermanent` | 묶음이 없다 | 해당 없음 | 9.5절 [키맵]. 고정 커밋의 키맵에 묶음이 없다 |
| 여러 항목(15.2) | `project_panel::CompareMarkedFiles` | `alt-d` | 확인하지 못함 | D:project-panel(Selecting Multiple Entries) [사이트 표기] |
| 만들기(15.4) | `project_panel::NewFile` | `ctrl-n` | 확인하지 못함 | 9.2절, 키맵 1015행 [키맵]. D:project-panel(Creating Files and Directories) [사이트 표기] |
| 만들기(15.4) | `project_panel::NewDirectory` | `alt-ctrl-n` | 확인하지 못함 | D:project-panel(Creating Files and Directories) [사이트 표기] |
| 이름(15.4) | 고른 항목의 이름 바꾸기(그 절은 동작 이름을 적지 않는다) | `f2` | 확인하지 못함 | D:project-panel(Renaming) [사이트 표기] |
| 이름(15.4) | `project_panel::Rename` | 확인하지 못함 | 확인하지 못함 | D:project-panel(Undo and Redo)는 동작 이름만 적는다 |
| 자르기와 붙여넣기(15.4) | `project_panel::Cut` | `ctrl-x` | `ProjectPanel` | 8.6절, 키맵 1017행 [키맵]. D:project-panel(Cut, Copy, and Paste) [사이트 표기] |
| 자르기와 붙여넣기(15.4) | `project_panel::Copy` | `ctrl-c` | `ProjectPanel` | 8.6절, 키맵 1019행 [키맵]. D:project-panel(Cut, Copy, and Paste) [사이트 표기] |
| 자르기와 붙여넣기(15.4) | `project_panel::Paste` | `ctrl-v` | `ProjectPanel` | 8.6절, 키맵 1021행 [키맵]. D:project-panel(Cut, Copy, and Paste) [사이트 표기] |
| 복제(15.4) | `project_panel::Duplicate` | 확인하지 못함 | 확인하지 못함 | D:project-panel(Duplicate)의 키 자리는 macOS 값만 있고 둘째 값이 비어 있다 |
| 지우기(15.4) | `project_panel::Trash` | `delete` | 확인하지 못함 | D:project-panel(Trash and Delete) [사이트 표기] |
| 지우기(15.4) | `project_panel::Delete` | `ctrl-delete` | 확인하지 못함 | D:project-panel(Trash and Delete) [사이트 표기] |
| 되돌리기(15.4) | `project_panel::Undo` | `ctrl-z` | `ProjectPanel` | 8.8절, 키맵 1024행 [키맵]. D:project-panel(Undo and Redo) [사이트 표기] |
| 되돌리기(15.4) | `project_panel::Redo` | `ctrl-shift-z` | `ProjectPanel` | 8.8절, 키맵 1025행 [키맵]. D:project-panel(Undo and Redo) [사이트 표기] |
| 그 밖(15.4) | `project_panel::RevealInFileManager` | `alt-ctrl-r` | 확인하지 못함 | D:project-panel(Other Actions) [사이트 표기] |
| 그 밖(15.4) | `project_panel::NewSearchInDirectory` | `ctrl-alt-shift-f` | 확인하지 못함 | D:project-panel(Other Actions) [사이트 표기] |
| 그 밖(15.4) | `project_panel::OpenContextMenu` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |

- 8.6절과 8.8절은 [키맵] 줄의 문맥을 `ProjectPanel`로 적는다. 9.2절은 `project_panel::NewFile`의 문맥 문자열을 적지 않았다.
- **같은 키의 다른 묶음.** `ctrl-n`, `ctrl-x`, `ctrl-c`, `ctrl-v`, `ctrl-z`, `ctrl-shift-z`는 다른 문맥에서 다른 동작이다(8.6절, 8.8절, 9.2절). `ctrl-left`와 `ctrl-right`는 `Editor`에서 낱말 이동이다(8.12절).

## 16. 파일 찾기 기준

근거, 출처 표기, 키의 표시는 12.1절과 같다.

### 16.1 여는 키와 동작

- 동작은 `file_finder::Toggle`이다(설명: 파일 찾기 화면을 켜고 끈다). 문서가 팔레트 이름의 예로 드는 것도 `file finder: toggle`이다(`D:development/glossary`).
- 고정 커밋의 Windows 키맵에서 이 동작은 문맥 `Workspace`에서 `ctrl-p`와 `ctrl-e`에 묶여 있다(9.9절).
- 문서 사이트: `D:finding-navigating`의 File Finder는 [사이트 표기] `ctrl-p`로 프로젝트의 어느 파일이든 연다고 적는다. `D:getting-started`의 키 표는 "Go to file"을 Linux/Windows에서 `Ctrl+P`라고 적는다 [W]. 두 글은 동작 이름을 적지 않는다.
- 파일 찾기는 picker다(10.6절의 낱말).

### 16.2 맞추기

- 파일 이름이나 경로의 일부를 치면 결과가 좁혀진다(`D:finding-navigating`의 File Finder).
- VS Code 이전 안내는 파일 찾기로 "파일 이름으로 fuzzy 찾기"를 한다고 적는다. 같은 쪽은 파일 찾기가 작업공간에서 파일, 심볼, 명령을 찾는다고도 적는다(`D:migrate/vs-code`의 Navigating in a Project). 사이트의 다른 쪽은 파일 찾기를 파일을 여는 것으로만 적는다.
- **확인하지 못한 것.** 맞추는 규칙(글자가 떨어져 있어도 맞는지, 대소문자, 경로 구분자). 점수와 결과의 차례. 이름과 경로 가운데 무엇을 먼저 보는지. 일치한 글자의 표시. 결과 수의 상한. 맞는 것이 없을 때의 표시.

### 16.3 빈 검색어

- 검색어가 비었을 때의 목록과 차례는 문서에 없다.
- 가까운 글은 둘이다.
  - `project_panel.hide_root`의 예시 주석은 그 설정이 "파일 찾기 이력"에서 경로가 보이는 모양에도 닿는다고 적는다(`D:visual-customization`의 Project Panel). 이력이 있다는 것만 알 수 있다. 빈 검색어에 그것이 보이는지와 그 차례는 적혀 있지 않다.
  - `file_finder.skip_focus_for_active_in_search`(기본 true)는 검색 결과에서 활성 파일에 포커스를 건너뛸지 정한다(`D:reference/all-settings`의 File Finder). 그것이 어느 항목을 처음에 활성으로 두는지는 적혀 있지 않다.

### 16.4 목록에 드는 것

- `file_scan_exclusions`에 맞는 것은 파일 검색에서 빠진다(15.3절).
- `file_scan_depth`로 아직 색인하지 않은 폴더의 내용은 파일 찾기에 보이지 않는다(15.3절).
- **git이 무시하는 파일.** `file_finder.include_ignored`의 기본값은 `smart`다. 검색하는 worktree마다 그 root 자체가 무시되는 것이면 무시된 파일을 넣는다. `all`은 색인된 무시 파일을 넣고, `indexed`는 `file_scan_inclusions` 같은 것으로 명시적으로 넣은 것 말고는 뺀다(`D:reference/all-settings`의 File Finder의 Include Ignored).
- `file_finder.include_channels`의 기본값은 false다(대화 채널을 결과에 넣지 않는다).

### 16.5 고르기와 목록 안의 키

- **고른 파일.** preview로 열지 않는다(`preview_tabs.enable_preview_from_file_finder` 기본 false. `D:reference/all-settings`의 Preview tabs, 9.5절).
- `file_finder::OpenWithoutDismiss`(설명: 고른 파일을 편집기에서 열고 파일 찾기를 닫지 않아 다른 파일을 잇달아 열 수 있다). `file_finder::SelectPrevious`(설명: 파일 찾기에서 이전 항목을 고른다).
- **검색어 미리 채우기.** `file_finder.prefill_query_from_selection`은 포커스가 있는 항목(편집기나 터미널)에서 선택한 글로 검색어를 채울지다. 사이트의 기본값은 false다. 고정 커밋의 문서는 true였다(8.1절).
- **모양 설정.** `file_finder.file_icons` true. `file_finder.modal_max_width` `small`(값은 `small`, `medium`, `large`, `xlarge`, `full`).
- **목록 안의 이동, 고르기, 닫기.** 파일 찾기에 묶인 키는 문서에 없다.
  - picker 일반의 묶음(10.7절의 문맥 없는 묶음과 `Picker > Editor` 묶음)은 문맥 규칙(8.1절)으로는 파일 찾기에도 맞는다.
  - 고정 커밋의 키맵에는 파일 찾기 고유의 묶음도 있고 10.7절은 그것을 싣지 않았다. 그 묶음이 위 키들을 바꾸는지는 확인하지 못했다.
  - 10.7절에서 문맥 없는 `ctrl-p`는 `menu::SelectPrevious`이고 9.9절에서 `Workspace`의 `ctrl-p`는 파일 찾기를 연다. 파일 찾기가 열린 채 `ctrl-p`가 하는 일은 확인하지 못했다.
- **확인하지 못한 것.** 고른 뒤의 포커스. 이미 열린 파일을 고를 때 그 탭으로 가는지(9.2절의 `reveal_if_open` 기본 false). 분할로 여는 키. 여는 키를 다시 누르면 닫히는지. 바깥을 누르면 닫히는지.

### 16.6 Windows 기본 키

읽는 법은 12.1절에 있다.

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 열기(16.1) | `file_finder::Toggle` | `ctrl-p`, `ctrl-e` | `Workspace` | 9.9절, 키맵 692, 695행 [키맵]. `ctrl-p`는 D:finding-navigating(File Finder) [사이트 표기]와 D:getting-started(2. Learn the Essential Commands의 Go to file) [W]도 동작 이름 없이 적는다 |
| 고르기(16.5) | `file_finder::OpenWithoutDismiss` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |
| 목록 안(16.5) | `file_finder::SelectPrevious` | 확인하지 못함 | 확인하지 못함 | D:all-actions에 동작만 있다 |

- 목록 안의 이동, 고르기, 닫기의 키는 10.7절의 표다. 파일 찾기에서도 그 묶음이 도는지는 16.5절의 "확인하지 못한 것"이다.

## 17. 세션 복원과 경로 창 기준

근거, 출처 표기, 키의 표시는 12.1절과 같다.

### 17.1 세션 복원

- **시작할 때.** `restore_on_startup`의 기본값은 `last_session`이다. 끝낼 때 열려 있던 작업공간을 모두 복원한다. `last_workspace`는 마지막으로 닫은 작업공간을, `empty_tab`은 늘 빈 편집기로, `launchpad`는 늘 환영 launchpad로 시작한다(`D:reference/all-settings`의 Restore on Startup). 9.6절과 같다.
- **저장되는 것.** Zed는 작업공간과 프로젝트의 자료를 로컬 SQLite 데이터베이스에 둔다. 문서가 드는 예는 프로젝트에서 열어 둔 탭과 pane, 열린 파일마다의 스크롤 위치, 연 적 있는 프로젝트의 목록(최근 프로젝트 모달 picker가 쓴다)이다. Windows에서는 `%LOCALAPPDATA%\Zed\db`다. 데이터베이스를 옮기면 새로 만들고, 최근 프로젝트와 열린 탭 같은 것이 "factory"로 돌아간다. 데이터베이스가 깨져 Zed가 시작하지 못한 경우가 드물게 있었다고도 적는다(`D:troubleshooting`의 Startup and Workspace Issues). 3.3절과 같다.
- 프로젝트마다 작업공간의 배치(분할, 탭)가 보존된다(`D:windows-and-projects`의 Working with Multiple Projects).
- **파일을 다시 열 때.** `restore_on_file_reopen`의 기본값은 true다. 파일을 다시 열면 앞의 상태를 되살리려고 한다. 상태는 pane마다 저장된다(`D:reference/all-settings`의 Restore on File Reopen).
- **저장 안 된 버퍼.** `session.restore_unsaved_buffers`의 기본값은 true다. 다시 시작할 때 저장 안 된 버퍼를 복원한다. true면 앱을 닫을 때 저장 안 된 파일을 저장할지 버릴지 묻지 않는다(`D:reference/all-settings`의 Session). 9.4절과 같다.
- **끝내기.** `confirm_quit`의 기본값은 false다(앱을 닫기 전에 묻지 않는다). `on_last_window_closed`(마지막 창을 닫을 때 할 일)의 기본값은 `platform_default`이고, `quit_app`은 늘 앱을 끝낸다(`D:reference/all-settings`의 On Last Window Closed).
- **새 창.** `on_new_window`의 기본값은 `launchpad`(최근 프로젝트가 있는 launchpad)다. 다른 값은 `empty_tab`(제목 없는 빈 버퍼), `readme`(새로 열거나 다시 연 프로젝트에 열린 항목이 없으면 README를 연다)다(`D:reference/all-settings`의 On New Window).
- **환영 쪽.** 폴더 없이 Zed를 열면 가운데 편집 영역에 환영 쪽이 보인다. 폴더 열기, 저장소 복제, 문서 보기 같은 빠른 동작이 있고, 폴더나 파일을 열면 사라진다(`D:getting-started`의 Welcome Page). 9.2절과 같다.
- **확인하지 못한 것.**
  - 복원할 폴더나 파일이 없어졌거나 읽을 수 없을 때의 표시. 복원하는 동안의 화면.
  - 창의 자리와 크기, dock의 열림이 저장되는지(3.3절과 같다).
  - `on_last_window_closed`의 `platform_default`가 Windows에서 하는 일.

### 17.2 시스템 경로 창과 앱 안의 경로 창

- **경로 창.** `use_system_path_prompts`의 기본값은 true다. 열기(Open)와 다른 이름으로 저장(Save As)에 시스템이 주는 대화상자를 쓴다. false면 Zed에 든 키보드 중심의 picker를 쓴다(`D:reference/all-settings`의 Use System Path Prompts). 예시 주석은 그것을 파일과 폴더 picker라고 부른다(`D:visual-customization`의 Workspace).
- VS Code 이전 안내는 VS Code의 `files.simpleDialog.enable`을 이 설정에 맞세운다(`D:migrate/vs-code`의 Files & Workspace).
- **확인 창.** `use_system_prompts`의 기본값은 true다. 확인 창(예시 주석의 예는 "Do you want to save?")에 시스템 대화상자를 쓴다. Linux에서는 이 설정을 무시하고 늘 Zed의 창을 쓴다(`D:reference/all-settings`의 Use System Prompts). 9.4절과 같다.
- **확인하지 못한 것.**
  - 앱 안의 경로 picker의 모양, 키, 경로를 맞추는 방식. 없는 경로나 쓸 수 없는 경로를 쳤을 때의 동작.
  - 시스템 대화상자가 떠 있는 동안 Zed 창이 키를 받는지.

### 17.3 여는 동작

- **동작.** `workspace::Open`(설명: 파일이나 폴더를 연다), `workspace::OpenFiles`(파일 여럿을 연다), `workspace::AddFolderToProject`(지금 프로젝트에 폴더를 더한다), `projects::OpenRecent`(설명: 최근 프로젝트 화면을 연다).
- **폴더 열기의 키.** 문서의 글은 Linux/Windows에서 `Ctrl+O`로 폴더를 연다고 적는다 [W](`D:getting-started`의 1. Open a Project). 고정 커밋의 키맵과 다르다. 9.9절에서 `ctrl-o`는 `workspace::OpenFiles`이고 `workspace::Open`은 `ctrl-k ctrl-o`다. 9.2절이 같은 차이를 적었다.
- **최근 프로젝트.** File > Open Recent는 [사이트 표기] `ctrl-r`이다. 목록에서 `enter`나 누르기는 지금 창에서 연다. Linux/Windows에서 `ctrl-enter`나 Ctrl을 누른 채 누르기는 새 창에서 연다 [W](`D:windows-and-projects`의 From Open Recent).
- **어느 창에 여는가.** 폴더는 기본으로 지금 창의 threads sidebar에 새 프로젝트로 열린다. `default_open_behavior`(UI에서 연 프로젝트와 바깥의 열기 요청)와 `cli_default_open_behavior`(CLI의 열기)의 기본값은 `existing_window`이고, `new_window`면 새 창을 쓴다(`D:windows-and-projects`의 How Projects Open, Via Settings).
- **확인하지 못한 것.** 열기 동작이 폴더를 고를지 파일을 고를지를 경로 창이 어떻게 나누는지. `workspace::Open`과 `workspace::OpenFiles`가 같은 경로 창을 쓰는지.

### 17.4 Windows 기본 키

읽는 법은 12.1절에 있다. 이 표는 17.3절의 여는 동작과 17.1절의 끝내기만 싣는다. 세션 복원과 경로 창에는 문서가 적은 키가 없다.

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 열기(17.3) | `workspace::OpenFiles` | `ctrl-o` | 없음 | 9.9절, 키맵 27행 [키맵] |
| 열기(17.3) | `workspace::Open` | `ctrl-k ctrl-o` | 없음 | 9.9절, 키맵 28행 [키맵] |
| 열기(17.3) | 폴더 열기(그 글은 동작 이름을 적지 않는다) | `ctrl-o` | 확인하지 못함 | D:getting-started(1. Open a Project) [W] |
| 최근(17.3) | Open Recent(그 글은 동작 이름을 적지 않는다) | `ctrl-r` | 확인하지 못함 | D:windows-and-projects(From Open Recent) [사이트 표기] |
| 최근(17.3) | 최근 프로젝트를 새 창에서 열기 | `ctrl-enter` | 확인하지 못함 | D:windows-and-projects(From Open Recent) [W] |
| 끝내기(17.1) | `zed::Quit` | `ctrl-q` | 없음 | 9.9절, 키맵 34행 [키맵] |
| 경로 창(17.2) | 앱 안의 경로 picker의 키 | 확인하지 못함 | 확인하지 못함 | 문서에 없다 |

- **같은 키의 다른 묶음.** `ctrl-o`는 고정 커밋의 키맵과 문서의 글이 다른 동작을 적는다(위 표, 9.2절). `ctrl-enter`는 문맥 없는 묶음에서 `menu::SecondaryConfirm`이다(10.7절).

## 18. 2단계 G 차선과의 대응

2단계 G 차선의 계약 계획(`D:\hbstudio-wt\coord\packages\S2-CG\plan.md`) 11절의 열린 결정 일곱과 ux.md의 줄이 이 문서의 어느 항목에 기대는지다. 결정은 이 문서가 하지 않는다. "근거 없음" 칸은 12~17절이 문서 사이트에서 찾지 못한 것이다. 그 항목은 ux.md와 2단계의 계약이 정하거나 소유자 확인으로 넘어간다(6.1절).

| 줄 | 묻는 것 | 근거인 절과 항목 | 근거 없음 |
|---|---|---|---|
| 계획 OD-6 | 줄 안 진단의 모양, 다음·이전 진단과 빠른 수정의 키 | 13.2절: 기본은 밑줄과 스크롤바의 표시. 13.3절: 포인터 툴팁, 다음·이전 진단의 동작과 그때 뜨는 창. 13.4절: 줄 끝의 글(error lens)은 기본으로 꺼져 있다. 13.5절: 코드 동작의 명령, 전구 아이콘, 줄 머리의 단추, `ctrl-.` [OS 없음], 확정 `enter` [키맵]. 키는 13.7절 | 다음·이전 진단의 키. 밑줄의 모양과 색 토큰. 떠 있는 창의 자리와 닫는 키. 코드 동작 메뉴를 닫는 키. 진단과 코드 동작의 연결 |
| 계획 OD-7 | outline의 자리 | 14.1절: 모달과 패널이 둘 다 있다. 14.4절: 패널의 기본 자리는 오른쪽 dock, 폭 300(예시는 왼쪽). 14.3절: 한 번 누르기와 두 번 누르기. 키는 14.5절 | 패널 안의 키. 패널이 처음부터 열려 있는지. 모달 outline의 동작 이름과 맞추는 규칙 |
| 계획 OD-8 | 완성을 띄우는 것과 받는 키 | 12.3절: 칠 때 뜬다(`show_completions_on_input` true), 손으로는 `editor::ShowCompletions`, `ctrl-space` [OS 없음]. 12.5절: `tab`이나 `enter`로 받는다, 키맵의 `editor::ConfirmCompletion`과 `editor::ComposeCompletion`. 12.4절: 메뉴 안의 이동 묶음과 옆의 설명. 키는 12.6절 | 메뉴를 띄우는 글자. 메뉴를 닫는 키. 메뉴가 열린 채 다른 글자를 칠 때. `editor::ComposeCompletion`이 하는 일. 키맵 줄의 문맥 속성 `showing_completions`가 참인 때 |
| 계획 OD-19 | 시작할 때의 동작 | 17.1절: `restore_on_startup` `last_session`, 저장되는 것(탭과 pane, 스크롤 위치, 최근 프로젝트), 저장 안 된 버퍼의 복원(`session.restore_unsaved_buffers` true), 폴더 없이 열면 환영 쪽 | 복원 실패의 표시. 창의 자리와 크기, dock의 열림이 저장되는지 |
| 계획 OD-20 | 폴더와 새 파일의 경로를 고르는 방식 | 17.2절: `use_system_path_prompts` true면 열기와 다른 이름으로 저장에 시스템 대화상자를, false면 앱 안의 키보드 중심 picker를 쓴다. 17.3절: 여는 동작과 키 | 앱 안의 경로 picker의 모양, 키, 맞추는 방식. 시스템 대화상자가 떠 있는 동안의 키 |
| 계획 OD-22 | 파일 찾기의 차례 | 16.2절: 이름이나 경로의 일부로 좁힌다. 문서는 fuzzy라고 적는다. 16.4절: 목록에 드는 것. 16.1절: 여는 키 | 맞추는 규칙과 점수. 빈 검색어의 목록과 차례(16.3절). 결과 수의 상한 |
| 계획 OD-23 | 탐색 트리에 보이는 것, 누르기가 여는 것, 파일 조작, 새로 고침 | 15.3절: 기본으로 빼는 것은 `file_scan_exclusions`이고, 점 파일과 git이 무시하는 것은 기본으로 보인다. 15.2절: 한 번 누르기와 `space`는 preview, 두 번 누르기와 고치기는 고정 탭, 화살표의 펼치기와 접기. 15.4절: 파일 조작과 키. 키는 15.5절 | `enter`가 하는 일. 폴더 행을 누를 때. 바깥의 변경이 트리에 반영되는 방식과 손으로 다시 읽기 |
| ux.md 4절 언어 도움 | 완성 | 12절 | 위 OD-8의 칸. 메뉴의 자리와 모양, 옆 설명의 자리 |
| ux.md 4절 언어 도움 | 줄 안 진단과 빠른 수정 | 13절 | 위 OD-6의 칸 |
| ux.md 4절 언어 도움 | outline | 14절 | 위 OD-7의 칸 |
| ux.md 2.1절 탐색 | 프로젝트 패널의 트리 | 15절 | 위 OD-23의 칸 |
| ux.md 2.1절 명령 팔레트, 파일 찾기 | file finder | 16절 | 위 OD-22의 칸. 목록 안의 키(16.5절) |

- 모든 줄에 걸리는 "근거 없음"이 셋 있다(12.1절): 사이트가 어느 Zed 판의 문서인지, [W]·[사이트 표기]·[OS 없음]의 키가 Windows 키맵의 키와 같은지, [키맵] 줄이 아닌 줄의 문맥.
- ux.md 4절이 쓰는 "줄 안 진단"과 Zed 문서의 "Inline diagnostics"는 가리키는 것이 다를 수 있다. Zed 문서에서 "Inline diagnostics (Error lens)"는 줄의 오른쪽에 보이는 글이고 기본으로 꺼져 있다. 기본으로 보이는 것은 밑줄이다(13.2절, 13.4절). 어느 것을 따르는지는 이 문서가 정하지 않는다.

## 19. 프로젝트 진단 보기 기준

### 19.1 근거와 읽는 법

19~24절은 3단계의 G 차선이 문제 패널, 실행 패널과 실행 설정 화면, 인자 폼과 명령 도움말, 결과와 실행 이력, 문서의 하위 보기를 만들기 전에 더한 절이다(ux.md 0절과 12절). 13.6절, 2.11절, 3.2절, 12.4절, 4절을 넓힌다. Zed가 하는 것만 적는다. hbstudio가 어떻게 하는지는 ux.md, 설계 10장, 3단계의 계약이 정한다. 25절은 이 절들이 3단계 G 차선의 열린 결정과 ux.md의 어느 줄의 근거인지를 적는다. 이 절의 읽는 법은 20~25절에도 그대로다.

- **근거는 고정 커밋의 자료가 먼저다.** 이 문서의 기준 커밋(v1.28.1)의 자료를 cargo의 git 체크아웃에서 2026-11-22에 읽었다(ADR 0018의 결정 6). 8.1절과 같은 자료다. 12~17절과 다르다: 그 절들은 이 자료를 열지 않았다.

  | 무엇을 | 어디서 | 출처 표기 |
  |---|---|---|
  | 키: 어느 키가 어느 문맥에서 어느 동작에 묶여 있는가 | Windows 기본 키맵 `assets/keymaps/default-windows.json` | "Windows 기본 키" 표의 출처 칸과 글의 "키맵 N행"은 `Z:assets/keymaps/default-windows.json:N`이다 |
  | 동작이 하는 일, 설정의 이름과 기본값 | 문서 `docs/src/`의 Markdown, 설정 파일 `assets/settings/default.json` | `Z:docs/src/쪽.md:줄`, `Z:assets/settings/default.json:줄`. 같은 쪽을 이어 적을 때는 `:줄`만 적는다 |

  - 설정의 기본값은 설정 문서(`Z:docs/src/reference/all-settings.md`)와 설정 파일이 같으면 그 값을 적는다. 다르면 둘을 함께 적는다.
  - 설정 이름, 기본값, 키 배치는 사실로 참고한다(1.2절). 설명 문장은 뜻만 옮겼다. 키맵과 설정 파일의 주석은 옮기지 않았다.
- **고정 커밋 밖에서 읽은 것.** 둘이다. 둘 다 2026-11-22에 읽었고 판 표기가 없다.
  - 동작의 한 줄 설명. 고정 커밋의 문서에서 동작의 목록은 자리 표시 한 줄뿐이다(8.1절). 그래서 설명은 문서 사이트의 `D:all-actions`에서 읽었다. "설명:"은 그 설명의 뜻만 옮긴 것이다. 그 쪽에 설명이 없는 동작은 "설명이 없다"고 적는다.
  - zed.dev 블로그의 글 둘: https://zed.dev/blog/debugger (2025-06-18)와 https://zed.dev/blog/settings-ui (2025-12-12). 2.11절과 3.2절이 조사 때 읽은 글을 다시 읽었다.
  - 이 웹 쪽들은 내려받지 않고 읽기 도구로 열었다. 그 도구는 쪽의 글을 요약해 돌려주므로, 원문을 옮겨 적지 않고 동작 이름, 설명의 뜻, 글이 다루는 것과 다루지 않는 것만 썼다. 원문과 기계로 대조하지 않았다(6.1절).
- **동작 이름.** 키맵 이름(`diagnostics::Deploy`)으로 적는다(8.1절).
- **Windows 기본 키 표.** 19~24절마다 하나다(19.5절, 20.6절, 21.4절, 22.5절, 23.4절, 24.5절). 칸은 12~17절의 표와 같다: 묶음(절), 동작, 키, 문맥, 출처.
  - 출처 칸의 표시는 12.1절의 넷이다. [키맵]의 뜻은 한 곳이 다르다: 19~24절의 [키맵]은 이번에 고정 커밋의 키맵을 열어 읽은 묶음이고, 출처 칸에 그 줄을 적는다. 2.11절, 3.2절, 8~10절이 이미 적은 묶음이면 그 절도 적는다.
  - [키맵] 줄의 문맥 칸은 키맵의 문맥 문자열 그대로다. 문맥 "없음"은 문맥 없이 정의된 묶음이다. 묶음에 인자가 붙어 있으면 출처 칸에 적는다. 인자의 뜻은 문서에 없으면 읽지 않는다.
  - "묶음이 없다"는 그 동작이 `default-windows.json`에 묶여 있지 않다는 뜻이다(8.1절). 그 줄의 문맥 칸은 "해당 없음"이다.
  - 문서의 글이 적은 키는 같은 줄의 출처 칸에 [W] 같은 표시와 함께 적는다. 19~24절에서 문서의 글이 적은 키는 모두 키맵의 키와 같았다.
  - 표는 그 절이 다루는 동작만 싣는다. 표에 없는 키가 Zed에서 비어 있다는 뜻이 아니다.
- **문맥과 우선순위.** 8.1절의 "문맥 읽는 법"이 그대로다. 문맥 속성(`debugger_session`, `showing_signature_help`, `not_searching` 같은 것)이 참인 때는 이름에서 읽지 않는다(12.4절).
- **열지 않은 것.** GPL 크레이트의 Rust 소스. `default-windows.json` 밖의 키맵 파일(8.1절의 `specific-overrides.json` 같은 것). 문서가 싣는 그림과 영상. Zed를 실행해 보지 않았다.
- **확인한 방법.** 쓴 뒤에 키 표의 [키맵] 줄마다 줄, 키, 동작, 문맥을 키맵 파일과 기계로 대조했다. "묶음이 없다"고 적은 동작이 키맵 파일에 없는 것도 기계로 확인했다. 글에 적은 문서와 설정 파일의 줄, 설정의 기본값, 동작 이름도 원문과 다시 대조했다. 6.2절의 검증(별도 검증 에이전트)은 거치지 않았다.
- **"확인하지 못함".** 8.1절과 같다. 고정 커밋의 키맵, 설정 파일, 문서와 문서 사이트, 블로그 어디에서도 찾지 못한 것이다. 사실로 쓰지 않는다. 절마다 끝의 "확인하지 못한 것" 항목에 모았고, 같은 것이 6.1절의 표에 있다. 그 자리는 ux.md와 3단계의 계약이 정하거나("우리가 정함") 소유자 화면 확인표로 넘어간다(ux.md 12절).

### 19.2 여는 동작과 상태 표시줄 단추

- **무엇인가.** 언어 서버가 있으면 진단 보기(문서의 말로는 "diagnostics pane")가 프로젝트 전체의 오류를 보인다(`Z:docs/src/multibuffers.md:37-39`). 그 결과는 multibuffer다(같은 쪽이 multibuffer의 쓰임으로 든다). 언어 서버의 진단(오류, 경고, 힌트)을 프로젝트 전체로 보는 명령이 `diagnostics::Deploy`라고도 적는다(`Z:docs/src/configuring-languages.md:536-538`). 설명: 프로젝트 진단 보기를 연다.
- **여는 길.** 상태 표시줄의 아이콘을 누르거나 `diagnostics::Deploy`를 돌린다. 문서의 글은 그 키를 Windows/Linux에서 `ctrl-shift-m`이라 적는다 \[W](`Z:docs/src/multibuffers.md:39`). 고정 커밋의 키맵에서 `ctrl-shift-m`은 문맥 `Workspace`의 `diagnostics::Deploy`다(키맵 698행). 13.6절과 13.7절이 문서 사이트에서 읽은 [W]의 키와 같다.
- **지금 파일만.** `diagnostics::DeployCurrentFile`(설명: 지금 포커스가 있는 파일의 프로젝트 진단 보기를 연다). 키맵에 묶음이 없고, 고정 커밋의 문서는 이 동작을 적지 않는다.
- **상태 표시줄 단추.** `diagnostics.button`의 기본값은 true다: 상태 표시줄에 프로젝트 진단 단추를 보인다(`Z:docs/src/reference/all-settings.md:3032-3056`, `Z:assets/settings/default.json:1752-1754`).
- **outline 패널.** 프로젝트 진단 multibuffer를 볼 때 outline 패널은 언어 서버가 알린 오류와 경고 모두의 요약을 보인다(`Z:docs/src/outline-panel.md:46-48`, 14.2절).
- **확인하지 못한 것.**
  - 상태 표시줄 단추에 보이는 것(오류와 경고의 수인지, 아이콘뿐인지)과 그 자리.
  - 진단 보기가 가운데 pane의 항목(탭)으로 열리는지 dock의 패널로 열리는지. 문서는 "pane"과 multibuffer라고만 적는다. `editor::ToggleDiagnostics`(설명: 진단 패널을 켜고 끈다, 13.6절)가 이 보기를 가리키는지.
  - 이미 열려 있을 때 `diagnostics::Deploy`가 하는 일.
  - 언어 서버가 없거나 아직 답하지 않은 동안, 그리고 진단이 하나도 없을 때 보기에 보이는 것.
  - 모으는 파일의 범위(열린 파일만인지, 언어 서버가 알린 것 모두인지). 문서는 "프로젝트 전체의 오류"라고만 적는다.

### 19.3 보기의 모양: multibuffer와 발췌

- **multibuffer.** 여러 파일의 발췌(excerpt)를 한 편집기에 모은 것이다. 평범한 파일처럼 고치고, 고친 것은 그 파일의 다른 열린 사본에 반영되며 저장할 수 있다(`Z:docs/src/multibuffers.md:21`). 발췌 사이에는 나누는 줄(divider)이 있다(`:29`).
- 프로젝트 검색의 결과 multibuffer는 맞는 줄마다 발췌가 하나라고 적는다(`:35`). 진단 보기의 발췌가 무엇마다 하나인지는 적지 않는다.
- **발췌의 줄 수.** `excerpt_context_lines`(기본 2, 1~32, 범위 밖의 값은 그 범위로 잘린다)는 발췌에 보이는 문맥 줄 수다. `expand_excerpt_lines`(기본 5)는 발췌를 넓히는 기본 줄 수다(`Z:docs/src/reference/all-settings.md:2411-2429`, `Z:assets/settings/default.json:503-506`).
- **경고.** `diagnostics.include_warnings`의 기본값은 true다: 경고를 기본으로 보인다(`Z:docs/src/reference/all-settings.md:3056-3057`, `Z:assets/settings/default.json:1755-1758`). 켜고 끄는 동작은 `diagnostics::ToggleWarnings`(설명: 경고 수준의 진단 표시를 켜고 끈다)이고 키맵에 묶음이 없다.
- **새로 고침.** `diagnostics::ToggleDiagnosticsRefresh`(설명: 진단의 자동 새로 고침을 켜고 끈다)는 문맥 `Diagnostics`에서 `ctrl-r`이다(키맵 1421-1424행). 문서는 이 동작을 적지 않는다.
- **확인하지 못한 것.**
  - 파일마다의 묶음과 그 머리(파일 이름, 경로, 수)의 모양. 발췌의 차례(파일 차례인지 심각도 차례인지).
  - 발췌 안에서 진단을 보이는 방식(밑줄만인지, 메시지 글이 함께인지).
  - 자동 새로 고침의 기본값과, 꺼져 있을 때 보기가 보이는 것.
  - 경고를 끈 상태가 보기의 어디에 보이는지. 보기에 도구 막대의 단추가 있는지.

### 19.4 위치로 가기

- **원본 파일로.** `Z:docs/src/multibuffers.md:27-31`의 Navigating to the Source File:
  - 발췌 사이의 나누는 줄을 누르거나, 커서를 발췌에 두고 `editor::OpenExcerpts`를 돌리면 원본 파일로 간다. 커서가 여럿이면 커서마다 그 아래의 원본 파일을 연다.
  - 발췌를 두 번 눌러 열려면 `double_click_in_multibuffer`를 `open`으로 한다. 기본값은 `select`이고, 그때 두 번 누르기는 평범한 버퍼처럼 낱말을 고른다. `open`이면 `alt`를 누른 채 두 번 누를 때 고르기다(`Z:docs/src/reference/all-settings.md:962-984`, `Z:assets/settings/default.json:744-752`).
- **키맵.** 문맥 `!AcpThread > Editor && mode == full`에서 `alt-enter`가 `editor::OpenExcerpts`, `shift-enter`가 `editor::ExpandExcerpts`, `ctrl-alt-enter`가 `editor::OpenExcerptsSplit`이다(키맵 951-956행). 설명: `editor::OpenExcerpts`는 지금 파일에서 발췌를 연다. 다른 둘의 설명은 읽지 않았다.
- **preview.** `preview_tabs.enable_preview_from_multibuffer`의 기본값은 true다: multibuffer에서 연 파일을 preview로 연다(`Z:docs/src/reference/all-settings.md:4565-4571`, 9.5절).
- **편집기 안의 다음·이전 진단.** 고정 커밋의 키맵에서 `f8`은 `editor::GoToDiagnostic`, `shift-f8`은 `editor::GoToPreviousDiagnostic`이고 문맥은 `Editor`다. 두 묶음에는 인자 `severity`(`min` `hint`, `max` `error`)가 붙어 있다(키맵 566-567행). 인자의 뜻은 문서에 없다. 13.3절과 13.7절은 문서 사이트만 읽어 이 두 키를 확인하지 못했다고 적었다. 그 절의 표는 고치지 않았다.
- **확인하지 못한 것.**
  - 진단 보기의 행에서 `enter`가 하는 일. 나누는 줄 밖의 진단 한 줄을 누를 때 하는 일.
  - 원본 파일로 갈 때 원본의 캐럿 자리와 포커스.
  - 진단 보기 안에서 `f8`과 `shift-f8`이 진단 사이를 옮기는지, 발췌와 파일을 넘는지.

### 19.5 Windows 기본 키

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 열기(19.2) | `diagnostics::Deploy` | `ctrl-shift-m` | `Workspace` | 키맵 698행 [키맵]. Z:docs/src/multibuffers.md:39도 같은 키를 적는다 [W] |
| 열기(19.2) | `diagnostics::DeployCurrentFile` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 진단 패널(19.2) | `editor::ToggleDiagnostics` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions(13.6절) |
| 경고(19.3) | `diagnostics::ToggleWarnings` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 새로 고침(19.3) | `diagnostics::ToggleDiagnosticsRefresh` | `ctrl-r` | `Diagnostics` | 키맵 1424행 [키맵] |
| 원본으로(19.4) | `editor::OpenExcerpts` | `alt-enter` | `!AcpThread > Editor && mode == full` | 키맵 954행 [키맵] |
| 원본으로(19.4) | `editor::OpenExcerptsSplit` | `ctrl-alt-enter` | `!AcpThread > Editor && mode == full` | 키맵 956행 [키맵] |
| 발췌(19.4) | `editor::ExpandExcerpts` | `shift-enter` | `!AcpThread > Editor && mode == full` | 키맵 955행 [키맵] |
| 다음과 이전(19.4) | `editor::GoToDiagnostic` | `f8` | `Editor` | 키맵 566행 [키맵]. 인자 `severity` |
| 다음과 이전(19.4) | `editor::GoToPreviousDiagnostic` | `shift-f8` | `Editor` | 키맵 567행 [키맵]. 인자 `severity` |

- **같은 키의 다른 묶음.** `ctrl-shift-m`은 `NotebookEditor`에서 다른 동작이다(키맵 1653, 1676행). `ctrl-r`은 `Workspace`에서 `projects::OpenRecent`다(키맵 648행). `alt-enter`, `shift-enter`, `ctrl-alt-enter`는 문맥 없는 묶음(키맵 23, 24행)과 `Editor && mode == full`(키맵 131행), 완성 메뉴(키맵 843행) 같은 다른 문맥에도 있다. 어느 것이 도는지는 8.1절의 규칙을 따른다.

## 20. 디버거 패널의 배치와 도구 막대 기준

근거, 출처 표기, 키의 표시는 19.1절과 같다. 2.11절을 넓힌다.

### 20.1 패널의 자리와 여는 동작

- **자리.** `debugger.dock`의 기본값은 `bottom`이고 `left`, `right`도 된다. `default_width` 300은 왼쪽이나 오른쪽에 둘 때, `default_height` 300은 아래에 둘 때의 기본 크기다(`Z:docs/src/debugger.md:174-201`, `Z:assets/settings/default.json:3002-3012`). 2.8절의 표와 같다. 설정 창에서는 Panels → Debugger Panel에 있다(`Z:docs/src/debugger.md:176-177`).
- 블로그는 패널을 끌어 다른 자리로 옮길 수 있다고 적는다(https://zed.dev/blog/debugger).
- **`debugger.button`.** 기본 true. 문서가 두 곳에서 다르게 적는다: 상태 표시줄의 디버그 단추(`Z:docs/src/debugger.md:186`, `Z:docs/src/visual-customization.md:609-613`)와 "debugger toolbar"의 단추(`Z:docs/src/debugger.md:269`).
- **여는 키.** `debug_panel::ToggleFocus`(설명: 디버그 패널의 포커스를 켜고 끈다)는 문맥 `Workspace`의 `ctrl-shift-d`다(키맵 702행). 실행과 시험의 안내도 Linux/Windows에서 `Ctrl+Shift+D`가 디버그 패널을 열어 구성을 고르게 한다고 적는다 \[W](`Z:docs/src/running-testing.md:27`). `debug_panel::Toggle`(설명: 디버그 패널을 켜고 끈다)은 키맵에 묶음이 없다.
- **확인하지 못한 것.** 세션이 없을 때 패널이 보이는 것. 세션을 시작할 때 패널이 저절로 보이는지.

### 20.2 패널의 하위 영역

- 블로그: threads, variables, breakpoints, call stack 같은 영역이 있고, 탭을 끌어 원하는 차례로 바꾼다(2.11절. 2026-11-22에 다시 읽었다). 블로그는 메모리 보기를 앞으로의 일로 적는다.
- IntelliJ 이전 안내: 디버그 패널은 변수, 호출 스택, 중단점을 보인다(`Z:docs/src/migrate/intellij.md:258`).
- 중단점: 프로젝트에서 켠 중단점 모두가 디버그 세션 UI의 "Breakpoints" 항목에 나열되고, 그 항목에서 예외 중단점도 다룬다(`Z:docs/src/debugger.md:163-164`).
- 용어집: `RunningState`는 디버그 세션의 보기 모두를 직접 다루고, `VariableList`는 변수와 watch 목록 보기다. `Console`, `Terminal`, `BreakpointList`의 풀이는 TODO다(`Z:docs/src/development/glossary.md:112-122`).
- `D:all-actions`의 포커스 동작은 영역 일곱을 이름으로 든다: `debugger::FocusBreakpointList`(중단점 목록), `debugger::FocusConsole`(디버거 콘솔), `debugger::FocusFrames`(호출 스택의 프레임), `debugger::FocusLoadedSources`(읽어 들인 소스), `debugger::FocusModules`(읽어 들인 모듈), `debugger::FocusTerminal`(터미널), `debugger::FocusVariables`(변수). 일곱 모두 키맵에 묶음이 없다.
- 키맵에는 영역의 문맥이 셋 있다: `VariableList`(키맵 1188-1199행), `BreakpointList`(키맵 1202-1209행), `DebugConsole > Editor`(키맵 1428-1433행). 묶음은 20.6절에 있다. 2.11절이 그 가운데 다섯을 이미 적었다.
- `debugger::ToggleExpandItem`(설명: 디버거 UI에서 고른 항목의 펼침을 켜고 끈다)은 문맥 `DebugPanel`의 `shift-alt-escape`다(키맵 1184행).
- `variable_list::GoToMemory`(설명: 변수의 메모리 자리로 간다)는 `D:all-actions`에 있고 키맵에 묶음이 없다.
- **확인하지 못한 것.**
  - 영역이 처음에 놓이는 꼴(탭인지 나란한 칸인지), 그 차례, 처음에 보이는 영역.
  - 블로그가 든 threads 영역과 포커스 동작 일곱의 짝. 목록에 threads의 포커스 동작은 없다.
  - 메모리 보기가 이 커밋에 있는지.

### 20.3 도구 막대

- 고정 커밋의 문서와 블로그는 디버그 패널 도구 막대의 단추를 나열하지 않는다. 문서가 적는 패널의 단추는 오른쪽 위의 "+"뿐이다: 20.4절의 대화상자를 연다(`Z:docs/src/debugger.md:42`, 2.11절).
- 세션을 다루는 동작은 `D:all-actions`에 있다(설명은 괄호 안): `debugger::Continue`(모든 스레드를 다음 중단점까지 계속), `debugger::Pause`(돌고 있는 프로그램을 멈춘다), `debugger::Stop`(디버그 세션을 멈춘다), `debugger::Restart`(지금 세션을 다시 시작한다), `debugger::RerunSession`(지금 세션을 같은 구성으로 다시 돌린다), `debugger::Rerun`(마지막 세션을 다시 돌린다), `debugger::StepOver`, `debugger::StepInto`, `debugger::StepOut`, `debugger::StepBack`(앞 문장으로 돌아간다), `debugger::Detach`(돌고 있는 프로세스에서 디버거를 뗀다), `debugger::ToggleIgnoreBreakpoints`(모든 중단점을 무시할지 켜고 끈다). 이 동작들이 도구 막대의 단추인지는 문서에 없다. 키는 2.11절과 20.6절에 있다.
- 아이콘 폴더에 디버거 아이콘의 이름이 있다(2.10절: `debug_continue`, `debug_pause`, `debug_step_over`, `debug_step_into`, `debug_step_out`, `debug_detach`, `debug_ignore_breakpoints` 같은 것). 이름이 있다는 것으로 단추의 구성과 차례를 정하지 않는다.
- 디버그 중에 변수 값을 줄 안에 보이는 표시(`inlay_hints.show_value_hints`, 기본 true)는 편집기 도구 막대의 Editor Controls 메뉴에서 켜고 끈다(`Z:docs/src/debugger.md:303-319`). 디버그 패널의 도구 막대가 아니다.
- **확인하지 못한 것.** 도구 막대 단추의 구성, 차례, 자리. 세션의 상태(실행 중, 정지 중)에 따라 단추가 꺼지거나 바뀌는지. `debugger::Restart`와 `debugger::RerunSession`의 차이.

### 20.4 새 세션 대화상자 (new process modal)

- **여는 길.** `debugger::Start`(설명: 새 디버깅 세션을 시작한다)는 "new process modal"을 연다. 그 모달은 지금 프로젝트에 미리 구성된 디버그 작업의 목록을 문맥에 따라 보인다. 디버그 작업은 시험, 진입점(`main` 함수 같은 것)과 그 밖의 원천에서 만들어진다(`Z:docs/src/debugger.md:40`). 디버그 패널 오른쪽 위의 "+" 단추도 같은 모달을 연다(`:42`). 키는 2.11절의 `f4`다.
- **목록의 원천.** 프로젝트 뿌리의 `.zed/debug.json`의 구성이 목록에 나오고, 그 파일에 구성이 없으면 `.vscode/launch.json`의 구성을 보인다(`:44-63`). 사용자 설정 옆의 전역 `debug.json`의 구성은 모든 작업공간에 합쳐져 "New Debug Session" 대화상자에 나온다(`:65-73`). 언어의 `debuggers` 배열의 차례가 그 모달에서 쓸 수 있는 디버거의 차례다(`Z:docs/src/extensions/languages.md:35`).
- **탭.** 키맵의 문맥 `RunModal`에서 `alt-1`~`alt-4`가 `new_process_modal::ActivateTaskTab`, `new_process_modal::ActivateDebugTab`, `new_process_modal::ActivateAttachTab`, `new_process_modal::ActivateLaunchTab`이다(키맵 1620-1625행). `D:all-actions`의 그 네 동작에는 설명이 없다. Zed 개발 안내는 그 모달에서 `Debug` 탭을 고른다고 적는다(`Z:docs/src/development/debuggers.md:13`). 같은 문맥에서 `ctrl-tab`과 `ctrl-shift-tab`은 `pane::ActivateNextItem`과 `pane::ActivatePreviousItem`이다(키맵 1436-1440행).
- **실행하기와 붙기.** 디버거는 프로그램의 새 인스턴스를 실행하거나(launch) 돌고 있는 프로세스에 붙는다(attach)(`Z:docs/src/debugger.md:75-83`). 구성 예의 주석은 `request`가 `attach`이고 프로세스 id가 없으면 프로세스 picker를 보인다고 적는다(지금은 node만, `:99-100`).
- **확인하지 못한 것.**
  - 탭이 보이는 차례와 이름. `alt-1`~`alt-4`의 차례가 탭의 차례인지.
  - Launch 탭과 Attach 탭의 칸(프로그램, 인자, 작업 폴더 같은 것)과 그 모양. 확정과 취소의 단추와 키.
  - 모달의 자리와 크기. 닫는 키: 문맥 없는 `escape`는 `menu::Cancel`이다(키맵 21행). 그 묶음이 이 모달을 닫는지.
  - 고른 구성이 시작되지 못했을 때의 표시.

### 20.5 세션 목록과 스레드 고르기

- **세션.** `debugger::ToggleSessionPicker`(설명: 세션 picker 드롭다운을 켜고 끈다)는 문맥 `DebugPanel`의 `ctrl-i`다(키맵 1179-1183행).
- **스레드.** `debugger::ToggleThreadPicker`(설명: 스레드 picker 드롭다운을 켜고 끈다)는 같은 문맥의 `ctrl-t`다(키맵 1182행).
- 구성 예의 주석은 구성의 `label`이 디버그 패널과 새 세션 대화상자 안에서 세션을 가리키는 이름으로 쓰인다고 적는다(`Z:docs/src/debugger.md:94`).
- 용어집: `DapStore`는 디버거 세션들을 다루고, `debugger::Session`은 세션 하나의 수명과 DAP 통신을, `DebugSession`은 세션의 UI와 실행 상태를 다룬다(`Z:docs/src/development/glossary.md:114-117`).
- 분할한 pane이 여럿이면 디버거는 활성 디버그 줄을 한 pane에 보이고 다른 pane의 배치를 지킨다(`Z:docs/src/debugger.md:166-172`).
- **확인하지 못한 것.** 세션 picker의 항목에 보이는 것(이름, 상태)과 차례. 세션이 여럿일 때 패널이 보이는 것. 끝난 세션이 목록에 남는지.

### 20.6 Windows 기본 키

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 패널(20.1) | `debug_panel::ToggleFocus` | `ctrl-shift-d` | `Workspace` | 키맵 702행 [키맵]. Z:docs/src/running-testing.md:27도 같은 키를 적는다 [W] |
| 패널(20.1) | `debug_panel::Toggle` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 새 세션(20.4) | `debugger::Start` | `f4` | 없음 | 2.11절, 키맵 35행 [키맵] |
| 새 세션(20.4) | `new_process_modal::ActivateTaskTab` | `alt-1` | `RunModal` | 키맵 1622행 [키맵] |
| 새 세션(20.4) | `new_process_modal::ActivateDebugTab` | `alt-2` | `RunModal` | 키맵 1623행 [키맵] |
| 새 세션(20.4) | `new_process_modal::ActivateAttachTab` | `alt-3` | `RunModal` | 키맵 1624행 [키맵] |
| 새 세션(20.4) | `new_process_modal::ActivateLaunchTab` | `alt-4` | `RunModal` | 키맵 1625행 [키맵] |
| 새 세션(20.4) | `pane::ActivateNextItem` | `ctrl-tab` | `RunModal` | 키맵 1439행 [키맵] |
| 새 세션(20.4) | `pane::ActivatePreviousItem` | `ctrl-shift-tab` | `RunModal` | 키맵 1440행 [키맵] |
| 세션과 스레드(20.5) | `debugger::ToggleSessionPicker` | `ctrl-i` | `DebugPanel` | 키맵 1183행 [키맵] |
| 세션과 스레드(20.5) | `debugger::ToggleThreadPicker` | `ctrl-t` | `DebugPanel` | 키맵 1182행 [키맵] |
| 하위 영역(20.2) | `debugger::ToggleExpandItem` | `shift-alt-escape` | `DebugPanel` | 키맵 1184행 [키맵] |
| 하위 영역(20.2) | `debugger::FocusBreakpointList` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 하위 영역(20.2) | `debugger::FocusConsole` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 하위 영역(20.2) | `debugger::FocusFrames` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 하위 영역(20.2) | `debugger::FocusLoadedSources` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 하위 영역(20.2) | `debugger::FocusModules` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 하위 영역(20.2) | `debugger::FocusTerminal` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 하위 영역(20.2) | `debugger::FocusVariables` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 변수 목록(20.2) | `variable_list::CollapseSelectedEntry` | `left` | `VariableList` | 키맵 1191행 [키맵] |
| 변수 목록(20.2) | `variable_list::ExpandSelectedEntry` | `right` | `VariableList` | 키맵 1192행 [키맵] |
| 변수 목록(20.2) | `variable_list::EditVariable` | `enter` | `VariableList` | 2.11절, 키맵 1193행 [키맵] |
| 변수 목록(20.2) | `variable_list::CopyVariableValue` | `ctrl-c` | `VariableList` | 키맵 1194행 [키맵] |
| 변수 목록(20.2) | `variable_list::CopyVariableName` | `ctrl-alt-c` | `VariableList` | 키맵 1195행 [키맵] |
| 변수 목록(20.2) | `variable_list::RemoveWatch` | `delete`, `backspace` | `VariableList` | 키맵 1196, 1197행 [키맵] |
| 변수 목록(20.2) | `variable_list::AddWatch` | `alt-enter` | `VariableList` | 2.11절, 키맵 1198행 [키맵] |
| 중단점 목록(20.2) | `debugger::ToggleEnableBreakpoint` | `space` | `BreakpointList` | 2.11절, 키맵 1205행 [키맵] |
| 중단점 목록(20.2) | `debugger::UnsetBreakpoint` | `backspace` | `BreakpointList` | 2.11절, 키맵 1206행 [키맵] |
| 중단점 목록(20.2) | `debugger::PreviousBreakpointProperty` | `left` | `BreakpointList` | 키맵 1207행 [키맵] |
| 중단점 목록(20.2) | `debugger::NextBreakpointProperty` | `right` | `BreakpointList` | 키맵 1208행 [키맵] |
| 콘솔(20.2) | `menu::Confirm` | `enter` | `DebugConsole > Editor` | 키맵 1431행 [키맵] |
| 콘솔(20.2) | `console::WatchExpression` | `alt-enter` | `DebugConsole > Editor` | 키맵 1432행 [키맵] |
| 세션(20.3) | `debugger::Restart` | 묶음이 없다 | 해당 없음 | 2.11절. 키맵. 동작은 D:all-actions |
| 세션(20.3) | `debugger::StepBack` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 세션(20.3) | `debugger::Detach` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 세션(20.3) | `debugger::ToggleIgnoreBreakpoints` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |

- 세션 중과 정지 중의 키(`f5`, `f6`, `shift-f5`, `ctrl-shift-f5`, `f10`, `f11`, `shift-f11`)와 중단점을 거는 키(`f9`, `shift-f9`)는 2.11절의 표에 있다. 이 표는 되풀이하지 않는다.
- **같은 키의 다른 묶음.** `ctrl-i`는 `Editor`에서 `editor::ShowSignatureHelp`다(22.5절). `ctrl-t`는 `Workspace`에서 `project_symbols::Toggle`이다(키맵 691행). `ctrl-tab`과 `ctrl-shift-tab`은 `Workspace`에서 탭 전환이다(9.9절). `alt-1`~`alt-9`는 `Workspace`에서 `workspace::ActivatePane`이고(키맵 663-671행) `Pane`에서 `pane::ActivateItem`이다(키맵 493-501행). `shift-alt-escape`는 `AcpThread`에서 다른 동작이다(키맵 260행).

## 21. 설정 컨트롤 기준

근거, 출처 표기, 키의 표시는 19.1절과 같다. 3.2절을 넓힌다.

### 21.1 컨트롤의 종류

- **조사 때 읽은 것.** 컨트롤은 toggle, dropdown, text field, +/- stepper가 있는 숫자 칸, 글꼴마다 그 글꼴로 미리 보이는 글꼴 선택기다(3.2절, 릴리스 노트).
- **블로그**(https://zed.dev/blog/settings-ui, 2025-12-12, 2026-11-22에 다시 읽음). 창은 왼쪽에 범주, 오른쪽에 컨트롤이다. 화면은 드롭다운, 토글, 글 칸 같은 작은 부품으로 되어 있다고 적고, 다른 곳에서 picker와 단추도 든다. 숫자 칸과 stepper는 이 글에 없다.
- **고정 커밋의 문서.**
  - 검색 칸에 치면 맞는 설정이 설명, 컨트롤과 함께 나온다(`Z:docs/src/configuring-zed.md:21`). 컨트롤의 종류는 적지 않는다.
  - 항목은 JSON 키가 아니라 이름으로 보인다. 예: "Threads Sidebar Position"을 찾으면 `agent.threads_sidebar.position`을 쓴다(`Z:docs/src/ai/parallel-agents.md:22`).
  - 범주는 쪽의 길로 적는다: Panels → Debugger Panel(`Z:docs/src/debugger.md:176`), Panels > Git Panel과 Version Control(`Z:docs/src/git.md:37-40`), Languages & Tools > Miscellaneous(`:72`).
  - 글이 컨트롤을 다루는 말은 "바꾼다"와 "끈다"다: Git 패널의 자리는 **Git Panel Dock**을 바꾸고(`:44`), 낱말 비교 강조는 **Word Diff Enabled**를 끈다(`:72`). 그 글은 컨트롤의 종류를 이름으로 적지 않는다.
- **값의 범위.** 설정 문서가 설정마다 적는다. 예: `ui_font_size`는 6~100의 정수(`Z:docs/src/reference/all-settings.md:7493-7501`), `buffer_font_size`는 6~100(`:683-691`). 범위 밖의 값을 가까운 끝으로 자르는(clamp) 설정이 있다: `agent.threads_sidebar.default_width`(200~800, `:170-178`), `excerpt_context_lines`(1~32, `:2421-2429`), 비활성 pane의 불투명도(0.0~1.0, `:57`). 이것은 파일의 값을 다루는 규칙이고 1.3절의 충돌과 같은 꼴이다. 컨트롤이 범위 밖의 입력을 다루는 방식은 적지 않는다(21.2절).
- **확인하지 못한 것.**
  - 숫자 칸의 모양: stepper의 한 걸음, 범위 끝에서 단추가 꺼지는지, 단위의 표시, 값을 칠 수 있는지.
  - 고르기(드롭다운)의 항목 글과 차례. 켜고 끄기의 모양. 글 칸의 값이 쓰이는 때(칠 때마다인지, 확정할 때인지).
  - 컨트롤 곁의 설명 글의 자리. 기본값과 다른 값의 표시(3.2절도 확인하지 못했다).

### 21.2 값을 쓰는 때와 잘못된 값

- 설정 창에서 바꾸면 설정 파일에 저절로 저장된다(`Z:docs/src/configuring-zed.md:21`, 3.1절). 설정 창에 아직 없는 설정은 JSON 파일로만 고친다(`:23`).
- 설정 창에서 바꾼 것은 모든 릴리스 채널에 적용된다(`:100`).
- 설정 항목으로 바로 가는 링크 `zed://settings/<설정 이름>`이 있다(`:102-110`).
- 깨진 파일의 경고 배너, 낡은 키의 이주 배너, 기본값으로 되돌리기는 3.1절과 3.2절에 있다.
- 블로그는 설정이 그냥 비어 있는 것과 일부러 "없음"으로 둔 것을 가르는 일을 적는다. 화면에서 그 둘이 어떻게 보이는지는 적지 않는다.
- **확인하지 못한 것.**
  - 컨트롤에 범위 밖이거나 꼴이 틀린 값을 넣을 때의 표시: 받지 않는지, 잘라 넣는지, 칸에 오류를 보이는지. 문서는 파일의 값을 자르는 설정만 적는다(21.1절).
  - 파일에 잘못된 값이 있을 때 그 항목의 컨트롤이 보이는 것.
  - 파일 밖에서 고친 값을 창이 따라 바꾸는 때.

### 21.3 창 안의 이동

- 블로그는 키보드 이동의 대부분을 화면 부품 안에 두었다고 적는다. 어느 키인지는 적지 않는다.
- 키맵의 문맥은 둘이다: `SettingsWindow`(키맵 1540-1564행)와 `SettingsWindow > NavigationMenu`(키맵 1575-1589행). 3.2절의 키 표가 이미 든 것(`ctrl-,`, `ctrl-f`, 창 안의 `ctrl-,`, `ctrl-1`~`ctrl-0`, `escape`, `ctrl-w`) 밖의 묶음은 21.4절에 있다: 창 줄이기, 탐색 막대와 내용 사이의 포커스 바꾸기, 앞뒤 파일, 탐색 메뉴 안의 위아래와 펴기·접기와 처음·끝.
- 설명: `settings_editor::ToggleFocusNav`는 탐색 막대와 주 내용 사이의 포커스를 바꾼다. `settings_editor::FocusNextNavEntry`와 `settings_editor::FocusPreviousNavEntry`는 다음(앞) 탐색 항목에 포커스를 주고 열되 포커스를 내용으로 옮기지 않는다. `settings_editor::FocusFile`에는 설명이 없다.
- 설정 창의 파일 고르기에는 **User** 탭과 **Project** 탭이 있다(`Z:docs/src/ai/skills.md:18`). 3.2절의 `ctrl-1`~`ctrl-0`이 그 파일을 고른다.
- **확인하지 못한 것.** 내용 쪽에서 컨트롤 사이를 옮기는 키와 그 차례. 컨트롤 안의 키(숫자 칸의 위아래, 드롭다운을 여는 키, 토글을 바꾸는 키).

### 21.4 Windows 기본 키

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 창(21.3) | `settings_editor::Minimize` | `ctrl-m` | `SettingsWindow` | 키맵 1545행 [키맵] |
| 창(21.3) | `settings_editor::ToggleFocusNav` | `left`, `ctrl-shift-e` | `SettingsWindow` | 키맵 1548, 1549행 [키맵] |
| 파일(21.3) | `settings_editor::FocusPreviousFile` | `ctrl-pageup` | `SettingsWindow` | 키맵 1561행 [키맵] |
| 파일(21.3) | `settings_editor::FocusNextFile` | `ctrl-pagedown` | `SettingsWindow` | 키맵 1562행 [키맵] |
| 탐색 메뉴(21.3) | `settings_editor::FocusPreviousNavEntry` | `up`, `shift-tab` | `SettingsWindow > NavigationMenu` | 키맵 1578, 1579행 [키맵] |
| 탐색 메뉴(21.3) | `settings_editor::FocusNextNavEntry` | `down`, `tab` | `SettingsWindow > NavigationMenu` | 키맵 1580, 1581행 [키맵] |
| 탐색 메뉴(21.3) | `settings_editor::ExpandNavEntry` | `right` | `SettingsWindow > NavigationMenu` | 키맵 1582행 [키맵] |
| 탐색 메뉴(21.3) | `settings_editor::CollapseNavEntry` | `left` | `SettingsWindow > NavigationMenu` | 키맵 1583행 [키맵] |
| 탐색 메뉴(21.3) | `settings_editor::FocusPreviousRootNavEntry` | `pageup` | `SettingsWindow > NavigationMenu` | 키맵 1584행 [키맵] |
| 탐색 메뉴(21.3) | `settings_editor::FocusNextRootNavEntry` | `pagedown` | `SettingsWindow > NavigationMenu` | 키맵 1585행 [키맵] |
| 탐색 메뉴(21.3) | `settings_editor::FocusFirstNavEntry` | `home` | `SettingsWindow > NavigationMenu` | 키맵 1586행 [키맵] |
| 탐색 메뉴(21.3) | `settings_editor::FocusLastNavEntry` | `end` | `SettingsWindow > NavigationMenu` | 키맵 1587행 [키맵] |
| 컨트롤(21.1) | 숫자 칸, 고르기, 켜고 끄기, 글 칸 안의 키 | 확인하지 못함 | 확인하지 못함 | 키맵에서 그 문맥을 찾지 못했다. 문서에 없다 |

- 3.2절의 키 표가 `ctrl-,`, `ctrl-alt-,`, 창 안의 `ctrl-f`와 `ctrl-,`, `ctrl-1`~`ctrl-0`, `escape`와 `ctrl-w`를 싣는다. 이 표는 되풀이하지 않는다.
- **같은 키의 다른 묶음.** `left`는 `SettingsWindow`에서 `settings_editor::ToggleFocusNav`이고 그 아래 층 `SettingsWindow > NavigationMenu`에서 `settings_editor::CollapseNavEntry`다. 8.1절의 규칙으로는 아래 층의 묶음이 이긴다. 실제로 도는 동작은 확인하지 못했다. `ctrl-shift-e`는 `Workspace`에서 `project_panel::ToggleFocus`다(키맵 699행). `ctrl-pageup`과 `ctrl-pagedown`은 `Pane`에서 탭 전환이다(키맵 503-504행, 9.9절). `ctrl-m`은 `NotebookEditor`에서 다른 동작이다(키맵 1652, 1675행).

## 22. 서명 도움 (signature help) 기준

근거, 출처 표기, 키의 표시는 19.1절과 같다. 12.4절의 "서명 도움"을 넓힌다.

### 22.1 뜨는 때

- **손으로.** `editor::ShowSignatureHelp`(설명: 지금 함수의 서명 도움을 보인다)는 문맥 `Editor`의 `ctrl-i`다(키맵 116행). 12.4절은 문서 사이트만 읽어 이 동작의 키를 적지 않았다.
- **저절로.** `auto_signature_help`의 기본값은 false다: 켜면 괄호 안에 있을 때 메서드 서명을 보인다. `show_signature_help_after_edits`의 기본값도 false다: 켜면 완성이나 괄호 짝을 넣은 뒤 서명 도움을 보인다. `auto_signature_help`가 켜져 있으면 이것도 켜진 것으로 다룬다(`Z:docs/src/reference/all-settings.md:515-529`, `Z:assets/settings/default.json:427-434`). 12.4절과 같다.
- **지연.** `hover_popover_delay`(기본 300ms)는 `auto_signature_help`가 켜졌을 때의 서명 도움에도 적용된다(`Z:docs/src/reference/all-settings.md:3660-3666`, `Z:assets/settings/default.json:151-153`).
- VS Code 이전 안내는 VS Code의 `editor.parameterHints.enabled`를 `auto_signature_help`에 맞세운다(`Z:docs/src/migrate/vs-code.md:64`).
- **확인하지 못한 것.** 서명 도움의 원천(언어 서버뿐인지). 괄호를 나가면 닫히는지. 함수 밖에서 `ctrl-i`를 누를 때.

### 22.2 자리와 모양

- `D:all-actions`의 설명은 그것을 "signature help popup"이라 부른다(22.3절의 두 동작). 떠 있는 창이다. 그 밖의 모양은 문서에 없다.
- **확인하지 못한 것.** 창의 자리(커서의 위인지 아래인지), 크기, 글의 구성(서명, 매개변수의 설명, 문서 글). 지금 인자의 표시(굵게인지, 색인지). 서명이 여럿일 때의 수 표시.

### 22.3 여러 서명

- `editor::SignatureHelpNext`(설명: 서명 도움 창에서 다음 서명으로 간다)와 `editor::SignatureHelpPrevious`(앞 서명으로 간다)는 문맥 `Editor && showing_signature_help && !showing_completions`에서 `down`과 `up`이다(키맵 902-906행).
- 그 문맥에는 `!showing_completions`가 든다. 완성 메뉴 안의 이동 묶음(12.6절)의 문맥에는 `showing_completions`가 든다. 두 문맥 속성이 참인 때는 확인하지 못했다(12.4절).
- **확인하지 못한 것.** 끝에서 도는지.

### 22.4 닫기

- 문서에 없다. `escape`는 문맥 `Editor`에서 `editor::Cancel`(설명: 지금 하던 일을 취소한다)이다(키맵 61행, 8.12절). 그 동작이 서명 도움을 닫는지는 확인하지 못했다.
- **확인하지 못한 것.** 닫는 키와 누르기. 창 밖을 누를 때. 커서가 괄호 밖으로 나갈 때.

### 22.5 Windows 기본 키

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 띄우기(22.1) | `editor::ShowSignatureHelp` | `ctrl-i` | `Editor` | 키맵 116행 [키맵] |
| 서명 사이(22.3) | `editor::SignatureHelpPrevious` | `up` | `Editor && showing_signature_help && !showing_completions` | 키맵 905행 [키맵] |
| 서명 사이(22.3) | `editor::SignatureHelpNext` | `down` | `Editor && showing_signature_help && !showing_completions` | 키맵 906행 [키맵] |
| 닫기(22.4) | 서명 도움 닫기 | 확인하지 못함 | 확인하지 못함 | 문서에 없다 |

- **같은 키의 다른 묶음.** `up`과 `down`은 `Editor`에서 캐럿 이동이고(8.12절) 완성 메뉴가 열려 있으면 메뉴 안의 이동이다(12.6절). `ctrl-i`는 `DebugPanel`에서 `debugger::ToggleSessionPicker`이고(20.6절) `AcpThread`, `Terminal`에서 다른 동작이다(키맵 254, 333, 1343행).

## 23. 에이전트 스레드 이력 기준

근거, 출처 표기, 키의 표시는 19.1절과 같다. 4.1절의 "스레드 제목과 기록"을 넓힌다.

### 23.1 목록과 여는 동작

- **Threads Sidebar.** 스레드는 프로젝트마다 묶여 보인다. 프로젝트마다 머리가 있는 칸이 있고, 그 아래 스레드가 제목, 상태 표시, 돌리는 에이전트와 함께 보인다(`Z:docs/src/ai/parallel-agents.md:14-16`). 터미널 스레드도 터미널 아이콘으로 같은 목록에 든다(`:18`).
  - 사이드바를 켜고 끄는 동작은 `multi_workspace::ToggleWorkspaceSidebar`(설명: 작업공간 전환 사이드바를 켜고 끈다)다(`:10`). 켜고 끄지 않고 포커스만 주는 것은 `multi_workspace::FocusWorkspaceSidebar`다(`:20`). 키는 23.4절에 있다.
  - 자리와 폭: `agent.threads_sidebar.position` 기본 `left`, `default_width` 300, `auto_open` true(폴더를 지금 창에 열 때 사이드바를 연다)(`Z:assets/settings/default.json:1191-1198`, `Z:docs/src/ai/parallel-agents.md:22-26`).
- **이력.** Thread History 보기는 보관한 것을 포함해 모든 스레드를 담는다. `agents_sidebar::ToggleThreadHistory`나 사이드바 아래 막대의 시계 아이콘으로 켜고 끈다(`:38`). 설명: 스레드 목록과 스레드 이력 사이를 바꾼다. 이력은 모든 프로젝트의 스레드를 시간 차례로 담는다(`Z:docs/src/ai/agent-panel.md:52`).
- **열기.** 사이드바의 스레드를 누르면 그 스레드로 바뀌고 에이전트 패널이 그 대화를 보인다(`Z:docs/src/ai/parallel-agents.md:30`). 이력에서 스레드를 누르면 스레드 목록으로 되돌리고 에이전트 패널에서 연다. 그 스레드가 지워진 Git worktree에서 돌았으면 worktree도 되살린다(`:40`).
- **사이드바 안의 키.** 문맥 `ThreadsSidebar`에서 `enter`와(찾는 중이 아닐 때) `space`는 `menu::Confirm`, `left`와 `right`는 `menu::SelectParent`와 `menu::SelectChild`다(키맵 755-775행). `menu::Confirm`이 스레드를 여는지는 문서에 없다.
- **스레드 전환.** `agents_sidebar::ToggleThreadSwitcher`(설명: 사이드바에 포커스가 있을 때 스레드 전환 창을 켜고 끈다)는 최근 스레드를 앞으로 돌고, `shift`를 함께 누르면 뒤로 돈다. 에이전트 패널과 사이드바 둘 다에서 된다(`:32`).
- **확인하지 못한 것.** 이력 보기가 사이드바의 목록 자리를 바꿔 차지하는지(설명은 "사이에서 바꾼다"뿐이다). 이력 보기를 닫는 다른 길.

### 23.2 항목에 보이는 것과 찾기

- 사이드바의 스레드 행에는 제목, 상태 표시, 돌리는 에이전트가 보인다(23.1절).
- 제목은 대화의 내용으로 저절로 만들어지고, 손으로 고치거나 다시 만들 수 있다(`Z:docs/src/ai/agent-panel.md:88-91`, 4.1절). 사이드바에서는 `agent::RenameSelectedThread`(설명: 고른 스레드의 이름을 바꾼다)가 있다.
- **찾기.** 사이드바에 포커스가 있을 때 `agents_sidebar::FocusSidebarFilter`(설명: 사이드바의 찾기 칸으로 포커스를 옮긴다)로 스레드를 찾는다(`Z:docs/src/ai/parallel-agents.md:20`). 이력에서도 찾을 수 있고, 찾기는 스레드 제목에 fuzzy로 맞춘다(`:44`).
- 이력에서 스레드를 되살리는 기능은 에이전트 통합에 따라 다르다(`Z:docs/src/ai/agent-panel.md:29`, 4.4절).
- **확인하지 못한 것.** 이력 행에 보이는 것(시각, 프로젝트, 에이전트, 상태)과 그 꼴. 시간 차례가 만든 때의 차례인지 마지막 활동의 차례인지. 날짜로 묶는지. 이력이 비었을 때의 표시. 이력의 상한.

### 23.3 보관, 되살리기, 지우기, 가져오기

- **보관.** 사이드바의 스레드 위에 포인터를 두면 나오는 보관 아이콘을 누르거나, 스레드를 골라 `agent::ArchiveSelectedThread`(설명: 고른 스레드를 보관한다)를 쓴다. 도는 스레드는 끝날 때까지 이력으로 옮길 수 없다(`Z:docs/src/ai/parallel-agents.md:36`).
- **되살리기.** 23.1절의 "열기"다.
- **지우기.** 이력에서 스레드 위에 포인터를 두고 휴지통 아이콘을 누른다. 대화 기록과 그 worktree 자료를 지우고 되돌릴 수 없다(`:42`). 동작은 `agent::RemoveSelectedThread`(설명: 고른 스레드를 지운다)다.
- **가져오기.** 외부 에이전트의 스레드를 이력 보기의 도구 막대에 있는 가져오기 아이콘으로 가져온다(`:46-50`, `Z:docs/src/ai/external-agents.md:186-194`). 가져온 스레드는 보관된 항목이고, 열면 되살아난다(`Z:docs/src/ai/external-agents.md:192`).
- **worktree.** 연결된 worktree에서 돈 스레드를 이력으로 옮기면, 그 worktree를 쓰는 다른 활성 스레드가 없을 때 worktree의 Git 상태를 저장하고 디스크에서 지운다. 되살리면 worktree도 되살린다(`Z:docs/src/ai/parallel-agents.md:92`).
- 키맵에는 문맥 `ThreadHistory`(키맵 395-400행)와 `ThreadsArchiveView`(키맵 402-407행)가 따로 있다. 문서의 Thread History 보기가 어느 문맥인지는 확인하지 못했다.
- **확인하지 못한 것.** 지울 때의 확인 창. 이력 보기 안에서 보관 키가 하는 일.

### 23.4 Windows 기본 키

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 사이드바(23.1) | `multi_workspace::ToggleWorkspaceSidebar` | `ctrl-alt-j` | `Workspace` | 키맵 675행 [키맵] |
| 사이드바(23.1) | `multi_workspace::FocusWorkspaceSidebar` | `ctrl-alt-;` | `Workspace` | 키맵 676행 [키맵] |
| 이력(23.1) | `agents_sidebar::ToggleThreadHistory` | `ctrl-g` | `ThreadsSidebar` | 키맵 763행 [키맵] |
| 열기(23.1) | `menu::Confirm` | `enter` | `ThreadsSidebar` | 키맵 761행 [키맵] |
| 열기(23.1) | `menu::Confirm` | `space` | `ThreadsSidebar && not_searching` | 키맵 774행 [키맵] |
| 이동(23.1) | `menu::SelectParent` | `left` | `ThreadsSidebar` | 키맵 759행 [키맵] |
| 이동(23.1) | `menu::SelectChild` | `right` | `ThreadsSidebar` | 키맵 760행 [키맵] |
| 전환(23.1) | `agents_sidebar::ToggleThreadSwitcher` | `ctrl-tab`, `ctrl-shift-tab` | `ThreadsSidebar` | 키맵 766, 767행 [키맵]. `ctrl-shift-tab`에는 인자 `select_last`가 붙어 있다. `AgentPanel`(키맵 227-228행)과 `ThreadSwitcher`(키맵 781-782행)에도 같은 묶음이 있다 |
| 찾기(23.2) | `agents_sidebar::FocusSidebarFilter` | `ctrl-f` | `ThreadsSidebar` | 키맵 762행 [키맵] |
| 이름(23.2) | `agent::RenameSelectedThread` | `shift-r` | `ThreadsSidebar && not_searching` | 키맵 775행 [키맵] |
| 새 스레드(23.1) | `agents_sidebar::NewThreadInGroup` | `ctrl-n` | `ThreadsSidebar` | 키맵 758행 [키맵] |
| 보관(23.3) | `agent::ArchiveSelectedThread` | `shift-backspace` | `ThreadsSidebar` | 키맵 764행 [키맵]. `ThreadsArchiveView`에도 같은 묶음이 있다(키맵 405행) |
| 지우기(23.3) | `agent::RemoveSelectedThread` | `ctrl-backspace` | `ThreadsSidebar` | 키맵 765행 [키맵] |
| 지우기(23.3) | `agent::RemoveSelectedThread` | `backspace` | `ThreadHistory` | 키맵 398행 [키맵] |

- **같은 키의 다른 묶음.** `ctrl-g`는 `Editor && mode == full`에서 `go_to_line::Toggle`이다(키맵 630행). `ctrl-f`, `ctrl-n`, `enter`, `space`, `left`, `right`는 다른 문맥에서 다른 동작이다(8.12절, 9.9절, 10.7절). `ctrl-tab`과 `ctrl-shift-tab`은 `Workspace`에서 탭 전환이다(9.9절). `ctrl-backspace`와 `shift-backspace`는 `Editor`에서 지우기다(8.12절).

## 24. 하위 보기 전환의 본보기 (확인할 것)

근거, 출처 표기, 키의 표시는 19.1절과 같다.

### 24.1 물음

3단계 G 차선의 계약 계획(`D:\hbstudio-wt\coord\packages\S3-CG\plan.md`) 4.0절이 확인할 것으로 둔 물음이다. 한 문서의 보기를 바꾸는 컨트롤(hbstudio에서는 원문 / 단계 / 다이어그램의 하위 보기, ux.md 2.1절과 10절)에 Zed의 본보기가 있는가. 편집기 도구 막대의 단추와 미리보기를 여는 동작을 Zed의 문서가 어떻게 적는지 본다. 답은 24.4절에 있다.

### 24.2 미리보기를 여는 동작

- **Markdown.** `D:all-actions`의 설명: `markdown::OpenPreview`는 지금 파일의 Markdown 미리보기를 연다. `markdown::OpenPreviewToTheSide`는 나눈 pane에 연다. `markdown::OpenFollowingPreview`는 편집기와 맞춰 움직이는("syncs with the editor") 미리보기를 연다. `markdown::CloseAndReturnToEditor`는 미리보기를 닫고 원문 편집기로 포커스를 돌린다.
- **키.** 문맥 `Editor && extension == md`에서 `ctrl-shift-v`가 `markdown::OpenPreview`, `ctrl-k v`가 `markdown::OpenPreviewToTheSide`다(키맵 602-607행). 미리보기의 문맥 `MarkdownPreview`에서 `ctrl-shift-v`는 `markdown::CloseAndReturnToEditor`다(키맵 1444-1455행). 같은 키가 원문 편집기에서는 미리보기를 열고 미리보기에서는 그것을 닫고 원문으로 돌아간다. `markdown::OpenFollowingPreview`는 키맵에 묶음이 없다.
- **SVG와 표 자료.** 같은 꼴의 동작과 키가 있다: `svg::OpenPreview`와 `svg::OpenPreviewToTheSide`(문맥 `Editor && extension == svg`, 키맵 610-615행), `tabular_data::OpenPreview`와 `tabular_data::OpenPreviewToTheSide`(csv, tsv, jsonl 같은 확장자의 문맥, 키맵 618-623행). `svg::OpenFollowingPreview`도 있다(`D:all-actions`). `tabular_data::*`의 동작에는 설명이 없다.
- **JSON Lines.** `tabular_data::OpenPreview`는 `.jsonl`이나 `.ndjson` 파일을 읽기 전용 표로 보인다. `tabular_data::OpenPreviewToTheSide`는 원문을 곁에 보이게 둔다. 미리보기는 원문을 고치면 따라 바뀌고, 잘못된 기록은 원문의 줄 번호와 함께 오류를 보인다(`Z:docs/src/languages/json.md:13-19`).
- **설정.** `markdown_preview.open_markdown_files_in_preview`의 기본값은 false다: 켜면 Markdown 파일을 그린 미리보기로 저절로 연다(`Z:docs/src/reference/all-settings.md:4186-4213`, `Z:assets/settings/default.json:117-127`).
- Markdown 언어 쪽(고정 커밋의 `docs/src/languages/markdown.md`와 사이트의 `D:languages/markdown`)은 미리보기를 적지 않는다.

### 24.3 편집기 도구 막대

- **요소.** `toolbar`의 기본값: `breadcrumbs` true, `quick_actions` true(빠른 동작 단추), `selections_menu` true, `agent_review` true, `code_actions` false. 모두 숨기면 편집기 도구 막대가 보이지 않는다(`Z:docs/src/reference/all-settings.md:2285-2305`, `Z:assets/settings/default.json:597-608`).
- 도구 막대에 Editor Controls 메뉴가 있다(`Z:docs/src/debugger.md:319`, `Z:docs/src/reference/all-settings.md:3397`). REPL 아이콘과 REPL 메뉴도 도구 막대에 있다고 적는다(`Z:docs/src/repl.md:40-44`).
- 문서는 빠른 동작 단추가 무엇인지 적지 않는다. 미리보기를 여는 단추가 도구 막대에 있는지도 적지 않는다.

### 24.4 판정

- **확인한 것.** Zed의 문서와 키맵은 같은 파일의 다른 보기를 미리보기를 여는 동작으로 연다. 여는 동작은 셋이다: 그냥 미리보기, 나눈 pane에 여는 것, 편집기와 맞춰 움직이는 것. Markdown에서는 같은 키(`ctrl-shift-v`)로 미리보기와 원문 편집기를 오간다(24.2절).
- **확인하지 못한 것.**
  - 한 탭 안에서 보기를 바꾸는 컨트롤(탭 본문의 단추 띠 같은 것). 문서, 키맵, 설정 파일 어디에도 없다.
  - `markdown::OpenPreview`가 원문의 탭을 바꾸는지, 새 탭을 여는지. 설명은 "지금 파일의 미리보기를 연다"뿐이다.
  - 미리보기를 여는 단추가 편집기 도구 막대에 있는지. 빠른 동작 단추가 무엇인지.
  - 편집기와 맞춰 움직이는 미리보기와 그냥 미리보기의 차이.
- 그래서 하위 보기 전환 컨트롤의 모양에는 고정 커밋의 자료가 보이는 본보기가 없다. 그 자리는 ux.md와 3단계의 계약이 정한다(25절의 계획 OD-12 줄).

### 24.5 Windows 기본 키

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 미리보기(24.2) | `markdown::OpenPreview` | `ctrl-shift-v` | `Editor && extension == md` | 키맵 606행 [키맵] |
| 미리보기(24.2) | `markdown::OpenPreviewToTheSide` | `ctrl-k v` | `Editor && extension == md` | 키맵 605행 [키맵] |
| 미리보기(24.2) | `markdown::OpenFollowingPreview` | 묶음이 없다 | 해당 없음 | 키맵. 동작은 D:all-actions |
| 원문으로(24.2) | `markdown::CloseAndReturnToEditor` | `ctrl-shift-v` | `MarkdownPreview` | 키맵 1455행 [키맵] |
| 미리보기(24.2) | `svg::OpenPreview` | `ctrl-shift-v` | `Editor && extension == svg` | 키맵 614행 [키맵] |
| 미리보기(24.2) | `svg::OpenPreviewToTheSide` | `ctrl-k v` | `Editor && extension == svg` | 키맵 613행 [키맵] |
| 미리보기(24.2) | `tabular_data::OpenPreview` | `ctrl-shift-v` | `Editor && (extension == csv \|\| extension == tsv \|\| extension == ssv \|\| extension == psv \|\| extension == jsonl \|\| extension == ndjson)` | 키맵 622행 [키맵] |
| 미리보기(24.2) | `tabular_data::OpenPreviewToTheSide` | `ctrl-k v` | `Editor && (extension == csv \|\| extension == tsv \|\| extension == ssv \|\| extension == psv \|\| extension == jsonl \|\| extension == ndjson)` | 키맵 621행 [키맵] |
| 보기 바꾸기(24.4) | 한 탭 안에서 보기를 바꾸는 컨트롤 | 확인하지 못함 | 확인하지 못함 | 문서, 키맵, 설정 파일에 없다 |

- **같은 키의 다른 묶음.** `ctrl-shift-v`는 `AcpThread > Editor`, `Terminal`, `StashList` 같은 문맥에서 다른 동작이다(키맵 332, 1329, 1341행).

## 25. 3단계 G 차선과의 대응

3단계 G 차선의 계약 계획(`D:\hbstudio-wt\coord\packages\S3-CG\plan.md`) 10절의 열린 결정과 ux.md의 줄이 이 문서의 어느 항목에 기대는지다. 결정은 이 문서가 하지 않는다. "근거 없음" 칸은 19~24절이 고정 커밋의 자료, 문서 사이트, 블로그에서 찾지 못한 것이다. 그 항목은 ux.md와 3단계의 계약이 정하거나("우리가 정함") 소유자 확인으로 넘어간다(6.1절).

| 줄 | 묻는 것 | 근거인 절과 항목 | 근거 없음 |
|---|---|---|---|
| 계획 OD-11 | 실행 설정 화면이 뜨는 자리 | 20.4절: `debugger::Start`(`f4`)와 디버그 패널의 "+"가 여는 모달(new process modal), 미리 구성된 작업의 목록과 그 원천, `RunModal`에서 탭 넷을 고르는 동작(`alt-1`~`alt-4`). 2.11절 | 모달의 자리와 크기, 탭의 차례와 칸, 확정과 취소의 키, 닫는 키, 시작하지 못했을 때의 표시 |
| 계획 OD-12 | 하위 보기 전환 컨트롤 | 24절: 같은 파일의 다른 보기는 미리보기를 여는 동작으로 연다(그냥, 나눈 pane에, 맞춰 움직이는 것). Markdown은 `ctrl-shift-v`로 미리보기와 원문을 오간다. 24.3절: 편집기 도구 막대의 요소 | 한 탭 안에서 보기를 바꾸는 컨트롤. 미리보기가 원문의 탭을 바꾸는지 새 탭인지. 도구 막대의 미리보기 단추 |
| 계획 OD-13 | 셸 고정 키에 `Shift-F5`를 더하나 | 2.11절의 키 표: `shift-f5` `debugger::Stop`과 `ctrl-shift-f5` `debugger::RerunSession`(문맥 `Workspace && debugger_session`), `f4` `debugger::Start`(문맥 없음) | 문맥 속성 `debugger_session`이 참인 때(19.1절) |
| 계획 OD-14 | 문제 패널을 여는 키 `Ctrl-Shift-M` | 19.2절, 19.5절: `ctrl-shift-m`은 문맥 `Workspace`의 `diagnostics::Deploy`다 [키맵]. 문서의 글도 같은 키를 적는다 [W]. 상태 표시줄의 단추(`diagnostics.button` true) | 이미 열려 있을 때 그 키가 하는 일. 상태 표시줄 단추에 보이는 것 |
| 계획 OD-15 | 셸이 등록 패널을 보이고 활성으로 하는 메서드 | 20.1절: `debug_panel::ToggleFocus`(`ctrl-shift-d`)는 패널의 포커스를 켜고 끈다. 19.2절: `diagnostics::Deploy`가 진단 보기를 연다 | 세션을 시작할 때 디버그 패널이 저절로 보이는지 |
| 계획 OD-22 | 폼이 받지 않는 값과 써 넣는 값의 경계 | 21.1절: 설정마다의 값 범위, 파일의 범위 밖 값을 자르는 설정들(1.3절과 같은 꼴). 21.2절: 바꾸면 저절로 저장한다, 비어 있는 것과 "없음"을 가른다 | 컨트롤에 범위 밖이거나 꼴이 틀린 값을 넣을 때의 표시. 파일에 잘못된 값이 있을 때의 컨트롤 |
| 계획 OD-23 | 명령 도움말과 인자 폼의 패널 수 | 22절: Zed의 서명 도움은 편집기 안의 떠 있는 창이고 `ctrl-i`로 띄운다. 21절: 설정 창은 왼쪽 범주와 오른쪽 컨트롤의 창이다 | 서명 도움 창의 자리와 구성, 지금 인자의 표시 |
| 계획 OD-24 | 카드와 칸 사이의 키보드 길 | 21.3절, 21.4절: 설정 창에서 탐색 막대와 내용 사이의 포커스를 바꾸는 `left`와 `ctrl-shift-e`, 탐색 메뉴 안의 키 | 내용 쪽에서 컨트롤 사이를 옮기는 키, 컨트롤 안의 키 |
| 계획 OD-26 | 문제 패널의 범위 | 19.2절: 언어 서버가 있으면 프로젝트 전체의 오류를 보인다, 지금 파일만 보는 `diagnostics::DeployCurrentFile`. 19.3절: 경고 켜고 끄기(`diagnostics.include_warnings` true, `diagnostics::ToggleWarnings`), 자동 새로 고침 | 모으는 파일의 범위. 파일마다의 묶음과 머리의 모양. 언어 서버가 없거나 답하지 않을 때와 진단이 없을 때의 보기 |
| 계획 OD-29 | 세션 밖의 `F5`, `F6`, `F11` | 2.11절의 키 표와 문맥 대조 표 | 2.11절과 같다. 새로 찾은 것이 없다 |
| ux.md 2.1절 문서 탭과 가운데 영역 | 하위 보기 | 24절 | 위 OD-12의 칸 |
| ux.md 2.1절 타입 있는 인자 폼 | Settings 컨트롤, signature help | 21절, 22절 | 위 OD-22, OD-23의 칸 |
| ux.md 2.1절 문제 | project diagnostics | 19절, 13.6절 | 위 OD-14, OD-26의 칸 |
| ux.md 2.1절 실행·디버그 패널 | 디버거 패널 | 20절, 2.11절 | 위 OD-11의 칸. 도구 막대 단추의 구성과 차례(20.3절). 하위 영역의 처음 배치(20.2절). 세션 picker의 항목(20.5절) |
| ux.md 2.1절 결과와 실행 이력 | project diagnostics, 에이전트 스레드 이력 | 19절, 23절 | 이력 행에 보이는 것, 시간 차례의 기준, 상한(23.2절) |
| ux.md 7.1절 키 | `F4`, `Shift-F5`, `Ctrl-Shift-F5`, 문제 패널의 키 | 2.11절의 키 표, 19.5절 | 위 OD-13, OD-14의 칸 |

- 모든 줄에 걸리는 "근거 없음"이 셋 있다(19.1절): 블로그와 문서 사이트가 어느 판의 글인지, 그 쪽들을 원문과 기계로 대조하지 않은 것, `default-windows.json` 밖의 키맵 파일이 키를 바꾸는지.
- 13.7절과 12.4절은 문서 사이트만 읽어 다음·이전 진단의 키와 서명 도움의 키를 확인하지 못했다고 적었다. 고정 커밋의 키맵에는 셋이 있다: `f8`과 `shift-f8`(문맥 `Editor`, 19.4절), `ctrl-i`(문맥 `Editor`, 22.1절). 13.7절과 12.6절의 표는 고치지 않았다. 어느 쪽을 근거로 쓸지는 이 문서가 정하지 않는다.

## 26. 4단계 화면의 공개 근거

아래는 2026-11-23에 읽은 Zed 공개 문서의 동작이다. 웹 문서에는 제품 판 표기가 없다. 고정 커밋의 Windows 기본값은 8~10절과 20절에서 확인한 범위까지 적용한다.

### 26.1 Extensions 쪽

사용자는 Windows에서 `Ctrl+Shift+X` 또는 메뉴로 Extension Gallery를 열고 언어·테마 등 확장을 찾아 설치한다. 설치된 확장의 소스와 확장 자체가 만든 파일은 서로 다른 디렉터리에 둔다. 이 문서는 항목의 고정 행 높이, 단추 순서, 권한 확인 대화상자의 배치를 정하지 않는다. [Zed 확장 설치](https://zed.dev/docs/extensions/installing-extensions)

### 26.2 환영 쪽

폴더 없이 열면 중앙 편집 영역에 환영 쪽이 나타난다. 폴더 열기, 저장소 복제, 문서 보기를 선택할 수 있다. 파일이나 폴더를 열면 환영 쪽이 사라진다. 분할한 창에서는 빈 중앙 pane에만 나타나며, 중앙 항목을 모두 닫거나 명령 팔레트에서 Welcome을 찾아 다시 열 수 있다. [Zed 시작 문서의 Welcome Page](https://zed.dev/docs/getting-started#welcome-page)

### 26.3 picker에서 범위를 좁히고 실행하기

명령 팔레트에서 검색어를 입력하면 목록이 좁아지고 Enter가 선택한 동작을 실행한다. 디버거의 시작 명령도 현재 프로젝트의 작업 후보를 고르는 창을 연다. 이 사례들은 후보를 고르는 흐름의 근거다. 장비 발견, 신원 확인, 무장 승인은 hbstudio의 별도 계약을 따른다. [Zed 명령 팔레트](https://zed.dev/docs/command-palette) · [Zed 디버거 시작](https://zed.dev/docs/debugger)

### 26.4 디버거 패널 배치

세션에서 스레드, 변수, 중단점과 호출 스택을 조사할 수 있다. 탭을 끌어 순서를 바꾸고 디버그 패널 자체의 위치를 옮길 수 있다. 고정 커밋에서 확인한 도크와 도구 막대의 근거는 20절에 있다. 정확한 치수와 Windows에서의 모양은 소유자 확인 필요다. [Zed 디버거 발표](https://zed.dev/blog/debugger)

## 27. 사용자 키 파일과 키맵 편집기 (KEY-R)

계약 변경 KEY-C(ADR 0064, ADR 0065) 앞에 주도 세션이 더한 절이다(꾸러미 KEY-R, 2026-12-02). 출처는 Zed 문서 사이트의 한 쪽 `D:key-bindings`다(웹 읽기 에이전트가 2026-12-02에 읽고 요약했다). 코드가 아니라 문서에 적힌 동작이다. 「문서에 없음」은 그 쪽이 말하지 않는 것이다. 3.2절의 키맵 편집기 세 줄(고정 커밋의 키맵에서 읽은 것)과 8.1절의 문맥 읽는 법이 함께 근거다.

### 27.1 사용자 키 파일

- **자리.** Windows에서는 로밍 앱 데이터 폴더의 `Zed\keymap.json`이다. 팔레트의 `zed: open keymap file`로 연다.
- **꼴.** JSON 배열이다. 원소마다 `bindings`(키 차례 → 동작)가 있고, 선택으로 `context`가 있다. 문맥이 없으면 늘 살아 있다. 원소에 `use_key_equivalents`를 둘 수 있다(QWERTY가 아닌 배열용).
- **없애기.** 동작을 `null`로 둔다. 그 문맥에서 키가 아무것도 하지 않는다. `null`도 보통의 우선순위를 따르므로 문맥 나무에서 더 위의 같은 키도 막는다. 위의 묶음이 이기게 하려면 원하는 문맥에서 원하는 동작으로 다시 묶는다.
- **인자 있는 동작.** 인자가 없으면 글, 하나면 `[이름, 값]`, 여럿이면 `[이름, {인자}]`다.
- **우선순위.** 문맥 나무에서 아래(깊은) 마디의 묶음이 이긴다. 문맥 없는 묶음은 가장 아래에 있다. 같은 높이면 나중에 정의한 것이 이긴다. 사용자 묶음은 시스템 묶음 뒤에 읽히므로 기본을 이긴다.
- **문맥 술어.** `&&`, `||`, `!`, `( )`, `X > Y`(X가 조상)를 쓴다. 속성은 그것을 정의한 마디에만 있다. `dev: open key context view`가 살아 있는 문맥을 보인다.
- **잘못된 파일.** 문서에 없다.

### 27.2 여러 키 차례와 대기 표시

- **꼴.** 한 묶음 키 안에서 빈칸으로 나눈다. 수식키는 `ctrl`, `cmd`(또는 `win`, `super`), `alt`, `shift`, `fn`, `secondary`다. 수식키 하나를 두 번 누르는 차례도 있다(놓을 때 돈다). `shift`는 글자와만 쓴다.
- **접두부 충돌.** 한 차례가 다른 차례의 접두부면 접두부 뒤 1초를 기다린다. 다음 키가 없거나 다른 키가 오면 짧은 쪽이 돌고, 다음 키가 맞으면 긴 쪽이 돈다.
- **글자.** chord의 시작일 수 있는 글자는 넣기를 잠깐 미룬다.
- **대기 표시.** 대기 중에는 상태 표시줄에 대기 중인 키가 보인다. 포인터를 올리면 아직 맞을 수 있는 묶음의 목록이 보인다. 시한이 있으면 남은 시간이 보이고 포인터를 올리면 멈춘다. 시한이 없으면 남은 시간이 없다. 설정 `status_bar.pending_keystrokes_indicator`로 숨길 수 있다.
- **대기 중 목록.** 대기 중 `alt-/`는 포커스를 옮기지 않고 묶음 목록을 연다. 열린 동안 시한이 멈춘다. `which_key` 설정이 더 큰 메뉴를 켠다.

### 27.3 키맵 편집기

- **여는 길.** `ctrl-k ctrl-s`나 팔레트의 `zed: open keymap`.
- **보이는 것.** 모든 동작과 기본 키. 칸의 목록은 문서에 없다.
- **바꾸기.** 팔레트 왼쪽 아래의 `Change Keybinding`/`Add Keybinding` 단추, 행에 포인터를 올리면 보이는 연필, 행 두 번 누르기, Enter.
- **저장.** 편집기에서 한 일은 `keymap.json`에 반영된다. 방법은 문서에 없다.
- **문서에 없는 것.** 칸, 동작·키로 찾기, 녹화의 방식, 충돌 표시·거르기, 행의 출처(기본/사용자/vim/기본 키맵), 기본값으로·지우기. 3.2절이 적은 키로 찾기, 녹화, 충돌 거르기 `alt-c`는 키맵 파일(`default-windows.json`)의 묶음에서 읽은 것이다.

### 27.4 base_keymap

- **고를 것.** Zed(기본), VS Code, Atom, Emacs(Beta), JetBrains, Sublime Text, TextMate, Cursor, None(모든 키 끔).
- **바꾸는 길.** 설정 창, `settings.json`, 팔레트의 `zed: toggle base keymap selector`.

### 27.5 hbstudio와 견주기

결정은 ADR 0064와 0065, 규칙의 원문은 `hbs_keymap.md`, 화면은 ux.md 7.1절과 11절의 「키보드 범주」다.

| 항목 | Zed(위 절) | hbstudio | 같음 / 다름 |
|---|---|---|---|
| 키 파일의 자리와 꼴 | 로밍 앱 데이터의 `keymap.json`, JSON 배열 | 로밍 앱 폴더(`%APPDATA%\hbstudio`)의 `keymap.toml`, TOML 판 1, `[[bind]]`·`[[unbind]]` 행 | 다르다(J126의 3) |
| 없애기 | 동작을 `null`로 | `[[unbind]]` 행. 그 기본 묶음을 등록하지 않는다(가리지 않는다) | 뜻은 같고 길은 다르다 |
| 우선순위 | 깊은 문맥, 같은 높이면 나중 것 | 같다(gpui의 규칙). 사용자 묶음이 기본 뒤에 등록된다 | 같다 |
| 문맥 | 술어 식 | 닫힌 이름 하나, 식 없음 | 다르다 |
| 인자 있는 동작 | 있다 | 없다 | 다르다 |
| 여러 키 차례와 1초 | 있다 | 있다(gpui 그대로) | 같다 |
| 수식키 | `ctrl`, `cmd`/`win`/`super`, `alt`, `shift`, `fn`, `secondary`, 두 번 누르기 | `ctrl`, `shift`, `alt`만 | 다르다 |
| 대기 표시 | 대기 키, 맞을 수 있는 묶음, 남은 시간, 숨기는 설정, `alt-/`, `which_key` | 대기 키, 맞을 수 있는 묶음(툴팁). 남은 시간, 숨기는 설정, `alt-/`, `which_key` 없음 | 일부 같다 |
| 키맵 편집기 | `ctrl-k ctrl-s`, 팔레트의 단추, 연필, Enter | `ctrl-k ctrl-s`, 팔레트 명령, 설정 창의 범주. 팔레트의 단추 없음. 출처 칸과 기본값으로를 더함 | 일부 같다 |
| 잘못된 파일 | 문서에 없음 | 파일 오류는 사용자 층 전체, 행의 오류는 그 행만 적용하지 않고 원문과 이유를 보인다 | 우리가 정함 |
| base_keymap | 아홉 가지 | 없다 | 다르다 |
| 안전 키 | 본보기 없음 | `ctrl-shift-f12`는 잠겨 있다 | 차이(ADR 0065) |

## 28. 탐색, 작업대, 실행의 입구 (UXR-C2)

UI/UX 리뷰(UXR)의 물결 2가 탐색(선언으로 가기, 쓰는 곳 찾기, 프로젝트 전체 찾기, 줄로 가기), 작업대(패널의 자리와 확대, 탭 전환기, 닫은 탭 다시 열기), 실행의 입구를 정하기 전에 더한 절이다. Zed가 하는 것만 적는다. hbstudio가 어떻게 하는지는 ux.md 1절, 2.1.1절, 4.9절, 7절, 7.1절과 `hbs_keymap.md` 12.5절, [ADR 0071](../adr/0071-ui-review-wave-2.md)이 정한다. 8.7절, 9절, 14절, 15절, 20절이 이미 적은 것은 그 절을 가리킨다.

### 28.1 근거와 읽는 법

- **근거는 고정 커밋의 자료뿐이다.** 기준 커밋(v1.28.1)의 자료를 cargo의 git 체크아웃에서 2026-12-06에 읽었다. 19.1절과 같은 자료이고 같은 표기다: "키맵 N행"은 `Z:assets/keymaps/default-windows.json:N`, 문서는 `Z:docs/src/쪽.md:줄`이다.
  - 연 파일: `assets/keymaps/default-windows.json`, `docs/src/`의 `finding-navigating.md`, `tab-switcher.md`, `running-testing.md`, `tasks.md`, `debugger.md`, `visual-customization.md`.
  - `docs/src/`의 그 밖의 Markdown은 끝까지 읽지 않았다. 글 찾기로만 훑었다: 최상위의 쪽들을 `file_finder`와 `이름:줄` 꼴의 글로, `all-actions.md`를 이 절의 동작 이름으로, `reference/all-settings.md`를 `indent_guides`로. 28.4절의 "읽은 문서에 없다"는 위 여섯 쪽과 이 글 찾기에서 나오지 않았다는 뜻이다.
  - 열지 않은 것: GPL 크레이트의 Rust 소스, `default-windows.json` 밖의 키맵 파일, 문서가 싣는 그림, 문서 사이트와 그 밖의 웹. Zed를 실행해 보지 않았다.
- **동작의 설명.** 이 절은 문서의 글이 적은 것만 옮긴다. 고정 커밋의 문서에 설명이 없는 동작은 이름과 묶음만 적고 하는 일을 이름에서 읽지 않는다. VS Code의 사실은 이 문서의 대상이 아니다.
- **Windows 기본 키 표.** 28.3절 하나다. 칸은 19~24절의 표와 같다: 묶음(절), 동작, 키, 문맥, 출처. [키맵] 줄은 이번에 키맵 파일에서 읽었고 출처 칸에 그 줄을 적는다. 8~10절, 14절, 15절, 20절이 이미 적은 묶음이면 그 절도 적는다. 14.5절과 15.5절이 문서 사이트만 읽어 문맥을 확인하지 못했던 두 줄(`ctrl-shift-b`, `ctrl-shift-e`)의 문맥이 이번에 읽은 키맵에 있다. 그 두 표는 고치지 않았다.
- **확인한 방법.** 28.3절의 줄마다 줄 번호, 키, 동작, 문맥을 키맵 파일의 글과 다시 대조했다. 28.4절의 "묶음이 없다"는 그 키나 그 동작이 `default-windows.json`에 없다는 것을 그 파일의 글 찾기로 확인한 것이다. 6.2절의 검증(별도 검증 에이전트)은 거치지 않았다.

### 28.2 문서가 적은 동작

- **프로젝트 검색.** `pane::DeploySearch`가 모든 파일에서 찾는다. 검색 칸에 검색어를 치고 Enter를 눌러 찾기를 돌린다. 결과는 multibuffer에 뜨고 그 자리에서 일치한 곳을 고친다(`Z:docs/src/finding-navigating.md:30-34`). 글 찾기 picker `project_search::OpenTextFinder`는 프로젝트의 글을 찾아 그 파일을 연다(`:26-28`). 정규식과 대소문자 같은 옵션의 문서는 8.7절이다. 글자 그대로만 찾는 방식이 따로 있는지는 이 쪽들에 없다.
- **정의로 가기.** `editor::GoToDefinition`이 심볼이 정의된 곳으로 간다. `Ctrl+누르기`로도 간다. 정의가 여럿이면 multibuffer로 연다(`:36-38`). 참조 찾기 `editor::FindAllReferences`는 그 쪽의 빠른 참조 표에 이름과 키로만 있고(`:75`) 결과가 어디에 뜨는지는 그 쪽에 없다.
- **심볼로 가기.** `outline::Toggle`은 활성 파일의 심볼 outline을 열고, `project_symbols::Toggle`은 모든 파일의 심볼을 찾는다(`:40-43`).
- **줄로 가기.** 상태 표시줄의 커서 위치 단추를 누르면 줄과 칸으로 가는 입력이 뜬다(`Z:docs/src/visual-customization.md:360-363`, `status_bar.cursor_position_button` 기본 true). `go_to_line::Toggle`의 설명은 고정 커밋의 문서에 없다. 줄만 받는지 `줄:칸`을 받는지, 범위 밖의 수를 어떻게 다루는지는 확인하지 못했다.
- **탭 전환기.** 열린 탭을 최근에 쓴 차례로 보인다(`Z:docs/src/tab-switcher.md:8-10`). 키로 열면 `ctrl`을 누르고 있는 동안 떠 있고, `tab`을 누를 때마다 다음 항목으로(`shift`와 함께면 거꾸로) 가며, `ctrl`을 떼면 고른 항목을 확정하고 닫힌다(`:16-24`). 목록을 옮기면 pane의 활성 항목이 따라 바뀐다(`:40-41`). 9.3절이 같은 것을 적었다.
- **패널의 자리.** 패널마다 `dock` 설정이 있다: 프로젝트 패널, git 패널, outline 패널, 협업 패널은 `left`나 `right`, 에이전트 패널, 터미널, 디버거는 `left`, `right`, `bottom`이다(`Z:docs/src/visual-customization.md:491`, `:535`, `:561`, `:599`, `:611`, `:619`, `:643`). 패널을 끌거나 메뉴로 옮기는 길이 있는지는 이 쪽에 없다. 탭 막대의 단추에 확대(zoom)가 있다(`:340`의 `show_tab_bar_buttons`). `workspace::ToggleZoom`이 무엇을 얼마나 키우는지는 9.7절이 적은 만큼이다.
- **들여쓰기 안내선.** 편집기의 `indent_guides`는 `enabled` true, `line_width` 1, `active_line_width` 1, `coloring` `fixed`다(`Z:docs/src/visual-customization.md:247-253`, 8.3절). 프로젝트 패널과 outline 패널에도 `indent_guides.show`가 있다(2.7절, 14.4절, 15.1절).
- **실행과 시험.** 실행은 작업(task)이다: `task::Spawn`이 작업을 띄우고 `task::Rerun`이 가장 최근에 띄운 작업을 다시 돌린다(`Z:docs/src/tasks.md:65-67`). 줄 옆의 실행 표시(inline runnable indicator)는 작업의 `tags`로 그 줄에 붙는다(`:59`, `:323-341`). 그 줄의 작업을 키로 돌리는 길은 코드 동작(`editor::ToggleCodeActions`, `ctrl-.`)이다(`:345`). 시험의 판정을 모아 보이는 화면, 실패한 시험만 다시 돌리는 동작은 이 쪽들에 없다.
- **디버그의 시작.** `debugger::Start`가 새 세션 대화상자(new process modal)를 연다(`Z:docs/src/debugger.md:40`, 20.4절). 디버그 패널은 `ctrl-shift-d`로 연다(`Z:docs/src/running-testing.md:27`, 20.1절). gutter에서 디버그 시나리오를 만드는 길이 있다는 한 줄이 있다(`Z:docs/src/debugger.md:147`). 모양은 그 글에 없다.

### 28.3 Windows 기본 키

| 묶음(절) | 동작 | 키 | 문맥 | 출처 |
|---|---|---|---|---|
| 영역(28.2) | `workspace::ToggleLeftDock` | `ctrl-b` | `Workspace` | 키맵 673행 [키맵] |
| 영역(28.2) | `workspace::ToggleBottomDock` | `ctrl-j` | `Workspace` | 키맵 674행 [키맵] |
| 영역(28.2) | `workspace::ToggleRightDock` | `ctrl-alt-b` | `Workspace` | 키맵 672행 [키맵] |
| 영역(28.2) | `workspace::ToggleAllDocks` | `ctrl-shift-y` | `Workspace` | 키맵 677행 [키맵] |
| 영역(28.2) | `workspace::ToggleZoom` | `shift-escape` | 없음 | 키맵 26행 [키맵]. 9.9절 |
| 패널(15.1) | `project_panel::ToggleFocus` | `ctrl-shift-e` | `Workspace` | 키맵 699행 [키맵]. 15.5절은 문맥을 확인하지 못했다 |
| 패널(14.1) | `outline_panel::ToggleFocus` | `ctrl-shift-b` | `Workspace` | 키맵 700행 [키맵]. 14.5절은 문맥을 확인하지 못했다 |
| 패널(20.1) | `debug_panel::ToggleFocus` | `ctrl-shift-d` | `Workspace` | 키맵 702행 [키맵]. 20.6절 |
| 패널(4.1) | `agent::ToggleFocus` | `ctrl-shift-/` | `Workspace` | 키맵 703행 [키맵] |
| 패널(26.1) | `zed::Extensions` | `ctrl-shift-x` | `Workspace` | 키맵 717행 [키맵] |
| 탐색(28.2) | `editor::GoToDefinition` | `f12` | `Editor` | 키맵 569행 [키맵] |
| 탐색(28.2) | `editor::GoToDefinitionSplit` | `alt-f12` | `Editor` | 키맵 570행 [키맵] |
| 탐색(28.2) | `editor::GoToImplementation` | `ctrl-f12` | `Editor` | 키맵 571행 [키맵] |
| 탐색(28.2) | `editor::FindAllReferences` | `shift-alt-f12` | `Editor` | 키맵 572행 [키맵] |
| 탐색(28.2) | `pane::DeploySearch` | `ctrl-shift-f` | `Workspace` | 키맵 683행 [키맵]. 8.7절 |
| 탐색(28.2) | `go_to_line::Toggle` | `ctrl-g` | `Editor && mode == full` | 키맵 630행 [키맵]. 23.4절의 "같은 키의 다른 묶음" |
| 탐색(28.2) | `outline::Toggle` | `ctrl-shift-o` | `Editor && mode == full` | 키맵 629행 [키맵]. 14.5절 |
| 탐색(28.2) | `project_symbols::Toggle` | `ctrl-t` | `Workspace` | 키맵 691행 [키맵]. 20.6절의 "같은 키의 다른 묶음" |
| 이력(9.3) | `pane::GoBack` | `alt-left`, `alt--`, `back` | `Pane` | 키맵 518, 517, 516행 [키맵]. 9.9절 |
| 이력(9.3) | `pane::GoForward` | `alt-right`, `alt-=`, `forward` | `Pane` | 키맵 521, 520, 519행 [키맵]. 9.9절 |
| 탭(9.3) | `tab_switcher::Toggle` | `ctrl-tab` | `Workspace` | 키맵 694행 [키맵]. 9.9절 |
| 탭(9.3) | `tab_switcher::Toggle`, 인자 `select_last: true` | `ctrl-shift-tab` | `Workspace` | 키맵 693행 [키맵]. 9.9절 |
| 탭(9.6) | `pane::ReopenClosedItem` | `ctrl-shift-t` | `Workspace` | 키맵 685행 [키맵]. 9.9절 |
| 탭(9.2) | `pane::CloseOtherItems`, 인자 `close_pinned: false` | `ctrl-shift-alt-t` | `Pane` | 키맵 509행 [키맵]. 9.9절 |
| 문맥 메뉴(15.4) | `project_panel::OpenContextMenu` | `menu`, `shift-f10` | `ProjectPanel` | 키맵 1037, 1038행 [키맵] |
| 문맥 메뉴(8.12) | `editor::OpenContextMenu` | `menu`, `shift-f10` | `Editor` | 키맵 120, 121행 [키맵] |
| 실행(28.2) | `task::Rerun`, 인자 `reevaluate_context: false` | `ctrl-shift-r` | `Workspace` | 키맵 720행 [키맵] |
| 실행(28.2) | `task::Rerun` | `alt-t` | `Workspace` | 키맵 721행 [키맵] |
| 디버그(2.11) | `debugger::Rerun` | `f5` | `Workspace` | 키맵 728행 [키맵]. 2.11절 |
| 디버그(2.11) | `debugger::Continue` | `f5` | `Workspace && debugger_stopped` | 키맵 747행 [키맵]. 2.11절. `Workspace && debugger_running`에서는 `f5`가 `null`이다(키맵 740행) |
| 디버그(2.11) | `debugger::Start` | `f4` | 없음 | 키맵 35행 [키맵]. 2.11절 |

- **같은 키의 다른 묶음.** `ctrl-shift-e`는 `!AcpThread > Editor && mode == full`에서 `pane::RevealInProjectPanel`이다(키맵 957행). `ctrl-shift-f`는 `Pane`에서 `project_search::ToggleFocus`다(키맵 524행). `ctrl-shift-r`은 hbstudio에서 변경 검토 패널의 키다(`hbs_keymap.md` 12.3절).
- 문맥의 뜻과 우선순위는 8.1절의 "문맥 읽는 법" 그대로다.

### 28.4 묶음이 없는 것과 확인하지 못한 것

| 항목 | 고정 커밋의 자료에서 본 것 |
|---|---|
| `ctrl-f5` | `default-windows.json`에 그 키의 묶음이 없다. Zed에는 "디버그 없이 실행"이라는 동작이 문서에 없다 |
| `alt-f8`, `shift-alt-f8`, `f7` | 그 키의 묶음이 없다. `f8`과 `shift-f8`은 `Editor`의 다음·이전 진단이다(키맵 566, 567행, 19.4절) |
| 세션 밖의 `f5`로 디버그를 시작하기 | 없다. 세션 밖의 `f5`는 `debugger::Rerun`이고 시작은 `f4`다(2.11절) |
| 커서의 시험을 돌리는 동작, 실패한 시험만 다시 돌리는 동작 | 그런 이름의 동작이 키맵과 읽은 문서에 없다. 줄의 작업은 코드 동작으로 돌린다(28.2절) |
| 계획만 걷는 재생 | Zed에 본보기가 없다 |
| 패널을 다른 dock으로 옮기는 동작과 키 | 키맵에 그런 묶음이 없다. 문서는 패널마다의 `dock` 설정을 적는다(28.2절) |
| 디스크에서 다시 읽는 동작과 키 | 키맵에 `reload`가 든 묶음이 없다. 바깥에서 바뀐 파일을 Zed가 어떻게 다루는지는 15.3절이 확인하지 못한 그대로다 |
| 파일 찾기의 `이름:줄` | 읽은 문서에 없다(`Z:docs/src/finding-navigating.md:24`는 이름이나 경로의 일부를 친다고만 적는다). 확인하지 못했다 |
| 참조 찾기의 결과가 뜨는 자리, 줄로 가기의 입력 꼴 | 읽은 문서에 없다(28.2절) |
| 트리와 목록의 문맥 메뉴에 드는 항목 | 프로젝트 패널에 문맥 메뉴를 여는 묶음이 있다는 것만 읽었다(28.3절). 항목은 15.4절이 적은 파일 조작이고 그 밖의 패널의 메뉴는 확인하지 못했다 |

### 28.5 ux.md와의 대응

hbstudio 쪽의 줄은 현재 문서를 요약한 것이다. 다르면 그 문서가 맞다.

| ux.md의 줄 | 근거인 절과 항목 | 같음 / 다름 |
|---|---|---|
| 7.1절: `Ctrl-B`, `Ctrl-J`, `Ctrl-Alt-B`(영역 열고 닫기), `Shift-Escape`(영역 최대화) | 28.3절의 영역 줄 넷 | 키는 같다. Zed의 확대는 활성 pane이나 dock이고 hbstudio는 포커스가 있는 영역이다 |
| 7.1절: `Ctrl-Shift-E`, `Ctrl-Shift-B`, `Ctrl-Shift-D`, `Ctrl-Shift-X`, `Ctrl-Shift-/`(패널 보기) | 28.3절의 패널 줄 다섯 | 키는 같다. Zed의 동작은 포커스를 켜고 끈다. hbstudio의 명령은 그 패널을 보이는 지금의 명령이다 |
| 1절: 패널 옮기기 | 28.2절의 `dock` 설정 | 다르다. hbstudio는 설정이 아니라 UI 상태이고 더 보기와 팔레트로 옮긴다 |
| 4.9절: 선언으로 가기(`F12`), 쓰는 곳 찾기(`Shift-Alt-F12`) | 28.2절, 28.3절 | 키는 같다. 문맥은 다르다(`Shell`). Zed는 언어 서버의 답이고 hbstudio는 결합이 아는 선언이다. `Ctrl+누르기`와 multibuffer는 없다 |
| 4.9절: 프로젝트에서 찾기(`Ctrl-Shift-F`), 「찾기」 패널 | 28.2절, 28.3절, 8.7절 | 키와 "Enter로 돌린다"는 같다. 정규식, 바꾸기, 결과에서 고치기는 없다 |
| 4.9절: 줄로 가기(`Ctrl-G`), 줄·열 항목 누르기 | 28.2절, 28.3절 | 키와 상태 표시줄의 길은 같다. 입력의 꼴과 범위 밖의 수는 우리가 정했다 |
| 4.9절: 테스트로 가기(`Ctrl-T`) | 28.3절의 `project_symbols::Toggle` | 키만 빌렸다. 심볼이 아니라 테스트와 그룹 명령의 목록이다 |
| 4.9절: 뒤로·앞으로(`Alt-Left`, `Alt-Right`) | 9.3절, 28.3절 | 첫 키는 같다. `alt--`, `alt-=`와 마우스 단추는 가져오지 않는다 |
| 2.1.1절: 탭 전환기, 닫은 탭 다시 열기, 다른 탭 닫기 | 9.2절, 9.3절, 9.6절, 28.2절 | 키는 같다. 전환기는 옮기는 동안 활성 항목을 바꾸지 않고 미리 보기가 없다 |
| 2.1.3절: 트리 행의 문맥 메뉴(`Shift-F10`, 메뉴 키) | 28.3절의 문맥 메뉴 줄 | 키는 같다. 항목은 다르다(파일 조작이 없다) |
| 4.6절: 들여쓰기 안내선 | 28.2절, 8.3절 | 켜진 것, 굵기 1, 한 색은 같다. 끄는 설정이 없다. 색 값은 One 테마에 없어 우리가 정했다(2.4절) |
| 4.8절: `test` 줄의 실행 표지, 커서의 테스트 명령 | 28.2절의 실행 표시 | 줄 옆의 표시라는 것만 같다. 작업이 아니라 직행 시작이다 |
| 7절, 7.1절: `F5`(디버그 시작 또는 계속), `Ctrl-F5`(디버그 없이 실행) | 2.11절, 28.3절의 디버그 줄, 28.4절 | 다르다. 세션 밖의 `F5`가 Zed에서는 다시 실행이다. 소유자의 답(ADR 0070의 A.2)이 VS Code의 뜻을 골랐다 |
| 7.1절: `Alt-F8`, `Shift-Alt-F8`(다음·이전 실패) | 28.4절 | 근거 없음. 우리가 정했다 |
