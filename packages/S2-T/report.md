# S2-T 보고
- rev: 14 | package: S2-T | status: blocked
- branch: pkg/S2-T | commit: 7c15a8c55fc129c328aa2d0cbb3f701d65a817d6 | gate: FAIL

## 변경 요약

### 본문

**커밋**
- `7c15a8c55fc129c328aa2d0cbb3f701d65a817d6`. base `f4f5eae5b36c6a6ee29dde1efdad618244ed8441` 위의 커밋 하나다.
- 바꾼 파일: `tools/gate.ps1`, `tools/lib/RustScan.cs`, `tools/policy/names.json`, `tools/test-gate.ps1`, `tools/README.md`.
- `crates/hbs_schema/src/unit.rs`는 바꾸지 않았다(아래 "계획과 달라진 곳").
- 작업 트리는 깨끗하다.

**막힌 까닭.** 새 데모 팩 검사가 `crates/hbs_plan/src/node.rs:75`를 거부한다. 문서 주석의 `acme.spin_up`이고, 범위 밖이다. 그래서 핵심 gate가 scans에서 실패한다. 지시대로 고치지 않았다. 질문은 아래 "주도 세션에 넘길 요청"의 1이다.

**한 일**

1. **`NotSupportedYet`의 단계 끝 허용 목록**
   - `names.json`에 `subsetMarker`를 더했다: `name` `NotSupportedYet`, `stageEndCrates` `["hbs_plan", "hbs_cli"]`.
   - 셈: scans 단계가 `legacy/` 밖의 모든 `.rs`에서 매번 센다. 시험과 주석도 센다(stage-stub 표시와 같다). 줄: `[gate] Subset marker NotSupportedYet found N time(s), M outside [hbs_plan, hbs_cli] (refused at stage end)`.
   - 거부: `-Mode full -StageEnd`에서, 목록에 없는 크레이트의 파일에 있는 표시마다 실패한다. 어느 크레이트에도 속하지 않는 `.rs`도 실패한다. 꼴: `stage-end: <파일>:<줄>: subset marker NotSupportedYet in crate <크레이트>; after this stage only hbs_plan, hbs_cli may hold it`.
   - 정책 검사: 항목이 작업 공간 크레이트가 아니거나, `name`이나 `stageEndCrates`가 없으면 scans가 매번 실패한다.

2. **데모 팩 이름의 검사**
   - `names.json`에 `proofPack`을 더했다.
     - pack: `demo`
     - places: `crates/*/src/**`, `packs/**`, `fixtures/s2/packs/std/**`
     - except: `crates/*/src/fixtures/**`
     - terms: 5절 검색의 다섯 낱말 `demo\.fan`, `demo\.rotation`, `\bdemo\b`, `\brpm\b`, `spin_up`. 대소문자를 가린다.
   - 단계 끝만이 아니라 매번 그 자리의 모든 글 파일을 찾는다.
   - 시험 코드 밖의 적중은 줄마다 실패한다. 꼴: `pack: <파일>:<줄>: names the pack demo: '<낱말>' (<까닭>); allowed only in test code and crates/*/src/fixtures/**`.
   - 더 긴 적중 안의 짧은 적중(`demo.fan` 안의 `demo`)은 한 번만 적힌다.
   - std 팩의 두 자리는 있으면 보고, 없으면 빈 자리다. 그래서 S2-CX 앞과 뒤 어느 쪽에서도 견딘다.
   - 정책 검사: 항목이 없거나, 자리가 glob이 아니거나, 낱말이 없으면 실패한다.

3. **시험 코드의 경계** (`RustScan.cs`의 `TestModules`, layers 단계)
   - 크레이트마다 `cargo metadata`가 적은 대상(lib, bin, test, example, bench, build)의 원천 파일에서 출발한다. `mod` 선언을 rustc처럼 따라간다:
     - `name.rs` 또는 `name/mod.rs`. 뿌리, `mod.rs`, `#[path]` 파일은 자기 폴더를 갖고, 다른 `a.rs`는 `a/`를 갖는다.
     - 둘러싼 인라인 모듈의 폴더.
     - `#[path]`의 값.
   - 시험 코드는 둘이다:
     - (a) 바깥 속성 `#[cfg(test)]` 또는 `#[cfg(all(.., test, ..))]`이 붙은 인라인 모듈. 첫 속성부터 닫는 중괄호까지다.
     - (b) 그런 선언으로만 닿는 파일 전체. 예: `hbs_cli`의 `#[cfg(test)] mod loader_cases;`가 가리키는 `src/loader_cases.rs`와 그 아래.
   - 제품 코드로 보는 것: `#[cfg(test)]` 함수, `cfg(any(test, ..))`, `cfg(not(test))`, 안쪽 `#![cfg(test)]`, 매크로 안의 모듈, 어떤 대상도 닿지 않는 파일, Rust가 아닌 파일.
   - 토큰에 글자 위치(`Start`, `End`)를 더했다. `.rs`는 layers가 시험 코드를 찾은 그 글에서 검색한다.

