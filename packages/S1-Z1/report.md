# S1-Z1 보고
- rev: 14 | package: S1-Z1 | status: done
- branch: pkg/S1-Z1 | commit: f861b00d55b7c75f85f0095c9a660ba29b859412 | gate: PASS

수정 회차다. 앞 회차의 커밋 `67bfd62` 위에 커밋 하나를 더했다. 고친 파일은 `docs/spec/zed-reference.md` 하나다(앞 커밋 대비 +768, -363. base 대비 +904, -7).

## 변경 요약

**fix.md의 결함마다 한 일**

- **F1: 고침.** 8.4절에 문서의 문장을 출처와 표시를 달아 넣었다: `cmd-/`(macOS)나 `ctrl-/`(Linux)로 지금 줄이나 선택의 주석을 켜고 끈다 [Linux] (`Z:docs/src/languages/json.md:24`). 고정 커밋의 문서에도 같은 문장이 있다.
  - 대상: 그 문장대로 "선택이 없으면 지금 줄"이라고 적었다. 6.1절과 11절의 주석 줄에서 "선택이 없을 때의 대상"을 뺐다.
  - 키: Windows 키맵에는 `ctrl-/`와 `ctrl-k ctrl-c` 둘 다 `editor::ToggleComments`에 묶여 있다(키맵 562~563행). 문서의 글(Linux 키 `ctrl-/`)과 사이트의 키 표기(둘째 값 `ctrl-k ctrl-c`)가 서로 다른 키를 적는다는 사실을 8.4절과 8.1절의 표에 적었다.
- **F2: 고침.** 8~10절의 "확인하지 못한 것"을 절마다 끝의 항목 하나에 모으고, 6.1절의 표를 그 항목들과 같게 다시 썼다(31줄). 본문의 다른 자리에는 "확인하지 못함"을 흩어 두지 않았다. 스크립트로 본문의 항목과 6.1절의 줄을 절 번호로 나란히 뽑아 대조했다.
- **F3: 고침.** [macOS] 표시를 없앴다. `migrate/vs-code`의 키 표는 8.1절에 한 번만 적었다: 그 표는 OS를 적지 않고 `Cmd`, `Opt` 같은 수식키 이름으로 키를 적으므로 이 문서는 그 표의 키를 쓰지 않는다. 남은 표시는 넷이고 정의가 실제 근거와 같다: [W](글이 Windows를 이름으로 적음), [Linux](글이 Linux를 적고 Windows는 적지 않음), [예시], [사이트 표기].

**fix.md의 "범위"에 적힌 결정마다 한 일**

- **계약의 문제 1과 2(출처의 범위): 반영.** 8~10절의 근거를 고정 커밋(v1.28.1, `e8bc16a`)으로 바꿨다.
  - 키는 `assets/keymaps/default-windows.json`에서 읽었다. 앞 회차에 "확인하지 못함"이던 캐럿 이동, 선택, 들여쓰기, 줄 옮기기와 복제, 되돌리기, 찾기 막대, 탭 닫기와 전환, pane 분할의 Windows 키가 모두 표에 들어갔다.
  - 동작이 하는 일과 설정의 기본값은 고정 커밋의 `docs/src/`에서 읽고 `Z:docs/src/쪽.md:줄`로 적었다. 설정은 표마다 "줄" 칸을 두었다.
  - 문서 사이트에만 있는 것은 `D:`로 표시했다. 8~10절에서 그런 것은 동작의 목록(`D:all-actions`: 팔레트 이름, 한 줄 설명) 하나다. 고정 커밋의 그 쪽은 자리 표시 한 줄뿐이다.
  - 사이트와 고정 커밋이 다른 곳을 8.1절에 적었다(아래 "가장 큰 결과").
- **계약의 문제 3(기계 검사가 기대는 표): 반영.** 절마다 "Windows 기본 키" 표를 하나씩 두었다: 8.12절(105줄, 묶음 119개), 9.9절(49줄, 73개), 10.7절(20줄, 30개). 다른 OS의 키, 문서의 글이 적은 키, 사이트의 키 표기, 예시 키맵의 키는 표 밖에 있다. 1.1절의 인용 표에서 키 표의 목록을 고쳤고, 8~10절에서는 이 세 표만이 기준이라고 적었다.
- **계약의 문제 4(picker): 반영.** 10.6절 "팔레트가 쓰는 picker"를 더했다: 낱말(glossary), 팔레트의 문맥(`CommandPalette > Picker > Editor`), 목록 안의 이동·고르기·닫기의 키와 문맥(10.7절의 표), 검색 글자와 목록의 관계, 검색 칸에서 편집 키와 겹치는 키. 파일 찾기와 다른 picker의 사실은 넣지 않았다.

