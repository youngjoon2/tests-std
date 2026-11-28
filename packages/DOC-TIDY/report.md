# DOC-TIDY 보고
- rev: 18 | package: DOC-TIDY | status: done
- branch: pkg/DOC-TIDY | commit: b21c6f853ade555ef56b81191b1c2d8df39f3fb9 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

글만 고쳤다. 6개 파일, 커밋 하나(`b21c6f8`). 결정 기록(`docs/adr/`)은 건드리지 않았다.

- `docs/spec/requirements.md`:
  - 0장의 O1
  - 1.6 HBT-1, 1.15 QLT-3
  - 2장의 "옛 CSV 가져오기" 행
  - 3장의 "실행" 행과 "그 밖" 행, 새 행 "AI 조작"
  - 4장 머리의 "기록 정리" 문장, ACC-6.6의 상태, 4장 끝의 ACC-0.4 문단
- `docs/architecture/quality-rules.md`: 머리의 DR 범위, ST-4, ER-7, TS-7의 확인 칸.
- `docs/architecture/overview.md`: 2장의 크레이트 문장, DR-6의 확인 칸.
- `docs/design/README.md`: 16장 행의 설명, O1.
- `docs/design/00-conclusion-and-decisions.md`: 상태 줄, O1 글머리, O1 표의 행, D2.
- `docs/process/setup.md`: 9절의 O1 행, 벤더 DLL 행.

O1 문장은 네 곳(요구 0장, 설계 목차, 설계 0장, setup 9절)에 같은 글로 넣었다.

> O1: 타입 집합은 기본 다섯(supply, relay, debugger, console, can)으로 간다. 소유자의 장비 목록(모델과 연결 방식)은 아직 받지 않았다. 그 기한이던 "4단계의 꾸러미를 자르기 전"(ADR 0030의 결정 7)은 지났다: 3단계는 장비 없이 가상 환경으로 검증했고(ADR 0030), 4~7단계도 장비와 장비 목록 없이 끝났다. 목록이 필요한 4단계 꾸러미 둘(소유자 장비의 기술 파일 S4-N4, VISA 대비책 S4-N5)은 하지 않았다(ADR 0035의 결정 7). 실장비 확인(ACC-4.3, ACC-4.4, ACC-5.2, ACC-7.3)은 목록과 장비가 생긴 뒤의 소유자 몫이다(수용 체크리스트).

setup 9절에서는 두 꾸러미의 괄호 설명을 줄였고, 끝에 "처음 기한은 ADR 0024가 정했다"를 남겼다. 원래 행이 ADR 0024를 근거로 들었기 때문이다.

## 수용 기준별 근거

### 기준 1: 목표 1~4를 고친 자리와 근거

