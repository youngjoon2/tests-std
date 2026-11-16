# T011 r1 보고
- Instruction-Rev: 7
- task: T011-catalog-evidence | round: 1 | status: done
- branch: task/T011-catalog-evidence | commit: 34f52d1e89d12e5e62523e0a88f0bed61a181c8d | gate: PASS

## 변경 요약

- 근거 ID의 닫힌 열거를 원문을 소유하는 `ContractId`로 교체했다. 공급자는 가정 대장의 어느 행이든 형식에 맞는 ID로 전달하고 조회 결과에서 같은 글자를 읽을 수 있다.
- 형식 오류는 원문을 담은 `InvalidContractId`로 반환한다. 근거 순서·중복과 미검증 근거가 최소 하나라는 보장은 유지했다.
- 공개 표면 변경에 맞춰 테스트·공유 fixture·측정 example을 옮겼다. 조회·검색·분류·KB 동작과 fixture의 공급 값은 바꾸지 않았다.
- 접점 설명의 공급자 예제와 ID 문법을 갱신하고 HC-188이 대장 14.1절에 등록된 가정이라는 사실을 반영했다.
- 지정 기준 커밋 `3510bbb203cbd99c64d84c92c802c3c3f2665168`에서 작업 브랜치를 만들었다. 변경은 허용된 9개 파일뿐이고 커밋 후 작업 트리는 깨끗하다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `tests/evidence.rs::route_rows_survive_lookup_with_order_and_duplicates`: HC-004·075·076·083·084 모두를 이름·alias의 근거로 공급한다. 정확 조회 뒤 입력 순서와 중복까지 같은 문자열인지 검사한다. 해당 값의 상태와 별도 HC-188 비교 근거도 확인한다. |
| 2 | `every_t008_id_retains_its_spelling_and_status`: 기존 14개 ID(HC-007~012, 154, 157~162, 188)를 각각 공급하고 조회된 이름과 명령의 근거에서 같은 문자열인지 검사한다. 기존 계약·속성 테스트도 통과했다. |
| 3 | `valid_id_spelling_is_opaque_and_not_bounded_by_register_or_integer_size`와 `malformed_ids_return_errors_with_the_exact_input`: 3자리 이상 ASCII 숫자, 선행 0, 4자리, u128보다 큰 번호를 허용하고 원문을 보존한다. 접두사 대소문자·구분자·짧은 숫자·부호·공백·제어 문자·비ASCII 숫자 등을 거절하고 오류의 원문 바이트가 입력과 같은지 검사한다. 계약은 설명 문서 2절에 적었다. |
| 4 | `provider_example_combines_route_and_value_contracts`: 설명 문서 4절의 가짜 공급자 예제와 같은 허용 키 값을 HC-083(조회 경로)·HC-159(메타데이터) 근거와 함께 만든다. Catalog 조회 뒤 값, 두 ID, 미검증 상태를 검사한다. |
| 5 | 설명 문서 3·5절과 `src/knowledge.rs`의 비교 정책 근거 주석을 등록된 사실에 맞췄다. `rg`로 `pending register`, `대장 등록 제안`, `아직 가정 대장`을 해당 두 경로에서 검색해 결과가 없음을 확인했다. |
| 6 | gate에서 기존 `tests/contract.rs` 11개, `tests/properties.rs` 2개, compile-fail doctest 1개가 모두 통과했다. 새 `tests/evidence.rs` 5개도 통과했다. 기존 테스트의 API 이관 내역은 아래 접점 절에 적었다. |
| 7 | `cargo build --locked --release -p hbs_catalog` 성공. `target/release/libhbs_catalog.rlib`(218,748바이트)를 읽어 아래 23개 fixture·example 표식과 문서 예시 명령 이름을 문자열 검색했고 모두 없었다. HC-188은 있었다. 라이브러리 모듈 목록에 fixture가 없고 공유 fixture는 `#![cfg(test)]`이며 `hbs_catalog::fixtures` import를 거절하는 doctest도 통과했다. |
| 8 | gate PASS. `cargo tree --locked -p hbs_catalog -e normal` 출력은 `hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_catalog)` 한 줄뿐이다. 일반 외부 의존성 0개다. |

