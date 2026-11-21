# S3-Z1 보고
- rev: 14 | package: S3-Z1 | status: done
- branch: pkg/S3-Z1 | commit: 9cfb6bf852b48b0d8062be97cbcb093e6e68c1c5 | gate: PASS

## 변경 요약

### 본문

- **커밋.** `9cfb6bf852b48b0d8062be97cbcb093e6e68c1c5`(base `220a49f`). 고친 파일은 `D:\hbstudio-wt\n2\docs\spec\zed-reference.md` 하나다. scope의 path 줄에 든다. 466줄을 더하고 7줄을 고쳤다.
- **한 일.**
  - **새 절 일곱.**
    - 19절 프로젝트 진단 보기(13.6절을 넓힘)
    - 20절 디버거 패널의 배치와 도구 막대(2.11절을 넓힘)
    - 21절 설정 컨트롤(3.2절을 넓힘)
    - 22절 서명 도움(12.4절을 넓힘)
    - 23절 에이전트 스레드 이력(4절을 넓힘)
    - 24절 하위 보기 전환의 본보기(확인할 것)
    - 25절 3단계 G 차선과의 대응
  - **19.1절.** 19~25절의 근거와 읽는 법이다.
    - 근거는 고정 커밋의 키맵, 설정 파일, 문서가 먼저다. 그 밖에는 `D:all-actions`와 블로그 둘만 쓴다.
    - 출처 표기, 표시 넷, 19~24절에서 [키맵]이 뜻하는 것을 적었다.
    - "묶음이 없다"와 "해당 없음", "확인하지 못함"과 "우리가 정함"의 자리를 적었다.
  - **"Windows 기본 키" 표 여섯.** 19.5, 20.6, 21.4, 22.5, 23.4, 24.5절에 있다.
    - 칸은 12~17절과 같다: 묶음(절), 동작, 키, 문맥, 출처.
    - [키맵] 줄이 72개, "묶음이 없다" 줄이 16개다.
  - **확인하지 못한 것.** 절마다 끝에 두었다. 6.1절에 19~24절의 표 20줄을 더했다.
  - **고친 기존 글.**
    - 머리 표: 기준 버전, 다루는 범위, 내력.
    - 0절: 출처 표기, 확인 수준, 지킨 경계.
    - 요약: 8번을 더했다.
    - 1.1절: "알고 싶은 것" 표에 한 줄을 더하고, 19~25절은 아직 인용되지 않는다는 문단을 더했다.
    - 2.11, 3.2, 4.1, 12.4, 13.6절: 새 절을 가리키는 줄을 하나씩 더했다.
    - 6.2절과 6.3절.
  - **바꾸지 않은 것.** 0~18절의 머리말과 기존 표다. base의 머리말 목록과 diff로 견줘 같다.
- **확인할 것 하나(목표 2)의 답은 24절이다.**
  - 한 탭 안에서 보기를 바꾸는 컨트롤은 고정 커밋의 문서, 키맵, 설정 파일 어디에도 없다.
  - Zed는 같은 파일의 다른 보기를 미리보기를 여는 동작으로 연다: `markdown::OpenPreview`, `…OpenPreviewToTheSide`, `…OpenFollowingPreview`. SVG와 표 자료도 같은 꼴이다.
  - Markdown은 같은 키 `ctrl-shift-v`로 원문과 미리보기를 오간다. 원문 편집기에서는 미리보기를 열고(키맵 606행), 미리보기에서는 `markdown::CloseAndReturnToEditor`다(키맵 1455행).
  - 확인하지 못한 것: 미리보기가 원문의 탭을 바꾸는지 새 탭인지, 편집기 도구 막대에 미리보기 단추가 있는지, `quick_actions`가 무엇인지.
  - 그래서 그 컨트롤의 모양은 계약이 정할 자리로 적었다(25절의 OD-12 줄).