| # | 자리 | 전 → 후 | 근거 |
|---|---|---|---|
| 1-a | requirements.md 3장 "그 밖" 행 | "CSV 가져오기"를 뺀 것으로 적었다. 이제 "옛 CSV 형식을 편집·저장·실행의 형식으로 쓰는 것"만 뺀 것이다. 보기·변환·가져오기·내보내기는 ADR 0038이 들였고(UI-16), 옛 명령은 팩이 선언한 대응표로만 풀린다고 적었다 | ADR 0038의 결정 2·5와 「결과」(13장의 "CSV 가져오기" 제외를 바꾼다). 설계 13장 27행의 같은 글 |
| 1-b | requirements.md 3장 "실행" 행 | 괄호를 더했다: "(에이전트가 시작하는 실행은 ADR 0045가 넣었다: 사람과 같은 길이고 무장 확인은 사람이다. AST-10~AST-18)" | ADR 0045의 「결과」(13장의 제외에서 지움). 설계 13장 21행의 같은 괄호. AIC-C `9313054`는 이 행에서 그 낱말만 지우고 괄호를 넣지 않았다 |
| 2 | quality-rules.md 머리(3행) | "DR-1~DR-7" → "DR-1~DR-8" | overview.md 3장의 표에 DR-1~DR-8이 있다(여덟 행). 설계 11장 의존 규칙 1~8, AGENTS 5절의 1~8과 같다 |
| 3-a | requirements.md 0장 O1(10행) | "4단계의 꾸러미를 자르기 전까지 받는다" → 위의 O1 글 | 주도 세션의 판단(brief 목표 3). ADR 0035의 결정 7. S4-N4·S4-N5 커밋 0건(`git log`). 단계 끝 커밋: 4단계 `30399e8`, 5단계 `26af609`, 6단계 `4863b65`, 7단계 `fe3a27d`. ACC-4.3·4.4·5.2·7.3의 상태 칸. `owner-checks.md` 2절과 3절의 "O1 장비 목록" |
| 3-b | design/README.md 46행 O1 | 3-a와 같다 | 3-a와 같다 |
| 3-c | design/00 7행 O1 글머리 | 3-a와 같다 | 3-a와 같다 |
| 3-d | design/00 12행 O1 표의 행 | "2단계 계약이 병합되기 전까지 바꿀 수 있다" → "있었다". 장비 목록의 기한은 지났고 4~7단계는 목록 없이 끝났다고 적었다(ADR 0035의 결정 7). "목록이 오면 그 장비의 드라이버부터 만든다"로 뜻은 남겼다 | 3-a. ACC-2.2(다섯 타입 적재, 2026-11-22). 설계 12장 36행의 같은 과거형 |
| 3-e | setup.md 9절 O1 행 | 3-a와 같다. ADR 0024는 "처음 기한"으로 남겼다 | 3-a와 같다 |
| 3-f | requirements.md 4장 끝 ACC-0.4 문단 | "0단계는 … 닫는다. 장비 목록은 4단계의 꾸러미를 자르기 전까지 받는다" → "닫았다. 장비 목록의 기한은 '4단계의 꾸러미를 자르기 전'이었고(…) 지났다. 목록은 아직 받지 않았고 4~7단계는 그것 없이 끝났다(0장의 O1)" | 3-a. ACC-0.1~0.5 닫힘(2026-11-19) |
| 4 | design/README.md 27행 16장의 설명 | "4~7단계는 잠정이다" → "4~7단계는 이 장을 쓸 때 잠정이었다(ADR 0026 결정 4). 4~7단계는 그 뒤 끝났다(수용 체크리스트)" | ADR 0026 결정 4. requirements.md 4장의 ACC-4.x~7.x 상태. 단계 끝 커밋은 3-a에 있다 |

### 기준 2: 목표 5로 고친 것

