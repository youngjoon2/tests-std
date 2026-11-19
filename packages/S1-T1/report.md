# S1-T1 보고
- rev: 14 | package: S1-T1 | status: done
- branch: pkg/S1-T1 | commit: 2fc3dc34e8658e115f312a009c63b6aaf44b2c7e | gate: PASS

(하네스가 D:\hbstudio-wt\coord\packages\S1-T1\report.md 쓰기를 막았다. brief의 "보고" 절대로 같은 내용을 이 메시지에 넣는다. 그 파일에는 아직 지난 회차 보고(b9396f5)가 들어 있다. 주도 세션이 이 글로 바꿔 넣어야 한다.)

## 변경 요약

수정 회차다(`fix.md`, reviewed_commit b9396f5). b9396f5 위에 커밋 2fc3dc3 하나를 더했다. worktree는 깨끗하다.

결함별로 한 일:

- **F1 고침.**
  - 리뷰가 말한 cargo 동작을 탐침으로 확인했다(`D:\hbstudio-wt\n1\target\probe\s1t1-fix`). `required-features = ["extra"]`인 bin은 `cargo build --workspace --bins`에서 말없이 빠지고, 종료 코드는 0이다.
  - full 모드의 기본 기능 빌드를 새 함수 `Invoke-DefaultFeatureBuild`로 옮겼다. 빌드는 `--message-format=json`으로 돈다.
  - 무엇이 빌드되었는지는 cargo의 `compiler-artifact` 보고로 판정한다. fresh 산출물도 보고된다는 것을 탐침으로 확인했다.
  - 작업공간의 bin target이 산출물에 없으면 `tests`가 실패한다. 실패 문구는 실행 파일 이름과 `required-features`를 찍는다.
  - 빌드 전에는 "빌드할" 실행 파일을 찍는다. "빌드했다"는 줄은 산출물로 확인한 뒤에만 찍는다.
  - `layers`의 `Test-FixtureFeatures`는 bin의 `required-features`도 경로의 시작으로 본다. 그 경로가 `fixtures`에 닿으면 모든 모드에서 실패한다.
- **F2 고침.**
  - 같은 탐침에서 확인했다. `a = { path, features = ["extras"] }`이고 `extras = ["fixtures"]`이면, 기본 기능 빌드가 `a`를 `features: ["extras","fixtures"]`로 보고한다.
  - `Test-FixtureFeatures`를 새 함수 `Get-FeatureSteps`와 함께 다시 썼다. 작업공간 크레이트 전체의 기능 그래프를 따라간다.
    - 시작점: 기본 기능, 선택적이 아닌 normal·build 의존 선언이 요구하는 기능, bin의 `required-features`.
    - 따라가는 것: 자기 기능, `x/name`, `x?/name`, `dep:x`, 선택적 의존의 이름. 선택적 의존이 켜지면 그 선언이 요구하는 기능도 따라간다. 크레이트와 단계 수에 제한은 없다.
    - 다른 크레이트의 `default`는 그 크레이트의 시작점이므로 다시 따라가지 않는다. 그래서 한 경로는 한 번만 찍힌다.
    - 출력 예: `hbs_link -> hbs_text (normal) asks for features that turn on fixtures (hbs_text/extras -> hbs_text/fixtures)`.
  - full 모드의 기본 기능 빌드가 둘째 방어선이다. cargo가 어느 작업공간 크레이트를 `fixtures` 기능으로 빌드했다고 보고하면 실패한다.
  - README "Executables without fixture code"(옛 103행)와 결정 30을 실제 동작에 맞췄다.
- **F3 고침.** README Scans의 문장을 고쳤다.
  - NUL 없는 BOM 없는 UTF-16은 대개 `not valid UTF-8 and no byte order mark`로 실패한다.
  - 일부는 우연히 유효한 UTF-8이다(`C3 AC C3 AC C3 AC`). 그런 파일은 다른 글자로 읽혀 통과하고, 그 안의 진짜 낱말은 보이지 않는다.
  - 사례를 `scans-text`에 넣었다.
