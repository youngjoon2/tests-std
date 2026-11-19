# S1-T1 보고
- rev: 14 | package: S1-T1 | status: done
- branch: pkg/S1-T1 | commit: b9396f5cbe9208844f99968c3c34c9a470485729 | gate: PASS

## 변경 요약

- `tools/lib/RustScan.cs`
  - `FixturePaths(files, texts)`를 새로 넣었다. fixture 모듈 경로를 토큰으로 찾는다(아래 설계 결정 1).
  - `WireFields(file, text, names, keys)`는 두 갈래다.
    - `names`(wire-fields.txt)의 뜻은 예전 그대로다. 이름과 같은 리터럴, 또는 이름을 따옴표 친 리터럴을 거부한다.
    - `keys`(wire-keys.txt)는 JSON 키 꼴만 거부한다. 하나는 리터럴 안의 `"이름"`이나 `\"이름\"` 뒤에 콜론이 오는 경우다(사이의 공백과 `\n` `\r` `\t` 이스케이프는 허용). 다른 하나는 이름과 같은 리터럴 바로 뒤에 토큰 `:`가 오는 경우다(`json!` 매크로의 키).
  - 문화권을 따르던 `StartsWith(string)` 세 곳을 `StringComparison.Ordinal`로 바꿨다. 쓰지 않게 된 `RustLex.Strings`는 지웠다.
- `tools/gate.ps1`
  - 서수 비교 도우미를 두었다: `Test-In`, `Select-Distinct`, `New-OrdinalTable`, `Test-RustFile`. 경로, 패키지 id, 파일 내용, 정책 글을 비교하는 곳은 모두 서수 비교로 바꿨다.
    - 접두어와 확장자: `legacy/`, `.rs`, `crates/hbs_wire/`, `target/`, 중첩 크레이트 접두어.
    - 정책과 범위: `names.json` 면제, scope의 `protected` 대조, glob 캐시와 scope 중복 검사의 키, scope 키워드(switch를 정규식으로), `..`와 `.` 조각.
    - 메타데이터: workspace 구성원 id, path 의존성 디렉터리.
    - clippy 설정: 파일 이름과 내용 대조.
    - dep-info: `legacy\`, `.rs`, 중복 제거.
    - 그 밖: cargo JSON 줄, `-Tree` 최상위 대조, 오류 목록 중복 제거, 줄 번호 계산(`IndexOf(char)`).
  - `layers`
    - `Test-Api`가 크레이트마다 `tests/`와 `src/fixtures/` 밖의 `.rs` 파일에 `FixturePaths`를 돌린다.
    - 새 `Test-FixtureFeatures`는 기본 기능이 `fixtures`에 닿는 크레이트를 거부한다. 자기 기능, 작업공간 의존성의 기능, 다른 기능을 거쳐 닿는 경우가 모두 해당한다. `fixtures`를 요구하는 일반·build 의존성도 거부하고, dev 의존성은 허용한다.
    - 요약 줄에 fixture 경로를 본 파일 수를 더했다.
  - `scans`
    - `Read-WireNames`가 두 목록을 읽는다. 공백, 따옴표, 역슬래시가 든 항목은 파일과 줄을 찍고 실패한다.
    - 요약 줄은 `N wire field names and M wire key names`다.
  - `tests`(full만)
    - `cargo build --workspace --bins --all-features --locked` 다음에 `cargo build --workspace --bins --locked`(기본 기능)를 한 번 더 돌린다.
    - 대상 실행 파일 목록과 걸린 시간을 찍는다. 실패하면 원인 문구와 함께 `FAIL [tests]`가 된다.
- `tools/policy/wire-keys.txt`: 새 파일이다. 머리 주석과 형식만 있고 이름은 없다.
- `tools/test-gate.ps1`
  - 새 사례를 넣었다(아래 기준별).
  - 기존 `full-pass`에 기본 기능 빌드 확인을 더했다.
  - `scans-text`에 NUL 없는 UTF-16 파일을 더했다.
- `tools/README.md`
  - 파일 표, Gate stages 표, "Executables without fixture code", "Text comparison"을 고쳤다.
  - 새 절 "Fixture paths"를 넣었다.
  - Scans의 wire 항목과 UTF-16 문장, Self-tests 목록을 고쳤다.
  - 정책 결정 5를 정정하고 정책 결정 29~32를 더했다.
- `tools/lib/tokens.ps1`: 머리 주석을 실제 동작에 맞췄다. 프로세스는 처음 자리를 잡은 뒤 끝날 때까지 job 안에 있고, 자리를 쥔 동안만 그 프로세스들을 함께 끝낸다.

## 수용 기준별 근거

1. fixture 경로 규칙 (`layers`에서 파일과 줄을 찍음)
   - `fixture-paths-refused`: 아래 네 경로가 각각 `hbs_schema: crates/hbs_schema/src/...:<줄>: [fixtures] uses ...`로 실패한다.
     - 제품 경로: lib.rs의 `hbs_text::fixtures::sample`.
     - 별칭: `use hbs_text as text_crate;` 뒤의 `text_crate::fixtures::sample`.
     - `src` 안 `#[cfg(test)]` 모듈: `use super::*;` 뒤의 `fixtures::wide`.
     - `src/product.rs:2`의 `crate::fixtures::wide`.
   - `fixture-paths-allowed-places`: 같은 실행에서 `[fixtures]` 줄은 정확히 넷이다. 다음은 하나도 나오지 않는다.
     - `tests/schema.rs`: 위쪽 크레이트의 `hbs_text::fixtures`와 자기 크레이트의 `hbs_schema::fixtures`.
     - `src/fixtures/mod.rs`에서 위쪽 크레이트를 부른 `hbs_text::fixtures::sample()`.
     - 기능 뒤의 `pub mod fixtures;` 두 줄.
     - 이름이 `fixtures`인 필드, 인수, 지역 변수(`names.rs`).
   - `fixture-paths-pass`: 거부할 경로만 뺀 같은 크레이트가 core gate 전체를 통과한다(clippy 두 번, `--all-features` 시험).
   - 스캐너 표 `fixtures-1`~`fixtures-20`
     - 걸려야 하는 15가지: `::hbs_plan::`, `use ... as fx`, 묶음 안의 `{fixtures::{self as f}}`, `use super::fixtures::*`, `p::`와 `c::` 별칭, `crate::`, `self::`, `super::super::`, glob 뒤의 `fixtures::`, `$crate::`, `$c::`, 매크로 인수, `<...>::` 안.
     - 걸리면 안 되는 5가지: 모듈 선언, 인수와 지역 변수, 필드와 필드 축약과 멤버, `Self::fixtures()`·`Kind::fixtures::<u8>()`·`fixtures.len()`, 주석·문자열·`fixtures!()`.