**그 밖에 고친 곳**

- 머리 표의 세 줄(기준 버전, 다루는 범위, 내력), 0절의 세 항목(출처 표기, 확인 수준, 지킨 경계), 요약의 6번, 1.1절의 인용 표, 6.2절의 마지막 문단, 6.3절의 8~11절 출처.
- 8~11절의 동작 이름을 팔레트 이름(`editor: move line up`)에서 키맵 이름(`editor::MoveLineUp`)으로 바꿨다. 키 표가 키맵 이름을 쓰기 때문이다.
- 0~7절의 절 번호와 제목은 그대로다. 8.1~8.11, 9.1~9.8, 10.1~10.5의 번호와 제목도 그대로이고, 새 소절은 끝에 붙였다(8.12, 9.9, 10.6, 10.7).

**가장 큰 결과**

- **문서 사이트가 Windows 독자에게 보이는 키는 Windows 키맵과 다른 곳이 있다.** 사이트는 `{#kb 동작}` 자리에 값 둘을 두고 macOS가 아니면 둘째 값을 보인다. 8~10절의 동작 가운데 넷이 다르다(8.1절의 표).

  | 동작 | 사이트의 둘째 값 | Windows 키맵 |
  |---|---|---|
  | `editor::Format` | `ctrl-shift-i` | `shift-alt-f`. 키맵의 `ctrl-shift-i`는 다른 동작이다 |
  | `editor::FormatSelections` | 묶음 없음 | `ctrl-k ctrl-f` |
  | `menu::Confirm` | `ctrl-enter` | `enter` |
  | `editor::ToggleComments` | `ctrl-k ctrl-c` | `ctrl-/`와 `ctrl-k ctrl-c` |

  앞 회차가 [표기]로 적은 `ctrl-shift-i`(문서 정리)와 `ctrl-enter`(탭 전환기의 확정)는 Windows 키가 아니었다.
- **문서의 글이나 예시가 키맵과 다른 곳이 둘 있다.** 문서는 Linux/Windows에서 `Ctrl+O`로 폴더를 연다고 적는데 키맵의 `ctrl-o`는 `workspace::OpenFiles`이고 `workspace::Open`은 `ctrl-k ctrl-o`다(9.2절). vim 쪽 예시 키맵의 `ctrl-y`(되돌리기)는 키맵에서 다시 하기다(8.8절).
- **사이트는 고정 커밋의 문서와 같은 판이 아니다.** 인용한 22쪽을 견줬다. 19쪽은 글이 같고 세 쪽이 다르다. 설정의 기본값이 다른 곳이 하나 있다(`file_finder.prefill_query_from_selection`: 고정 커밋 true, 사이트 false). 8~10절이 적은 값에는 걸리지 않는다.
- **같은 키가 여러 문맥에 묶여 있다.** 예: 팔레트의 검색 칸에서 `up`, `down`, `escape`, `tab`은 `Editor` 문맥의 편집 동작과 `Picker > Editor` 문맥의 목록 동작에 함께 묶여 있다. 문서의 우선순위 규칙은 옮겨 적었지만 실제로 어느 것이 도는지는 실행하지 않아 확인하지 못했다(6.1절).

## 수용 기준별 근거

