# S1-T1 검토
- reviewed_commit: b9396f5cbe9208844f99968c3c34c9a470485729 | base: 93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `brief.md`, `scope.txt`, worktree의 `AGENTS.md`(rev 14), S1-C `plan.md`의 C-2, C-4, 3.9, 6장("Per-crate manifests", "What the gate builds"), 8장 OD-10과 OD-24, `decisions.md`. `report.md`는 검토하는 동안(23:42부터 끝날 때까지) 꾸러미 폴더에 없었다.
- `git diff 93adee5...b9396f5`의 6개 파일을 끝까지 읽었다: `tools/README.md`, `tools/gate.ps1`, `tools/lib/RustScan.cs`, `tools/lib/tokens.ps1`, `tools/policy/wire-keys.txt`(새 파일), `tools/test-gate.ps1`. 6개 모두 `scope.txt`의 `protected` 줄과 정확히 같다. `layers.json`과 `wire-fields.txt`는 바뀌지 않았다. `wire-keys.txt`에는 머리 주석만 있고 이름은 없다. worktree는 깨끗하고 HEAD는 검토한 커밋이다.
- 서수 비교를 훑었다. 커밋된 `gate.ps1`과 `RustScan.cs`에서 `StartsWith`/`EndsWith`/`-eq`/`-ceq`/`-contains`/`-in`/`switch`/`@{}`/`Select-Object -Unique`/`IndexOf`를 쓰는 곳을 모두 찾았다. 문화권을 따르는 비교로 남은 것은 크레이트 이름(cargo가 ASCII로 제한한다), target kind, 커밋 해시, 바이트, 모드 인자뿐이다. 경로, 정책 글, package id는 모두 서수로 비교한다.
- 메모리 안에서 탐침을 돌렸다(`RustScan.cs`를 Add-Type으로 올림. 파일도 cargo도 쓰지 않음).
  - `FixturePaths`가 잡은 것: `pub use crate::fixtures;`, `use crate::fixtures::{self as f};`, 값으로 쓴 `crate::fixtures::x`, `S::<fixtures::X>`, glob import 뒤의 `fixtures::x`.
  - `vec![Self::fixtures()]`도 잡혔다. 결정 29대로다.
  - `include!("fixtures/x.rs")`와 `#[path]` 모듈은 잡히지 않았다. 순수 크레이트에서는 기존 API 규칙이 `include!`와 `#[path]`를 막는다. 계획 6장에서 fixture를 가진 크레이트는 모두 순수 크레이트이므로 실제 구멍은 아니다.
  - `WireFields`(keys에 `id`)가 잡은 것: `json!` 키, 이스케이프와 공백을 둔 키, 산문 속 `\"id\":`(결정 31).
  - `WireFields`가 지나보낸 것: `match`의 `"id" =>`, 값 자리의 `\"id\"`, `concat!`으로 나뉜 키, `m!{"id" => 1}`.
- UTF-16 문서도 메모리 안에서 탐침했다. U+ACC3 세 글자를 BOM 없는 UTF-16 LE로 바꾸면 바이트는 `C3 AC C3 AC C3 AC`다. NUL이 없고, 엄격한 UTF-8 디코더로 U+00EC 세 글자로 읽힌다(F3).
- 이 커밋에서 `tools\test-gate.ps1`을 직접 돌렸다(로그 `target\review-test-gate.log`). 마지막 줄은 `[test-gate] PASS (210 passed, 0 failed)`, 종료 코드는 0이다.
- 구현 에이전트가 `target\`에 남긴 로그를 읽었다.
  - `gate-core.log`: 커밋 23:36:44 직후인 23:36:48에 만들어졌고 `[gate] PASS (core: ...)`다.
  - `gate-full.log`: `[gate] PASS (full: ...)`다. 기본 기능 빌드 줄은 "Executables with default features (no fixtures): none in the workspace"와 "that build took 1.0 s"다.
- cargo 탐침은 돌리지 못했다. F1을 확인하려고 `target\` 아래에 `required-features`를 단 bin 하나짜리 작은 패키지를 만들어 `tools\cargo.ps1 build --bins`로 빌드하려 했지만 권한 시스템이 거부했다. 만들어진 파일은 없다.

## 수용 기준 대조

1. 충족한다. `Test-Api`가 `tests/`와 `src/fixtures/` 밖의 `.rs`를 `FixturePaths`에 넘기고, 결과는 `layers`에서 파일과 줄로 찍힌다.
   - 사례 `fixture-paths-refused`: 제품 경로, 별칭, `#[cfg(test)]` 모듈의 glob 뒤 경로, `crate::` 경로가 실패한다.
   - 사례 `fixture-paths-allowed-places`: 정확히 4건만 나온다. `tests/`, 위쪽 크레이트를 부르는 `src/fixtures/`, 모듈 선언, 필드·인자·변수 이름 `fixtures`는 잡히지 않는다.
   - 사례 `fixture-paths-pass`: 위 크레이트들이 clippy와 tests까지 핵심 gate 전체를 통과한다.
   - 스캐너 표에 20건이 있다.
