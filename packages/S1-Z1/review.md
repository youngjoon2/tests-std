# S1-Z1 검토
- reviewed_commit: 67bfd62606933dcf5865e8b709fc163a49024840 | base: 93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc | verdict: 수정 필요

## 수행한 검증

- `AGENTS.md`(Instruction-Rev 14), `brief.md`, `scope.txt`를 읽었다. `report.md`는 검토 시점에 꾸러미 폴더에 없었다("확인하지 못한 것").
- `git diff 93adee5...67bfd62`를 끝까지 읽었다(파일 하나, +498 −6). 고친 경로는 `docs/spec/zed-reference.md` 하나이고 scope의 `path`와 맞다. 보호 경로 변경 없음. worktree는 깨끗하고 가지는 `pkg/S1-Z1`, 커밋 메시지는 `S1-Z1: ...` 꼴이다.
- 절 번호: 기준 커밋과 검토 커밋의 제목 목록을 대조했다. 0~7절의 번호와 제목은 그대로이고 8~11절이 끝에 붙었다. 참고서를 인용하는 곳(ux.md의 "참고서 §N" 인용 전부, `hbs_ui.md`의 4.1, `quality-rules.md`, `interfaces.md`, `dependencies.md`, ADR 0018, 0024, 설계 10장)이 가리키는 절이 모두 그대로 있다.
- 상대 링크: 참고서의 상대 링크 다섯 개가 모두 있는 파일을 가리킨다. 8~11절은 상대 링크를 더하지 않았다.
- 훑기: `tools/policy/names.json`의 낱말과 정규식을, 공백을 한 칸으로 줄인 본문에 손으로 대조했다(0건). 사용자 폴더 경로, 주소, BOM, CR이 없고 파일은 LF로 끝난다. gate와 cargo는 돌리지 않았다(9절 3).
- Zed 사실 대조. 2026-11-19에 `https://zed.dev/docs/llms.txt`가 가리키는 Markdown 쪽 190개 전부와 `https://zed.dev/docs/theme/plugins.js`를 받아 대조했다. Zed 문서 사이트의 주소만 열었고, 받은 사본은 이 검토 세션의 임시 폴더에 두었다(worktree와 조율 폴더에는 쓰지 않았다).
  - 8~11절이 적은 동작 이름 177개가 모두 `all-actions`에 있다. 인용한 설명 50여 개(낱말 지우기의 "공백 둘 이상" 단서, `editor: tab`·`indent`·`outdent`, 줄 동작의 "current line", 클립보드의 "selected text", `command palette: remove selected`의 빈 설명, `editor: format selections`가 숨는 조건, `workspace: clear navigation history` 등)가 원문과 맞다.
  - 설정 기본값과 설명 90개 남짓(캐럿과 선택, 들여쓰기, 찾기, gutter, 스크롤, soft wrap, 저장할 때의 손질, 탭, preview 탭, 세션, pane, 탭 막대, 탭 전환기, 팔레트)이 `reference/all-settings`와 `visual-customization`의 원문과 맞다.
  - [W], [표기], [예시], [Linux]가 붙은 키와 그 쪽·절 이름이 원문과 맞다(`getting-started`, `troubleshooting`, `multibuffers`, `vim`, `finding-navigating`, `tab-switcher`, `command-palette`, `project-panel`, `terminal`, `key-bindings`, `extensions/languages`, `languages/markdown`, `languages/html`, `migrate/vs-code`, `migrate/webstorm`, `git`, `debugger`, `development/glossary`, `windows-and-projects`). `plugins.js`가 macOS·iOS가 아니면 둘째 값을 보이고 그 값을 linux 키라고 부른다는 8.1절의 서술도 맞다.
  - 본문이 "확인하지 못함"이나 "문서에 없다"로 적은 키와 동작을 사이트 전체(190쪽)에서 다시 찾았다(`ctrl-w`, `ctrl-z`, `ctrl-y`, `ctrl-/`, `ctrl-shift-t`, `ctrl-pageup`, `alt-up`, `f3`, `ctrl-n`, unsaved·dirty, 탭 제목의 표시, search bar, fuzzy, picker, current line, no selection). 문서에 있는데 없다고 적은 것은 F1 하나를 찾았다.
