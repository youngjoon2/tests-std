# S1-T2 보고
- rev: 14 | package: S1-T2 | status: done
- branch: pkg/S1-T2 | commit: f7447f5b2feeb2bbc243e877dec6d4c7e7c9dc90 | gate: PASS

## 변경 요약

- `tools/test-gate.ps1`
  - fixture 틀의 정책은 이제 test-gate가 직접 만든다(새 절 "fixture policy", `Write-FixturePolicy`).
    - 직접 만드는 파일: `tools/policy/layers.json`(fixture 크레이트와 사례가 쓰는 API 규칙 항목), `names.json`, `wire-fields.txt`(`probe_field`), `wire-keys.txt`(이름 없음), `clippy-pure.toml`, 루트 `clippy.toml`, `crates/hbs_rpc/clippy.toml`.
    - names.json에는 가짜 낱말만 둔다: hex 이름, 식별자, 정규식 인용 형식, 한글 두 낱말, 표식 `ProbeStageStub`.
    - 저장소에서 복사하는 것은 시험 대상 코드(`gate.ps1`, `cargo.ps1`, `lib\*`)와 `deny.toml`, `rustfmt.toml`, `.gitattributes`뿐이다(`$script:CopiedFiles`).
  - 스캐너 사례(`scanner-N-*`, 80건)의 규칙도 같은 layers.json에서 읽는다(`New-RuleFromPolicy`). 저장소 names.json을 읽던 `Get-OldRunnerName`은 지우고 `$script:FixtureNames`로 바꿨다.
  - 목록을 읽고 dependencies 단계 전에 끝나는 사례를 `Test-ListCases`로 묶었다: paths, layers, API 둘, clippy 설정 파일 둘, scans 다섯 묶음, stage-end.
    - 블록은 옮기기만 했고 이름 관련 줄만 바꿨다. 이동은 `git diff --color-moved`로 구분된다.
    - `full-stage-end-marker`는 자기 폴더 `case-stage-end`로 옮겼다. scans에서 실패하는 사례라 실행 파일과 fixture 모듈이 필요 없다.
  - 확인 사례: `New-OtherListsSource`가 저장소와 내용이 다른 목록을 가진 대역 원천을 만든다. 그 원천으로 만든 틀에서 `Test-ListCases`를 한 번 더 돌린다(이름 끝 `.other-lists`, 24건). 대역의 목록은 다음과 같다.
    - wire-fields.txt: 저장소 글 + `id`, `other_field_01`~`16`
    - wire-keys.txt: 저장소 글에서 `except` 줄을 주석으로 빼고 `kind`, `status`를 더함
    - names.json: 다른 낱말 `Fixture`, 다른 표식
    - layers.json: fixture 정책에서 reach와 API 규칙 항목을 비우고, `hbs_files`를 빼고, testBins 항목을 더함
    - `other-lists-differ-from-the-repository`는 이 네 목록이 실제로 저장소 것과 다른지 본다.
  - `scans-wire-keys`
    - 저장소 wire-keys.txt에 `except hbs_rpc`가 없으면 멈추던 throw를 지웠다.
    - 사례가 자기 틀에 `except hbs_rpc`, `id`, `type`, `value`를 넣는다.
    - 요약 줄 기대 `1 wire field names and 3 wire key names`는 그대로다. 이제 그 수는 사례가 정한 fixture 목록의 수다.
  - `clippy-pure-lists`: fixture layers.json에서 순수 규칙을 빼는 치환이 아무것도 바꾸지 못하면 throw한다.
  - 기준 2: 사례 `full-default-build-fixtures-on-no-claim-before-build`를 더했다. 빌드 앞 줄을 기대하던 패턴 넷을 새 줄로 바꿨다.
  - 기준 3: `fixture-features` 사례에 이름을 바꾼 의존 둘을 더했다. 사례 이름은 `fixture-features-renamed-dependency`, `-by-package-name`이다.
    - `hbs_wire`: `txt = { package = "hbs_text" }`, `default = ["txt/extras"]`
    - `hbs_link`: 선택적 `txt`가 fixtures를 요청, `default = ["dep:txt"]`
