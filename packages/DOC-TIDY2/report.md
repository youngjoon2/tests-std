# DOC-TIDY2 보고
- rev: 18 | package: DOC-TIDY2 | status: done
- branch: pkg/DOC-TIDY2 | commit: 81e0a60cf8a12b27e3bed50b308c93686c6baf26 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

글만 고쳤다. 8개 파일, 커밋 둘이다.
- `892cf4a`: 목표 1~4, 6, 7.
- `81e0a60`: 띄운 뒤에 더해진 목표 8.

`docs/adr/`와 `quality-rules.md`는 고치지 않았다(목표 5에서 멈춤).

- `docs/design/12-migration.md`: 36행 O1
- `docs/design/15-owner-decisions.md`: 7행 O1, 12행 O1 표의 권장 칸, 18행 O7 표의 권장 칸
- `docs/design/16-stages-3-to-7.md`: 장 머리에 상태 문단 하나
- `docs/design/README.md`: D3, D5
- `docs/design/00-conclusion-and-decisions.md`: O7 표의 행, D3, D5
- `docs/spec/requirements.md`: PRD-9, PRD-10
- `docs/process/lead.md`: 3절의 O1 두 줄(70·71행), 3절 4번(완성의 절), 3절 68행(0단계), 6절 150행(실제 실행), 12절 탐침 행, 13절 O1 칸(311행), 16절 393행(worktree)
- `docs/process/setup.md`: 2절 38행(worktree), 4절 70행(override), 5절 106행(hook), 7절 180행(실제 실행), 8절 194행(legacy)

O1은 DOC-TIDY가 네 곳에 넣은 글을 그대로 썼다. 같은 글이라 다음에도 grep 하나로 함께 찾을 수 있다. 12장 36행과 lead.md 71행은 그 글에 없는 사실도 담고 있었다. 그 사실은 과거형으로 바꿔 남겼다.

## 수용 기준별 근거

### 기준 1: 목표 1~6, 8을 고친 자리와 근거