2. 부분 충족이다. 전체 gate에 기본 기능 빌드 단계가 있고 사례 `full-default-features-build`와 `full-pass`가 있다. main 트리는 통과한다(`gate-full.log`). 그러나 F1과 F2의 입력에서는 실행 파일이 `fixtures`가 켜져야만 빌드되는데도 전체 gate가 통과한다.
3. 충족한다. 두 갈래의 목록이 있다.
   - 사례 `scans-wire-keys`: `hbs_link`의 raw-string 키, 이스케이프 키, 매크로 키가 실패한다. `"id"`, `"type"`, 콜론 없이 따옴표 친 낱말은 지나간다. `hbs_wire` 안은 둘 다 지나간다.
   - 스캐너 사례 `scanner-wire-keys-*`와 목록 항목 검사 `scans-wire-list-entry`가 있다.
4. 충족한다. 사례 `scans-ordinal-paths`와 `scans-ordinal-rs-extension`이 다음을 확인한다.
   - `leg<U+00AD>acy/`, `crates/hbs_wi<U+00AD>re/`, `tools/policy/na<U+00AD>mes.json`이 훑기에서 빠지지 않는다.
   - `notes.r<U+00AD>s`는 Rust로 읽히지 않는다.
   - `upper.RS`는 Rust로 읽힌다.
5. 부분 충족이다. `tools\README.md` 결정 5(`alloc`)와 `tools\lib\tokens.ps1` 머리 주석은 코드(`TokenNative.cs`의 `Hold`/`Release`)와 같다. UTF-16 문장은 F3이다.
6. 충족한다. 내가 돌린 test-gate가 `[test-gate] PASS (210 passed, 0 failed)`이다(210 ≥ 177). 핵심 gate도 PASS다(`gate-core.log`).

## 결함

F1 [주요] `tools/gate.ps1` 1237-1254(full 모드의 기본 기능 빌드)와 `Test-FixtureFeatures` 588-649. 어긴 요구: 수용 기준 2, `AGENTS.md` 2절 6("없는 것은 없다고 보인다").
   실패 방식: 작업공간 크레이트의 `[[bin]]`에 `required-features = ["fixtures"]`가 있고, 그 bin이 `#[cfg(feature = "fixtures")]` 뒤의 함수를 부른다고 하자.
   - cargo는 이름을 대지 않고 `--bins`로 고른 대상의 required-features가 꺼져 있으면 그 대상을 건너뛴다. 그래서 `cargo build --workspace --bins --locked`는 그 bin을 빌드하지 않고 0으로 끝난다.
   - gate는 metadata의 bin 목록을 그대로 `[gate] Executables with default features (no fixtures): <bin> (<crate>)`로 찍는다. 이어서 `Executables build with default features too`를 찍고 PASS한다.
   - `layers`의 `Test-FixtureFeatures`는 target의 `required-features`를 보지 않는다.
   - 기대: `fixtures`가 켜져야만 빌드되는 실행 파일이 있으면 전체 gate가 실패한다. 빌드하지 않은 실행 파일을 기본 기능으로 빌드했다고 찍지 않는다.
   - cargo의 이 동작은 탐침으로 확인하지 못했다(권한 거부). 근거는 cargo 매니페스트 문서의 `required-features` 설명이다: 켜지지 않은 기능이 있으면 그 target은 건너뛴다.