4. **`tools/README.md`**
   - 파일 표, 단계 표, 명령 주석.
   - Scans 절의 "Subset marker", "Proof pack", "Test code". 경계를 어떻게 가르는지와 무엇이 시험 코드가 아닌지를 적었다.
   - 자기 시험 범위, 정책 결정 35, 36.

5. **자기 시험** (`test-gate.ps1`)
   - fixture `names.json`에 `ProbeSubset`(허용 `hbs_link`)과 팩 `probepack`(`probepack.gauge`, `zrpm`, `spin_probe`)을 두었다. 목록 사례는 다른 목록의 원천으로 한 번 더 돈다.
   - 하위 집합 표시
     - 실패 `full-stage-end-subset-marker`: 다른 크레이트의 것과 크레이트 없는 `.rs`의 것이 파일, 줄, 크레이트, 셈과 함께 실패한다.
     - 통과 `full-stage-end-subset-marker-allowed-crate`.
     - 통과 `full-pass`: 단계 끝이 아니면 밖의 것도 통과한다.
     - 통과 `full-stage-end-pass`: 허용 크레이트에만 남은 트리가 `-Mode full -StageEnd` 전체를 통과한다.
   - 데모 팩
     - 실패 `scans-proof-pack`, 10줄. 제품 코드, `src/`의 Rust 아닌 파일, `packs/std/`, `fixtures/s2/packs/std/`, `src/Fixtures/`, `cfg(any)` 모듈, `#[cfg(test)]` 함수에 적힌 경우다. 한글이 붙은 id도 잡는다.
     - 통과 `scans-proof-pack-allowed-places`: 인라인 시험 모듈, `#[cfg(test)]` 파일과 그 아래(허용 4), `src/fixtures/`, `tests/`, `docs/`, `fixtures/s2/demo/`, 낱말을 품기만 한 단어. 각 적중은 한 번만 적힌다.
     - 통과 `core-pass`: 시험 코드에 이름 셋을 둔 트리가 핵심 gate 전체를 통과한다.
   - 정책 항목
     - 실패 `scans-names-json-markers`: 식별자가 아닌 표시, 없는 크레이트, `/`로 시작하는 자리, 낱말 없음.
     - 실패 `scans-names-json-markers-missing`.
   - 시험 코드 표(`test-modules-*`): 전체 파일 열둘과 비시험 사례, 인라인 범위, 범위 경계.
   - 결과: 커밋된 판에서 `[test-gate] PASS (273 passed, 0 failed)`.
   - 변이 확인(`target\s2t\mut\`): 시험 코드 표로 `RustScan.cs` 변이 여섯을 돌렸고 모두 잡혔다.
     - `cfg(any)`를 시험으로 봄
     - 시험 파일 아래로 물려주지 않음
     - 범위가 `}` 앞에서 끝남
     - non-mod-rs의 폴더를 무시함
     - 글자 크기 대체를 뺌
     - 매크로 안의 `mod`를 읽음

**계획과 달라진 곳과 이유**

- **`unit.rs` 30줄은 이미 고쳐져 있다.** base에서 그 줄은 ``/// A dimension a pack declares, by its qualified name (`acme.speed`).``다. S2-C3 행 h1이 고쳤다(`demo-pack.md` 5절, 결정 30절). 그래서 바꾸지 않았다. `crate hbs_schema`는 범위에 남지만, gate가 scans에서 멈춰 이번에는 그 clippy와 tests가 돌지 않았다.
- **`\b`는 ASCII 단어 경계로 읽었다.** 한글이 붙은 `demo`도 잡으므로 UTF-8 지역 설정의 grep보다 엄격하다. 지금 트리의 결과는 5절의 grep과 같은 13곳이다.
- **`not-supported-yet` 철자는 세지 않는다.** 계획은 식별자 하나를 말한다. 철자는 여러 크레이트의 시험에 글로 있다(README 결정 35).

**수용 기준 2의 보고** (범위 밖이라 고치지 않았다)

- **데모 팩: 시험 코드 밖 적중은 하나다.**
  - `crates/hbs_plan/src/node.rs:75`: ``/// The name as written: `power_up`, `dut.reset`, `acme.spin_up`.``
  - 커밋 `5578b90`(S2-C3 행 h1)이 썼다. 5절 검색의 `spin_up`에 걸린다.
  - 행 g가 `command.rs`의 `demo.spin_up`을 `acme.spin_up`이 아니라 `acme.adc_read`로 바꾼 것과 같은 경우로 보았다.
- **시험 코드에서 허용된 12곳**(grep의 나머지와 같다):
  - `hbs_catalog/src/registry.rs:389`
  - `hbs_cli/src/loader_cases.rs` 1067, 1071, 1084, 1088(파일 전체가 시험 모듈)
  - `hbs_cli/src/load_text.rs` 1158, 1161
  - `hbs_run_store/src/units.rs` 109, 117, 119
  - `hbs_simhost/src/text.rs` 225, 229
  - `packs/`와 `fixtures/s2/packs/std/`에는 적중이 없다.
- **`NotSupportedYet`: 29곳 가운데 `hbs_plan`(17)과 `hbs_cli`(11) 밖은 하나다.**
  - `crates/hbs_script/tests/s2_surface/mod.rs:231`: `for marker in ["Unsupported", "NotSupportedYet", "not-supported-yet"]`. 표시가 없음을 보는 시험의 글이다.
  - 단계 끝 gate가 이것을 거부한다.
- **`-Mode full -StageEnd`:** `NotInThisStage` 다섯을 빼면 위의 둘이 전부다.

**주도 세션에 넘길 요청**

1. **(질문, 막힘)** `node.rs:75`를 어떻게 할지 정해 주면 같은 worktree에서 이어 간다.
   - (a) 범위에 `path crates/hbs_plan/src/node.rs`(그 주석만)와 `crate hbs_plan`을 더한다. 그러면 이 팩의 이름이 아닌 예(`acme.adc_read`, 설계 6.4절)로 바꾸고 핵심 gate를 다시 돌린다.
   - (b) 낱말 `spin_up`을 뺀다. `demo.spin_up`은 `\bdemo\b`가 덮는다. 바꿀 것은 `names.json` 한 줄과 README 결정 36이다.
   - (a)를 권한다. 5절의 검색이 그대로 남는다.
2. 단계 끝 손질: `crates/hbs_script/tests/s2_surface/mod.rs:231`의 `NotSupportedYet` 글.
3. `stageEndCrates`는 2단계 끝의 목록이다. 3단계 끝에 `hbs_cli`를 빼는 것은 주도 세션이 한다.

## 수용 기준별 근거

1. **규칙마다 실패와 통과 사례가 있다.** 충족한다.
   - 하위 집합 표시: 실패 `full-stage-end-subset-marker`. 통과 `-allowed-crate`, `full-pass`, `full-stage-end-pass`(전체 gate 통과).
   - 데모 팩: 실패 `scans-proof-pack`. 통과 `-allowed-places`, `core-pass`(핵심 gate 전체 통과).
   - 정책 항목과 `test-modules-*`도 있다.
   - `[test-gate] PASS (273 passed, 0 failed)`.
2. **지금 트리에서 새 검사가 통과한다.** 충족하지 않는다. 범위 밖 `node.rs:75` 하나가 거부된다. 나머지 12곳은 시험 코드에서 허용된다. `NotSupportedYet` 밖의 자리는 `s2_surface/mod.rs:231` 하나다.
3. **핵심 gate가 통과한다.** 충족하지 않는다. `FAIL [scans]`이고 위 한 줄뿐이다. inputs, toolchain, paths, format, layers는 통과했다. dependencies, clippy, tests는 돌지 않았다.

## 설계 결정과 이유

- **정책은 `names.json`에 둔다.** 범위가 허락한 정책 파일이 이것뿐이다. 낱말은 이름 검사와 같은 꼴로 쓰고 같은 함수로 만든다(`Get-NameMatchers`가 목록을 받게 바꿨다).
- **시험 코드는 줄 추측이 아니라 모듈 길로 가른다.**
  - `loader_cases.rs`는 파일 전체가 시험 모듈이라, 파일 안의 `#[cfg(test)]`만 보아서는 가를 수 없다.
  - 판단이 어긋날 때는 언제나 제품 코드 쪽으로 기운다. 풀리지 않는 선언, 두 꼴이 다 있는 이름, 매크로, 닿지 않는 파일이 그렇다. 그래서 놓치는 대신 더 잡는다.
