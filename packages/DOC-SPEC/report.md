# DOC-SPEC 보고
- rev: 18 | package: DOC-SPEC | status: done
- branch: pkg/DOC-SPEC | commit: b713261346dd08e4ef8e36a06a62831c0f5e9741 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 `D:\hbstudio-wt\coord\packages\DOC-SPEC\report.md`를 쓰는 것을 막았다. 보고 전문을 여기에 둔다.)

## 변경 요약

- `docs/spec/functional-spec.md`를 새로 썼다(1,783줄). 머리에 "main `20eff48` 기준"을 한 줄로 둔다.
- **0절 읽는 법:** 칸의 뜻, ID 규칙, 검증 칸의 낱말, 코드 지도 링크의 예외.
- **1절 기능 목록:** 요구 1장의 영역 열다섯을 그대로 쓰고 기능은 132개다(PRD 2, TYP 12, PCK 10, CMD 3, DUT 10, HBT 9, ENG 15, SIM 6, EDT 14, CHK 6, EXE 9, DEB 8, AST 14, UI 10, QLT 4).
  - 기능마다 `#### FS-<영역>-<번호>` 머리(바뀌지 않는 앵커)가 있다.
  - 그 아래 칸은 한 줄 기능, 입구, 규칙과 한계, 검증, 근거, 크레이트다.
- **2절 요구와 다른 점:** D1~D5.
- **3절 참조 표:**
  - 3.1 명령줄: 행 열넷. 인자, 하는 일, 종료 코드, 규범 절, 구현 파일, 기능 ID.
  - 3.2 파일 형식: 열아홉 형식. 이름 꼴, 규범, 예 파일, 크레이트.
  - 3.3 설정: 행 1~11 전부.
  - 3.4 화면: 서른 행. 패널, 문서 탭의 하위 보기, 겹침 층, 둘째 창.
  - 3.5 상태 낱말: 링크만 둔다.
- **4절 없는 것과 한계:**
  - 4.1 일부러 뺀 것: 요구 3장을 한 줄씩.
  - 4.2 지금 판의 한계: 설명서의 장을 기능별로 묶고 확인한 자리를 적었다.
  - 4.3 실장비와 실제 AI 에이전트로 확인하지 않은 것.
  - 4.4 소유자가 눈으로 확인할 것.
  - 4.5 기능이 아닌 수용 항목.
- **5절 수용 항목에서 기능으로:** 90행.
- 크레이트 이름 51개는 참조 링크로 `../architecture/code-map/{pure,io,app}.md#hbs_xxx`에 건다. 어느 파일로 가는지는 DOC-MAP1~3의 범위대로다.

## 수용 기준별 근거

1. **파일과 절:** 파일이 있다. 목표 1·2는 1절, 목표 3은 3절, 목표 4는 4절이다. 목표 2의 칸 설명은 0절의 표에 있다.
2. **기능의 칸:** 기능 132개 모두 여섯 칸(제목 줄, 입구, 규칙과 한계, 검증, 근거, 크레이트)이 있다.
   - 검증 칸은 ACC ID와 4장의 상태 글이거나, "수용 항목 없음"과 시험 파일이다.
   - 수용 항목이 없는 기능은 32개이고, 모두 시험 파일을 하나 이상 적었다.
3. **수용 항목 전부 등장:** 스크립트로 `requirements.md` 4장 표의 `| ACC-x.y |` 행을 모았다(90개, ACC-0.1~ACC-7.16).
   - 이 문서의 기능별 "검증" 줄과 4.3~4.5절에서 찾았고 빠진 것은 0이다. 그 결과가 5절 표다.
   - ACC-0.4와 ACC-0.5는 4.5절에, ACC-7.3과 ACC-7.4는 4.3절에만 있다.
