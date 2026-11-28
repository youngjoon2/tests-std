# DOC-MAP1 보고
- rev: 18 | package: DOC-MAP1 | status: done
- branch: pkg/DOC-MAP1 | commit: 946921704ee5ef0221a52e25c69954dd8e9c3ad1 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- 새 파일 `docs/architecture/code-map/pure.md` 하나를 썼다(763줄). 다른 파일은 고치지 않았다.
- 머리에는 기준 커밋 `20eff48` 한 줄을 두었다. 다루는 열 크레이트와 계층, 다른 지도 `io.md`, `app.md`와 색인 `README.md`로 가는 링크, 열 크레이트의 `src` 합계(238개 파일, 102,907줄)도 적었다.
- 순수 계층의 공통 사항은 다섯 부분이다.
  - 지키는 것: 외부 크레이트·IO·시계·스레드가 없다. 금지 API는 시험에도 걸린다. 부동소수가 없다. 다이제스트는 IO 계층이 계산한다. 같은 층 의존은 `extraDeps`뿐이다.
  - gate 규칙 표: 이 계층에 걸리는 규칙을 적고 `tools/README.md`의 Layer policy, Forbidden APIs, Fixture paths, Scans 절로 링크했다.
  - 의존 그림: Mermaid로 그렸고 노드는 사각 `[ ]`만 썼다.
  - 시험을 돌리는 법: `--all-features`가 필요하다. 핵심 gate는 하류 크레이트를 고르지 않는다. 규범 문서를 컴파일 때 읽는 시험을 표로 적었다. 검증 수준도 적었다.
  - 이 파일을 읽는 법: 안전 관문의 I 번호와 overview의 불변식 I 번호가 다르다는 것을 적었다.
- 크레이트 절은 열 개다(`## hbs_text` … `## hbs_debug`, 브리프의 차례). 절마다 `###` 머리 여섯을 두었다: 한 줄 표, 의존, 모듈, 입구, 주의, 시험.

## 수용 기준별 근거

1. **여섯 칸.** 열 절 모두 `### 한 줄 표`, `### 의존`, `### 모듈`, `### 입구`, `### 주의`, `### 시험`이 있다.
   - 확인: `awk`로 `## hbs_*` 절마다 `###` 머리를 셌다.
   - 결과: 열 절 모두 6개다.
2. **모듈 표가 `src`의 `.rs` 파일을 빠짐없이 다룬다.**
   - 확인: 스크립트가 `git ls-files crates/<크레이트>/src`의 `.rs` 목록과 모듈 표 첫 칸의 파일을 견주었다. 묶은 줄(`fixtures/`: `a.rs`, …)은 앞의 폴더를 붙여 풀었다.
   - 결과: 빠진 것, 남는 것, 겹친 것이 모두 없다. `hbs_text` 6/6, `hbs_schema` 16/16, `hbs_script` 18/18, `hbs_catalog` 32/32, `hbs_bench` 36/36, `hbs_plan` 51/51, `hbs_engine` 28/28, `hbs_record` 28/28, `hbs_sim` 13/13, `hbs_debug` 10/10.
   - 묶은 줄은 각 크레이트의 `fixtures/`, `hbs_bench`의 `descriptor/decode/`, `hbs_plan`의 `descriptor/`와 `scenario_csv/`다. 각 줄에 그 폴더의 파일을 모두 적었다.