- **"시험은 적어도 된다"를 좁게 읽었다.** 시험에서만 컴파일되는 모듈이나 파일만 시험 코드다(결정 36).
- **검색은 5절 그대로다.** 매번 돌고 대소문자를 가린다. except는 적힌 그대로 맞춘다.
- **찾은 것은 줄마다 하나로 모은다.** 더 긴 적중 안의 짧은 적중은 버린다.
- **정책 항목의 오류는 원인을 적고 scans를 실패시킨다.** 빈 표시 이름은 셈을 끝없이 돌게 한다. 없는 크레이트는 아무것도 허용하지 않는다.
- **토큰 위치는 고리마다 적는다.** 고리 한 번에 토큰은 많아야 하나라, 다음 고리의 머리에서 앞 토큰의 시작과 끝을 기록한다.

## gate 출력

핵심 gate(`-Mode core -Scope D:\hbstudio-wt\coord\packages\S2-T\scope.txt`, 커밋 7c15a8c, 깨끗한 트리), 요약부 원문:

```
[gate] START scans
[gate] Scans: 1504 files outside legacy/ (1502 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 5 time(s)
[gate] Subset marker NotSupportedYet found 29 time(s), 1 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 327 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 1 line(s) refused
[gate]   pack: crates/hbs_plan/src/node.rs:75: names the pack demo: 'spin_up' (its command demo.spin_up, group spin_up); allowed only in test code and crates/*/src/fixtures/**
[gate] FAIL [scans]: 1 line(s) naming the pack demo (listed above)
```