- `tools/gate.ps1`: 기본 기능 빌드 앞 줄을 `[gate] Executables to build with default features (no --all-features): <목록>`으로 바꿨다(", so without fixtures"를 지움). `Invoke-DefaultFeatureBuild` 머리 주석도 같은 뜻으로 바꿨다. 판정, 단계, 마지막 줄, 종료 코드는 그대로다.
- `tools/README.md`: 다음을 고쳤다.
  - 경로 출력 문장(이전 129행)
  - 빌드 앞뒤 줄의 설명
  - 단계 표의 tests 행
  - Self-tests 절: fixture 정책, 다른 목록으로 다시 돌리기, Covered 목록

## 수용 기준별 근거

1. 목록의 이름 수와 내용에 기대지 않는다.
   - 네 목록과 clippy 설정은 fixture가 직접 만든다.
   - test-gate.ps1에서 저장소의 `tools\policy\`를 읽는 곳은 `New-OtherListsSource` 하나다. 그 글은 다른 목록을 만들고 저장소 것과 견주는 데만 쓰고, 틀에는 들어가지 않는다.
   - 확인 사례: 다른 목록의 원천에서 만든 틀에서 같은 24 사례가 통과한다(아래 마지막 30줄).
   - 변이 확인(커밋하지 않음, `target\s1t2-mutation\`)
     - New-Template이 원천의 네 목록을 틀에 복사하게 바꾼 사본을 돌렸다. `.other-lists` 25건 가운데 15건이 실패했다.
     - layers.json 때문에: `layers-violations`, `api-violations`, `api-pure-bypass-forms`
     - names.json 때문에: `paths-hide-banned-term-in-path`, `scans-names-wire-private`, `scans-text-encodings`, `-terms-across-white-space`, `-term-in-path`, `scans-ordinal-paths`, `-rs-extension`, `full-stage-end-marker`
     - wire 목록 때문에: `scans-wire-keys` 넷
     - 즉 이 사례는 "틀이 저장소의 목록을 가져간다"는 변이를 잡는다.
   - 같은 식으로 기대던 사례(모두 위 방식으로 고침):
     - wire 목록
       - `scans-wire-keys`: 요약 줄의 수가 저장소 목록을 따라갔고, `except hbs_rpc`가 없으면 throw했다.
       - 틀을 쓰는 모든 사례: 저장소 이름이 fixture 문자열과 같으면 scans에서 실패했다. 예: `fixtures`는 `#[cfg(feature = "fixtures")]`에, `id`나 `type`은 plain.rs에 걸린다.
     - names.json
       - 첫 hex 낱말(대소문자 무시, 4자 이상 가정): `paths-hide-banned-term-in-path`, `scans-names-wire-private`, `scans-do-not-print-terms`, `scans-text-encodings`, `scans-text-term-in-path`, `scans-text-do-not-print-terms`, `scans-ordinal-paths`
       - why 글: `scans-names-wire-private`의 `old vocabulary`와 영문 인용 형식
       - 공백이 있는 첫 text 낱말과 영문 인용 정규식: `scans-text-terms-across-white-space`. 낱말이 없으면 하네스 오류였다.
       - stageStubMarker: `full-stage-end-marker`, `full-pass`, `scans-ordinal-rs-extension`
       - 틀을 쓰는 모든 사례: 새 낱말이 fixture 글과 맞으면 실패했다.
     - layers.json
       - 스캐너 사례 80건 전부. 예: knowledge의 `hbs_rpc::LaunchSpec`, `hbs_rpc::connect`. README 결정 15가 hbs_rpc 재작업 때 바뀐다고 적은 이름이다.
       - `layers-violations`: 계층 순서, `hbs_files`, `hbs_extra` 부재, reach, `pureDevExternal`
       - API 규칙: `api-violations`, `api-pure-bypass-forms`, `sources-legacy-path(-full)`, `fixture-paths-refused`
       - `clippy-pure-lists`: `"appliesTo": ["@pure"],`를 글자 그대로 치환했다.
       - `core-pass`, `fixture-paths-pass`: testBins.map에 `hbs_text`, `hbs_schema`, `hbs_wire` 항목이 생기면 fixture에 없는 패키지를 빌드하려 했다.
       - 틀을 쓰는 모든 사례: fixture 크레이트의 의존이 저장소 deps에 허용되어야 했다.
     - clippy-pure.toml(+ 같아야 하는 루트 clippy.toml)
       - `clippy-config-files`: `Command::status` 항목
       - `clippy-pure-lists`: 항목 넷
       - `clippy-config-warning`: `disallowed-methods = [` 글
       - `clippy-spawn-through-rpc`, `clippy-allow-is-refused`: 루트의 `Command::spawn`
       - `core-pass`, `fixture-paths-pass`, `full-pass`: 모든 항목이 툴체인에서 풀려야 했다.