3. **경로, 식별자, 링크.** 확인은 기준 트리의 worktree에서 스크립트로 했다.
   - 링크 247개를 보았다.
     - 대상이 `git ls-files`에 있는 파일이나 폴더인지 보았다.
     - 앵커는 대상 파일의 머리를 GitHub 앵커 규칙으로 바꾼 목록에 있는지 보았다. 규칙은 소문자로 바꾸고, 글자·숫자·`-`·`_`·공백만 남기고, 공백을 `-`로 바꾸고, 같은 앵커에 `-1`을 붙이는 것이다.
     - 기존 파일과 절로 가는 링크 51개는 모두 맞다.
     - 예외는 아직 없는 `io.md`(101개), `app.md`(94개), `README.md`(1개)다. 이 링크의 앵커는 공통 꼴의 `## hbs_xxx` 절 이름이다(예: `io.md#hbs_wire`).
   - backtick 안의 경로는 저장소 뿌리, 그 크레이트의 `src/`, `tests/`에서 찾았다.
     - 남은 것은 파일 종류의 이름(`hbstudio.toml`, `pack.toml`, `csv-map.toml`)이고 트리에 있다.
     - 시험 무리 이름은 모두 `crates/<크레이트>/tests/<무리>/`로 있다.
   - 식별자는 `::`로 나눈 조각마다 낱말로 찾았다.
     - 모듈 칸과 입구 칸의 식별자는 그 크레이트의 `src`에서 찾았다. 다른 곳에서 찾은 것은 모두 의도한 것이다: `hbs_wire`의 `encode_line`과 `decode_line`, 크레이트 이름 `hbstudio`, `hbs_engine`의 `Engine::new`.
     - `A::b` 꼴은 `A`와 `b`가 정의되어 있는지 보았다.
     - `Type`(`m`, …) 꼴은 `m`이 `Type`의 `impl` 안 `fn`이거나 필드인지 보았다. 모두 맞다.
     - 금지 경로(`std::fs` 등), `hbs_rpc::end_recorded`, `hbs_files::LoadedDescriptor`, `hbs_files::load_registry`는 `tools/policy/layers.json`에 있는 것을 확인했다.
     - 낱말이 아닌 글 55개(명령, 철자, `[verb.<v>]` 같은 키 꼴, `twins-no-descriptor-parsing` 같은 규칙 이름)는 하나씩 소스나 문서에서 확인했다.
   - 절 번호: 모듈 표 "계약 절" 칸의 번호와 크레이트 절 안의 "N절"이 그 크레이트 계약 문서의 번호 있는 머리인지 보았다. 모두 있다. 예외는 `hbs_plan` 절의 "설계 6.9절" 두 곳이고, 이것은 `docs/design/06-script-format.md`의 `## 6.9`를 가리킨다.
   - 다른 계층의 크레이트 이름은 모두 `io.md`나 `app.md`의 절로 링크했다. 스크립트로 셌을 때 링크 밖의 이름은 0개다.
   - 시험 명령의 꼴은 실제로 돌려 확인했다. `.\tools\cargo.ps1 test -p hbs_text --all-features`는 단위 시험 14개, 통합 시험 99개, 문서 시험 2개를 통과했다.
4. **규범과 코드가 다른 곳.** "리드에게 요청"의 R1~R4에 적었다.
5. **핵심 gate PASS.** 출력은 아래에 있다.

## 설계 결정과 이유

- **여섯 칸을 `###` 머리로 두었다.** GitHub 목차로 칸을 찾을 수 있다. 같은 이름의 머리가 열 번 나와 앵커는 `의존-1`처럼 붙지만, 이 파일은 그 앵커로 링크하지 않는다.
- **모듈 표에 "계약 절" 칸을 더했다(브리프 판단 3).** 값은 모듈의 문서 주석이 가리키는 절이다. 주석이 없으면 그 모듈의 대표 식별자가 나오는 계약 절이고, 그 절은 스크립트로 찾았다. 번호 없는 절은 제목으로 링크했다. 계약의 글은 옮기지 않았다.
- **의존 그림은 직접 의존을 다 그리지 않았다.** 직접 의존 31개를 다 그리면 읽기 어렵다. 그래서 다른 화살표로 이어지는 화살표를 빼고 12개를 그렸다. 점선 3개를 더했다: `hbs_engine`의 dev 의존 `hbs_sim`, 그리고 `hbs_record`가 기능 `fixtures`로 켜는 선택 의존 둘이다. 그림 위에 이렇게 줄였다고 적었고, 직접 의존 전부는 절마다 "의존" 칸에 있다.
- **"쓰는 쪽" 목록.** 모든 `crates/*/Cargo.toml`의 `[dependencies]`와 `[dev-dependencies]`를 읽었다. 일반 의존과 dev 의존만인 것을 나눠 적었다.
- **"입구"의 "가장 많이 들여오는 것".** 다른 크레이트의 `src`(`src/fixtures/` 제외)에서 `use hbs_xxx::…` 나무와 `hbs_xxx::이름` 경로를 세어 골랐다. 누가 부르는지는 `grep`으로 확인한 크레이트만 적었다.
- **시험 명령에 `--all-features`를 붙였다.** `AGENTS.md` 6절의 짧은 꼴은 순수 크레이트 여덟에서 컴파일이 멈춘다(R1).
- **절의 차례는 브리프의 차례다.** 이것은 `AGENTS.md` 5절 표의 차례이기도 하다. `hbs_engine`이 `hbs_record`에 의존하지만 둘은 같은 층이라 이 차례를 지켰다.
- **다른 지도로 가는 링크.**
  - `hbs_cli`, `hbs_simhost`, 드라이버, `hbs_testkit`은 DOC-MAP2 브리프대로 `io.md`로 링크했다.
  - 모델·UI 크레이트와 `hbstudio`는 `app.md`로 링크했다.
  - 아직 없는 `docs/architecture/runtime.md`(DOC-RUN)에는 링크하지 않았다. 브리프의 예외 셋 밖이기 때문이다.