| # | 자리 | 전 → 후 | 근거 |
|---|---|---|---|
| 5-1 | requirements.md 3장, 새 행 "AI 조작" | 설계 13장 22행 "AI 조작의 첫 걸음에 두지 않은 것"을 같은 글로 옮겼다 | 3장 머리가 "설계 13장의 목록이다"라고 적는다. ADR 0045의 「결과」: "requirements.md에 … 3장이 바뀐다". AIC-C `9313054`는 13장에만 이 줄을 넣었다 |
| 5-2 | requirements.md 2장 "옛 CSV 가져오기" 행 | "없음. 옛 명령 이름에는 정의가 없어서 … \| 3장" → "CSV 형식의 보기·변환·가져오기·내보내기 … 옛 명령은 팩이 선언한 대응표로만 풀리고, 대응이 없으면 원문과 `풀리지 않음`이다(ADR 0038) \| UI-16" | ADR 0038의 결정 2·5·6, UI-16, ACC-7.7 |
| 5-3 | requirements.md HBT-1 | "옛 CSV와의 호환은 요구가 아니다(D2)" → "실행 형식으로서는 요구가 아니다(D2). 옛 CSV 형식은 보기·변환·가져오기·내보내기의 형식이다(UI-16, ADR 0038)" | ADR 0038의 「결과」: "D2의 '…요구가 아니다'는 실행 형식으로서의 호환만 가리킨다" |
| 5-4 | design/00 D2 행 | 설계 목차의 D2와 같은 글로 맞췄다("실행 형식으로서는", "옛 CSV 형식은 보기·변환·가져오기·내보내기의 형식이다(ADR 0038, 2026-11-24 소유자 지시)") | 목차 34행: "D1~D5는 … 0장의 표와 같다". 목차 39행의 D2가 이미 이 글이다. ADR 0038의 「결과」 |
| 5-5 | requirements.md QLT-3 | "의존 규칙 일곱 가지" → "여덟 가지(DR-1~DR-8)" | 2와 같다 |
| 5-6 | requirements.md 4장 머리 | "'기록 정리'(EXE-7)는 5단계에 만든다" → "만들었다(`hbs_run_store.md`의 「5단계 · 기록 정리」, 설명서의 「기록 삭제」)" | `hbs_run_store.md` 295행의 절. 설명서 「기록 삭제」. S5-C2 `6da86a5` |
| 5-7 | requirements.md ACC-6.6 상태 | "미확인" → "소유자 확인 필요(6단계 확인표를 냄)" | BOARD 첫 줄의 6단계 끝("6.6 화면은 소유자 확인 필요: 확인표 `packages\S47-X\check-6.md`"). `check-6.md` 머리("6단계 화면 확인표 (ACC-6.6…)"). `owner-checks.md` 3절. 같은 꼴인 ACC-4.5·5.6도 "소유자 확인 필요"다 |
| 5-8 | design/00 5행 상태 줄 | "구현이 따를 설계" → "구현이 따르는 설계" | 설계 목차 3행의 상태 줄. 구현이 끝났다(3-a의 커밋) |
| 5-9 | quality-rules.md ST-4 | "7단계 S7-N-LANG에서 구현한다" → "7단계 S7-N-LANG이 구현했다(main `3c3d81c`)" | 커밋 `3c3d81c`(S7-N-LANG). `hbs_cli.md` 「사람용 출력 언어」. ACC-7.5 |
| 5-10 | quality-rules.md ER-7 | "둘째 원인을 오류에 싣는지는 계약 27이 정한다" → "2단계부터는 계약 27이 둘째 원인을 오류에 싣는다: 오류의 `leftover`가 남은 임시 파일의 경로와 지우기가 실패한 원인을 갖는다(`hbs_workspace.md` 3.7절 5번, `ux.md` 4.7절)" | `hbs_workspace.md` 3.7절 5번. `hbs_cli.md` 982행("계약 27이 둘째 원인을 싣기로 정했다(`leftover`)"). `ux.md` 837행 |
| 5-11 | quality-rules.md TS-7 확인 칸 | "gate(`api` 규칙, 기술 파일 계약의 행이 병합될 때)" → "gate(`api` 규칙 `twins-no-descriptor-parsing`, 3단계 끝 main `b9fdab0`부터)" | `tools/policy/layers.json` 364행의 규칙. `git log -S`로 그 규칙을 넣은 커밋이 `b9fdab0`(주도 세션의 병합 몫, 2026-11-23)임을 확인했다 |
| 5-12 | overview.md DR-6 확인 칸 | "`api` 규칙이 본다(S3-C0이 규칙을 둔다)" → "`api` 규칙 `twins-no-descriptor-parsing`이 본다(3단계 끝에 주도 세션이 두었다, main `b9fdab0`)" | 5-11과 같다. 규칙을 둔 것은 S3-C0가 아니다 |
| 5-13 | overview.md 2장 표 아래 문장 | "나머지는 단계마다 계약과 함께 들어온다" → "(51개). 위 표의 크레이트는 모두 들어왔다. 크레이트는 단계마다 계약과 함께 들어왔고, 7단계 뒤의 `hbs_control_mcp`도 계약 59와 함께 들어왔다" | 뿌리 `Cargo.toml`의 members는 51개다. 개요 2장과 설계 11장의 크레이트가 모두 그 안에 있다(grep으로 대조) |
| 5-14 | setup.md 9절 벤더 DLL 행 | "3단계 끝의 읽기 전용 탐침에서 소유자가 확인한다" → "장비가 생긴 뒤 소유자가 확인한다: 읽기 전용 탐침(ACC-3.15)과 디버거 드라이버의 실장비 몫(ACC-5.2). 3단계 끝에 하려던 탐침은 장비가 생길 때까지 미뤘다(ADR 0030의 결정 6)" | ADR 0030의 결정 6. ACC-3.15, ACC-5.2의 상태 칸 |

