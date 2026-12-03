# E-C 보고
- rev: 24 | package: E-C | status: done
- branch: pkg/E-C | commit: 5cf286f71f821779ff770ed3ed1ff03d23924729 | gate: PASS

## 변경 요약
- **새 크레이트 `crates/hbs_gate`**(`hbs-gate.exe`, bin만 있음, 의존 없음). 파일은 `main.rs`, `gate.rs`(실행 하나, `Disk` trait, `Outcome`), `args.rs`, `scope.rs`, `stages.rs` 다섯 개다.
  - 인자: `-Mode`/`-Scope`/`-Tree`/`-StageEnd`를 읽는다. 확인 차례와 문구는 `gate.ps1`과 같다.
  - `-Tree`: 폴더인지 확인한다.
  - 범위 파일: 읽고 해석한다. 줄마다의 오류 문구는 `Read-ScopeFile`과 같고, 세부는 200줄까지 찍는다.
  - 성공하면 머리 줄과 안내 한 줄을 찍고 `[gate] INCOMPLETE (not run here: …)`와 끝 코드 2로 끝난다. full 모드의 INCOMPLETE 줄에는 `paths`가 빠진다.
  - 인자나 범위 파일이 잘못되면 `[gate] FAIL [inputs]: …`와 끝 코드 1이다.
- **`tools\gate.cmd`**(ASCII, CRLF)는 세 걸음을 차례로 한다.
  1. `ops\env.cmd`
  2. `tools\cargo.cmd build -p hbs_gate --locked --manifest-path <트리>\Cargo.toml`
  3. `hbs-gate.exe %*`
  - 1이나 2가 실패하면 `[gate.cmd] REFUSED: …`와 끝 코드 3이고, 앞선 빌드가 남긴 exe도 띄우지 않는다.
- **작업공간**: 뿌리 `Cargo.toml`에 멤버 하나를 더했고, `Cargo.lock`에는 `hbs_gate` 항목만 늘었다. 외부 패키지는 그대로라 `vendor\`와 `third-party\`는 바뀌지 않았다.
- **`tools/policy/layers.json`**
  - 집합 `tool`과 계층 `tool`(gpui 없음)을 새로 두었다.
  - `hbs_gate`는 `{ layer: tool, deps: [] }`다.
  - reach 규칙을 하나 더했다: `@tool`은 어느 크레이트도 닿지 않는다(`onlyFrom` 비어 있음).
  - api 규칙 `spawn`의 except에 `@tool`을 더했다. `about`에 ADR 0069의 명시 예외라고 적었다.
- **`tools/test-gate.ps1`**
  - `Test-GateCmd` 사례 여섯 개를 더했다(`gate-cmd-*`). 덫 PATH를 쓰는 cmd.exe로 돌고, 픽스처 운영 배치 트리에서 실제 툴체인과 실제 cargo로 hbs_gate를 짓는다.
  - `cmd-scripts-name-no-powershell`의 목록에 `gate.cmd`를 더했다.
  - 머리 주석도 고쳤다.
- **문서**
  - ADR 0069를 새로 쓰고 `docs/adr/README.md` 색인에 넣었다. 0044 행의 상태 칸에 「결정 2의 gate 부분은 0069가 대체」를 적었다.
  - `tools/README.md`
    - 파일 표에 `gate.cmd`와 `hbs_gate`를 더하고, cmd 명령 예시를 넣었다.
    - INCOMPLETE와 REFUSED의 끝 줄·끝 코드를 적었다.
    - 단계 표에 "Runs in" 열을 두었다(지금은 모두 `gate.ps1`). 이전 규칙과 지금의 차이는 "Where each stage runs" 문단에 적었다.
    - Layer policy(tool 계층, `@tool`, reach, spawn 예외), cmd.exe entries 행과 문단, Self-tests 항목도 고쳤다.
  - `docs/process/setup.md` 11절: 되는 것 표에 gate 진입점 행을 더하고, 안 되는 것 표의 gate 행을 이전 동안의 상태로 바꾸었다. ADR 0069도 안내한다.
  - 설계 11장: 크레이트 표에 도구 행을 더하고, 규칙 3에 예외 표시를 달고, 규칙 10을 새로 두었다.
  - `dependencies.md`: `serde_json`, `sha2`, `toml_edit` 행에 도구 계층 사용처를 적고, 도구 계층이 제품이 아니라는 문단을 더했다.
  - 코드 지도: `README.md`의 크레이트 수를 54로 바꾸고 행을 더했다. `io.md`에 `## hbs_gate` 절을 새로 썼다.