2. 기능 없는 빌드 (full)
   - `full-default-features-build`: 실행 파일 `probe`(hbs_link)는 `hbs_text`의 `#[cfg(feature = "fixtures")] pub fn sample_value()`를 부른다. `--all-features` 빌드는 통과하고, 기본 기능 빌드에서 `cannot find function sample_value`와 함께 `FAIL [tests]`가 된다.
   - `full-pass`: 실행 파일이 없는 fixture 작업공간에서 `> cargo build -j 2 --workspace --bins --locked`가 돌고 gate가 PASS다.
   - 지금의 main 트리: 이 가지에서 돌린 전체 gate가 PASS다(아래 출력).
   - (추가, 근거는 설계 결정 3) `fixture-features-refused`, `fixture-features-dev-dependency-passes`.
3. 전송 필드 두 갈래
   - `scans-wire-keys`: fixture의 wire-keys.txt에 `id`, `type`, `value`를 넣었다.
     - 지나감: `hbs_link`의 `"id"`, `"type"`, `"say \"value\" here"`(plain.rs).
     - 실패: `r#"{"id": 1, ...}"#`(keyed.rs:1), `"{\"value\":2}"`(keyed.rs:2), `keys!("value": 1)`(keyed.rs:11).
     - `hbs_wire` 안에 같은 파일을 두면 지나간다(`scans-wire-keys-words-and-hbs_wire-pass`).
   - `scanner-wire-keys-only-as-keys`, `scanner-wire-keys-messages`: 13줄을 줄 단위로 확인한다. 맨 단어, 키가 아닌 인용, 다른 이름, 쉼표가 뒤따르는 인용, 주석은 지나간다.
   - (가) 갈래는 그대로다: 기존 `scanner-wire-fields`, `scans-names-wire-private`.
   - `scans-wire-list-entry`: 공백이나 따옴표가 든 목록 항목은 줄을 찍고 실패한다.
