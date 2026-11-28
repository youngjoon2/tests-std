# DOC-MAP2 보고
- rev: 18 | package: DOC-MAP2 | status: done
- branch: pkg/DOC-MAP2 | commit: 2eb78aa87a3e4e62c75927704c9978d467229338 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(조율 폴더의 `report.md`는 실행 환경이 쓰기를 막아 쓰지 못했다. 보고 본문 전체를 여기에 둔다.)

## 변경 요약

- `docs/architecture/code-map/io.md`를 새로 썼다(1122줄, 한 파일). 기준은 main `20eff48`이고 머리에 그 줄을 두었다. worktree `D:\hbstudio-wt\n3`, 커밋 하나, 작업 트리 깨끗함.
- 머리: 이 파일이 다루는 것, 다른 지도(`README.md`, `pure.md`, `app.md`)와 `../runtime.md`로 가는 링크, 차례.
- 공통 사항: 이 계층이 지키는 것(gpui 없음, 비동기 런타임 없음, I7, I8, 설정·환경 변수 없음, 상한 상수), 프로세스와 장비 통신이 허락된 곳(DR-3, `layers.json`의 `api`·`reach` 규칙별 표), 전송 필드 이름의 자리(DR-5, `wire-fields.txt`·`wire-keys.txt`는 가리키기만), 열여덟 크레이트의 의존 그림(Mermaid, 사각 노드만), 한눈 표(계층, 실행 파일, `src`·`tests`의 파일 수와 줄 수, 계약 문서), 시험을 돌리는 법.
- 크레이트 열여덟마다 `## hbs_xxx` 절: 한 줄 표, 의존, 모듈 표, 입구, 주의, 시험. 실행 파일이 있는 여덟 크레이트(`hbs_adapter`, `hbs_knowledge_mcp`, `hbs_control_mcp`, `hbs_cli`, `hbs_simhost`, 드라이버 셋, `hbs_testkit`)는 바이너리 표를 더했다. `hbs_cli`는 하위 명령 표(15행)에 `Command` 변형, 부르는 함수, 구현 파일, 계약 절을 적었다.
- 데이터 폴더: 넷에 공통인 규칙(README 규칙 2~6과 증명 팩), `packs/std`(파일마다, 읽는 곳, 고칠 때 함께 바뀌는 것), `templates`(폴더마다 한 줄과 읽는 곳), `conformance`(벡터 파일마다 벡터 수, 쓰이는 타입, 읽는 곳), `fixtures`(`README.md`와 `s1`~`s10`마다 파일 수, 첫 단 하위 폴더, 읽는 크레이트, README 절 링크)와 고칠 때의 규칙.

## 수용 기준별 근거

확인은 모두 이 worktree(기준 커밋 + 이 파일)에서 했다. 스크립트는 worktree 밖에 둔 커밋하지 않은 Python 스크립트이고 제품 코드를 부르지 않는다.