- hbstudio를 말하는 문장(5절의 새 행, 8.2·8.11·9.7·10.5절의 "hbstudio 쪽", 6.1절의 "넘어가는 곳" 칸)을 ux.md 1·2.1·4·7.1·9·12절, `quality-rules.md` WU-5~WU-7, `hbs_ui.md`의 "gpui 근거와 확인 범위", 설계 10장과 대조했다. 모두 그 문서의 요약이고 새 동작을 정하지 않는다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1. 에디터 절 | 충족, F1 있음 | 8.2(글자·낱말·줄·문단·쪽·문서 단위의 이동과 선택), 8.3(여러 줄 들여쓰기·내어쓰기), 8.4(줄 주석), 8.5(옮기기·복제), 8.6(클립보드와 선택 없을 때), 8.7(찾기 막대: 여는 키, 다음·이전, 옵션, 닫기), 8.8(되돌리기·다시 하기), 8.9(줄 번호, gutter, 현재 줄 강조), 8.10(스크롤, soft wrap 기본값). 항목마다 Windows 키 칸과 출처가 있다. 8.4의 키와 선택 없을 때의 서술이 문서와 다르다(F1) |
| 2. 문서 탭 절 | 충족 | 9.2(열기·닫기), 9.3(전환), 9.4(저장 안 된 표시, 닫을 때의 확인), 9.5(preview), 9.6(순서, 닫힌 탭 다시 열기), 9.7(분할). 출처가 있다 |
| 3. 명령 팔레트 절 | 충족 | 10.1(여는 키), 10.2(검색), 10.3(이름, 키), 10.4(실행과 닫기), 10.5(범위). 출처가 있다 |
| 4. 확인하지 못한 것을 6.1절에 | 미충족 | F1(문서가 적은 것을 "문서에 없다"로 적음), F2(본문의 "확인하지 못함" 일부가 6.1절에 없음), F3(표시 하나의 정의가 실제 근거와 다름). 6.1절의 "넘어가는 곳"은 ux.md 또는 소유자 화면 확인표로 적혀 있다 |
| 5. 대응 표 | 충족, F1 있음 | 11절: ux.md 4절의 위젯 몫 여섯 묶음이 아홉 줄로, 2.1절의 문서 탭 줄이 네 줄로, 명령 팔레트 줄이 한 줄로 있다. IME와 저장 안 된 표시는 "근거 없음"이다. 주석 줄의 "근거 없음" 칸이 F1에 걸린다 |
| 6. 인용, 링크, gate | 일부만 확인 | 절 번호와 인용, 상대 링크는 확인했다. 보고서가 없어 gate PASS와 구현 쪽의 링크 확인 방법·결과를 확인하지 못했다. 손으로 한 이름 훑기는 0건이다 |
| 7. hbstudio 동작을 새로 정하지 않음 | 충족 | "수행한 검증"의 마지막 항목 |

## 결함