- **계획과 달라진 곳과 이유.**
  1. **근거의 종류.** 2단계 본보기의 12~17절은 문서 사이트만 읽었다.
     - 이번 brief의 목표 3이 "고정 커밋의 기본 키맵과 설정 파일"을 든다. 그래서 8~10절처럼 cargo 체크아웃의 `default-windows.json`, `default.json`, `docs/src/`를 읽었다.
     - 그 결과 [키맵] 줄은 키맵에서 직접 읽은 묶음이고, 출처 칸에 그 줄 번호를 적었다.
     - 12~17절의 [키맵]은 8~10절의 묶음을 옮긴 것이었다. 19.1절이 그 차이를 적는다.
  2. **문제 패널의 키.** 계획 4.0절은 "`ctrl-shift-m`은 지금 [W]"라고 적었다. 고정 커밋의 키맵에서 그 키는 문맥 `Workspace`의 `diagnostics::Deploy`다(키맵 698행). 19.5절에 [키맵]으로 적었다.
  3. **절의 수.** 계획의 절 다섯과 확인할 것 하나를 19~24절의 여섯 절로 했다. 부록 V 1.0절과 2단계 18절의 꼴을 따라 대응 절 25절을 더했다.
  4. **웹 쪽을 읽은 길.** brief대로 WebFetch를 썼다.
     - 그 도구는 쪽의 글을 요약해 돌려준다. 그래서 웹 쪽의 원문을 옮겨 적지 않았고, 원문과 기계로 대조하지도 못했다. 19.1절과 6.1절에 그렇게 적었다.
     - 연 쪽: `D:all-actions`(네 구간), `D:languages/markdown`, 블로그 debugger와 settings-ui.
     - 릴리스 노트 쪽 하나도 열었지만 최신 목록만 돌려줘서 쓰지 않았다.
     - 내려받은 파일은 없다.
- **주도 세션에 넘길 요청.** 아래 "리드에게 요청"에 있다.

## 수용 기준별 근거