### 기준 2: 범위 밖에서 찾은 것(고치지 않음)

1. **같은 O1 문장(기한이 지남)이 범위 밖에도 있다.**
   - `docs/design/12-migration.md` 36행
   - `docs/design/15-owner-decisions.md` 7행과 12행
   - `docs/process/lead.md` 70·71·311행: "3단계를 시작할 때 다시 묻는다" 포함
   - `docs/adr/README.md` 91행: ADR 목차다. 이 꾸러미는 `docs/adr/`를 고치지 않는다
2. **`docs/design/16-stages-3-to-7.md`의 잠정 표현과 기한.**
   - 잠정 표현: 9행 "4~7단계는 잠정이다", 1483·1816·1838·2178행
   - "4단계 꾸러미 전" 기한 행: 33, 95, 582, 711, 1009, 1040, 1415, 2070, 2164, 2179행
   - 2단계 끝에 쓴 계획 문서라서 그 시점의 기록으로 둘지, 맞출지는 주도 세션이 정할 일이다.
3. **화면 언어(범위 안의 파일이지만 결정의 글이라 고치지 않음).**
   - `requirements.md` PRD-9는 "UI는 한국어 … (O7)"이다. 설계 0장 O7 행은 "한국어 UI, 영어 키워드", 15장 O7은 권장 (a)다.
   - 이 셋은 UI-14와 ADR 0037(두 언어, 기본 영어)과 어긋난다. ADR 0037은 O7이나 PRD-9를 바꾼다고 적지 않는다.
4. **D3(범위 안의 파일이지만 결정의 글이라 고치지 않음).** 설계 목차와 0장의 D3은 "Claude 세션 하나 … Opus 5.5 에이전트가 한다"이다. 3~7단계는 Codex 세션이 했다(ADR 0033, 0035). 두 ADR은 D3을 바꾼다고 적지 않는다.
5. **`quality-rules.md` HB-11(안전 규칙의 읽기라 고치지 않음).**
   - 지금 글: "터널을 무시할 수 있는 코드 어댑터 팩은 3단계 `hbs pack test`가 받지 않는다".
   - `hbs_cli.md` 2067행은 그 거부가 바뀌었다고 적는다(선언한 `test_peer`로 시험, FX-DOC3이 코드로 확인).
   - HB-11의 "device.invoke를 짓는 타입은 이 둘뿐"이 그대로 맞는지는 확인하지 않았다.
6. **`setup.md`(확인하지 못해 고치지 않음).**
   - 7절 180행: "`Add`, `Switch`, `Remove`의 실제 실행은 이 문서를 쓸 때까지 한 번도 없었다". 낡았을 가능성이 크지만 `git worktree`를 쓰지 않는 규칙 때문에 확인하지 못했다.
   - 2절 38행의 "지금 worktree는 coord, g1, g2다"와 4절 70행의 override 목록도 n 차선이 있는 동안은 맞지 않는다.
7. **날짜가 붙은 상태 칸 안의 앞날 문장(그날의 사실이라 두었다).**
   - ACC-2.1의 "release 측정은 7단계 성능 예제"
   - ACC-2.4의 "벤더 고유 동작의 검사는 3단계다 … 지금은 …"
   - ACC-2.7의 "앱 수준의 레지스트리 시나리오는 3단계다"
   - ACC-2.4의 "지금은"이 3단계 뒤에도 맞는지는 확인하지 않았다.
8. **확인하고 그대로 둔 것.**
   - ACC-3.15와 4장 끝 소유자 확인 지점의 "4단계의 실장비 도달 전": ACC-4.4(첫 무장 실행)가 남았으므로 차례로서 맞다.
   - ACC-3.15의 TRACE32 "소유자에게 묻는 중": `owner-checks.md` 3절에 "OD-8 TRACE32 시점"이 남은 소유자 몫으로 있다.

## 설계 결정과 이유