F1 [주요] `docs/spec/zed-reference.md` 913행과 916행(8.4절), 744행과 745행(6.1절), 1245행(11절의 주석 줄). 수용 기준 1·4·5, brief의 "추측 금지"(문서 쪽에서 확인한 것만 사실로 적는다).
   실패 방식: Zed 문서 사이트의 `D:languages/json`(JSONC 절, 2026-11-19)은 "you can use `cmd-/` (macOS) or `ctrl-/` (Linux) to toggle comments on the current line or selection"이라고 적는다. 참고서는 이 쪽을 읽지 않았다(6.3절의 쪽 목록에 없다). 그래서 8.4절은 `ctrl-k ctrl-c`[표기] 밖에 "다른 기본 키가 더 있는지는 문서에 없다"고 적고 `ctrl-/`를 JetBrains 키맵의 키로만 든다. 또 "선택이 없을 때 어느 줄을 바꾸는가"를 "문서에 없는 것"으로 적는다. 6.1절 744·745행과 11절의 주석 줄도 같은 두 가지를 근거 없음으로 적는다. 이 절을 근거로 계약 46을 쓰는 사람은 "선택이 없으면 지금 줄을 바꾼다"는 문서상의 사실과 Linux 키 `ctrl-/`를 모른 채 그 동작과 키를 정하게 된다. 같은 동작에 대해 `D:extensions/languages`의 표기 둘째 값(`ctrl-k ctrl-c`)과 `D:languages/json`의 Linux 키(`ctrl-/`)가 다르다는 사실도 빠져 있다. 이것은 8.1절과 6.1절(763행)이 미해결로 둔 "[표기]의 둘째 값이 어느 키맵의 값인가"에 닿는 단서다. 기대: 문서가 적은 이 문장이 출처와 표시를 달고 8.4절에 있고, 6.1절과 11절은 그 두 가지를 "문서에 없다"로 적지 않는다.

F2 [경미] 6.1절의 8~10절 표(739~765행). 수용 기준 4("6.1절에 모은다").
   실패 방식: 본문이 "확인하지 못함"으로 적었는데 6.1절 표에 없는 항목이 있다. 8.5절 `editor: newline`, `newline above`, `newline below`의 키. 8.7절 `buffer search: deploy replace`, `search: toggle replace`, `search: select all matches`, 옵션 켜고 끄기(낱말 단위, 정규식, 선택 안에서만), `search: cycle mode`, 검색 이력, `buffer search: use selection for find`, `buffer search: focus editor`의 키. 8.8절 이력의 상한. 8.9절 줄 번호의 정렬. 8.10절 soft wrap 켜고 끄기의 키, 관성과 부드러운 스크롤, 스크롤바를 끌거나 눌렀을 때. 9.3절 번호로 고르기, 마지막 탭, `pane: go back`·`go forward`의 키. 9.4절 save as, save all, save without format, format and save의 키. 9.6절 `pane: swap item left`·`right`의 키, 닫기 동작이 고정한 탭을 다루는 방식. 9.7절 분할 밖의 pane 동작(데리고 분할, 이동, 탭 옮기기, 합치기, 크게 보기)의 키. 10.4절 실행한 뒤 포커스가 가는 곳. 6.1절만 보고 ux.md나 소유자에게 넘길 것을 고르는 사람은 이 항목들을 놓친다. 그중 찾기 막대의 옵션 키는 수용 기준 1이 찾기 막대에 요구한 "옵션"이다. 기대: 본문의 "확인하지 못함" 항목을 모두 6.1절에서 찾을 수 있다.

F3 [경미] 833행(8.1절의 [macOS] 정의)과 그 표시가 붙은 키(8.2절 구문 단위 선택, 8.5절 줄 옮기기, 8.10절 soft wrap, 9.2절 탭 닫기, 9.3절 다음·이전 탭, 9.7절 분할). 수용 기준 4, `AGENTS.md` 2절 1("선언한 대로만 안다").
   실패 방식: 8.1절은 [macOS]를 "문서의 글이 그 OS만 적은 키"로 정의한다. 그런데 이 키들의 출처인 `D:migrate/vs-code`의 "Common Shared Keybindings", "Different Keybindings", "Unique to Zed" 표에는 OS가 적혀 있지 않다. 그 쪽이 OS를 적는 곳은 설치 안내와 `Cmd+O`, `Cmd+Shift+P`, `Cmd+,`의 문장뿐이다. macOS라는 판단은 `Cmd`, `Opt` 같은 수식키 이름에서 나왔다. 근거의 종류를 표시로 가르는 절에서, 표시가 정의한 근거와 실제 근거가 다르다. 기대: 표시가 그 키의 실제 근거를 말한다.

## 계약의 문제