## 수용 기준별 근거
1. **gate.cmd의 끝 줄과 끝 코드.** cmd.exe에서 `tools\gate.cmd -Mode core -Scope <범위>`가 `[gate] INCOMPLETE (not run here: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)`와 끝 코드 2로 끝난다.
   - 자체 시험 `gate-cmd-core-incomplete`와 `gate-cmd-full-incomplete`가 확인한다. 범위 파일 경로에는 공백과 괄호가 든다.
   - 인자 오류와 범위 파일 오류는 `gate-cmd-argument-error-fails-inputs`와 `gate-cmd-scope-errors-fail-inputs`가 확인한다(세부 줄과 FAIL 줄이 정확히 같아야 한다).
   - 거부 둘은 `gate-cmd-env-refused`와 `gate-cmd-build-failure-refused`가 확인한다.
   - PowerShell을 띄우지 않음은 `cmd-scripts-start-no-powershell`가 확인한다. 덫 기록이 0이어야 한다.
   - 내 worktree에서 실제 범위 파일로도 돌려 보았다(INCOMPLETE, 끝 코드 2).
2. **계층 정책과 시험.** `hbs_gate`가 계층 정책과 api 규칙을 지킨다: gate의 layers 단계가 크레이트 54개 모두 위반 없음이라고 했다. 단위 시험은 32개이고 모두 통과한다.
   - `args`: 오류 문구, 글자 크기 무시, 콜론 꼴, 중복, 값 없음, 위치 인자 거부, 유니코드 아닌 인자.
   - `scope`: README 예, BOM과 CRLF, 줄마다의 오류 20종, 대문자 base, 보호 집합 glob.
   - `gate`: 가짜 디스크로 머리 줄, INCOMPLETE, 실패 줄, 세부 200줄 상한.
   - `stages`: 두 모드의 INCOMPLETE 줄.
3. **`gate.ps1` 그대로.** `gate.ps1`은 고치지 않았다. 기존 자체 시험을 포함해 636개가 모두 통과했다.
4. **gate와 자체 시험.** 핵심 gate는 PASS이고, `tools\test-gate.ps1`도 PASS(636 passed, 0 failed)다.