| # | 자리 | 전 → 후 | 근거 |
|---|---|---|---|
| 1-a | 12장 36행 O1 | "4단계의 꾸러미를 자르기 전까지 받는다" → DOC-TIDY의 O1 글. 남긴 사실은 과거형이다: 타입 집합을 바꿀 수 있었던 때, 3단계 가상 환경의 구성, 3단계 끝의 탐침을 미뤘다는 것. "탐침과 4단계의 기술 파일을 그 목록에서 고른다"는 "읽기 전용 탐침의 장비와 소유자 장비의 기술 파일은 목록이 온 뒤 그 목록에서 고른다"로 바꿨다 | 같은 글이 이미 요구 0장 10행, 설계 목차 46행, 설계 0장 7행, setup 9절에 있다. ADR 0030의 결정 6·7, ADR 0035의 결정 7 |
| 1-b | 15장 7행 O1 | 1-a의 O1 글 | 1-a와 같다 |
| 1-c | 15장 12행 O1 권장 칸 | "바꿀 수 있다" → "바꿀 수 있었다". "4단계의 꾸러미를 자르기 전까지 받는다" → "아직 받지 않았다. 그 기한이던 4단계의 꾸러미를 자르기 전(ADR 0030의 결정 7)은 지났고, 4~7단계는 목록 없이 끝났다(ADR 0035의 결정 7)". "(a)로 간다"는 그대로다 | 설계 0장 12행의 O1 행(DOC-TIDY 3-d)과 같은 과거형이다 |
| 1-d | lead.md 70행 O1 | 1-a의 O1 글 | 1-a와 같다 |
| 1-e | lead.md 71행 | 현재형을 과거형으로 바꿨다(타입 집합, 1~3단계, 물결 4, 탐침을 미룬 것). "목록은 4단계의 꾸러미를 자르기 전에 필요하다"는 지웠다. 기한은 1-d의 줄이 말한다. "주도 세션은 3단계를 시작할 때 소유자에게 다시 묻는다" → "다시 물었고, 답이 ADR 0030이다" | brief 목표 1. ADR 0030 머리 표(소유자, 2026-11-21) |
| 1-f | lead.md 311행(13절 표) | O1 글을 넣었다. "3단계를 시작할 때 다시 묻는다(3절)" → "다시 물었고 답이 ADR 0030이다(3절)". "이 기한을 옮기는 것은 설계의 변경이다" → "기한을 다시 정하는 것은 설계의 변경이다(14절)". "근거는 ADR 0024다" → "처음 기한의 근거는 ADR 0024다" | 1-a, 1-e. 기한이 지나서 "이 기한을 옮기는" 일은 남지 않았다. 규칙(기한은 설계의 변경으로 정한다)은 그대로다 |
| 2 | 16장 머리(제목 아래) | 상태 문단 하나를 더했다(`> **상태: 2단계 끝에 쓴 계획.**`). 이 장은 2단계 끝(2026-11-22)에 쓴 3~7단계의 계획이다. 3~7단계는 그 뒤 끝났다(수용 체크리스트). 본문의 기한(예: "4단계 꾸러미 전")과 "잠정"은 쓸 때의 것이다. 지금의 상태는 수용 체크리스트와 결정 기록에 있다. 본문은 건드리지 않았다 | brief 목표 2. 16장 0절 7행(기준 main `27628b4`, 2026-11-22). 이 장을 처음 쓴 커밋은 `7154982`(2026-11-22)다. 본문에 "4단계 꾸러미 전"은 4번, "잠정"은 11번 나온다 |
| 3-a | 요구 PRD-9 | 원래 글 뒤에 더했다: "화면 언어는 ADR 0037이 바꿨다(소유자 지시, 2026-11-24): 화면과 `hbs.exe`가 사람에게 보이는 글은 영어와 한국어 두 벌이고 기본은 영어다(UI-14). 파일의 키와 낱말은 언어 설정과 상관없이 그대로다(ADR 0037의 A.5)". 설계 칸에 "ADR 0037"을 더했다 | ADR 0037의 머리, A.1, A.5. 요구 UI-14(265행), ACC-7.5 |
| 3-b | 설계 0장 O7 행 | 3-a와 같은 글을 더했다. "한국어 UI, 영어 키워드"는 그대로다 | 3-a와 같다 |
| 3-c | 15장 O7 권장 칸 | "(a)" 뒤에 3-a와 같은 글을 더했다. 두 벌은 "선택지 (b)의 두 언어 UI"라고 적었다 | 3-a와 같다. 15장 O7의 선택지 (b)가 "두 언어 UI"다 |
| 4-a | 설계 목차 D3 | 원래 글 뒤에 예외를 더했다. 꾸러미 S3-X(3단계의 나머지, ADR 0033)와 S47-X(정리의 코드 몫과 4~7단계, ADR 0035, 5단계 뒤 초기화는 ADR 0036)는 소유자 지시로 Codex 세션 하나가 구현했다. 그동안에도 판정과 병합은 주도 세션이 했다(ADR 0033의 결정 2, ADR 0035의 결정 3·5). 그 뒤의 꾸러미(전체 검토의 수정, AI 조작 등)는 다시 주도 세션이 띄운 Opus 5.5 에이전트가 했다 | `CLAUDE.md` 「없어진 것」 항목의 예외 문장과 같은 뜻이다. ADR 0033·0035·0036. 뒤의 꾸러미가 하위 에이전트의 것이라는 근거는 둘이다: FX-GEN, FX-ASK2, FX-HALTCLK, FX-GEN2, FX-CLI, AIC-F의 `report.md` 머리("하위 에이전트가 …"), FX·AIC 커밋의 `Co-Authored-By: Claude Opus 5.5` 줄 |
| 4-b | 설계 0장 D3 | 4-a와 같은 글 | 목차 34행: "D1~D5는 … 0장의 표와 같다" |
| 5 | `quality-rules.md` HB-11 | **고치지 않았다(멈춤).** 까닭은 아래에 있다. "device.invoke를 짓는 타입은 이 둘뿐"은 코드에서 지금도 맞다 | 아래 |
| 6-a | setup 2절 38행 | "지금 worktree는 `coord`, `g1`, `g2`다. N 차선 worktree는 꾸러미가 필요할 때 만든다" → 규칙: 조율 worktree `coord` 하나, G 차선 둘(`g<숫자>`, 따뜻하게 두고 돌려쓴다), N 차선(`n<숫자>`, 꾸러미마다 만들고 병합하면 지운다). 그때그때의 목록은 `git -C D:\hbstudio worktree list`로 본다(3절) | lead.md 6절의 차선 표. 2026-11-28 `D:\hbstudio-wt` 아래 폴더는 coord, g1, g2, n1, n2, n4, n5다. 옛 문장은 틀렸다 |
| 6-b | setup 4절 70행 | "지금 override가 걸린 곳: `D:\hbstudio`, `g1`, `g2`" → "override가 걸리는 곳: `D:\hbstudio`(10절의 준비)와 꾸러미 worktree마다(`n<숫자>`, `g<숫자>`. `ops\worktree.ps1`이 `Add`에서 걸고 `Remove`에서 푼다). `coord`에는 없다. 그때그때 걸린 곳은 `rustup override list`로 본다(3절)" | setup 7절의 `Add`·`Remove`. 2026-11-28 `rustup override list`(읽기만): `D:\hbstudio`, g1, g2, n1, n2, n4, n5. coord는 없다 |
| 6-c | setup 7절 180행 | "실제 실행은 이 문서를 쓸 때까지 한 번도 없었다" → "주도 세션은 1단계부터 꾸러미마다 `Add`, `Switch`, `Remove`를 실제로 써 왔다". "gate 자체 시험은 `-DryRun`만 본다"는 그대로다. "처음 쓸 때는" → "처음 쓰는 동작은" | 근거는 다섯이다. lead.md 3절 67행("1단계부터는 이 문서의 절차를 쓴다"). 1단계 꾸러미의 `--no-ff` 병합(예: `deafdf7` S1-T1, 2026-11-20). 이 가지의 reflog `branch: Created from 7da3cf4f`. 6-b의 override 목록. `tools\test-gate.ps1` 1149~1167행의 worktree 시험은 지금도 `-DryRun`뿐이다 |
| 8-a | 설계 목차 D5 | 원래 글 뒤에 더했다: "모서리만은 ADR 0046(`../adr/0046-square-corners.md`)이 정한다(소유자 지시, 2026-11-28): 앱이 그리는 상자의 모서리는 각지다. 상자가 아닌 점 표시와 아이콘의 획은 그대로다. 배치, 키, 상호작용, 색, 간격과 요소 높이는 D5대로 Zed를 따른다" | ADR 0046의 결정 1, 2, 5와 대체하는 기록. UI-CORNER 커밋 `6731a34`의 파일을 `git show`로 읽기만 했다. UI-CORNER 보고의 「리드에게 요청」 3 |
| 8-b | 설계 0장 D5 | 8-a와 같은 글 | 목차 34행 |