`-Mode full -StageEnd`(같은 커밋):

```
[gate]   pack: crates/hbs_plan/src/node.rs:75: names the pack demo: 'spin_up' (its command demo.spin_up, group spin_up); allowed only in test code and crates/*/src/fixtures/**
[gate]   stage-end: crates/hbs_script/tests/s2_surface/mod.rs:231: subset marker NotSupportedYet in crate hbs_script; after this stage only hbs_plan, hbs_cli may hold it
[gate]   stage-end: crates/hbs_plan/tests/skeleton/mod.rs:469: stage-stub marker NotInThisStage
[gate]   stage-end: crates/hbs_record/src/fixtures/results_b.rs:5: stage-stub marker NotInThisStage
[gate]   stage-end: crates/hbs_script/tests/s2_surface/mod.rs:175: stage-stub marker NotInThisStage
[gate]   stage-end: crates/hbs_script/tests/s2_surface/mod.rs:178: stage-stub marker NotInThisStage
[gate]   stage-end: crates/hbstudio/tests/start/mod.rs:21: stage-stub marker NotInThisStage
[gate] FAIL [scans]: 1 line(s) naming the pack demo, 1 subset marker(s) outside [hbs_plan, hbs_cli] at stage end, 5 stage-stub marker(s) at stage end (listed above)
```

자기 시험(커밋된 판): `[test-gate] PASS (273 passed, 0 failed)`

## 계약과 다른 점, 남은 것

- `unit.rs`는 바꾸지 않았다. 이미 고쳐져 있었다.
- 남은 것: `node.rs:75`(요청 1), `s2_surface/mod.rs:231`(요청 2).
- 확인하지 못한 것: 핵심 gate의 dependencies, clippy, tests. 커밋은 `tools/`만 바꿨다.
- 로그는 모두 D:\hbstudio-wt\n2\target\s2t\ 아래에 있다: `core-gate-1.log`, `full-stageend-2.log`, `test-gate-4.log`, `mut\`.

## 의존성과 lock 변경

없음.

## 리드에게 요청

위 "주도 세션에 넘길 요청" 1~3이다. 답이 필요한 것은 1뿐이다.