F2 [주요] `tools/gate.ps1` `Test-FixtureFeatures` 588-649. `tools/README.md` 103행("Executables without fixture code")과 664행(결정 30)의 주장도 같은 문제다. 어긴 요구: 수용 기준 2.
   실패 방식: `hbs_text`에 `[features] extras = ["fixtures"]`가 있다. `hbs_link`는 `hbs_text = { path = "../hbs_text", features = ["extras"] }`로 의존한다(또는 `[features] default = ["hbs_text/extras"]`). `hbs_link`의 bin은 `hbs_text`의 `#[cfg(feature = "fixtures")]` 함수를 부른다.
   - 의존 선언 검사는 `features` 목록에 글자 그대로 `fixtures`가 있을 때만 거부한다. 기본 기능 탐색은 자기 기능과 `<작업공간 의존>/fixtures` 항목만 따라가고, 의존 크레이트 쪽 기능 그래프로는 들어가지 않는다. 그래서 `layers`가 통과한다.
   - 기본 기능 빌드에서도 `hbs_text`의 `fixtures`가 켜진다. 빌드가 성공하고 gate는 "(no fixtures)"라고 찍고 PASS한다.
   - 결정 30의 "Default features and normal or build dependencies may not turn `fixtures` on"과 실제가 다르다.
   - 기대: 기본 기능 빌드에서 작업공간 크레이트의 `fixtures`가 켜지는 경로가 있으면 실패한다. 의존 크레이트의 다른 기능을 거치는 경로도 포함한다.

F3 [경미] `tools/README.md` 328-331행(Scans 절 "Text files"의 BOM 없는 UTF-16 문장). 어긴 요구: 수용 기준 5.
   실패 방식: 문서는 NUL이 없는 BOM 없는 UTF-16(한글만)이 UTF-8로 읽혀 `not valid UTF-8 and no byte order mark`로 실패한다고 적는다.
   - 실제로는 그런 글 중 일부의 바이트가 유효한 UTF-8이다. 예: U+ACC3 세 글자는 `C3 AC C3 AC C3 AC`이고 U+00EC 세 글자로 읽힌다.
   - 그런 파일은 text로 세어져 통과한다. 내용은 엉뚱한 글자로 훑어지므로 그 안의 금지 낱말은 보이지 않는다.
   - 기대: 이 경우에도 문서가 실제 동작과 같다.

## 계약의 문제

- 계획 6장의 `hbs_record`는 `hbs_script`, `hbs_catalog`, `hbs_bench`를 선택적 normal 의존으로 두고 `fixtures`가 그것들을 켠다. 이 꾸러미의 결정 30에 따르면, 그 선택적 의존 선언에 `features = ["fixtures"]`를 적으면 `layers`가 거부한다(kind normal, optional은 따지지 않음). 계획 6장대로 `fixtures` 기능 목록에서 전달하면 통과한다. 뼈대 꾸러미(S1-C0)의 지시에 이 점이 적혀 있어야 한다.
- 계획 OD-24 (b)는 "builds the binaries without features"라고 적고, 브리프 기준 2는 "기능 없이(기본 기능으로)"라고 적는다. 구현은 기본 기능으로 빌드한다(결정 30). 기본 기능이 `fixtures`를 켜지 못하게 하는 보조 검사가 F1과 F2만큼 비어 있다.

## 확인하지 못한 것

- `report.md`가 없어서 보고서의 주장을 대조하지 못했다. 대조하지 못한 것은 설계 결정과 이유, 붙인 test-gate 마지막 30줄과 전체 gate 요약, 의존성과 lock 변경, 리드에게 요청이다.
- 브리프 "추측 금지" 둘째 항목(main 트리에서 잰 기본 기능 빌드의 값): 구현 에이전트의 `target\gate-full.log`에는 실행 파일이 없는 main 트리의 "none in the workspace"와 1.0 s만 있다. gpui 크레이트의 빌드가 늘어나는지는 지금 트리에서 잴 수 없다. 보고서가 이것을 어떻게 적었는지는 보지 못했다.
- F1의 cargo 동작은 탐침을 돌리지 못했다(권한 거부).
- 전체 gate는 내가 다시 돌리지 않았다. 구현 에이전트의 `gate-full.log` PASS만 보았다.

REVIEW S1-T1 b9396f5cbe9208844f99968c3c34c9a470485729 verdict=수정 필요