- **수용 기준 3 보완(주도 세션의 결정).**
  - `wire-keys.txt`는 `except <crate>` 줄을 받는다. 그 작업공간 크레이트의 파일에서는 키 꼴을 검사하지 않는다. 크레이트의 파일은 그 디렉터리에 있는 파일이고, 안쪽에 든 다른 크레이트의 디렉터리는 빠진다.
  - `hbs_wire`는 예전처럼 늘 빠진다.
  - (가) 목록(`wire-fields.txt`)은 예외 크레이트에서도 그대로 거부한다.
  - 다음 줄은 줄 번호와 함께 실패한다: 없는 크레이트를 적은 `except`, 크레이트가 하나가 아닌 `except`, `wire-fields.txt`에 든 `except`.
  - `wire-keys.txt`에는 형식, 머리 주석, `except hbs_rpc`와 그 이유(주석)만 넣었다. 이름은 넣지 않았다.
  - scans 요약 줄 끝에 `(as keys also allowed in hbs_rpc)`가 붙는다.

파일별:

- `tools/gate.ps1`
  - 새 함수: `Get-FeatureSteps`, `Invoke-DefaultFeatureBuild`, `Get-OwnerCrate`.
  - 다시 쓴 것: `Test-FixtureFeatures`.
  - 고친 것: `Read-WireNames`에 `-Excepts`를 더했고, `Test-Scans`가 `$model`을 받는다. 머리 주석도 고쳤다.
- `tools/policy/wire-keys.txt`: 형식, `except hbs_rpc`와 그 이유.
- `tools/test-gate.ps1`
  - 새 사례 11건.
  - 기대 문구를 바꾼 사례 넷: `fixture-features-refused`, `full-pass`, `full-default-features-build`, `scans-wire-keys`.
- `tools/README.md`
  - 파일 표와 Gate stages 표.
  - "Executables without fixture code"를 다시 썼고, "The `fixtures` feature in the manifests" 항목을 새로 넣었다.
  - Text files의 UTF-16 문장, Wire fields 절, Self-tests 목록.
  - 결정 30을 고쳤고 결정 33을 새로 넣었다.
- `RustScan.cs`와 `tokens.ps1`은 이번 회차에 바꾸지 않았다.

## 수용 기준별 근거

1. 바꾸지 않았다. fixture-paths 사례 셋과 스캐너 표 20건이 그대로 통과한다.
2. 기능 없는 빌드
   - `full-required-features`
     - 입력: bin `probe`(hbs_link)에 `required-features = ["extra"]`가 있고, `extra`는 기본 기능이 아니다. layers는 통과한다.
     - 결과: `executable probe (hbs_link) was not built (required-features [extra]): cargo skips a bin whose required features are off ...`로 `FAIL [tests]`.
     - `-not-claimed`: "Executables built with default features" 줄이 없다.
   - `full-default-build-fixtures-on`
     - 준비: fixture의 gate 사본에서 `Test-FixtureFeatures` 호출 줄을 지웠다.
     - 입력: hbs_link가 hbs_text에 `features = ["extras"]`로 의존한다. bin은 `#[cfg(feature = "fixtures")]` 함수를 부르고, 빌드는 성공한다.
     - 결과: `hbs_text (lib target hbs_text) was built with the features [extras, fixtures]; fixtures must stay off without --all-features`로 `FAIL [tests]`. `-not-claimed`도 통과한다.
   - layers 사례 셋: `fixture-features-through-dependency-features`, `-bin-requires-fixtures`, `-each-route-once`. 아래 다섯 경로가 각각 정확히 한 번 찍힌다.
     - hbs_link의 normal 의존이 `extras`를 요구한다.
     - hbs_wire `default = ["hbs_text/extras"]`.
     - hbs_schema `default = ["hbs_text?/extras"]`.
     - hbs_script `default = ["dep:hbs_text"]`. 그 선택적 선언이 `fixtures`를 요구한다.
     - hbs_link bin의 `required-features = ["fixtures"]`.
     - 통과하는 대조군: hbs_catalog. 선택적 선언이 `fixtures`를 요구하지만, 그 의존을 켜는 것은 자기 `fixtures`뿐이다(S1-C의 hbs_record 모양).
   - `full-pass`
     - fixture 모듈을 가진 크레이트 위에서 bin `probe`를 기본 기능으로 빌드한다.
     - 기대 줄: `Executables built with default features: probe (hbs_link); 4 workspace crate(s) built, none with fixtures on`.
     - 산출물 대조가 깨지면 이 사례가 잡는다.
   - `full-default-features-build`: 컴파일 오류로 실패한다. `-not-claimed`도 통과한다.
   - main 트리: 이 가지(2fc3dc3)에서 돌린 전체 gate가 PASS다.
