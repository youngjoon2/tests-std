# S1-T1 검토
- reviewed_commit: 2fc3dc34e8658e115f312a009c63b6aaf44b2c7e | base: 93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc | verdict: PASS

## 수행한 검증

- 수정 회차다. 읽은 것: worktree의 `AGENTS.md`(rev 14), `brief.md`, `scope.txt`, `fix.md`, 이전 `review.md`, `report.md`. `report.md`는 1회차 그대로다(아래 "확인하지 못한 것").
- `git diff b9396f5 2fc3dc3`의 4개 파일을 끝까지 읽었다: `tools/gate.ps1`, `tools/README.md`, `tools/test-gate.ps1`, `tools/policy/wire-keys.txt`.
  - 넷 다 `scope.txt`의 `protected` 줄에 있다. `layers.json`과 `wire-fields.txt`는 바뀌지 않았다. `RustScan.cs`와 `tokens.ps1`은 이번 회차에 바뀌지 않았다.
  - 바뀐 것은 F1~F3과 `fix.md`의 예외 보완뿐이다.
  - `.ps1` 셋과 `wire-keys.txt`는 ASCII만 있고 CR이 없다. diff에 private 값(사용자 경로, 주소, 포트)이 없다.
- 이 커밋에서 `tools\test-gate.ps1`을 직접 돌렸다. HEAD는 2fc3dc3이고 트리는 깨끗했다. 결과는 `[test-gate] PASS (221 passed, 0 failed)`, 종료 코드 0이다(로그 `target\review2-test-gate.log`). 돌린 뒤에도 트리는 깨끗하다.
- 사례 로그(`target\gate-selftest\logs\`)에서 실제 출력을 확인했다.
  - `full-required-features`: `executable probe (hbs_link) was not built (required-features [extra])`가 찍히고 `FAIL [tests]`다. "Executables built" 줄은 없다. 1회차에 탐침하지 못한 cargo 동작도 이 사례가 보여 준다: required-features가 꺼진 bin을 cargo가 종료 코드 0으로 건너뛴다.
  - `full-fixtures-on`: fixture 사본 gate에서 `Test-FixtureFeatures` 호출을 뺀 경우다. `hbs_text (lib target hbs_text) was built with the features [extras, fixtures]`가 찍히고 `FAIL [tests]`다.
  - `full-pass`: `probe (hbs_link)`, 작업공간 크레이트 4개, fixtures가 켜진 것 없음, PASS.
  - `fixture-routes`: 다섯 경로가 한 번씩 나오고 `hbs_catalog`는 나오지 않는다.
  - `scans-wire-keys`: `hbs_rpc/src/keyed.rs`는 찍히지 않고 `hbs_rpc/src/field.rs`의 `wire-fields.txt` 이름은 찍힌다. 요약 줄에 `(as keys also allowed in hbs_rpc)`가 있다.
- 탐침 (a): `case-full`의 fixture gate를 full로 한 번 더 돌렸다(`target\review2-full-fresh.log`). 모든 단위가 이미 빌드된 상태다. 기본 기능 빌드는 cargo가 fresh 단위에도 산출물을 보고해서 `probe (hbs_link); 4 workspace crate(s) built`와 PASS를 냈다.
- 탐침 (b): 메모리 안에서만 돌렸다. `gate.ps1`의 함수를 AST로 꺼내 합성 매니페스트 모델에 돌렸고, 파일도 cargo도 쓰지 않았다.
  - `Test-FixtureFeatures`가 거부한 것:
    - 이름을 바꾼 의존(`txt` → `hbs_text`, `default = ["txt/extras"]`)
    - `extras`를 요청한 build 의존
    - 선택적 의존의 약하지 않은 `x/extras`
    - 중간 크레이트의 기능을 거치는 경로(`hbs_d -> hbs_m [foo]`, `foo = ["hbs_text/extras"]`)
    - bin의 `required-features = ["hbs_text/extras"]`
  - 계획 6장의 `hbs_record` 모양은 0건이다. 선택적 의존을 자기 `fixtures`만 켜고, `hbs_wire`의 dev 의존이 `fixtures`를 요청하는 모양이다.
  - `Get-OwnerCrate`: 중첩 크레이트의 파일은 안쪽 크레이트로 판정된다. `crates/hbs_rpc2/`는 `hbs_rpc`가 아니다. U+00AD가 든 경로는 어느 크레이트도 아니다.
- 구현 에이전트가 `target\`에 남긴 로그를 보았다.
  - `gate-core-fix.log`: 00:14:36에 끝났고(커밋은 00:14:23) `[gate] PASS (core: ...)`다.
  - `gate-full-fix.log`: `[gate] PASS (full: ...)`다. 기본 기능 빌드 줄은 `none in the workspace; 0 workspace crate(s) built, none with fixtures on; that build took 1.0 s`다.
- 새 시험과 각각이 잡는 변이:
  - `scans-text-utf16-valid-as-utf8`: 우연히 UTF-8인 BOM 없는 UTF-16을 찍거나 읽지 못한 것으로 세는 변경. 문서와 동작이 갈라지는 것을 잡는다.
  - `scans-wire-keys-except-crate`: 예외가 `wire-fields.txt` 이름에도 걸리는 변이.
  - `scans-wire-keys-except-crate-passes-keys`: `except` 줄을 무시하는 변이.
  - `scans-wire-list-entry`(확장): `except` 줄 검증을 빼는 변이, `wire-fields.txt`가 `except`를 받는 변이.
  - `fixture-features-through-dependency-features`: 다른 크레이트의 기능, 약한 항목, 선택적 의존을 따라가지 않는 변이(F2).
  - `fixture-features-bin-requires-fixtures`: bin의 `required-features`를 보지 않는 변이.
  - `fixture-features-each-route-once`: 다른 크레이트의 `default`를 다시 따라가 같은 경로를 두 번 보고하는 변이, 자기 `fixtures`만 켜는 선택적 의존을 거부하는 변이.
  - `full-pass`(바뀜): 산출물에서 bin을 찾지 못하는 변이.
  - `full-required-features`와 `-not-claimed`: 기대한 bin과 산출물을 대조하지 않는 변이(F1).
  - `full-default-build-fixtures-on`과 `-not-claimed`: 산출물의 features를 보지 않는 변이(F2의 빌드 쪽).
  - `full-default-features-build-not-claimed`: 종료 코드를 보기 전에 "built"를 찍는 변이.

## 수용 기준 대조

1. 충족한다. 이번 회차에 바뀌지 않았고 `fixture-paths-*` 사례가 통과한다.
2. 충족한다.
   - 기본 기능 빌드는 cargo의 `compiler-artifact` 보고로 판정한다. 작업공간의 bin이 산출물에 없으면 실패하고, `fixtures`가 켜진 채 빌드된 작업공간 크레이트가 있어도 실패한다.
   - `layers`는 다른 크레이트의 기능, 선택적 의존, bin의 `required-features`를 거치는 경로까지 따라간다.
   - 사례가 있다: `full-required-features`, `full-default-build-fixtures-on`, `fixture-routes`. 지금의 main 트리는 전체 gate를 통과한다(`gate-full-fix.log`).
3. 충족한다.
   - 1회차의 두 갈래가 그대로다.
   - `fix.md`의 보완이 들어갔다: `wire-keys.txt`에 `except <crate>`를 적을 수 있고 `except hbs_rpc`와 그 이유 주석이 있다. 예외는 키 꼴에만 걸리고 `wire-fields.txt` 이름에는 걸리지 않는다. 적히지 않은 크레이트(`hbs_link`)의 같은 키 꼴은 실패한다.
   - README의 Scans 절과 결정 33에 적혀 있다.
4. 충족한다. 이번 회차에 바뀌지 않았다.
5. 충족한다. UTF-16 문장(F3)을 고쳤고 사례가 있다. 결정 5와 `tokens.ps1` 머리 주석은 1회차에서 이미 충족했다.
6. 충족한다. 내가 돌린 test-gate는 221건 통과다(177 이상). 핵심 gate PASS는 구현 에이전트의 `gate-core-fix.log`로 보았다.

## 결함

`fix.md` 결함의 상태:
- F1 해결.
  - `Invoke-DefaultFeatureBuild`는 metadata의 bin마다 산출물이 있는지 대조한다. 없으면 `was not built (required-features [...])`로 실패한다.
  - 빌드 전 줄은 "to build"이고, "built" 줄은 대조가 끝난 뒤에만 찍힌다.
  - `Test-FixtureFeatures`도 bin의 `required-features`를 경로의 시작으로 본다.
  - 사례 `full-required-features`와 `-not-claimed`, `fixture-features-bin-requires-fixtures`가 있다.
- F2 해결.
  - `layers`가 작업공간 전체의 기능 그래프를 따라간다: 다른 크레이트의 기능, `dep:`, `x/name`, `x?/name`, 선택적 의존의 선언. 여러 단계를 거쳐도 따라간다.
  - 빌드 쪽도 산출물의 features로 판정한다. 그래서 매니페스트 검사가 놓친 경로도 full에서 실패한다.
  - README 103행 이하와 결정 30이 동작과 같다.
- F3 해결. README 346-353행이 두 경우를 모두 적는다. NUL 없는 UTF-16이 UTF-8로 읽혀 실패하는 경우(`5C D5 6D AD B4 C5`)와, 우연히 유효한 UTF-8이라 통과하고 실제 낱말은 훑어지지 않는 경우(`C3 AC C3 AC C3 AC`)다. `scans-text-utf16-valid-as-utf8`가 두 번째 경우를 시험한다.

새로 찾은 것:

F4 [경미] `tools/test-gate.ps1` 1263행(`scans-wire-keys`의 `'1 wire field names and 3 wire key names \(as keys also allowed in hbs_rpc\)'`). 어긴 요구: `AGENTS.md` 12절("시험은 동작이 깨지면 실패해야 한다". 동작이 그대로인데도 실패한다).
   실패 방식:
   - fixture 틀(`New-Template`)은 저장소의 `wire-fields.txt`와 `wire-keys.txt`를 복사한 뒤 `probe_field`와 `id`, `type`, `value`를 덧붙인다. 그래서 요약 줄의 개수는 저장소 목록의 내용을 따라간다.
   - 브리프가 말한 대로 S1-C는 같은 때에 `wire-fields.txt`에 이름 16개를 넣는다(S1-C `report.md`). 둘을 병합하면 요약 줄은 `17 wire field names ...`가 된다. 이 패턴은 맞지 않고 `scans-wire-keys`가 실패한다.
   - 주도 세션이 `wire-keys.txt`에 이름을 채울 때도 같다.
   - 기대: gate의 동작이 바뀌지 않았는데 계획된 목록 갱신 때문에 test-gate가 실패하지 않는다.

F5 [경미] `tools/gate.ps1` 1210행(`Executables to build with default features (no --all-features, so without fixtures)`). 어긴 요구: `AGENTS.md` 2절 6(확인하지 않은 것을 사실로 찍지 않는다).
   실패 방식: `full-fixtures-on` 사례의 로그를 보면 빌드 전에 "so without fixtures"를 찍는다. 같은 빌드가 끝난 뒤에는 `hbs_text ... was built with the features [extras, fixtures]`를 찍는다. 빌드 전 줄이 아직 확인하지 않은 성질을 단정하고, 그것이 틀린 경우가 생긴다. 기대: 빌드 전 줄에는 아는 것(`--all-features` 없이 기본 기능으로 빌드한다는 것)만 있다.

F6 [경미] `tools/README.md` 129행("Each route is printed as the manifests write it"). 어긴 요구: 수용 기준 5의 취지(문서가 실제 동작과 같다).
   실패 방식: 이름을 바꾼 의존(`txt = { package = "hbs_text", ... }`, `default = ["txt/extras"]`)에서 gate는 경로를 `default -> hbs_text/extras -> hbs_text/fixtures`로 찍는다(메모리 탐침). 매니페스트에 적힌 것은 `txt/extras`다. 기대: 문서와 출력이 같다. 코드 주석(`another crate's as crate/name`)은 실제 동작과 같다.

## 계약의 문제

- 이전 검토의 첫째 항목은 풀렸다. 계획 6장의 `hbs_record`가 선택적 의존 선언에 `features = ["fixtures"]`를 적어도, 그 의존을 자기 `fixtures`만 켜면 통과한다(`fixture-routes`의 `hbs_catalog`, 메모리 탐침).
- 결정 30에 따라 작업공간의 모든 bin은 기본 기능으로 빌드되어야 한다. 계획 6장의 bin(`hbs`, `hbs-sim`, `hbs_testkit`의 `hbs-peer`)에는 `required-features`가 없으므로 맞는다. 뼈대 꾸러미가 bin에 `required-features`를 달면 full gate가 실패한다.
- `test-gate.ps1`의 `wire-keys` 사례는 저장소 `wire-keys.txt`에 `except hbs_rpc` 줄이 있다고 가정한다. 없으면 test-gate가 멈춘다(의도한 throw). 주도 세션이 목록을 채울 때 알아야 한다.
- `wire-fields.txt`의 머리 주석(S1-C 범위)은 아직 예외와 키 갈래를 말하지 않는다. 구현 에이전트가 1회차에 적은 대로다.

## 확인하지 못한 것

- `report.md`가 수정 회차 것으로 바뀌지 않았다(00:14와 00:26에 확인. 1회차 커밋 b9396f5를 가리킴). 그래서 결함별 조치 기록과 2fc3dc3에서 붙인 gate 출력을 대조하지 못했다. gate 결과는 `target\`의 로그로 보았다.
- 핵심 gate와 전체 gate는 내가 돌리지 않았다(브리프가 허락한 것은 test-gate와 탐침). 로그에는 커밋 해시가 없다. 그래서 커밋 시각(00:14:23), 로그 시각(00:14:36, 00:15:09), 깨끗한 트리로 판단했다.
- 기본 기능 빌드가 gpui 크레이트의 빌드를 늘리는 값은 여전히 잴 수 없다. main 트리에 bin이 없다.
- 이름을 바꾼 의존, build 의존, 중첩 크레이트의 예외 판정은 test-gate 사례에 없다. 메모리 탐침으로만 확인했다.

REVIEW S1-T1 2fc3dc34e8658e115f312a009c63b6aaf44b2c7e verdict=PASS