## 설계 결정과 이유
- **끝 코드.** INCOMPLETE는 2로 두어 FAIL(1)과 가른다. gate.cmd의 거부는 3이다. 끝 줄이 판정이고, 0이 아니면 모두 PASS가 아니다.
- **spawn 예외의 범위.** api 규칙만 `@tool`을 뺐다. `@spawn` 집합에 넣지 않은 까닭: 넣으면 gate가 `crates/hbs_gate/clippy.toml`(보호 경로이고 이 범위 밖)을 요구한다. 그래서 지금은 뿌리 clippy의 Command 금지가 hbs_gate에도 걸린다. 이 꾸러미의 exe는 프로그램을 띄우지 않으므로 맞다.
- **비계의 인자·범위 파일 읽기는 `inputs` 단계로 세지 않았다.** git 확인과 `-Tree`가 작업 트리의 꼭대기인지는 아직 gate.ps1의 몫이라서다. 그래서 INCOMPLETE에 `inputs`가 있다. 범위 파일의 해석은 E-1까지 두 곳에 있다(ADR과 README에 적었다).
- **base는 문서대로 소문자만 받는다.** 발견: gate.ps1의 `-notmatch '^[0-9a-f]{40}$'`는 글자 크기를 가리지 않아 대문자 base도 받는다.
- **인자.** 이름은 글자 크기를 가리지 않고 `-Name:value`를 받는다. 줄인 이름과 위치 인자는 받지 않는다(모르는 인자로 FAIL).
- **gate.cmd의 `--manifest-path`.** 현재 폴더가 `vendor\` 패키지 안일 때도 작업공간을 정확히 고르려고 붙였다.
- **자체 시험 픽스처.** `crates\hbs_gate`를 복사하고, `Cargo.toml`과 `Cargo.lock`은 손으로 쓴 단독 작업공간에 넣었다. 그 픽스처 자리에서 실제로 짓는다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_gate]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 14 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 467 file(s) from 8 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
자체 시험: `[test-gate] PASS (636 passed, 0 failed)`

## 계약과 다른 점, 남은 것
- 실패 세부의 금지어 `?` 가리기가 hbs-gate.exe에는 없다. E-2가 훑기와 함께 옮긴다.
- 범위 밖이라 고치지 않은 문서:
  - `AGENTS.md` 5절의 계층 표에 도구 계층이 없다(지시대로 손대지 않았다).
  - `docs/architecture/overview.md`의 DR 규칙, `docs/architecture/runtime.md`, `docs/spec/functional-spec.md`에 도구 계층과 gate.cmd가 없다.
- 단계 표의 "Runs in" 열과 INCOMPLETE 목록은 지금 모두 `gate.ps1`이다. 옮긴 단계를 적을 자리(`stages.rs`의 표)는 E-1이 연다.

## 의존성과 lock 변경
- 외부 의존은 없다.
- `Cargo.lock`에는 작업공간 패키지 `hbs_gate 0.1.0` 항목 하나만 늘었다. 그래서 `vendor\`와 `third-party\`는 바뀌지 않았고, gate의 vendor·third-party 확인도 통과했다.

## 리드에게 요청
1. **E-1의 범위에 넣을 것.**
   - `protected crates/hbs_gate/clippy.toml`
   - `tools/gate.ps1`의 `Test-ClippyConfig` 처리. 지금은 `@spawn`과 `@pure` 사본만 허락하므로, hbs_gate를 `spawn` 집합으로 옮기거나 그 함수가 `@tool`을 알게 해야 한다. 옮기면 api `spawn`의 `@tool` 예외는 겹친다.
   - dev 의존 `hbs_testkit`(devOnly이므로 정책 변경은 필요 없다)는 프로세스 시험에 쓸 수 있다.
2. **단계 사이의 데이터 넘김(판단 요청).** 단계 차례가 섞인다: inputs→…→format→links→vendor→layers→scans→dependencies→clippy→tests. 뒤의 단계는 앞 단계의 결과를 쓴다.
   - layers는 vendor의 cargo metadata를 쓴다.
   - scans는 layers가 찾은 시험 코드를 쓴다.
   - clippy와 tests는 inputs의 범위 파일과 바뀐 경로를 쓴다.
   - 권하는 길:
     - (a) 차례의 앞에서부터 옮긴다. E-2를 links, vendor, layers, scans로 하고 RustScan 포트를 함께 옮긴다. 그러면 토큰 훑개가 C#과 Rust 두 곳에 있는 기간이 없다.
     - (b) hbs-gate.exe가 넘김 파일(`target\` 아래 JSON: 바뀐 경로, 범위, 메타데이터)을 쓰고, gate.ps1의 남은 단계가 그것을 읽는다. 그러면 계산마다 구현이 하나다.
   - 초안의 E-2·E-3 나눔(links+scans / vendor+layers+dependencies)대로면 E-2 뒤에 RustScan이 C#(layers)과 Rust(scans) 두 곳에 있게 된다.
3. **catch 절 확인의 자리(판단 요청).** format을 옮긴 뒤 PowerShell이 도는 PC에서 이 확인을 누가 돌리는지 정해야 한다.
   - (a) gate.ps1에 그 확인만 남긴다. 단계가 나뉜다.
   - (b) hbs-gate.exe가 `powershell.exe -NoProfile -File tools\lib\<catch>.ps1`을 argv로 띄운다. AllSigned PC에서는 그 실패가 까닭 있는 FAIL이 된다.
4. **E-1~E-4 수용 기준 초안**(DRAFT-REV 8절 표 기준).
   - **E-1**: inputs(git 확인과 `-Tree` 꼭대기 포함), toolchain, paths, format.
     - catch 절 확인은 결정 7대로: 바뀐 `.ps1`이 있으면 FAIL(이유), 없으면 해당 없음.
     - gate.ps1에서 이 단계들을 지우고 hbs-gate.exe를 부른다. `Read-ScopeFile`은 없어진다.
     - 기존 자체 시험 사례(scope 오류, 인자, GNU 호스트, paths, format)가 같은 FAIL 줄을 Rust 시험과 gate.ps1 경유 양쪽에서 낸다.
     - gate.cmd의 INCOMPLETE 줄에는 links 이후 일곱만 남는다.
     - base의 대문자 처리는 문서에 맞춘다.
   - **E-2**: links(Markdown 읽개), scans(이름, 전송 필드와 키, private 경로, 표식, 증명 팩), 금지어 `?` 가리기, Rust 토큰 훑개.
     - 같은 결함 트리에서 같은 FAIL 줄이 난다.
     - 사내 PC에서 싼 단계가 돈다.
   - **E-3**: vendor(`.cargo-checksum.json`의 SHA-256, sha2), layers(메타데이터와 정책, 금지 API, 앱 폴더, third-party), dependencies(cargo-deny에 줄 메타데이터 사본, serde_json·toml_edit).
     - 같은 FAIL 줄이 난다.
   - **E-4**: clippy 두 번과 compiled sources(dep-info), tests(실행 파일 먼저 짓기, 기본 기능 빌드 확인), gate.ps1 정리, 문서(`setup.md` 11절, AGENTS 6·8절과 `Instruction-Rev`, `ops\setup.cmd`의 gate 줄).
     - AllSigned PC 조건(자체 시험에서는 PowerShell을 띄우지 않음을 덫으로 확인)에서 `tools\gate.cmd -Mode core`가 열한 단계를 돌고 `[gate] PASS (...)`로 끝난다.
     - 어느 커밋에서도 한 단계의 구현은 한 곳이다.
   - 공통: 각 꾸러미는 별도 검토를 받는다. 자체 시험의 픽스처 작업공간(`Test-GateCmd`)은 의존이 들면 vendor 사본과 `.cargo\config.toml`을 함께 갖춰야 한다.

REPORT E-C 5cf286f71f821779ff770ed3ed1ff03d23924729 gate=PASS