### 목표 5에서 멈춘 까닭

**지금의 동작(코드와 시험에서 확인).**

- `test_peer`가 없는 실행 드라이버(`run`)가 하나라도 있으면 아무것도 띄우지 않는다. `Pack` 오류다(`crates/hbs_cli/src/packs/testing.rs` 82~95행).
- `test_peer`가 있는 실행 드라이버는 이렇게 간다(같은 파일 176~251행).
  - `command_test::pinned_for_test`가 현재 팩의 허용 기록을 요구한다. id·판·자리·다이제스트가 맞아야 하고, 개발 폴더면 그 폴더여야 한다. 없으면 "실행 드라이버·코드 명령 적합성에는 현재 팩의 허용 기록이 필요함"이다.
  - 그 기록의 인터프리터로 실행 파일을 띄우고, `hbs_link`의 적합성 세션에 `DriverProgram::Executable`로 넘긴다.
- 시험(`hbs_cli`):
  - `tests/pack_commands/mod.rs` 175행 `bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`: 선언이 없으면 거부한다. 종료 2이고 저장소가 생기지 않는다.
  - `tests/pack_commands/external.rs` 20행 `explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance`와 133행 `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector`: 허용 기록이 필요하고, 허용한 인터프리터로 돈다.
- 계약: `conformance.md` 107~111행 「5단계 계약 34c · 허용한 실행 드라이버와 독립 메모리 상대」, `hbs_cli.md` 2067행, `hbs_bench.md` 1517행.