3. 전송 필드
   - `scans-wire-keys`
     - fixture 목록은 `id`, `type`, `value`에 저장소의 `except hbs_rpc`를 더한 것이다.
     - hbs_link의 키 꼴 셋은 실패한다.
     - 같은 `keyed.rs`를 hbs_rpc에 두면 통과한다(`scans-wire-keys-except-crate-passes-keys`).
     - hbs_rpc의 `"probe_field"`는 (가) 목록이라 실패한다(`scans-wire-keys-except-crate`).
   - `scans-wire-list-entry`는 다섯 문제가 각각 줄 번호와 함께 실패하는 것을 확인한다.
4. 바꾸지 않았다. 새 비교도 서수 비교다: `StartsWith`는 Ordinal, 이름 대조는 `Test-In`, 표는 ordinal.
5. F3 문서와 사례 `scans-text-utf16-valid-as-utf8`이 있다. 이 사례에서 binary는 9, unreadable은 4로 그대로다. 그러니 이 파일은 text로 세어졌다.
6. `[test-gate] PASS (221 passed, 0 failed)`. 지난 회차는 210, 처음은 177이었다. 핵심 gate는 PASS다.

## 설계 결정과 이유

1. **기본 기능 빌드의 판정은 cargo의 보고로 한다.**
   - "빌드했다"와 "fixtures 없음"은 실제 산출물과 그 기능 목록에서만 나온다. layers의 매니페스트 모형은 그보다 먼저 막는 경고다.
   - `--bin <name>`으로 이름을 대어 빌드하면 cargo의 오류를 얻을 뿐이다. 산출물 대조는 F1과 F2를 한 곳에서 판정한다.
2. **`required-features`가 무엇이든, 기본 기능에서 빌드되지 않는 bin은 실패한다.**
   - gate가 그 bin이 fixture 없이 빌드된다고 말할 수 없기 때문이다(엄격한 쪽, 결정 30).
   - 계획된 bin(hbs, hbs-sim, hbs-peer)에는 `required-features`가 없다.
3. **layers 경로 탐색의 세부**
   - `x?/name`은 x가 켜진 것처럼 센다(엄격한 쪽).
   - 선택적 의존의 선언은 경로 위의 기능이 그 의존을 켤 때만 센다. 그래서 hbs_record 모양은 통과한다. 리뷰의 "계약의 문제" 1이 이것으로 풀린다.
   - 다른 크레이트의 `default`는 다시 따라가지 않는다. 그래도 시작점들의 도달 범위를 합하면 전체 도달 범위와 같고, 한 경로는 한 번만 찍힌다.
4. **둘째 방어선의 시험**
   - fixture gate 사본에서 layers 호출 한 줄을 지운다.
   - 지울 줄이 없으면 하네스가 실패한다.
   - 기존 시험이 정책 규칙을 빼고 clippy 목록을 시험하는 것과 같은 방식이다.
5. **wire-keys 예외**
   - 형식은 `except <crate>`다. 공백이 든 이름은 본래 오류이므로 이름과 겹치지 않는다.
   - 크레이트는 metadata의 구성원 이름과 대조한다. 파일의 크레이트는 가장 긴 크레이트 디렉터리로 정한다.
   - 없는 크레이트를 적으면 실패한다. 아무것도 빼지 않고 넘어가지 않는다(결정 33).

## gate 출력

핵심 gate(2fc3dc3 위에서, `target\gate-core-fix.log`):
```
[gate] Layers: 3 workspace crate(s) checked against the policy; API rules applied to 3 crate(s); fixture paths checked in 50 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 160 files outside legacy/ (160 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
licenses ok, sources ok
[gate] Selection: owners of changed files []; crate entries []
[gate] START clippy
[gate] Clippy: no crate selected
[gate] START tests
[gate] Tests: no crate selected
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`tools\test-gate.ps1` 마지막 30줄(`target\test-gate-fix1.log`):
```
[test-gate] ok   fixture-features-dev-dependency-passes
> cargo generate-lockfile --offline
[test-gate] ok   fixture-features-through-dependency-features
[test-gate] ok   fixture-features-bin-requires-fixtures
[test-gate] ok   fixture-features-each-route-once
> cargo fmt --all
[test-gate] ok   core-pass
[test-gate] ok   format-crlf
[test-gate] ok   format-rustfmt
> cargo generate-lockfile --offline
     Locking 1 package to latest Rust 1.98.1 compatible version