1. **열여덟 절의 여섯 칸과 바이너리 표.** 스크립트가 `## hbs_xxx` 절마다 `| 항목 | 내용 |`, `**의존.**`, `**모듈.**`, `**입구.**`, `**주의.**`, `**시험.**`의 머리를 셌다: 열여덟 절 모두 여섯이다(첫 실행에서 `hbs_driver_gdb`, `hbs_driver_t32`에 입구가 빠진 것을 찾아 더했다). `**바이너리.**`는 실행 파일이 있는 여덟 절에 있다. `hbs.exe`의 하위 명령은 `crates/hbs_cli/src/command.rs`의 `pub enum Command` 변형(`Run`, `RunProfiles`, `BenchRun`, `Fmt`, `Check`, `CheckProfiles`, `CheckBench`, `Plan`, `Engine`, `Export`, `PackTest`, `PackEnable`, `PackList`, `Probe`, `Safe`, `PermitList`)과 `parse_args`·`command/stage_args.rs`의 낱말(`run`, `fmt`, `check`, `plan`, `engine`, `export`, `pack test|enable|list`, `permit list`, `probe`, `safe`)과 전역 `--lang`(`command_language`)을 읽고, `src/main.rs`의 분기와 `stage_three.rs`의 위임(`crate::packs::test`, `crate::bench::probe`, `crate::bench::safe` 등)을 따라 구현 파일을 적었다. 모두 표에 있다.
2. **모듈 표가 `src`의 `.rs`를 빠짐없이.** 스크립트가 크레이트마다 `src/` 아래 `.rs` 파일 집합과 모듈 표 첫 칸의 파일 이름 집합(한 행 안의 `bodies/` 같은 폴더 머리 뒤의 이름은 그 폴더 아래로 읽음)을 견줬다. 결과: 열여덟 모두 빠진 것 0, 없는 것 0, 겹친 것 0(`hbs_rpc` 21, `hbs_wire` 54, `hbs_files` 28, `hbs_run_store` 9, `hbs_machine_store` 8, `hbs_link` 33, `hbs_engine_client` 7, `hbs_adapter` 19, `hbs_transport` 14, `hbs_agent` 19, `hbs_knowledge_mcp` 5, `hbs_control_mcp` 10, `hbs_cli` 71, `hbs_simhost` 13, `hbs_driver_std` 12, `hbs_driver_gdb` 5, `hbs_driver_t32` 5, `hbs_testkit` 15). 데이터 폴더: 스크립트가 `packs/`, `templates/`, `conformance/`, `fixtures/`의 첫 단 항목 전부, `packs/std` 아래 파일 여덟, `fixtures/sN`의 둘째 단 항목 전부가 데이터 절에 backtick으로 나오는지 봤다. 빠진 것 0. 파일 수와 줄 수는 `find <dir> -name '*.rs' | wc -l`과 `cat ... | wc -l`로 셌다(열여덟의 `src` 합 116305줄, `tests` 합 104499줄).
3. **경로, 식별자, 링크.** 식별자: 스크립트가 문서의 backtick 2782개를 뽑아, Rust 식별자와 `a::b` 경로는 모든 마디가 트리(`crates`, `tools`, `docs`, `fixtures`, `packs`, `templates`, `conformance`, `ops`, 뿌리 파일. 이 문서 제외)의 글에 낱말로 있는지 봤다. 없는 것 0. 경로는 저장소 뿌리, 그 절의 크레이트 폴더, 그 크레이트의 `src`·`tests` 아래 접미사로 찾았다. 못 찾은 17개는 경로가 아닌 것뿐이다: 확장자 `.rs`(4), 빌드 산출 자리 `target\`, `target\testkit\`(5), MCP 메서드 이름 `tools/list`, `tools/call`(6), 기록 파일 이름 `run.jsonl`(1), 주소 범위 `192.0.2.0/24`(1). 분류하지 못한 161개는 트리에서 글 그대로 찾아 117개가 있었고, 나머지 44개는 자리표시가 든 명령의 꼴(`hbs run <test.hbt>... --dut <file> ...`, `.\tools\cargo.ps1 test -p hbs_rpc --all-features` 같은 것), glob(`fx_*`, `conformance/*.vectors`), JSON 경로(`sets.spawn`, `onlyFrom: @drivers`), 기준 커밋 `20eff48`, 실행 파일 이름 `hbs-driver-gdb.exe`, `%LOCALAPPDATA%\hbstudio\codex-home`(코드의 `HOME_PARTS`), 템플릿 머리 줄의 꼴이다. 하나씩 눈으로 봤다. 개별 사실(호출자, 스레드를 띄우는 파일, 상수 값, fixture 경로를 적은 크레이트)은 `grep`으로 확인했고, fixture 폴더의 "읽는 크레이트"는 `//` 주석 줄을 뺀, 따옴표가 든 코드 줄의 경로만 셌다. 링크: 스크립트가 상대 링크 178개의 파일과 앵커를 GitHub 머리 앵커 규칙(소문자, 글자·숫자·`-`·`_` 밖 제거, 공백은 `-`, 겹치면 `-1`)으로 확인했다. 깨진 것 0. 아직 없는 파일로 가는 링크는 예외: `README.md`, `pure.md`, `app.md`(같은 폴더)와 `../runtime.md`, 그리고 `pure.md#hbs_text`처럼 그 파일들의 `## hbs_xxx` 앵커.
4. **규범과 코드가 다른 곳.** 아래 "리드에게 요청"에 적었다. 어느 쪽도 고치지 않았다.
5. **핵심 gate.** 아래 출력. 커밋한 그대로 다시 돌려 PASS.

## 설계 결정과 이유

- **계약 절은 번호를 글로 적고 파일로 링크한다.** 계약 문서의 머리는 길고 괄호와 가운뎃점이 많아 앵커가 깨지기 쉽다. 절 앵커는 이 파일 안, `fixtures/README.md`의 단계 절, 아직 없는 지도의 `## hbs_xxx`에만 걸었다.
- **"읽는 크레이트"의 셈.** 경로를 코드에 적은 크레이트만 센다(주석 제외). 시험이 주인 크레이트의 fixture 함수(`hbs_files::fixtures::example_project()`, `hbs_bench`의 바이트 상수 같은 것)로 받는 경우는 주인 크레이트로 셌고, 그 규칙을 문서에 적었다. `fixtures/README.md`의 표는 fixture 소비자까지 적으므로 둘은 다를 수 있다(예: `hbs_simhost`는 `s1`의 경로를 코드에 적지 않고 `hbs_bench`의 fixture로 받는다).
- **시험 명령은 `--all-features`를 붙였다.** `fixtures/README.md`의 "Rust fixture"가 손으로 돌리는 `cargo.ps1 test`에 그것이 필요하다고 적는다. 다른 패키지의 실행 파일이 필요한 크레이트는 `testBins.map`을 가리키고 핵심 gate나 먼저 짓는 명령을 적었다.
- **의존 그림은 열여덟 사이의 일반 의존만.** 순수 크레이트로 가는 간선까지 그리면 읽을 수 없어서 크레이트마다의 "의존" 칸에 두었다. `hbs_testkit`은 간선 없이 "dev 의존으로만" 노드로 두었다.
- **시험 무리.** 시험 폴더가 많은 크레이트(`hbs_wire` 38, `hbs_files` 41, `hbs_cli` 49)는 무리로 묶은 표나 목록으로 적고, 폴더 이름은 하나도 빼지 않았다.
- **규범을 옮기지 않았다.** 메시지 표, 동작 표, 전송 필드 목록, 한계 값의 뜻은 계약으로 가리키고 이름만 적었다.

## gate 출력

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\DOC-MAP2\scope.txt base=20eff4853b89b09e859867a6f6a6d360df6ab875; 1 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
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

- **아직 없는 문서로 가는 링크.** `README.md`, `pure.md`, `app.md`, `../runtime.md`. `pure.md#hbs_text`, `app.md#hbs_workspace` 같은 앵커는 DOC-MAP1과 DOC-MAP3가 크레이트 절의 머리를 `## hbs_xxx` 그대로 쓴다고 보고 걸었다(공통 판단의 "코드 지도의 꼴"). 머리가 다르면 앵커가 깨진다. DOC-HAND가 색인을 쓴 뒤 링크 검사를 한 번 더 돌릴 것을 권한다.
- **눈으로 볼 것.** Mermaid 그림이 GitHub에서 그려지는지는 확인하지 않았다(소유자 확인 필요). 문법은 사각 노드와 `subgraph`만 쓴다.
- **시험을 개별로 돌리지 않았다.** 글만 바꾼 꾸러미라 gate의 선택은 `hbs_bench` 하나였다. 문서의 시험 명령은 읽어서 적은 것이다.
- **지시와 다른 사실.** 지시는 `hbs_testkit`을 "약 15만 줄"이라고 적었으나 기준 트리의 `hbs_testkit`은 `src` 15 파일 4110줄, `tests` 11 파일 2006줄이다. 열여덟 크레이트 전체는 `src` 116305줄, `tests` 104499줄이다. 문서에는 센 값을 적었다.
- **공유 scratchpad.** 작업 중에 다른 에이전트가 같은 scratchpad의 내 스크립트 하나(`revdeps.py`)를 덮어썼다. 결과는 이미 받아 둔 뒤였고, 이후 스크립트는 하위 폴더로 옮겼다. 산출물에는 영향이 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

규범과 코드가 다른 곳(공통 판단 3). 어느 쪽도 고치지 않았다.

1. **`Install::templates`를 부르는 제품 코드가 없다.** 규범: `docs/interfaces/hbs_cli.md` 1971행 "Install::driver_std와 templates는 hbs.exe 곁의 hbs-driver-std.exe와 templates 폴더를 빌려준다", `AGENTS.md` 10절 "쓰지 않는 코드를 남기지 않는다". 코드: `crates/hbs_cli/src/install.rs` 83행의 `pub fn templates`를 부르는 곳은 `crates/hbs_cli/tests/surface/stage_three.rs` 85행뿐이다. 설명서는 설치 폴더의 `templates\`에 템플릿 아홉이 실린다고 적지만(`docs/manual/README.md`), 트리에서 `templates/`를 실행 파일 곁에 놓는 코드나 스크립트를 찾지 못했다(`ops/`, `tools/`, `crates/*/src`를 `templates`로 훑음).
2. **`hbs_driver_t32::state_result`를 부르는 곳이 시험뿐이다.** 규범: `AGENTS.md` 10절. 코드: `crates/hbs_driver_t32/src/lib.rs` 11행의 `pub fn state_result`는 `tests/states.rs`만 부른다. 같은 파일의 `DebuggerState`는 `src/operations.rs`가 쓴다.
3. **`hbs_rpc`의 시험 대상 셋이 "지울 예외"로 남았다.** 규범: `tools/policy/layers.json`의 `integrationTests.about` "Listed crates are pre-pivot exceptions to remove", `tools/README.md` "Layer policy"의 "`hbs_rpc` is listed as a pre-pivot exception". 코드: 7단계 뒤인 기준 트리에도 `crates/hbs_rpc/tests/`에 `contract.rs`, `mcp.rs`, `transport.rs` 셋이 있고 `exempt`에 `hbs_rpc`가 있다.
4. **`conformance/debugger@1.vectors`에 손 다이제스트가 없다.** 규범: `fixtures/README.md` 276행과 `docs/interfaces/conformance.md` 70행은 `fixtures/s4/transport/templates.digests` 판 3이 "`conformance/`의 벡터 여섯"을 담는다고 적는다. 코드: `conformance/`에는 벡터 파일이 일곱이고(`debugger@1.vectors` 포함), `hbs_link`의 `builtin_vectors`(`crates/hbs_link/src/conformance/vectors.rs` 234행)가 일곱 모두를 싣는다. 다이제스트 파일에는 `debugger@1.vectors`의 줄이 없다. 규범의 "여섯"은 파일과 맞지만, 실리는 벡터 하나가 손 기준 밖에 있다. 의도인지 확인을 청한다.
5. **계약 10의 "쓰는 쪽"이 하나 모자란다.** 규범: `docs/architecture/interfaces.md` 3.1절의 계약 10 행 "쓰는 쪽: 엔진 호스트, 어댑터 런타임, 에이전트 백엔드, 지식 통로". 코드: `crates/hbs_control_mcp/Cargo.toml`도 `hbs_rpc`에 의존한다(조작 서버의 메시지 읽기, `layers.json`의 `control-mcp` 규칙이 허락). 그 밖에 `hbs_link`, `hbs_engine_client`, `hbs_simhost`, `hbs_cli`가 쓴다.

REPORT DOC-MAP2 2eb78aa87a3e4e62c75927704c9978d467229338 gate=PASS