**고치면 뜻이 넓어지는 까닭.**

- HB-11의 읽기와 ADR 0032의 N은 두 가지를 짝지었다.
  - 적합성 세션의 `device.invoke`는 가드를 지나지 않아도 된다. 그 세션은 호스트 메모리와 터널로만 말하기 때문이다.
  - 터널을 무시할 수 있는 코드 어댑터는 그래서 받지 않는다.
- 지금은 코드 어댑터(사용자 코드)가 같은 가드 밖 세션에서 돈다. 그 코드가 실제 포트에 닿지 않게 하는 것은 이제 터널의 구조가 아니라 사람의 허용 기록이다(`pack enable`. HB-26: 팩에 샌드박스가 있다고 말하지 않는다).
- 그래서 HB-11을 지금의 동작대로 고치면, 규칙이 가드 밖 세션에 들이는 범위가 제품 드라이버·기술 파일에서 허용받은 사용자 코드까지로 넓어진다.
- 이 바뀜을 HB-11의 읽기로 받아들인 결정 기록은 찾지 못했다. ADR 목차에서 0032의 상태 칸은 N을 대체했다고 적지 않는다.
- 그래서 brief대로 고치지 않았다.

**"`device.invoke`를 짓는 타입은 이 둘뿐"은 지금도 맞다.** 호스트 쪽에서 `device.invoke`를 짓는 곳은 `hbs_link` 안의 둘뿐이다.

- `src/session.rs`의 `encode_call`. 부르는 곳은 `prepare(CheckedCall)`과 `prepare_recovery`다. `prepare_recovery`는 `hbs_engine` `src/guard.rs`의 `RecoverySession::with_confirmation`이 빌려 준 `CheckedCall`의 부분을 쓴다(연결 없이 안전 상태로 갈 때의 확인 읽기).
- `src/conformance/runner/calls.rs` 63~71행의 `TunnelCall`. 비공개이고, `src/conformance.rs` 1~9행의 `compile_fail` 문서 시험이 지킨다.

나머지 자리도 확인했다.

- 코드 명령의 콜백(`hbs_wire::command::Invoke`)은 `src/command/bind.rs`에서 `hbs_engine::command::Callback::Invoke`가 되어 가드로 간다.
- `hbs_driver_std/src/action.rs` 250행은 드라이버 안에서 저장된 안전 계획의 항목을 자기 준비 길로 돌리려고 `device::Invoke` 값을 짓는다. 호스트가 짓는 호출이 아니다.
- 그 밖의 제품 소스(`crates/*/src`)에는 `device::Invoke`를 짓는 곳이 없다. 짓는 것은 시험 코드뿐이다.
- 다만 이것을 gate가 지키지는 않는다(범위 밖 2).

### 기준 2: 목표 7로 고친 것