4. 서수 비교
   - `scans-ordinal-paths`: 다음이 모두 잡힌다.
     - `leg<U+00AD>acy/notes.md`의 금지 낱말.
     - `crates/hbs_wi<U+00AD>re/src/lib.rs`의 wire 이름.
     - `tools/policy/na<U+00AD>mes.json`의 금지 낱말.
     - `crates/hbs_link/src/upper.RS`의 wire 이름.
   - `scans-ordinal-rs-extension`: `docs/notes.r<U+00AD>s`는 Rust로 읽히지 않는다. wire 결과가 없고 단계 표지는 0회다.
   - 변이 확인: 같은 fixture에 base(93adee5)의 `gate.ps1`과 `RustScan.cs`를 넣어 돌렸다. 위 넷을 모두 놓치고, `docs/notes.r<U+00AD>s`만 wire로 찍고, 표지를 1회로 센다. 탐침은 `D:\hbstudio-wt\n1\target\probe\ordinal-base`에 있다.
5. 문서 셋
   - README 정책 결정 5: `std`와 `core`만 예약이라고 적었다. `alloc`은 금지 경로가 없어서 이름으로 써도 지나간다. 기존 스캐너 시험의 `alloc` 사례와 같다.
   - README Scans: BOM 없는 UTF-16에 NUL이 없으면 UTF-8로 읽혀 `not valid UTF-8 and no byte order mark`로 실패한다고 적었다. `scans-text-encodings`에 `5C D5 6D AD B4 C5` 파일을 넣어 이 문구로 실패함을 시험한다(읽지 못한 파일이 3에서 4로).
   - `tokens.ps1` 머리 주석: README Build tokens 절과 같은 내용으로 고쳤다.
6. `[test-gate] PASS (210 passed, 0 failed)`(이전 177). 핵심 gate도 PASS다.

## 설계 결정과 이유

1. **fixture 경로는 별칭을 해석하지 않고 토큰 인접으로 찾는다.**
   - 코드에서 fixture 모듈에 닿는 모든 길은 `fixtures`를 `::`로 이은 모듈 조각으로 적는다(`p::fixtures::x`, `$c::fixtures::x`, glob 뒤의 `fixtures::x`). 그래서 별칭, 매크로 변수, glob을 따로 해석하지 않아도 잡힌다.
   - 세는 것: 경로에 `fixtures` 조각이 있는 import, 코드에서 `fixtures` 뒤에 `::`와 이름이 오는 경로, 매크로 토큰 트리 안에서 `::`로 이어진 `fixtures`.
   - 세지 않는 것: 홀로 쓰인 낱말(변수, 필드, 인수, `mod fixtures;`), 매크로 밖에서 `fixtures`로 끝나는 경로(그 이름의 항목, `Self::fixtures()`).
   - 경로가 어느 크레이트를 가리키는지 모르므로 다른 이름의 지역 모듈 `fixtures`와 바깥 크레이트의 `fixtures` 모듈도 걸린다. 엄격한 쪽을 골랐다(README 정책 결정 29). `examples`, `benches`, `build.rs`도 예외가 아니다.
2. **단계는 `layers`다.** 다른 Rust 소스 규칙(API, 모듈 소스)과 같은 곳에서, 빌드 전에 실패한다. 단계 이름, 순서, 마지막 줄은 그대로다.
3. **기본 기능 검사(`Test-FixtureFeatures`)를 더했다.**
   - 기본 기능이 `fixtures`를 켜면 기능 없는 빌드는 아무것도 증명하지 못한다(`default = ["fixtures"]`, 또는 일반 의존성의 `features = ["fixtures"]`).
   - brief가 직접 요구한 검사가 아니라서 리드의 판정을 청한다(아래).