> cargo fmt --all
[test-gate] ok   dependencies-license
> cargo generate-lockfile --offline
> cargo fmt --all
[test-gate] ok   full-stage-end-marker
[test-gate] ok   full-pass
> cargo generate-lockfile --offline
> cargo fmt --all
[test-gate] ok   full-required-features
[test-gate] ok   full-required-features-not-claimed
> cargo generate-lockfile --offline
> cargo fmt --all
[test-gate] ok   full-default-build-fixtures-on
[test-gate] ok   full-default-build-fixtures-on-not-claimed
> cargo generate-lockfile --offline
> cargo fmt --all
[test-gate] ok   full-default-features-build
[test-gate] ok   full-default-features-build-not-claimed
[test-gate] PASS (221 passed, 0 failed)
```

이 가지에서 돌린 전체 gate의 요약부(2fc3dc3 위에서, `target\gate-full-fix.log`, 전체 28.3 s):
```
[gate] Compiled sources: 169 file(s) from 11 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[tokens] slot-1 of 2 taken; free space 628.4 GB
> cargo build -j 2 --workspace --bins --all-features --locked
warning: target filter `bins` specified, but no targets matched; this is a no-op
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.21s
[gate] Executables to build with default features (no --all-features, so without fixtures): none in the workspace
[tokens] slot-1 of 2 taken; free space 628.4 GB
> cargo build -j 2 --workspace --bins --locked --message-format=json
warning: target filter `bins` specified, but no targets matched; this is a no-op
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.84s
[gate] Executables built with default features: none in the workspace; 0 workspace crate(s) built, none with fixtures on; that build took 1.0 s, a wait for a build slot included
[tokens] slot-1 of 2 taken; free space 628.4 GB
> cargo test -j 2 --workspace --all-features --locked
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.38s
...
[gate] PASS (full: inputs, toolchain, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **잰 값**
  - main 트리에는 bin이 없다. 기본 기능 빌드가 1.0 s 걸렸다(cargo가 찍은 시간은 0.84 s).
  - gpui 크레이트 빌드가 늘어나는지는 재지 못했다. gpui에 닿는 bin이 아직 없다.
  - S1-C 뒤의 bin 셋(hbs, hbs-sim, hbs-peer)에 드는 값도 재지 않았다. gate가 실행할 때마다 대상, 빌드된 크레이트 수, 시간을 찍으므로 그때 읽으면 된다.
- **동작이 달라진 곳**
  - 결정 30: 선택적 선언은 그 의존이 켜질 때만 센다. bin의 `required-features`도 본다. 빌드되지 않는 bin은 무엇이든 실패한다.
  - 결정 33: `except` 줄이 새로 생겼다.
  - full 모드의 기본 기능 빌드가 JSON 출력으로 돌고, 문구가 바뀌었다.
  - scans 요약 줄에 예외 크레이트가 붙는다.
- **보지 못하는 것**
  - layers는 외부 크레이트의 기능을 따라가지 않는다. 외부 크레이트는 작업공간 크레이트에 의존할 수 없다.
  - `x?/name`은 엄격한 쪽으로 센다.
  - 실제로 켜진 것은 full 모드에서 cargo의 보고로 판정한다.
- **S1-C와 맞물리는 곳**: 지난 보고 그대로다. `src` 안 `#[cfg(test)]`에서 fixture를 부르는 코드는 거부된다. `wire-fields.txt`의 머리 주석은 한 갈래만 말한다.
- 탐침은 `D:\hbstudio-wt\n1\target\probe\s1t1-fix`에 있고 커밋하지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **report.md 교체.** 하네스가 report.md 쓰기를 막았다. 이 글을 `D:\hbstudio-wt\coord\packages\S1-T1\report.md`에 넣어 주기 바란다.
2. **wire-keys.txt를 채울 때.** 지난 탐침에서 나온 89건은 모두 hbs_rpc였다. 이제 hbs_rpc는 키 꼴 검사에서 빠진다. 다만 예외를 둔 상태에서 같은 이름 목록으로 다시 훑지는 않았다.
3. **결정 30(바뀜)과 33(새것)을 확인해 주기 바란다.** 특히 둘이다.
   - fixture와 무관한 `required-features`라도, 그 bin은 전체 gate를 실패시킨다.
   - 선택적 의존의 선언은 그 의존이 켜질 때만 센다.
4. **참고(지난 보고 4와 같음).** S1-C C-6은 순수 크레이트에서 `alloc`을 이름으로 쓸 수 없다고 적는다. 그러나 gate는 `alloc`을 거부하지 않는다.