| # | 자리 | 전 → 후 | 근거 |
|---|---|---|---|
| 7-1 | 요구 PRD-10 | D3과 같은 결정의 요구 행이다. 뒤에 더했다: "예외는 소유자 지시로 Codex 세션 하나가 구현한 꾸러미 S3-X와 S47-X다(ADR 0033, ADR 0035. 설계 0장 D3의 예외)" | 4-a |
| 7-2 | lead.md 3절 4번 | "완성의 절은 2단계 앞에 쓴다" → "썼다(참고서 12절)" | `zed-reference.md` 1760행 「12. 완성 기준」, 설계 12장 78행 |
| 7-3 | lead.md 3절 68행 | "0단계를 닫는다" → "닫았다(2026-11-19)" | ACC-0.1~0.5의 상태 칸(모두 2026-11-19). 요구 471행 |
| 7-4 | lead.md 6절 150행 | "실제 실행은 주도 세션의 첫 사용이 처음이다" → "1단계부터 주도 세션이 꾸러미마다 해 왔다" | 6-c |
| 7-5 | lead.md 12절, 읽기 전용 탐침의 "때" | "3단계 끝" → "장비가 생긴 뒤, 4단계의 실장비 도달 전(처음에는 3단계 끝이었다. ADR 0030의 결정 6)" | ADR 0030의 결정 6. 설계 12장 18행과 ACC-3.15의 같은 글 |
| 7-6 | lead.md 16절 393행 | "지금 worktree는 `coord`, `g1`, `g2`다. …" → 6-a와 같은 규칙과 목록 명령(2절) | 6-a |
| 7-7 | setup 5절 106행 | 날짜 붙은 옛 관측은 두었다. 뒤에 더했다: "그 뒤 새 hook이 설치되었고, 2026-11-28에 설치본은 원본과 같았다(파일 해시로 견줌)" | `D:\hbstudio\.git\hooks\pre-commit`과 `ops\hooks\pre-commit`의 SHA-256이 같았다(읽기만) |
| 7-8 | setup 8절 194행 | "태그 …는 `legacy\`를 지운 뒤 옛 자료의 원천이 된다" → "태그 …가 옛 자료의 원천이다. `legacy\`는 7단계에 지웠다(S7-L)" | 트리에 `legacy\`가 없다. 마지막으로 그 폴더를 건드린 커밋은 `9ef49e2`(S47-X: S7-L, 2026-11-24)다. ACC-7.1 |

### 기준 2: 범위 밖에서 찾은 것(고치지 않음)

1. **`docs/adr/README.md`.**
   - 91행 O1이 "4단계의 꾸러미를 자르기 전까지 받는다"로 남아 있다.
   - 44행 "`legacy\`는 7단계에서 지운다"가 앞날 문장이다(7-8과 같은 꼴).
2. **HB-11의 확인 칸.**
   - 칸에는 "invoke 길을 `hbs_link`에 가두는 훑기(주도 세션, 호스팅 구현의 병합 때)"라고 적혀 있지만, 그런 규칙은 없다.
   - `tools/policy/layers.json`의 규칙은 pure, spawn, ffi, device, knowledge-files-digest, knowledge, control-mcp, machine-store-app, no-window-control, twins-no-descriptor-parsing, end-recorded-cli-only뿐이다. `tools/`의 스크립트에도 그 훑기가 없다.
   - 같은 일이 할 일로 남아 있는 곳: 설계 16장 461행, `hbs_cli.md` 656행.
3. **설계 12장 216행.** 4단계 N의 "소유자의 전원 장치와 릴레이 보드의 기술 파일"은 하지 않은 S4-N4의 계획 글이다. 12장 36행의 O1이 이제 그 사실을 말하므로 계획으로 두었다.
4. **일반 방식의 글.** 설계 12장 「일하는 방식(D3)」 7~8행과 lead.md 7절 표에 "구현 에이전트 Opus 5.5"가 있다. 예외는 D3과 lead.md 1절 9번이 적으므로 두었다.
5. **lead.md의 다른 "때" 칸.** 12절의 동작 탐침 "첫 무장 전(4단계)", 실장비 확인표 "7단계", 11절의 "공개 안정 선언은 … 실장비 검증 뒤다(7단계)". 단계는 장비 없이 지났고 ACC-4.4, ACC-7.3은 남았다.
6. **DOC-TIDY가 남긴 날짜 붙은 앞날 문장**(ACC-2.1, ACC-2.4, ACC-2.7). 이 brief의 목표에 없어서 두었다.

## 설계 결정과 이유

- **결정의 원래 글은 지우지 않았다.** PRD-9, O7(0장·15장), D3(목차·0장), PRD-10, D5(목차·0장)에서 원래 글은 그대로 두고, 무엇이 바꿨는지를 뒤에 붙였다.
- **O7과 PRD-9에 ADR 0037의 A.5를 함께 적었다.** 원래 글의 "영어 키워드"가 지금도 맞는지 답하기 위해서다.
- **D3의 예외는 꾸러미 이름(S3-X, S47-X)으로 적었다.** 그 기간에도 Opus 에이전트의 꾸러미가 있었다: `pkg/S7-T`, `pkg/S7-STOP2`, 설명서 커밋에 Claude 귀속 줄이 있다. `CLAUDE.md`도 꾸러미 이름으로 적는다.
- **D3에는 "설계"를 넣지 않고 "판정과 병합"만 적었다.** 4~7단계에서는 Codex 세션이 단계 계획과 계약을 먼저 썼다(ADR 0035의 결정 3).
- **D5에는 ADR 0046의 결정 5를 옮겼다**(모서리뿐이고 나머지는 Zed를 따른다).
- **16장은 상태 문단 하나만 더했다.** 0장·목차와 같은 `> **상태: …**` 꼴이고, 본문의 잠정 표현과 기한은 쓸 때의 기록으로 두었다.
- **worktree와 override는 그때의 목록 대신 규칙과 목록 명령을 적었다.** 사용자 경로와 이름은 쓰지 않았다.
- **확인은 읽기만 했다.** `git worktree`는 쓰지 않았다(AGENTS 7절). 폴더 목록, `rustup override list`, 파일 해시로 확인했다.
- **링크 확인.** 바뀐 8개 파일의 상대 링크는 모두 풀린다. 예외는 `../adr/0046-square-corners.md`(설계 목차와 설계 0장의 D5) 하나로, 이 꾸러미의 기준(`7da3cf4`)에는 없다. UI-CORNER가 넣는 중이다(brief 목표 8대로 적는다).

## gate 출력

커밋 `81e0a60`의 내용 그대로인 작업 트리에서 돌린 핵심 gate다. gate 뒤에는 커밋만 했다.

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\DOC-TIDY2\scope.txt base=7da3cf4f284bbc27bfc5a01eedee3f5c3d9bba63; 8 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 8 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 842 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1539 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3298 files (3286 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 862 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 8 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약과 다른 점: 없다. 결정, 계약, 설계의 뜻은 바꾸지 않았다.
- 남은 것: 목표 5(HB-11), 그리고 「범위 밖에서 찾은 것」의 1~6이다.
- 병합 순서: D5의 ADR 0046 링크는 UI-CORNER가 main에 들어간 뒤에 풀린다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **HB-11을 정해 주세요.** 허용 기록과 `test_peer`가 있는 코드 어댑터를 가드 밖 적합성 세션에서 띄우는 지금의 동작을 HB-11의 읽기로 받아들일지는, 안전 규칙의 뜻을 넓히는 판단입니다. ADR 0032 N을 이을 결정 기록이 필요할 수 있습니다. 받아들이면 고칠 곳은 HB-11의 마지막 문장 하나입니다.
2. **HB-11 확인 칸의 훑기.** "invoke 길을 `hbs_link`에 가두는 훑기"가 gate에 없습니다(범위 밖 2). 칸을 고칠지, 도구 일로 남길지 정해 주세요.
3. **`docs/adr/README.md`.** 91행(O1)과 44행(`legacy\`)이 같은 꼴로 낡았습니다(범위 밖 1).
4. **lead.md 11·12절의 다른 "때" 칸**(범위 밖 5)을 7-5처럼 맞출지 정해 주세요.
5. **병합 순서.** UI-CORNER보다 먼저 병합하면 D5의 ADR 0046 링크가 잠시 끊깁니다.
6. 이 보고를 `D:\hbstudio-wt\coord\packages\DOC-TIDY2\report.md`로 옮겨 주세요. 하위 에이전트는 보고 파일 쓰기가 막혀 있습니다.

REPORT DOC-TIDY2 81e0a60cf8a12b27e3bed50b308c93686c6baf26 gate=PASS
