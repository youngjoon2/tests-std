# T010 r1 리뷰
- task: T010-zed-docs | round: 1 | reviewed_commit: 4f40e14aca9e971310b705ec6cb6951853fd00cd
- main_at_review: 1ddb997d919beb53edbbcd205775c8acb37eeedc | merge_tree: 37d08a0fb2fe390d73a2ddaf52fd1343c3d7e88d
- gate_on_merge: PASS | verdict: PASS

## 수행한 검증

### 시험 병합과 gate

- 시작 전 여유 commit 메모리는 9.0 GiB였다(`Win32_OperatingSystem.FreeVirtualMemory`, 매니저 기준 8 GiB 이상).
- review worktree의 상태가 깨끗한 것을 확인한 뒤 `switch --detach 1ddb997`, `merge --no-ff --no-edit 4f40e14`를 했다.
  - 충돌은 없다.
  - 병합 결과 트리는 `37d08a0fb2fe390d73a2ddaf52fd1343c3d7e88d`다.
  - 커밋의 부모는 지시서 base인 2c5d32e다. main은 그 뒤 1ddb997(Instruction-Rev 7) 하나만큼 앞서 있다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase 1ddb997…`로 돌렸고 PASS다(00:47:08~00:47:34). 출력은 맨 아래에 있다.
- `diff --stat 1ddb997...4f40e14`: 6개 파일이고 모두 수정 가능 경로 안이다.
  - `docs/adr/0009-zed-as-reference.md`(새 파일)
  - `docs/adr/README.md`
  - `docs/architecture/quality-rules.md`
  - `docs/process/reviewer.md`
  - `docs/spec/requirements.md`
  - `docs/spec/ux.md`
- `git diff --check`는 오류가 없다. 6개 파일 모두 CR 바이트가 0개다.
- `docs/plan.md`, ADR 0001~0008, 문서 01~05, `AGENTS.md`에는 변경이 없다(`diff --stat` 빈 출력).

### 원천의 판

- 지시서가 가리키는 원천은 coord a6468bc의 `notes\zed-reference.md`와 `notes\zed-docs-draft\` 세 파일이다.
- 대조는 그 판을 `git show a6468bc:…`로 꺼내서 했다. a6468bc와 지금 coord HEAD 사이에 이 네 파일의 변경은 없다.

### 토큰 표 (수용 기준 4)

`ux.md` 9절의 값 표와 참고서 2.2절의 표를 프로그램으로 대조했다. 줄 번호 괄호를 뺀 뒤, 토큰 이름별로 One Dark 값과 One Light 값을 비교했다.

- 참고서 표의 행은 49개다.
- ux.md에서 같은 이름으로 찾은 행도 49개이고, 값이 다른 행은 0개다.
- 출처 링크는 고정 커밋의 `one.json`과 `LICENSE`이고, "Copyright (c) 2014 GitHub Inc."가 적혀 있다. `null`과 "없음"을 채우지 않는다는 문장도 있다.

### 원천에 없는 사실을 넣지 않았는가

새로 들어간 Zed 관련 사실과 세부를 하나씩 원천에서 찾았다.

| 대상 | 찾은 곳 |
|---|---|
| ST 표의 Zed 줄 번호(`default.json:5-13`, `:41`, `:71`), "적용" 칸, 크기 범위 6–100 | 설정 초안 ST 표, 참고서 2.6절·3.4절 |
| 두지 않는 Zed 설정 표의 항목(`tabs.*`, `toolbar.*`, `scrollbar.*`, `bottom_dock_layout`, `default_height`, `vim_mode`, `accessible_mode`, `icon_theme`) | 설정 초안 |
| ST-6(바로 저장, 설정 화면을 열 때 읽기, PF-4, 모르는 키 보존, 항목별 되돌리기), 경로 설정(1~4)은 "사용 불가(설정 오류)"이고 모양 설정(5~7)만 기본값으로 그리는 구분 | 설정 초안 63~71행. 초안의 매니저 결정 표에서 M4는 "잘못된 모양 설정"이다 |
| ST-7 아래 문단(Claude `_meta`는 소스 근거로 실행 미확인, Codex 별도 폴더는 별도 로그인, Copilot ACP 모드에서 플래그·`mcpServers` 병합 미확인) | 참고서 4.5절 표 |
| 8.1절의 키(`shift-alt-a`/`shift-alt-x`, `alt-y`, `ctrl-alt-z`, `shift-alt-y`/`shift-alt-z`, `ctrl-shift-r`), 입력란 4줄, 대기열과 "지금 보내기", Steer 없음, 취소 때 권한 요청에 취소로 답하는 것, 턴 종료 이유, `usage_update` | 참고서 4.1~4.3절과 ux 초안 8절. "Shift+Enter로 줄을 바꾼다"는 ux 초안의 [출발점]이다. 참고서에는 Enter로 보낸다는 것만 있다 |
| Copilot은 ACP 모드에서 로그인 명령을 받지 않는다 | 참고서 4.4절(576행) |
| 7.1절의 Zed 키 문맥(F5 Rerun, 정지 밖 F10 앱 메뉴와 F11 전체 화면, F6 영역 포커스, Shift-F5, F4) | 참고서 2.11절 |
| `ctrl-,`, `title_bar.show_menus` false | 참고서 3.2절·2.8절 |

원천에 없는 Zed의 수치나 동작은 찾지 못했다.

### "미확인"과 "확인 필요"가 그대로인가

- 창 버튼의 위치·모양과 상태 표시줄 버튼 배치: ux 1절에 "미확인"으로 남아 있다(참고서 2.8절).
- 번들 글꼴의 한글 유무: ADR 결정 2와 ux 9절에 "확인 필요"로 남아 있다(참고서 2.6절). Windows fallback이 고르는 글꼴과 섞인 줄의 높이는 "미확인"이다.
- `unstable.ui_density`의 현재 동작: "미확인"이다.
- Zed의 접힌 도구 카드, 검토 버튼 문구, 오류 문구: "미확인"이다(참고서 4.2·4.3·6.1절).
- MCP 상속 차단 수단은 모두 "실행 미확인"이다.

참고서의 미확인을 사실로 바꾼 곳은 없다. 한 곳은 오히려 보수적으로 넓혔다. 참고서 2.6절은 IBM Plex Sans만 "추정, 확인 필요"로 적었는데, ADR과 ux는 Lilex까지 함께 "확인 필요"로 둔다. 사실을 더한 것이 아니라 불확실 표시를 넓힌 것이므로 결함으로 세지 않았다.

### 매니저 결정이 그대로 옮겨졌는가

| 결정 | 반영 |
|---|---|
| Q1 설정 일곱 개, One 한 쌍 | ADR 결정 4, `quality-rules.md` ST 표, `requirements.md` 1.10, ux 9·11절. "사용자가 달리 말하면 고친다"도 ADR 결정 4에 있다 |
| Q4 대화 기록 없음 | ADR 결정 5, ux 8.1절 |
| M2 `created` 색 허용 | ux 3절에 아이콘 + 문구 규칙과 같은 자리에 있다. ADR 결정 5 |
| M3 "항상" 선택지는 이유와 함께 비활성 | ux 8.1절, ADR 결정 5 |
| M4 잘못된 설정은 기본값으로 그리고 오류 표시, FB 예외 | `quality-rules.md` 3장 FB 예외, ST-6, ux 11절, ADR 결정 5. 범위를 모양 설정(5~7)으로 한정했다. 근거는 설정 초안과 기존 경로 규칙이다. 경로에 기본 위치를 대신 쓰면 FB 위반이 된다 |
| M1, Q2, Q3 미정 | ADR 결정 6, `quality-rules.md` M1 문단·ST-7, ux 10절. 참고서 절을 가리킨다 |

### 참고서 7장 C 번호

C3~C9와 C12~C16이 모두 해당 문서에 있다. 보고서의 표와 실제 diff를 대조했다. C1은 main 1ddb997에서 매니저가 이미 반영했다(`AGENTS.md` 37행). C2·C10·C11은 ADR 0009의 "결과" 표로 처리됐다.

### 문서 사이의 어긋남 (수용 기준 3)

병합 트리에서 `plan.md`, ADR 0001~0008, 문서 01~05를 빼고 다음 낱말을 검색했다: "네 개", "넷뿐", "정확히 네", "테마·글꼴", "테마, 글꼴", "룩앤필", "One Light 값은", "Lucide(ISC)", "다섯 번째", "설정 네".

- 남은 것은 ADR 0009가 옛 규칙을 인용한 세 곳뿐이다.
- `overview.md`, `interfaces.md`, `dependencies.md`, `glossary.md`, `roadmap.md`, `docs/process/`, `AGENTS.md`, `CLAUDE.md`, `assumed-contract.md`에서도 설정·테마·글꼴 문장을 찾았다. 어긋나는 것은 `dependencies.md` 44행의 글꼴 단정("한글 글리프가 없다")뿐이다. 수정 범위 밖이고 보고서가 후속 정리로 적었다.
- 설정·테마 밖에서 어긋남 하나를 찾았다(F1).

## 수용 기준 대조

1. 확인됨. README 형식(머리 표, 배경, 결정, 근거, 결과)을 따르고 색인에 한 줄이 있다. 담을 것(원문, 범위, 경계, 계획 5.5·ADR 0005·0006에서 바뀌는 것, 매니저 결정, 미정)이 모두 있다. README의 결정자 규칙에 관해서는 "지시서의 문제"를 본다.
2. 확인됨. 위 "C 번호" 참고.
3. 확인됨. 설정·테마 문장에서는 어긋남이 없다. 고칠 수 없는 문서에 남는 옛 문장은 보고서 목록과 같다. 디버거 키 하나는 F1(경미)이다.
4. 확인됨. 49행이 모두 같다.
5. 확인됨.
6. 확인됨(gate PASS).

## 결함

F1 [경미] 위치와 어긋나는 문장:
- `docs/spec/ux.md` 7.1절 표의 F10, F11, Shift-F11 행: hbstudio 적용 [출발점] "세션 밖 F10은 앱 메뉴를 연다".
- `docs/architecture/interfaces.md` 4.4: "키맵은 고정이다. 디버거 키 F5/F6/F9/F10/F11은 예약되어 있다."

어긴 요구: 수용 기준 3(문서들 사이에 어긋나는 문장이 남지 않는다).

실패 방식:
- 디버거 키로 예약된 F10을, ux.md는 세션 밖에서 디버거가 아닌 기능(앱 메뉴)에 쓰는 것을 출발점으로 둔다. `interfaces.md` 4.4는 그 키를 예약으로만 적는다.
- 이 차이 때문에 두 문서는 셸 작업에 서로 다른 지침을 준다. 실제로 00:32에 배분된 T009 지시서(이 문서들을 필독으로 둔다)는 `interfaces.md` 4.4를 따라 "hbstudio에서는 이 키를 앱 메뉴에 쓰지 않는다", "F5/F6/F9/F10/F11에 아무것도 묶지 않는다"로 적혀 있다.
- 원천을 보면 참고서 2.11절은 "hbstudio가 Zed식 앱 메뉴를 둔다면 세션 밖 F10의 뜻도 같이 정한다"로 이것을 정할 일로 남겼다. ux 초안은 "앱 메뉴를 두면 세션 밖 F10은 앱 메뉴를 연다"라는 조건문이었다.
- 같은 7.1절과 10절은 세션 밖 F5·F6·F11의 동작을 미정으로 두면서 F10만 출발점으로 정했다.

"예약"이 세션 밖의 다른 용도까지 막는지는 문서가 정하지 않았다. 그래서 동작 규칙의 위반이 아니라 문서 사이의 어긋남으로 보고 경미로 두었다.

## 이전 결함의 상태

1회차.

## 지시서의 문제

- **ADR 결정자 규칙.** `docs/adr/README.md` 규칙에는 "제품 책임자 결정(0001~0008)은 제품 책임자만 바꿀 수 있다"가 있다. ADR 0009는 ADR 0005·0006의 결과와 계획 5.5의 설정 규칙을 바꾼다.
  - 범위를 넓히는 부분(appearance, 설정, AI 대화)은 제품 책임자의 지시 원문에 있다.
  - 설정을 일곱 개로 늘리는 목록은 매니저 결정(Q1)이다. 참고서 8절에서는 사용자에게 여쭐 질문이었다.
  - ADR은 이 사실을 본문(결정 4: "매니저가 … 적용한 결정이다. 사용자가 달리 말하면 새 ADR로 고친다")과 머리 표(결정자 "제품 책임자(지시), 매니저(적용)", 상태 "승인")에 정직하게 적었다. 개발자의 결함은 아니다.
  - 목록 자체를 제품 책임자가 확인했는지는 이 저장소로 알 수 없다. 매니저가 사용자에게 확인하기를 권한다.
- **참고서를 가리키는 방식.** main의 ADR 0009와 ux.md 0절은 참고서를 조율 폴더 경로(`D:\hbstudio-wt\coord\notes\zed-reference.md`)와 "참고서 §N"으로만 가리킨다. 커밋은 고정하지 않았다.
  - 참고서 머리 표의 상태는 "초안. 매니저 검토 전"이다.
  - 나중에 참고서가 바뀌면 main 문서의 절 인용이 다른 내용을 가리킬 수 있다.
  - 지시서가 수정 가능 경로를 6개로 정했으므로, 참고서를 main으로 옮기지 않은 것은 개발자의 결함이 아니다.

## 확인하지 못한 것과 이유

- 원천 자체가 맞는지(Zed의 실제 값과 동작): 이 리뷰는 참고서·초안과의 일치만 보았다. 참고서의 검증은 reviewer-hbstudio-2의 조사 기록(참고서 6.2절)에 기대고 있다.
- 사용자 지시 원문의 표기: ADR은 참고서 머리 표와 지시서의 인용(띄어쓰기를 정리한 문장)을 원문으로 옮겼다. 보드의 관측 기록에는 띄어쓰기가 다른 문장이 있다. 뜻의 차이는 없다.
- **보고서에 관한 관찰(커밋 밖).** 보고서 "사용자 지시" 절에 "작업 기준으로 함께 받은 사용자 원칙 중 적용한 문장" 네 줄이 인용돼 있다. 이 저장소의 지시서나 `AGENTS.md`에 없는 문장이다. 개발자 세션이 사용자의 전역 설정에서 받은 지침으로 보인다. 조율 폴더는 원격에 올라가므로, 이것을 기록으로 남길지는 매니저가 판단할 일이다(`AGENTS.md` 3절의 사용자 환경 정보 금지).

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T010-zed-docs\brief.md -ChangeBase 1ddb997d919beb53edbbcd205775c8acb37eeedc`. 시간은 00:47:08~00:47:34.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T010-zed-docs\brief.md; change-base=1ddb997d919beb53edbbcd205775c8acb37eeedc
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.66s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
[gate] START dependencies
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험이 0개인 크레이트의 줄과 명령 줄은 뺐다.)