- **O1 문장을 네 곳에 같은 글로 넣었다.** 같은 결정을 같은 말로 적어야 다음 정리 때 grep 하나로 찾아 함께 고칠 수 있다.
- **결정의 뜻은 그대로 두었다.** 타입 집합은 기본 다섯이고, "목록이 오면 그 장비의 드라이버부터 만든다"도 그대로다. 바꾼 것은 기한과 상태의 사실뿐이다.
- **새 기한을 지어내지 않았다.** 목록을 언제까지 받는다는 새 기한이 없으므로, 지난 사실과 소유자 몫만 적었다.
- **3장에 "AI 조작" 행을 더했다(5-1).** 3장은 13장의 목록이라고 스스로 적고, ADR 0045의 「결과」가 3장이 바뀐다고 적는다. 글은 13장 22행을 그대로 옮겼다.
- **D2와 HBT-1은 고쳤고, O7·PRD-9와 D3은 고치지 않았다.** D2와 HBT-1은 ADR 0038의 「결과」가 D2의 읽기를 명시하고, 설계 목차가 이미 그 글이다. O7·PRD-9와 D3은 결정 기록이 그 글을 바꾼다고 적지 않아서, 고치면 결정을 다시 쓰는 셈이 된다.
- **조율 가지의 경로를 문서 글에 넣지 않았다.** ACC-6.6의 근거(BOARD, `check-6.md`)는 조율 가지에만 있다. 그래서 상태 칸에는 "6단계 확인표를 냄"만 적고 경로는 이 보고에 남겼다.
- **링크.**
  - 새로 넣은 상대 링크(ADR 0035·0038·0045·0030·0024, `hbs_run_store.md`, `hbs_workspace.md`)와 앵커 `#4-수용-체크리스트`, `#0-읽는-법`의 대상이 있는 것을 확인했다.
  - 여섯 파일의 모든 상대 경로 링크가 풀리는 것도 확인했다(셸 한 번, 파일은 남기지 않았다).

## gate 출력

커밋 `b21c6f8`의 트리에서 다시 돌린 핵심 gate의 `[gate]` 줄이다. 앞선 실행도 PASS였다.

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\DOC-TIDY\scope.txt base=ffaca1bd35ccc8e453ceef2cfd6f120c524f801d; 6 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 6 changed path(s) authorized (committed since base, index, working tree, untracked)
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
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_view_settings (docs/architecture/quality-rules.md), hbs_workspace (docs/architecture/quality-rules.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1151 file(s) from 21 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 331 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate를 돌린 뒤 고친 것은 없다. 작업 트리는 깨끗하다.
- `quality-rules.md`를 읽는 시험(`hbs_workspace` contract27, `hbs_view_settings` surface)이 골라져 통과했다. 그 시험들은 2장의 번호 행과 키 표만 보고, ST-4와 ER-7의 수정은 그 표 밖이다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점.** 없다. 결정, 계약, 설계의 뜻은 바꾸지 않았다.
- **남은 것.** 위 「범위 밖에서 찾은 것」의 1~7이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 범위 밖 1(12·15장, lead.md, ADR 목차의 O1 문장)과 2(16장의 잠정 표현과 기한)를 맞출지 정해 주세요. 같은 O1 글을 쓰면 됩니다.
2. 범위 안이지만 고치지 않은 결정의 글을 판단해 주세요.
   - PRD-9와 O7(화면 언어, ADR 0037)
   - D3(Codex 세션, ADR 0033·0035)
3. HB-11의 "3단계 `hbs pack test`가 받지 않는다"를 지금 판(`test_peer`)에 맞출지 판단해 주세요. 안전 규칙의 읽기라서 고치지 않았습니다.
4. 고친 것 가운데 결정의 글에 닿는 것은 5-1(3장의 새 행), 5-3(HBT-1), 5-4(0장 D2)입니다. 받아들이지 않으면 그 셋만 되돌리면 됩니다.
5. 이 보고를 `D:\hbstudio-wt\coord\packages\DOC-TIDY\report.md`로 옮겨 주세요. 에이전트에게 보고 파일 쓰기가 막혀 있습니다.

REPORT DOC-TIDY b21c6f853ade555ef56b81191b1c2d8df39f3fb9 gate=PASS