4. **기능 없는 빌드는 full에서 `--all-features` 빌드 다음에 돈다.**
   - 둘째로 돌아야 찍히는 시간이 이 확인이 더하는 값이 된다.
   - `--no-default-features`가 아니라 기본 기능이다(brief의 "기본 기능으로").
   - 실패 문구는 원인을 말한다: 기본 기능 빌드, fixture 없이.
5. **wire 키는 콜론을 요구한다.**
   - 흔한 낱말(`in`, `step`)이 진단 문구에 인용될 때(`expected "in"`)는 지나가야 하기 때문이다.
   - `json!` 꼴(리터럴 뒤의 토큰 `:`)도 손으로 조립한 JSON 객체라서 센다.
   - 두 목록에 같은 이름이 있으면 (가)가 이기고 gate는 실패하지 않는다. 리드가 3.9의 전체 목록을 그대로 옮길 수 있게 하려는 것이다.
6. **`.rs`는 대소문자를 무시하고, 폴더 접두어는 쓴 그대로 비교한다.**
   - Windows는 `mod foo;`에 `Foo.RS`를 연다.
   - 반대로 `Legacy/`처럼 대소문자만 다른 접두어는 훑기에서 빠지지 않고 훑어진다(엄격한 쪽).
   - scope `protected`와 바뀐 경로의 대조는 예전처럼 대소문자를 구분한다.

## gate 출력

핵심 gate (커밋 b9396f5 위에서):
```
[gate] START layers
> cargo metadata --format-version 1 --all-features --locked
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s); fixture paths checked in 50 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 160 files outside legacy/ (160 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names and 0 wire key names; stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
> cargo deny --manifest-path D:\hbstudio-wt\n1\Cargo.toml --metadata-path D:\hbstudio-wt\n1\target\gate-dependencies-2f7977fa7dd848c1b6b4ef379e68570d.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\n1\deny.toml check licenses sources
licenses ok, sources ok
[gate] Selection: owners of changed files []; crate entries []
[gate] START clippy
[gate] Clippy: no crate selected
[gate] START tests
[gate] Tests: no crate selected
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`tools\test-gate.ps1` 마지막 30줄:
```
[test-gate] ok   scans-wire-keys
[test-gate] ok   scans-wire-keys-words-and-hbs_wire-pass
[test-gate] ok   scans-wire-list-entry
[test-gate] ok   scans-ordinal-paths
[test-gate] ok   scans-ordinal-rs-extension
> cargo generate-lockfile --offline
> cargo fmt --all
[test-gate] ok   fixture-paths-refused
[test-gate] ok   fixture-paths-allowed-places
> cargo generate-lockfile --offline
> cargo fmt --all
[test-gate] ok   fixture-paths-pass
> cargo generate-lockfile --offline
[test-gate] ok   fixture-features-refused
[test-gate] ok   fixture-features-dev-dependency-passes
> cargo fmt --all
[test-gate] ok   core-pass
[test-gate] ok   format-crlf
[test-gate] ok   format-rustfmt
> cargo generate-lockfile --offline
     Locking 1 package to latest Rust 1.98.1 compatible version