4. **명령줄 표와 설정 표:**
   - 명령줄은 다음과 견줬다: `crates/hbs_cli/src/main.rs`의 `help`(12줄: 머리 둘과 `usage_line`이 주는 사용법 줄 열), `command.rs`의 `parse_args` 첫 낱말 갈래, `command/stage_args.rs`의 `pack`(`test`, `enable`, `list`). 명령 열하나가 모두 있고 행은 열넷이다.
   - 구현 파일은 열어서 확인했다: `pack list`와 `enable`은 `packs/trust.rs`, `test`는 `packs/testing.rs`, `safe`는 `bench/recovery.rs`, `probe`는 `bench/mod.rs`.
   - 설정은 `quality-rules.md` 2장의 행 1~11과 키 표를 다음과 견줬다: `crates/hbs_workspace/src/settings.rs`의 `SETTING_KEYS`(10개), `UI_FONT_DEFAULT`, `CONTENT_FONT_DEFAULT`, `THEME_MODE_DEFAULT`, `FONT_PX_MIN`/`FONT_PX_MAX`. 빠진 행은 없다.
5. **경로, 식별자, 링크:** 스크래치 파이썬 스크립트로 확인했다.
   - **링크 668개(인라인과 참조 정의):** 대상 파일이 있고, 앵커가 GitHub 머리 규칙으로 계산한 그 파일의 앵커에 있다.
     - 예외는 아직 없는 코드 지도 파일 넷이다: `code-map/README.md`, `pure.md`, `io.md`, `app.md`(0절의 링크 넷과 크레이트 참조 정의 51).
   - **코드 스팬 696개:** 추적 파일의 경로나 폴더로 있거나, 그 철자가 다른 추적 파일에 그대로 있다. 그렇지 않은 것은 아래뿐이다.
     - 커밋 해시 둘.
     - 이 문서가 정한 이름 꼴 `*.vectors`, `FS-<영역>-<번호>`.
     - 3.1절의 `crates/hbs_cli/src/`에서 본 파일 이름 넷(`bench_check.rs`, `engine_output.rs`, `fmt.rs`, `probe_report.rs`). 모두 있다.
     - 사용법 줄 조각을 이은 명령 예(`tools/gate.ps1 -Mode core|full` 등).
     - 아직 없는 `pure.md`.
     - 실행 파일 이름은 `[[bin]]` 이름과 견줬다.
   - **금지 낱말과 private 경로:** `names.json`의 금지 낱말 14개와 gate의 private 경로 정규식 둘에 걸린 것은 0건이다. 표의 칸 수가 어긋난 행도 없다.
6. **요구, 설명서, 코드가 다른 곳:** 문서 2절과 아래 "리드에게 요청"에 적었다.
7. **gate:** 핵심 gate PASS(아래).

## 설계 결정과 이유

- **기능의 꼴:** 기능마다 ID만 든 `####` 머리와 굵은 칸 이름의 목록으로 썼다. 일곱 칸 표는 칸이 길어 읽기 어렵다. 머리가 ID뿐이라 앵커(`#fs-eng-5`)가 바뀌지 않고, 3.4절과 5절이 그 앵커로 간다.
- **절 번호:** 수용 기준 3이 "4절의 목록"이라고 부르므로 없는 것과 한계를 4절에 두었다. 2절은 판단 2가 말한 "요구와 다른 점"이다.
- **영역:** 새 영역은 없다. 명령줄 공통은 ENG, 화면 언어는 UI, CSV 형식과 타이핑 없는 작성은 EDT, AI 조작은 AST에 넣었다.
- **구현 확인:** 철자(명령 id, 상수, 낱말, 타입)를 `crates/*/src`에서 찾고 그 파일을 열어 확인했다.
  - 확인하지 못한 문장은 지웠다: 탐색 패널에 파일 조작이 없다는 것, 찾기의 범위, 팔레트의 조합 중 검색.
  - 4.2절 "확인한 자리" 칸에는 코드에서 본 것만 파일을 적었다. 나머지 칸은 "설명서"다.
- **5절 색인:** 1절의 검증 줄과 4절에서 스크립트로 모았다. 1절을 고치면 5절도 같이 고쳐야 한다.
- **크레이트 링크:** 같은 링크가 수백 번 나와 파일 끝의 참조 정의로 모았다.