2. 기본 기능 빌드의 앞 줄은 단정하지 않는다.
   - `full-fixtures-on` 출력:
     ```
     [gate] Executables to build with default features (no --all-features): probe (hbs_link)
     [gate]   hbs_text (lib target hbs_text) was built with the features [extras, fixtures]; fixtures must stay off without --all-features
     [gate] FAIL [tests]: the default-feature build of the executables did not show them building without fixture code (1 problem(s) listed above)
     ```
   - 새 사례는 다음을 본다: 빌드 앞 줄이 정확히 이 한 줄이고, 출력 어디에도 `without fixtures`가 없다.
   - 잡는 변이: 앞 줄에 단정을 되돌리는 것.
3. README 문장이 실제 출력과 같다.
   - 고친 문장은 다음과 같다.
     - 시작 크레이트의 기능은 이름으로 찍는다.
     - 선택적 의존은 매니페스트의 키로 `dep:<key>`처럼 찍는다.
     - 다른 크레이트의 단계는 그 패키지 이름을 앞에 붙인다. 매니페스트가 의존을 다른 키로 불러도 같다(예: `txt/extras` → `hbs_text/extras`).
   - 실제 출력:
     ```
     hbs_wire: its default features turn on fixtures (default -> hbs_text/extras -> hbs_text/fixtures)
     hbs_link: its default features turn on fixtures (default -> dep:txt -> hbs_text/fixtures)
     ```
   - 두 사례가 이 출력을 고정한다. 잡는 변이: 매니페스트 키로 찍는 것, 또는 선택적 의존을 패키지 이름으로 찍는 것.
4. 건수와 gate
   - `[test-gate] PASS (249 passed, 0 failed)`, 종료 코드 0.
   - 221건에서 28건 늘었다: 새 사례 4건과 `.other-lists` 24건.
   - 핵심 gate는 PASS다.
   - 두 실행 모두 커밋한 내용 그대로에서 돌렸다.

## 설계 결정과 이유

1. 목록을 복사하고 기대값을 계산하는 대신 직접 만든다.
   - "어떤 내용이든"을 만족하려면 복사하면 안 된다. 기대값을 목록에서 계산해도, 저장소 이름이 fixture 문자열과 우연히 같으면 실패한다.
   - wire 스캔은 `.rs`만 읽는다. 그래서 저장소 gate도 test-gate.ps1에서 이런 충돌을 미리 잡지 못한다.
   - AGENTS.md 12절의 "fixture는 손으로 만든 값"과도 맞는다.
2. clippy-pure.toml과 루트 clippy.toml도 직접 만든다.
   - clippy-pure.toml은 정책 파일이고 사례가 그 항목에 기댔다.
   - 루트 clippy.toml과 블록 밖이 같아야 하므로 둘을 함께 만든다.
3. 다시 돌리는 범위는 목록을 읽고 dependencies 전에 끝나는 사례로 한정했다.
   - 이 사례들은 빌드가 없어 몇 분이면 끝난다.
   - 빌드하는 사례까지 넣으면 실행 시간이 거의 두 배가 된다.
   - 네 목록 각각이 새면 이 묶음에서 실패가 난다(변이 확인).
4. 대역 목록은 이렇게 만들었다.
   - wire 둘은 저장소 글에 이름을 더하고 except를 빼서 만든다. S1-C와 주도 세션의 계획된 변경을 흉내 낸 것이다.
   - names.json과 layers.json은 저장소 JSON을 해석하지 않는다. 해석하면 확인 사례가 저장소 JSON의 구조에 기대게 된다.
5. 가짜 낱말과 표식
   - `zephyrprobe`, `ProbeOldKey`, `probe cite 0N`, `ProbeStageStub`은 복사하는 파일에 없다(grep으로 확인).
   - 옛 실행 도구의 실제 이름은 fixture 파일에 더 쓰이지 않는다.
   - 한글 낱말은 test-gate.ps1을 ASCII로 두려고 코드 포인트로 만들고, names.json에는 `\u` 이스케이프로 적는다.
6. 빌드 앞 줄은 아는 것만 말한다. fixtures가 꺼졌는지는 빌드 뒤 줄이 cargo 보고로 말한다.

## gate 출력