1. **에디터 절.** 8절. 캐럿 이동과 선택 확장 8.2, 들여쓰기와 내어쓰기 8.3, 줄 주석 8.4, 줄 옮기기와 복제 8.5, 클립보드 8.6, 찾기와 바꾸기 8.7, 되돌리기와 다시 하기 8.8, 줄 번호와 gutter와 현재 줄 강조 8.9, 스크롤과 soft wrap 8.10, 입력과 저장할 때의 손질과 IME 8.11. Windows 기본 키는 8.12절의 표에 동작, 키, 문맥, 줄로 있다. 선택이 없을 때의 잘라내기와 복사는 문서에 없어 "확인하지 못한 것"이다.
2. **문서 탭 절.** 9절. 열고 닫기 9.2, 전환 9.3, 저장 안 된 표시와 닫을 때의 확인 9.4, preview 탭 9.5, 순서와 고정과 닫힌 탭 다시 열기 9.6, pane 분할 9.7, 탭 막대 9.8. Windows 기본 키는 9.9절의 표다. 저장 안 된 탭의 표시와 확인 창의 모양은 고정 커밋의 문서에도 없다.
3. **명령 팔레트 절.** 10절. 여는 키 10.1, 검색 10.2, 항목에 보이는 것 10.3, 실행과 닫기 10.4, 범위 10.5, 팔레트가 쓰는 picker 10.6. Windows 기본 키는 10.7절의 표다.
4. **확인하지 못한 것.** 고정 커밋의 키맵과 문서, 문서 사이트 어디에도 없는 것만 남겼다. 절마다 끝의 "확인하지 못한 것" 항목과 6.1절의 표(31줄)가 같은 내용이다. 표의 "넘어가는 곳" 칸이 ux.md의 절, 소유자 확인, 주도 세션을 적는다.
5. **대응 표.** 11절. ux.md 4절의 묶음 여섯과 2.1절의 문서 탭 줄, 명령 팔레트 줄을 14줄로 나눠 근거인 절과 키 표의 묶음, "근거 없음"을 적었다. 근거가 전혀 없는 줄은 둘이다: IME 조합, 저장 안 된 표시.
6. **인용과 링크와 gate.**
   - 절 번호: base, 앞 커밋, 지금의 제목 줄(`## `, `### `)을 견줬다. base의 37줄이 모두 그대로 있다. 앞 커밋과 견주면 네 줄이 더해졌을 뿐이다(8.12, 9.9, 10.6, 10.7). 다른 문서가 인용하는 절(2.2, 2.4, 2.5, 2.6, 2.7, 2.8, 2.10, 2.11, 3.2, 3.4, 3.5, 4, 4.1, 4.5, 6.1)은 번호와 제목이 그대로다. `git grep`으로 인용하는 곳을 다시 찾아 확인했다.
   - 상대 링크: `git ls-files '*.md'`에서 `legacy/`를 뺀 49개 파일을 앞 회차의 스크립트(`target\s1-z1\scripts\check_links.pl`)로 검사했다. 상대 링크 350개 가운데 없는 파일을 가리키는 것 0, 파일 안 제목을 가리키는 11개 가운데 맞는 제목이 없는 것 0. `zed-reference.md`의 상대 링크는 5개이고 모두 유효하다.
   - gate: 커밋 `f861b00`에서 `[gate] PASS`. `scans` 단계가 포함돼 있다.
7. **hbstudio의 동작을 새로 정하는 문장.** 없다. 8~11절에서 hbstudio를 말하는 문장은 앞 회차의 넷 그대로다(8.2의 여러 커서, 8.11, 9.7, 10.5). "8~10절에서 키의 기준은 이 표뿐이다"는 이 문서의 어느 표가 기준인지를 말하는 문장이고 fix.md의 결정을 옮긴 것이다.

## 설계 결정과 이유

- **키 표를 소절로 두고 본문에는 키를 되풀이하지 않았다.** 본문의 소절(8.2~8.11 등)은 동작과 설명만 적고 "키는 8.12절의 … 묶음"이라고 가리킨다. 키가 두 곳에 있으면 어긋날 수 있고, 기준이 표 하나라는 결정과도 맞지 않는다. 표의 첫 칸 "묶음(절)"이 본문의 소절로 되돌아가는 길이다.
- **표의 칸.** fix.md가 든 칸(동작, 키, 문맥, 출처 줄)에 "묶음(절)" 칸을 앞에 더했다. 파일 경로(`Z:assets/keymaps/default-windows.json`)는 표 위에 한 번 적고 칸에는 줄 번호만 두었다. 2.11절의 키 표와 같은 방식이다.
- **한 줄에 동작 하나.** 같은 동작에 키가 여럿이면 한 줄에 적고 "줄" 칸을 같은 차례로 적었다. `alt-1`~`alt-9`처럼 인자만 다른 아홉 묶음은 한 줄로 줄였다.
- **인자를 적었다.** 묶음에 붙은 인자(`stop_at_indent: true`, `close_pinned: false` 등)는 "어느 동작에 묶였는가"의 일부라 표에 적었다. 인자의 뜻은 문서에 없어서 이름에서 뜻을 지어내지 않고 "확인하지 못한 것"에 올렸다.
- **표의 범위.** 표는 그 절이 다루는 동작의 묶음만 싣는다. `Editor` 문맥의 다른 묶음(접기, 완성, 언어 서버, git, AI)은 싣지 않고 어디에 있는지만 적었다. "표에 없는 키가 Zed에서 비어 있다는 뜻이 아니다"라고 8.1절에 적었다.
- **우선순위는 규칙만 옮겼다.** 같은 키가 여러 문맥에 있을 때의 결과를 단정하지 않았다. 문서의 규칙(`Z:docs/src/key-bindings.md:169-172`)과 묶음의 사실을 적고, 규칙을 적용한 결과를 적은 한 곳(10.6절)에는 "확인 필요"를 붙였다.
- **줄 번호의 표기.** 글에서 키맵의 줄은 "키맵 N행", 설정 문서의 줄은 "설정 문서 N행"으로 적고 8.1절에 `Z:` 표기와의 대응을 정의했다. 모든 줄 번호 앞에 둘 가운데 하나를 붙여 어느 파일의 줄인지 헷갈리지 않게 했다.
- **JetBrains 키맵의 키와 vim 모드의 `:`를 뺐다.** 다른 키맵과 다른 모드의 키이고, Windows 기본 키가 채워진 지금은 쓸 곳이 없다.
- **사이트의 [표기] 키를 본문에서 뺐다.** 사이트의 둘째 값은 Windows 키맵과 다를 수 있으므로 값마다 적지 않고, 다른 곳 넷만 8.1절의 표에 모았다.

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
> cargo deny --manifest-path D:\hbstudio-wt\n3\Cargo.toml --metadata-path D:\hbstudio-wt\n3\target\gate-dependencies-6ddb1487ddf544eb943cda3656d5fbf6.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\n3\deny.toml check licenses sources
licenses ok, sources ok
[gate] Selection: owners of changed files []; crate entries []
[gate] START clippy
[gate] Clippy: no crate selected
[gate] START tests
[gate] Tests: no crate selected
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