## gate 출력

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n8 scope=D:\hbstudio-wt\coord\packages\DOC-SPEC\scope.txt base=20eff4853b89b09e859867a6f6a6d360df6ab875; 1 changed path(s)
[gate] policy from D:\hbstudio-wt\n8\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 1 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 843 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3303 files (3291 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 863 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 1 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **코드 지도 링크:** 코드 지도 네 파일로 가는 링크는 DOC-MAP1~3과 DOC-HAND가 병합되기 전까지 깨져 있다. 크레이트 앵커는 공통 판단의 꼴(`## hbs_xxx` → `#hbs_xxx`)을 가정했다. 병합 뒤에 링크 검사를 다시 돌릴 것.
- **설명서의 한계 장:** 「지금 판의 한계」 항목은 모두 4.2절에 옮겼다. 코드로 하나씩 재현하지는 않았고, 코드에서 본 것만 파일을 적었다.
- **화면:** 화면을 띄우거나 읽지 않았다(AGENTS.md 4절).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **요구와 코드가 다른 곳.** 문서 2절과 같고, 어느 쪽도 고치지 않았다.
   - **D1** requirements ENG-1이 명령줄을 `run`, `check`, `plan`, `fmt`, `pack test`·`enable`·`list`, `probe`, `safe`로 적는다.
     - 코드는 `export`, `engine`, `permit`, `help`도 받는다(`crates/hbs_cli/src/main.rs`의 `help`, `command.rs`의 `parse_args`).
   - **D2** `ux.md` 3절의 드라이버(능력별) 낱말은 넷이다.
     - `StatusWord`에도 넷이 있다. 그러나 `ReadVerifiedOnThisDevice`와 `OperationAndSafetyVerifiedOnThisDevice`는 `crates/hbs_schema/src/language.rs` 밖에서 부르지 않는다.
     - 그래서 화면은 「이 버전이 모르는 값 {값}」을 보인다. 설명서의 한계 장은 이것을 적었다.
   - **D3** DUT-7은 벤치 설정 흐름에 "신원 확인"을 둔다.
     - 마법사는 기대 신원을 고르기까지만 하고, 대조는 연결 뒤에 한다(`crates/hbs_view_bench/src/setup.rs`, 설계 16장 4.2절).
   - **D4** UI-9는 환영 쪽 항목을 셋으로 적는다.
     - `WelcomeAction::ALL`은 넷(새 프로젝트 포함)이고 최근 폴더 목록도 있다(`crates/hbs_view_welcome/src/lib.rs`).
   - **D5** ACC-0.2는 "링크 검사가 통과한다"를 자동 시험으로 확인했다고 적는다.
     - 지금 `tools/gate.ps1`의 아홉 단계에는 Markdown 링크 검사가 없다. `format` 단계의 "no links"는 파일 시스템 링크를 말한다.
     - 그래서 이 꾸러미는 스크래치 스크립트로 링크를 봤다. 상태 글을 고칠지, gate에 링크 검사를 둘지 정해 달라.
2. **수용 항목이 없는 구현 기능.** 4장에 항목이 없는 요구들이다. 모두 1절 검증 칸에 자동 시험 파일을 적었다.
   - HBT-15(FS-HBT-9), DUT-3의 프로필 축(FS-DUT-5), CHK-6(FS-CHK-6)
   - DEB-5(FS-DEB-5), DEB-7(FS-DEB-8)
   - EXE-10(FS-EXE-9), EXE-7(FS-EXE-5)
   - ENG-9(FS-ENG-10), ENG-10(FS-ENG-11)
   - SIM-4(FS-SIM-4), TYP-8(FS-TYP-7), DUT-7(FS-DUT-6)
   - PCK-4·PCK-7(FS-PCK-2), PCK-10(FS-PCK-7)
   - UI-8(FS-UI-7), EDT-5(FS-EDT-8)
3. **코드 지도와 잇기.** DOC-HAND가 `code-map/README.md`의 "기능에서 코드로"에서 이 문서의 `FS-…` 앵커를 쓰면 두 문서가 같은 ID로 이어진다.

REPORT DOC-SPEC b713261346dd08e4ef8e36a06a62831c0f5e9741 gate=PASS