## gate 출력

```text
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

- 계약과 다른 점: 없음. 글만 더했다.
- 남은 것: `io.md`, `app.md`, `README.md`로 가는 링크 196개는 DOC-MAP2, DOC-MAP3, DOC-HAND가 병합되어야 열린다. 그 파일들이 공통 꼴대로 `## hbs_xxx` 절을 두면 앵커가 맞는다. 병합 뒤 링크 검사를 한 번 더 돌릴 것을 권한다.
- 확인하지 못한 것: Mermaid 그림이 GitHub에서 그려지는 모양. 화면은 보지 않았고, 문법은 `flowchart TD`, 사각 노드, `-->`와 `-.->|글|`만 썼다. 소유자 확인 필요.

## 의존성과 lock 변경

없음.

## 리드에게 요청

규범과 코드가 다른 곳이다. 어느 쪽도 고치지 않았다.

- **R1. 시험 명령.**
  - 규범: `AGENTS.md` 6절은 "cargo는 토큰 스크립트로만 돌린다: `.\tools\cargo.ps1 test -p <크레이트>`"라고 적는다. `docs/process/lead.md` 155줄, `docs/process/setup.md` 141·143줄, `tools/README.md` 44·46줄의 예도 기능 지정 없이 `.\tools\cargo.ps1 test -p hbs_text`다.
  - 코드: 기능 `fixtures` 없이는 시험 대상이 `compile_error!`로 멈추는 크레이트가 열여섯이다(예: `crates/hbs_text/tests/hbs_text.rs` 8줄).
    - 순수 크레이트 여덟: `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record`.
    - 그 밖의 여덟: `hbs_shell`, `hbs_ui`, `hbs_view_command`, `hbs_view_diagram`, `hbs_view_problems`, `hbs_view_source`, `hbs_view_steps`, `hbs_workspace`.
  - 실제로 `.\tools\cargo.ps1 test -p hbs_text`는 "the hbs_text tests build their documents with hbs_text::fixtures: run cargo with --all-features"로 멈춘다. `--all-features`를 붙이면 통과한다.
  - `tools/README.md` 53줄의 cmd.exe 예는 `--all-features`를 붙인다.
- **R2. `hbs_record`의 의존.**
  - 규범: `docs/interfaces/hbs_record.md` 5줄은 "`hbs_text`, `hbs_schema`에 의존한다. fixture에서만, 기능 `fixtures`가 켜는 선택 의존으로 `hbs_script`, `hbs_catalog`, `hbs_bench`를 쓴다"라고 적는다.
  - 코드: `crates/hbs_record/Cargo.toml`에서 `hbs_script`는 일반 의존이다. 선택 의존은 `hbs_catalog`과 `hbs_bench` 둘뿐이다. 제품 코드 `src/export.rs` 7줄과 `src/lines.rs` 11줄이 `hbs_script::parse`를 쓴다.
  - 지도에는 코드의 사실을 적었고, 이 다름은 `hbs_record` 절의 주의 칸에 적었다.
- **R3. `hbs_engine`의 의존.**
  - 규범: `docs/interfaces/hbs_engine.md` 5줄은 "`hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`과, 허가된 예외로 `hbs_record`에 의존한다"라고 적는다.
  - 코드: `crates/hbs_engine/Cargo.toml`에서 `hbs_text`는 dev 의존뿐이고, `src`는 `hbs_text`를 부르지 않는다.
- **R4. (경미) 의존 규칙의 수.**
  - 규범: 설계 11장의 의존 규칙은 여덟이다(8번이 `hbs_control_mcp`).
  - 정책: `tools/README.md` 237줄은 "Source: design chapter 11 (crate table and the seven dependency rules)"라고 적고, `tools/policy/layers.json`의 `about` 첫 줄도 "the seven dependency rules"라고 적는다.
  - 순수 계층과는 무관하지만 찾아서 적는다.

REPORT DOC-MAP1 946921704ee5ef0221a52e25c69954dd8e9c3ad1 gate=PASS