핵심 gate, 원문:
```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S1-T2\scope.txt base=7c71a739503073f36cadfdcc38c07cd3152a97f8; 3 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 3 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
> cargo fmt --all -- --check
[gate] START layers
> cargo metadata --format-version 1 --all-features --locked
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s); fixture paths checked in 50 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 160 files outside legacy/ (160 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
> cargo deny --manifest-path D:\hbstudio-wt\n1\Cargo.toml --metadata-path D:\hbstudio-wt\n1\target\gate-dependencies-1bbbbb9055954db7bedb6fcf26389124.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\n1\deny.toml check licenses sources
licenses ok, sources ok
[gate] Selection: owners of changed files []; crate entries []
[gate] START clippy
[gate] Clippy: no crate selected
[gate] START tests
[gate] Tests: no crate selected
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

test-gate 마지막 30줄, 원문(전체: `D:\hbstudio-wt\n1\target\s1t2-test-gate.log`):
```
> cargo fmt --all
[test-gate] ok   layers-violations.other-lists
> cargo fmt --all
[test-gate] ok   api-violations.other-lists
> cargo fmt --all
[test-gate] ok   api-pure-bypass-forms.other-lists
> cargo fmt --all
[test-gate] ok   clippy-config-files.other-lists
[test-gate] ok   clippy-config-empty-spawn-ban.other-lists
> cargo fmt --all
[test-gate] ok   scans-names-wire-private.other-lists
[test-gate] ok   scans-wire-allowed-in-hbs_wire.other-lists
[test-gate] ok   scans-do-not-print-terms.other-lists
[test-gate] ok   scans-text-encodings.other-lists
[test-gate] ok   scans-text-binary-not-read.other-lists
[test-gate] ok   scans-text-utf16-valid-as-utf8.other-lists
[test-gate] ok   scans-text-terms-across-white-space.other-lists
[test-gate] ok   scans-text-term-in-path.other-lists
[test-gate] ok   scans-text-do-not-print-terms.other-lists
> cargo fmt --all
[test-gate] ok   scans-wire-keys.other-lists
[test-gate] ok   scans-wire-keys-words-and-hbs_wire-pass.other-lists
[test-gate] ok   scans-wire-keys-except-crate.other-lists
[test-gate] ok   scans-wire-keys-except-crate-passes-keys.other-lists
[test-gate] ok   scans-wire-list-entry.other-lists
[test-gate] ok   scans-ordinal-paths.other-lists
[test-gate] ok   scans-ordinal-rs-extension.other-lists
> cargo fmt --all
[test-gate] ok   full-stage-end-marker.other-lists
[test-gate] PASS (249 passed, 0 failed)
```

## 계약과 다른 점, 남은 것

- 계약은 그대로다: 단계 이름과 순서, 마지막 줄, 종료 코드, 정책 파일 형식. `tools\policy\`는 고치지 않았다.
- test-gate가 더는 보지 않는 것:
  - 저장소 clippy-pure.toml의 항목이 툴체인에서 풀리는지. main(hbs_rpc, hbs_ui, hbs_shell)에는 순수 크레이트가 없어서 실제 gate도 지금은 이것을 보지 않는다. S1-C가 순수 크레이트를 들이면 실제 gate가 매번 본다.
  - 저장소 names.json과 layers.json의 특정 항목. 이 파일들의 형식은 실제 gate가 매번 읽어서 본다.
- 여전히 복사하는 것과 그것에 기대는 사례:
  - `deny.toml`: `dependencies-license`는 GPL-3.0-only가 허용 목록에 없어야 하고, 통과 사례는 `[licenses.private] ignore = true`가 있어야 한다.
  - `rustfmt.toml`, `.gitattributes`
  - 이것들은 정책 목록이 아니어서 범위에서 뺐다.
- test-gate.ps1 diff의 +498/-221 대부분은 블록 이동이다.

## 의존성과 lock 변경

없음

## 리드에게 요청

- 브리프는 "다른 정책 파일"로 names.json과 layers.json만 이름 댔다. 나는 tools/policy/clippy-pure.toml(+ 루트 clippy.toml)도 같은 기준으로 보고 fixture에서 직접 만들었다.
  - 의도와 다르면 clippy 설정을 다시 복사하고, 항목에 기대는 세 사례만 따로 고칠 수 있다: `clippy-config-files`, `clippy-pure-lists`, `clippy-config-warning`.
- 위의 공백: main에 순수 크레이트가 들어오기 전까지는, 저장소 clippy-pure.toml이 툴체인에서 풀리는지 어느 시험도 보지 않는다.