1. **절마다의 근거.**
   - 표기: `Z:`는 Zed 저장소의 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`의 파일이다(cargo의 git 체크아웃, 2026-11-22에 읽음). "키맵"은 `Z:assets/keymaps/default-windows.json`이다.
   - **19절**
     - 키맵 566-567, 648, 698, 951-956, 1421-1424, 1653, 1676행
     - `Z:assets/settings/default.json` 503-506, 744-752, 1752-1758행
     - `Z:docs/src/multibuffers.md:21-39`
     - `Z:docs/src/configuring-languages.md:536-538`
     - `Z:docs/src/outline-panel.md:46-48`
     - `Z:docs/src/reference/all-settings.md` 962-984, 2411-2429, 3032-3057, 4565-4571행
     - https://zed.dev/docs/all-actions
   - **20절**
     - 키맵 35, 691, 702, 1179-1209, 1428-1440, 1620-1625행
     - `Z:assets/settings/default.json:3002-3012`
     - `Z:docs/src/debugger.md` 40-100, 163-201, 269, 303-319행
     - `Z:docs/src/development/debuggers.md:13`
     - `Z:docs/src/development/glossary.md:112-122`
     - `Z:docs/src/extensions/languages.md:35`
     - `Z:docs/src/running-testing.md:27`
     - `Z:docs/src/migrate/intellij.md:258`
     - `Z:docs/src/visual-customization.md:609-613`
     - https://zed.dev/docs/all-actions
     - https://zed.dev/blog/debugger
   - **21절**
     - 키맵 503-504, 699, 1540-1589행
     - `Z:docs/src/configuring-zed.md` 21, 23, 100, 102-110행
     - `Z:docs/src/ai/parallel-agents.md:22`
     - `Z:docs/src/debugger.md:176`
     - `Z:docs/src/git.md` 37-40, 44, 72행
     - `Z:docs/src/ai/skills.md:18`
     - `Z:docs/src/reference/all-settings.md` 57, 170-178, 683-691, 2421-2429, 7493-7501행
     - https://zed.dev/blog/settings-ui
     - https://zed.dev/docs/all-actions
   - **22절**
     - 키맵 61, 116, 902-906행
     - `Z:docs/src/reference/all-settings.md` 515-529, 3660-3666행
     - `Z:assets/settings/default.json` 151-153, 427-434행
     - `Z:docs/src/migrate/vs-code.md:64`
     - https://zed.dev/docs/all-actions
   - **23절**
     - 키맵 227-228, 395-407, 675-676, 755-782행
     - `Z:assets/settings/default.json:1191-1198`
     - `Z:docs/src/ai/parallel-agents.md` 10-50, 92행
     - `Z:docs/src/ai/agent-panel.md` 29, 52, 88-91행
     - `Z:docs/src/ai/external-agents.md:186-194`
     - https://zed.dev/docs/all-actions
   - **24절**
     - 키맵 602-623, 1444-1455행
     - `Z:docs/src/languages/json.md:13-19`
     - `Z:docs/src/reference/all-settings.md` 2285-2305, 3397, 4186-4213행
     - `Z:assets/settings/default.json` 117-127, 597-608행
     - `Z:docs/src/debugger.md:319`
     - `Z:docs/src/repl.md:40-44`
     - `Z:docs/src/languages/markdown.md`: 미리보기를 적지 않는다
     - https://zed.dev/docs/all-actions
     - https://zed.dev/docs/languages/markdown
   - **25절**
     - 위 절들
     - `D:\hbstudio-wt\coord\packages\S3-CG\plan.md` 10절(OD-11~15, 22~24, 26, 29)
     - `docs/spec/ux.md` 2.1절, 7.1절
2. **핵심 gate.** `[gate] PASS (core: …)`가 나왔다(아래 "gate 출력").
   - 이름 훑기(scans)가 지났다.
   - 참고서를 읽는 크레이트 셋(`hbs_shell`, `hbs_ui`, `hbs_view_settings`)의 시험이 모두 지났다.
- **추가로 한 확인.**
  - **키 표.** [키맵] 줄 72개를 키맵 파일과 기계로 대조했다: 줄, 키, 동작, 문맥, 그리고 인자가 붙은 묶음이면 출처 칸이 그 인자를 적는지. 어긋남은 0이다.
  - **"묶음이 없다" 줄 16개.** 그 동작이 키맵 파일에 없는 것을 기계로 확인했다.
  - **글 안의 "키맵 N행".** 모두 키맵 파일에서 다시 열어 봤다. 두 곳이 틀려 고쳤다: 문맥 없는 `alt-enter`의 줄, `workspace::ActivatePane`의 줄.
  - **문서와 설정의 줄.** 글에 적은 `Z:docs`와 `Z:assets/settings`의 줄을 모두 다시 열어 대조했다.
  - **표 모양.** 파일의 표 74개에서 칸 수가 머리와 다른 줄은 0이다. 각 "Windows 기본 키" 머리말 바로 아래 첫 표가 키 표다. 시험 도구 `spec_table`이 그 꼴로 읽는다.
  - **대조 도구.** `D:\hbstudio-wt\n2\target\z1\check_tables.py`와 `check_shapes.py`다. 커밋하지 않았다.

## 설계 결정과 이유

- **새 키 표의 칸 이름은 "출처"다.**
  - 12~17절과 같은 칸이어야 계약의 근거 시험이 한 꼴로 읽는다. `hbs_ui` 시험의 `reference_rows`는 머리가 `["묶음(절)", "동작", "키", "문맥", "출처"]`이기를 요구한다.
  - 키맵을 직접 읽었으므로 출처 칸에는 "키맵 N행 [키맵]"을 적었다.
- **기존 표(12.6절, 13.7절)는 고치지 않았다.**
  - 그 표를 계약 28의 시험과 `ux.md` 7.1절이 읽는다.
  - 고정 커밋의 키맵이 그 표의 "확인하지 못함"과 다른 곳(`f8`, `shift-f8`, `ctrl-i`)은 새 절, 요약 8번, 25절 끝에만 적었다.
- **동작 이름에서 뜻을 읽지 않았다.**
  - 새 세션 대화상자의 탭 넷: "키맵에 그 탭을 고르는 동작이 있다"까지만 적었다. 탭이 보이는 차례와 이름은 "확인하지 못함"이다.
  - 포커스 동작 일곱: 영역 일곱의 이름을 든다는 것만 적었다. 블로그의 threads 영역과는 짝 짓지 않았다.
  - 아이콘 이름(2.10절)으로 도구 막대의 단추를 정하지 않았다.
- **hbstudio를 정하는 문장은 없다.** 19~25절에서 hbstudio를 말하는 글은 "ux.md와 3단계의 계약이 정한다"와 "이 문서가 정하지 않는다"뿐이다. "hbstudio 쪽" 문단은 새로 쓰지 않았다.
- **디버거 패널 배치의 시점.** 머리 표의 "다루는 범위"는 그것을 "4단계 전"이라 적었다. 3단계 앞에 20절로 더했다고 고쳤다. 근거는 `ux.md` 12절 끝의 "참고서 행의 때는 가장 늦은 때다"다.

## gate 출력

```
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_shell (docs/spec/zed-reference.md), hbs_ui (docs/spec/zed-reference.md), hbs_view_settings (docs/spec/zed-reference.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 631 file(s) from 20 dep-info file(s); none under legacy/, every .rs file scanned; 171 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 시험 결과 줄 10개가 모두 `0 failed`다. 통과 수는 32, 130, 120, 240, 22, 72이고, 나머지 넷은 시험이 없는 대상이다.
- 전체 로그는 `D:\hbstudio-wt\n2\target\z1\gate.log`에 있다.
- gate가 통과한 작업 트리를 그대로 커밋했다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점.** 없음.
  - 범위 파일 하나만 고쳤다.
  - GPL 크레이트의 소스, 다른 키맵 파일, 문서의 그림은 열지 않았다. 옮긴 코드는 없다.
- **남은 것.** 6.1절의 19~24절 표 20줄은 어디에서도 찾지 못한 것이다. 계약이 "우리가 정함"으로 적거나 소유자 화면 확인표로 넘길 주요한 것:
  - 디버그 패널 도구 막대 단추의 구성과 차례(20.3절). 조사 때부터 미확인이었다.
  - 새 세션 대화상자의 자리, 탭의 차례와 칸, 확정·취소·닫기의 키(20.4절)
  - 설정 창 컨트롤 안의 키와 잘못된 값의 표시(21.1~21.3절)
  - 서명 도움 창의 자리, 지금 인자의 표시, 닫는 키(22.2~22.4절)
  - 이력 행에 보이는 것과 차례의 기준(23.2절)
  - 한 탭 안에서 보기를 바꾸는 컨트롤(24.4절)
  - 진단 보기의 묶음과 머리, 모으는 파일의 범위, 행에서의 `enter`(19.2~19.4절)
- **웹 쪽의 원문 대조.** `D:all-actions`의 설명과 블로그의 글은 원문과 기계로 대조하지 않았다(19.1절). 다시 대조할지는 주도 세션이 정한다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **기존 절과 고정 커밋 키맵의 차이.**
   - 13.7절은 `editor::GoToDiagnostic`과 `editor::GoToPreviousDiagnostic`의 키를, 12.4절과 12.6절은 `editor::ShowSignatureHelp`의 키를 "확인하지 못함"으로 둔다. 문서 사이트만 읽었기 때문이다.
   - 고정 커밋의 키맵에는 그 키가 있다.
     - `f8`, `shift-f8`: 문맥 `Editor`, 인자 `severity`, 키맵 566-567행
     - `ctrl-i`: 문맥 `Editor`, 키맵 116행
   - `ux.md` 10절과 4.8절은 `f8`, `shift-f8`을 "우리가 정한" 키로 적는다. 키는 같아서 동작은 바뀌지 않는다. 근거의 이름표만 다르다.
   - 13.7절과 12.6절의 표를 고칠지, 지금처럼 둘지 정해 주십시오. 고치면 그 표를 읽는 계약 28의 시험도 함께 맞춰야 한다.
   - 비슷한 것: 17.4절의 `ctrl-r`(Open Recent, [사이트 표기])은 키맵 648행에서 문맥 `Workspace`의 `projects::OpenRecent`다.
2. **`ux.md` 12절의 "참고서" 행.**
   - 그 행은 "Extensions 쪽, 환영 쪽, picker, 디버거 패널 배치는 4단계 전에 쓴다"고 적는다. 디버거 패널 배치는 이제 3단계 앞에 있다(20절).
   - 그 행과 설계 10장의 같은 문장은 이 꾸러미의 범위 밖이라 고치지 않았다.
3. **새 키 표의 지위.**
   - 19~24절의 "Windows 기본 키" 표가 `ux.md` 12절의 "참고서의 표"에 드는지는 이 문서가 정하지 않는다고 1.1절에 적었다.
   - 계약 55(행 a0) 앞에 `ux.md` 12절의 "키" 행에 넣을지 정해 주십시오.
   - 근거는 2단계의 표 여섯과 다르다: 문서 사이트가 아니라 고정 커밋의 키맵이다.
4. **1.1절의 옛 문장.** 1.1절은 "12~18절은 2026-11-20에 더했고 아직 인용하는 곳이 없다"고 적는다. 지금은 `ux.md`와 계약 28의 시험이 12~17절을 인용하므로 맞지 않는다. 이 꾸러미가 쓴 글이 아니라서 고치지 않았다.