release 검색 문자열(전부 부재): `FAKE-RUNNER-T008`, `FAKE-CATALOG-T008`, `FAKE-KB-T008`, `FakeRoleX`, `FakeFamily가`, `FakeEffect🧪X`, `FakeContextKey`, `FakeKeyZ`, `fakeKeyA`, `FakeCard:Wait`, `FakeCard:PART`, `FakeSource:17`, `WaitTime`, `SendCanMsgOnce`, `ExpectCanRx`, `WaitForFake`, `Fake한글🧪AbAba`, `가짜 KB 본문`, `가짜 부분 본문`, `가짜 완독 미확인 본문`, `FAKE-MEASURE-RUNNER`, `FAKE-MEASURE-CATALOG`, `FakeCommand`.

소스의 `CommandKind::Wait`는 기존 내부 분류 variant이므로 명령 목록 내장 여부의 문자열 표식으로 쓰지 않았다. 제품 소스에는 명령 이름 문자열을 추가하지 않았다. 검사 기록은 로컬 `target/T011-release-scan.txt`에 있다.

## 설계 결정과 이유

1. ID 문법은 전체 문자열 기준 `HC-[0-9]{3,}`다. 대장의 현재 최대 번호를 코드에 묶지 않고, 숫자로 변환하지 않아 정수 범위에도 묶이지 않는다. `HC-000`·`HC-0004` 같은 형식상 값의 수용은 행 존재의 주장이 아니다. 실제 사용한 행과 검증 상태는 공급자가 선택한다.
2. `ContractId`의 내부 표현은 비공개 `Cow<'static, str>`다. 외부 입력은 소유 문자열로 보존하고, 이미 등록된 ASCII 비교 가정 HC-188만 내부 상수로 빌려서 각 조회 결과를 만들 때 ID 문자열을 새로 할당하지 않는다. 공개된 제한 목록이나 옛 enum 호환 상수는 남기지 않았다.
3. `new`만 형식을 검증한다. ID·오류 모두 `as_str()`로 원문을 반환한다. 잘못된 입력은 오류이며 공백 제거·대소문자 접기·숫자 재표기·자동 누락을 하지 않는다.
4. `UnverifiedBasis`의 첫 ID와 추가 ID 목록 구조는 유지했다. 비어 있는 미검증 근거를 만들 수 없고, 값의 확인 상태를 자동 승격하는 경로도 없다. iterator는 이제 공유 참조를 반환하므로 문자열을 복제하지 않고 모든 ID를 읽는다.
5. 가정 대장 파일을 읽거나 hilbench 조회 형식을 만들지 않았다. 문서 명시 행도 미확인이면 근거라는 대장 17절의 규칙을 공개 표면으로 표현할 수 있게 했다.

## gate 출력

실행: 자기 worktree에서 `ops/env.ps1`로 Rust 1.98.1 MSVC를 확인한 뒤 지시서의 gate 명령을 실행했다. 첫 실행은 테스트 보조 함수의 `expect`에서 실패했다. 보조 함수를 명시적 `match`와 테스트 실패로 고친 다음 같은 gate를 다시 실행해 PASS했다. 각 로그는 로컬 `target/T011-gate-r1.log`, `target/T011-gate-r1-final.log`다.

첫 실행 실패 부분 원문:

```text
error: used `expect()` on a `Result` value
   --> crates\hbs_catalog\tests\properties.rs:178:5
    |
178 |     ContractId::new(text).expect("test contract ID has valid spelling")
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: if this value is an `Err`, it will panic
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#expect_used
    = note: requested on the command line with `-D clippy::expect-used`

error: could not compile `hbs_catalog` (test "properties") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: used `expect()` on a `Result` value
   --> crates\hbs_catalog\tests\contract.rs:389:5
    |
389 |     ContractId::new(text).expect("test contract ID has valid spelling")
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: if this value is an `Err`, it will panic
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#expect_used
    = note: requested on the command line with `-D clippy::expect-used`

error: could not compile `hbs_catalog` (test "contract") due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

최종 실행 마지막 부분 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-d1576e39904e4c8f8650e70a0f3eff2d.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 5의 근거 ID 표현 변경 제안이다. T008의 조회·검색·분류·KB 계약은 유지한다.

| 이전 | 이후 |
|---|---|
| `ContractId`의 14개 `HcNNN` variant, `Copy` | 비공개 문자열 표현의 `ContractId`; `Clone`, `Debug`, `PartialEq`, `Eq`, `Hash` 유지, `Copy` 제거 |
| `ContractId::Hc159` 같은 직접 생성 | `ContractId::new("HC-159") -> Result<ContractId, InvalidContractId>`; 공급자는 오류를 처리한다 |
| `ContractId::as_str(self) -> &'static str` | `ContractId::as_str(&self) -> &str` |
| `UnverifiedBasis::contracts() -> impl Iterator<Item = ContractId> + '_` | `UnverifiedBasis::contracts() -> impl Iterator<Item = &ContractId>` |
| 형식 오류 타입 없음 | 공개 `InvalidContractId`, `as_str()`, `Display`, `std::error::Error` |

기존 테스트의 변경 전·후:

- `tests/contract.rs`: 입력과 기대 근거의 `ContractId::HcNNN`을 `contract_id("HC-NNN")`으로 옮겼다. 보조 함수는 새 `new`의 성공값을 반환하고 오류면 테스트를 실패시킨다. 기존 11개 테스트의 이름·기대값·assert는 유지했다. `contracts().map(ContractId::as_str)`은 참조 iterator에서도 그대로 동작한다.
- `tests/properties.rs`: 생성 입력의 HC-159와 비교 정책 기대값 HC-188을 같은 방식으로 옮겼다. oracle, seed 8008, 256회, Unicode·제어 문자·긴 입력 검사와 기존 2개 테스트의 기대 결과는 그대로다.
- 기존 fixture import compile-fail doctest는 수정하지 않았고 통과했다.
- 공유 fixture 위치는 `crates/hbs_catalog/fixtures/catalog.rs`이고 `snapshot() -> Catalog` 표면은 유지했다. ID 생성만 새 공개 표면을 사용하며 공급 데이터는 그대로다.
- `examples/measure_catalog.rs`도 새 ID 생성 오류를 `Result`로 반환하고 필요한 ID를 명시적으로 복제한다. 측정 방식·입력은 바꾸지 않았으며 이번에는 성능을 다시 측정하지 않았다.

## 지시서와 다른 점, 남은 것

없음. 기준 커밋, 수정 가능 경로, 보호 경로, 의존성 제약을 지켰다. T008 확정 기록을 관리하는 `docs/architecture/interfaces.md`와 가정 대장은 수정하지 않았다. 이번 접점 변경의 확정은 리뷰·병합 뒤 매니저가 기록할 일이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. Cargo.toml·Cargo.lock은 변경하지 않았다. 표준 라이브러리만 사용했고 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 제안은 없다. HC-188은 이미 등록된 가정으로 계속 미검증이다. HC-004·075·076·083·084를 비롯해 값을 읽는 데 쓴 행이 미확인이면 공급자가 그 ID를 빠짐없이 전달할 수 있다. ID 형식 검사와 대장 등록·검증 상태 확인은 구별한다. 실제 hilbench·장비·네트워크를 조회하거나 실행하지 않았다.

## 매니저에게 요청

리뷰·병합 후 접점 5 확정 기록을 이번 ID 표현으로 갱신해 달라. 새 의존성, 가정 대장 변경, 다른 모듈 수정 요청은 없다.

## 사용자 지시

> [dev-a] T011 r1: D:\hbstudio-wt\coord\tasks\T011-catalog-evidence\brief.md를 읽고 수행