1. **키맵 파일.** brief는 Zed 저장소의 키맵 파일을 열지 못하게 했다. 그런데 ADR 0018의 결정 4와 참고서 1.2절 (가)는 "키 배치는 사실로 참고한다"고 하고, 참고서의 기존 절(2.11, 3.2, 3.3)은 고정 커밋의 `assets/keymaps/default-windows.json`을 줄 번호로 인용한다(6.3절). ux.md 7.1절은 "키 배치는 Zed의 Windows 기본값과 같다"고 한다. 그 결과 8~10절에서 캐럿 이동, 줄 편집, 되돌리기, 탭 닫기와 전환, 찾기 막대의 Windows 키가 거의 모두 "확인하지 못함"이다. 6.1절은 그것을 ux.md 7.1절로 넘기지만 ux.md 7.1절에는 그 키가 없다. S1-C plan의 계약 46은 팔레트, 찾기, 바꾸기, 탭의 새 키를 그 계약에 둔다. 그 키를 어디서 가져올지 주도 세션의 결정이 필요하다.
2. **기준 판.** ADR 0018 결정 6은 기준을 v1.28.1로 두고 새 판을 따라가지 않는다고 한다. 8~10절은 판 표기가 없는 현재 문서 사이트에서 왔다(참고서가 스스로 밝혔다). 고정 커밋의 `docs/src`(문서 Markdown이고 크레이트 소스가 아니다)는 brief가 열 곳을 문서 사이트로 적어서 쓰이지 않았다. 사이트와 v1.28.1 문서의 차이를 어떻게 다룰지는 주도 세션의 몫이다.
3. **기계 검사의 "참고서의 표".** 설계 10장(32행), ADR 0018의 결과, ux.md 12절은 "키는 참고서의 표와 같다"를 기계 검사로 둔다. 8~10절의 표에는 [표기], [예시], [macOS], [Linux] 키가 함께 있다. 참고서 1.1절의 인용 표는 "Windows 기본 키" 표를 2.11, 3.2, 4.1~4.3절로 한정하지만 설계, ADR, ux.md의 문장은 그렇게 한정하지 않는다. 계약 46의 키 시험이 어느 표를 기준으로 삼는지 모호하다.
4. **picker.** S1-C plan의 계약 46은 kit에 picker를 만들고 팔레트를 그 위에 올린다. "Must exist first"에는 "for the command palette and picker"가 있다. ux.md 12절과 이 brief는 picker 절을 4단계 전으로 두고 이번 범위에서 뺐다. ux.md 12절의 주("더 앞 단계에서 만드는 화면이 같은 절을 쓰면 그 화면을 만들기 전에 절을 더한다")가 1단계 kit의 picker에 해당하는지 판단이 필요하다. 지금 10.4절은 목록 동작의 이름만 적고 키는 확인하지 못했다.
5. **설계 10장 31행.** "zed-reference.md는 지금 appearance, 설정, 디버거, 에이전트 패널을 다룬다"는 이 꾸러미 뒤로 사실과 다르다. 설계는 이 꾸러미의 범위 밖이다.

## 확인하지 못한 것

- `report.md`가 검토 시점에 꾸러미 폴더에 없다. 그래서 핵심 gate의 결과, 구현 쪽의 링크 확인 방법과 결과(수용 기준 6), 연 주소와 열지 못한 주소의 목록(brief의 "보고")을 확인하지 못했다. 읽은 쪽의 목록은 참고서 6.3절에 있다. 검토도 gate를 돌리지 않았다.
- 문서 사이트와 v1.28.1 문서의 차이. 검토도 2026-11-19의 사이트만 대조했다.
- 문서 쪽의 그림과 영상이 보이는 것(참고서도 열지 않았다).
- 8.1절의 "글꼴 크기 두 항목의 줄 위치가 2.6절이 인용한 줄 번호와 일정하지 않게 어긋난다"는 판단. v1.28.1의 줄 번호와 다시 대조하지 않았다.