> cargo fmt --all
[test-gate] ok   dependencies-license
> cargo fmt --all
[test-gate] ok   full-stage-end-marker
[test-gate] ok   full-pass
> cargo generate-lockfile --offline
> cargo fmt --all
[test-gate] ok   full-default-features-build
[test-gate] PASS (210 passed, 0 failed)
```

이 가지에서 돌린 전체 gate의 요약부(커밋 직전의 작업 트리에서 실행했고, 그 내용이 그대로 커밋되었다):
```
[gate] Compiled sources: 169 file(s) from 11 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[tokens] slot-1 of 2 taken; free space 628.4 GB
> cargo build -j 2 --workspace --bins --all-features --locked
warning: target filter `bins` specified, but no targets matched; this is a no-op
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.98s
[gate] Executables with default features (no fixtures): none in the workspace
[tokens] slot-1 of 2 taken; free space 628.4 GB
> cargo build -j 2 --workspace --bins --locked
warning: target filter `bins` specified, but no targets matched; this is a no-op
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.88s
[gate] Executables build with default features too; that build took 1.0 s, a wait for a build slot included
[tokens] slot-1 of 2 taken; free space 628.4 GB
> cargo test -j 2 --workspace --all-features --locked
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.10s
...
[gate] PASS (full: inputs, toolchain, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **잰 값**
  - 지금 main 트리에는 bin 대상이 없다(`hbs_rpc`, `hbs_ui`, `hbs_shell` 모두 lib). 그래서 기능 없는 빌드는 아무것도 빌드하지 않았고 1.0 s(cargo `Finished` 0.88 s)가 걸렸다.
  - gpui 크레이트의 빌드를 늘리는지는 **재지 못했다.** 재려면 gpui에 닿는 bin이 있어야 한다(`hbstudio`가 생긴 뒤).
  - 같은 이유로 S1-C 뒤의 `hbs`, `hbs-sim`에 드는 값도 재지 않았다. gate가 full 실행마다 대상 목록과 시간을 찍으므로 그때 읽을 수 있다.
  - 이 worktree의 `target\`은 비어 있었다. 전체 gate 전에 `tools\cargo.ps1 test --workspace --all-features --locked --no-run`을 한 번 돌렸다(142.6 s). 전체 gate 자체는 81.4 s였다.
- **보지 못하는 것**(README에 적음)
  - `src\fixtures\`에 정의해 밖에서 부르는 매크로. 실행 파일에 대해서는 기능 없는 빌드가 받친다.
  - 매크로 인수로 홀로 넘긴 `fixtures`.
  - `concat!`으로 콜론과 갈라 놓은 키.
- **동작이 달라진 곳**(README 정책 결정 29~32)
  - `.RS` 같은 대문자 확장자도 Rust로 훑는다.
  - `wire-fields.txt`에도 항목 검사가 붙었다.
  - `Scans`와 `Layers` 요약 줄의 문구가 바뀌었다.
- **S1-C와 맞물리는 곳**
  - 병합 뒤에는 `src` 안의 `#[cfg(test)]` 모듈에서 fixture를 부르는 코드가 거부된다. S1-C의 계약 단위 시험이 그렇게 되어 있으면 `tests\`로 옮겨야 한다.
  - `wire-fields.txt`의 머리 주석(S1-C 범위)은 아직 한 갈래만 말한다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **wire-keys.txt를 채우기 전에 확인할 것.**
   - S1-C plan 3.9의 이름(장비 프로토콜과 기록, wire-fields.txt의 16개 제외)을 키로 넣고 지금 트리를 이 스캐너로 훑었다(탐침이며 커밋하지 않음). 89건이 나왔고 모두 `hbs_rpc`다(src 25, tests 64).
   - 이름별: `id` 39, `name` 22, `n` 7, `type` 6, `code` 6, `call` 4, `version` 2, `window`·`message`·`args` 각 1.
   - JSON-RPC 봉투(`id`, `code`, `message`)와 MCP 필드(`name`, `version`)다. 이 이름들을 목록에 넣으면 main이 실패한다.
   - 크레이트별 예외는 이 꾸러미가 만들지 않았다(brief에 없음). 넣을 이름이나 예외를 정해 주기 바란다.
2. **`Test-FixtureFeatures`를 남길지 판정.** 기본 기능과 일반·build 의존성이 `fixtures`를 켜는 것을 거부하는 검사는 brief가 직접 요구하지 않았다. 기능 없는 빌드를 의미 있게 하려고 넣었다(설계 결정 3).
3. **정책 결정 29~32 확인.** 특히 둘을 봐 주기 바란다.
   - 29: 이름이 `fixtures`인 모든 모듈 경로를 센다.
   - 31: 키 꼴에 `json!` 토큰 꼴을 넣고, 인용 뒤에 콜론이 오는 산문도 키로 센다.
4. 참고: S1-C plan C-6은 순수 크레이트에서 `alloc`도 이름으로 못 쓴다고 적는다. gate는 `alloc`을 거부하지 않는다(이번에 정정한 정책 결정 5와 같음).