커밋하기 전의 작업 트리에서 한 번, 커밋 `f861b00`에서 한 번 돌렸고 둘 다 PASS다. 위는 커밋 뒤의 출력이다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

**보고 파일.** 맨 위에 적은 대로 `report.md`를 쓰지 못했다. 이 글이 보고의 전부다.

**확인한 방법**

- 키 표: 표의 줄을 자료 파일로 적고, 스크립트가 키맵 파일을 읽어 묶음마다 줄, 키, 동작, 인자, 문맥을 대조한 뒤 표를 만들어 냈다. 묶음 222개, 어긋남 0. 문서에 들어간 표가 만들어 낸 표와 같은지도 다시 대조했다.
- 동작 이름: 8~11절의 이름 229개가 모두 키맵 파일이나 사이트의 동작 목록에 있다.
- "묶음이 없다"고 적은 동작 45개는 키맵 파일에 한 번도 나오지 않는다.
- 줄 번호: 글에 적은 키맵의 줄, 문서의 줄, 설정 문서의 줄을 모두 뽑아 그 줄의 원문을 읽었다. 틀린 곳 하나를 찾아 고쳤다(`configuring-languages.md`의 줄 범위).
- 사이트와 고정 커밋: 인용한 22쪽을 키 자리, 동작 이름 자리, 코드 블록의 꼬리표를 뺀 뒤 diff했다. 문서의 키 자리 298곳을 사이트의 키 표기와 짝지어 8~10절의 동작을 Windows 키맵과 견줬다.
- 별도 검증 에이전트는 거치지 않았다. Zed를 실행하지 않았다.

**연 것과 열지 않은 것**

- 로컬에서 연 것(cargo의 git 체크아웃, 고정 커밋 `e8bc16a`): `assets/keymaps/default-windows.json` 전체, `docs/README.md`, `docs/src/` 아래의 Markdown. 인용한 쪽은 22쪽과 `all-actions.md`다. "확인하지 못한 것"이 정말 없는지 보려고 `docs/src/`의 Markdown 전체를 낱말로 검색했다(dirty, unsaved, picker, fuzzy, IME, undo, comment 등). 저장소 뿌리, `docs/`, `assets/keymaps/`는 파일 이름만 보았다.
- 열지 않은 것: `crates/` 아래의 Rust 소스, `default-windows.json` 밖의 키맵 파일(`default-macos.json`, `default-linux.json`, `specific-overrides.json`, `vim.json` 등), `assets/settings/`, 고정 커밋의 `docs/theme/`, 문서가 싣는 그림과 영상.
- 바깥 요청: 이번 회차에는 하나도 하지 않았다. 사이트의 자료는 앞 회차(2026-11-19)에 받아 둔 사본을 썼다(`D:\hbstudio-wt\n3\target\s1-z1\all\`, `site\`). 그래서 연 주소의 목록은 앞 회차의 것 그대로이고 열지 못한 주소는 없다.
- 도구와 중간 파일은 `D:\hbstudio-wt\n3\target\s1-z1\`에 있다(`scripts\`, `fix\`. git이 무시하는 폴더).

**계약과 다른 점**

- 없다. fix.md가 든 표의 칸에 "묶음(절)" 칸 하나를 더한 것은 위 "설계 결정"에 적었다.

**남은 것**

- 6.1절의 8~10절 표 31줄이 남은 것의 전부다. 계약 46에 바로 걸리는 것은 아래다.
  - 저장 안 된 탭의 표시, 닫을 때의 확인 창의 모양과 선택지.
  - 찾기 막대의 배치와 일치 개수의 표시.
  - 되돌리기 한 번의 범위.
  - 선택이 없을 때의 잘라내기와 복사, 여러 줄 선택에서의 줄 옮기기와 복제.
  - 묶음에 붙은 인자의 뜻. 예: `home`의 `stop_at_indent: true`, 주석의 `comment_empty_lines: true`, 닫기의 `close_pinned: false`.
  - 같은 키가 여러 문맥에 있을 때 실제로 도는 동작.
- 다른 키맵 파일을 열지 않았다. Windows 키맵 파일은 picker의 미리보기와 동작 메뉴의 묶음이 `specific-overrides.json`에 있고 그 파일이 기본 키맵 뒤에 읽혀 겹치는 묶음을 이긴다고 적는다(키맵 1261~1264행). 그 파일이 세 표의 키를 바꾸는지는 확인하지 못했다(6.1절의 첫 줄).

## 의존성과 lock 변경

없음

## 리드에게 요청

1. **`specific-overrides.json`을 열지 정해 달라.** fix.md는 키맵에서 `default-windows.json`만 이름으로 들었고, 참고서 0절의 "지킨 경계"는 앞선 조사가 `assets\keymaps\`를 열었다고 적는다. 지시에 이름이 없어서 열지 않았다. 그 파일이 Windows에서 표의 키를 덮는 묶음을 갖고 있으면 10.7절(과 어쩌면 8.12절)의 표가 달라진다.
2. **다른 문서에서 본 Zed와의 차이.** 고치지 않았다. 키맵을 읽고 새로 보인 것만 적는다(앞 회차의 요청 4는 주도 세션이 가져갔다).
   - **Ctrl+Alt+Left / Ctrl+Alt+Right.** ux.md 7.1절과 `hbs_shell.md`는 이 키를 "다음 / 이전 보이는 영역"으로 고정한다. Zed의 Windows 키맵에서 이 두 키는 편집기(`Editor` 문맥)의 subword 이동이다(8.12절). Zed의 영역 이동은 `f6`, `shift-f6`, `ctrl-f6`이다(2.11절, 키맵 642~644행). 편집기 위젯 안에서 겹치는데 ux.md 2절에 차이로 적혀 있지 않다.
   - **Tab.** 앞 회차에 알린 것의 근거가 생겼다. Zed의 Windows 키맵에서 `tab`과 `shift-tab`은 `Editor` 문맥에서 `editor::Tab`과 `editor::Backtab`이고, 문맥 없는 묶음에서 `menu::SelectNext`와 `menu::SelectPrevious`다.
   - **팔레트의 키.** ux.md 7.1절은 Ctrl-Shift-P만 적는다. Zed의 Windows 키맵은 `f1`도 팔레트에 묶는다(10.7절).
   - **Ctrl+O.** ux.md에 열기의 키는 아직 없다. 정할 때 Zed의 문서와 키맵이 서로 다르다는 것(9.2절)을 알고 정하면 된다.
3. **"참고서의 표"를 말하는 세 문서.** 설계 10장, ADR 0018의 결과, ux.md 12절의 문장은 그대로다. 참고서 1.1절과 8.1절이 8~10절에서는 세 표(8.12, 9.9, 10.7)만이 기준이라고 적었다. 그 세 문서도 표를 이름으로 가리키게 할지는 주도 세션이 정할 일이다.
4. **검토에 쓸 수 있는 것.** 키 표는 아래로 다시 대조할 수 있다(읽기만 한다). 묶음마다 줄, 키, 동작, 인자, 문맥을 키맵 파일과 견주고 어긋남의 수를 낸다.
   `perl target\s1-z1\scripts\keytable.pl <체크아웃>\assets\keymaps\default-windows.json target\s1-z1\fix\keys8.txt` (`keys9.txt`, `keys10.txt`도 같다)
