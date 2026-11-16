# T008 r1 리뷰
- task: T008-catalog | round: 1 | reviewed_commit: eec2df2c93b9f2c5adc5ffdcecafaa500620da99
- main_at_review: 1ddb997d919beb53edbbcd205775c8acb37eeedc | merge_tree: 4b7721152c9e7911f1e9fd8698228f86345ba931 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 지시서 초안은 reviewer-hbstudio-1)

## 수행한 검증

1. **문서에서 먼저 계산한 기대값**(구현을 읽기 전)

   | 입력 | 문서가 말하는 결과 | 근거 |
   |---|---|---|
   | `Wait`, `wait`, `WAIT` | Wait 명령. 원래 철자 `Wait` | 문서 02 §1 L18 "대소문자 무시" |
   | `WaitTime`, `waittime`, `wAiTtImE` | Wait 명령의 alias `WaitTime`으로 일치 | 문서 02 §1 L29 |
   | `Ä`와 `ä`처럼 ASCII 밖에서 대소문자만 다른 이름 | 서로 다른 이름(일치하지 않음). 한글은 그대로 | 매니저 결정 = HC-188(지금 `assumed-contract.md:254`) |
   | `ExpectCanRx`, `SendCanMsgOnce`, `WaitForFake`에 분류 데이터가 없음 | 분류 미확정 | 문서 03 §3 L51, HC-154 |
   | 허용 키 목록 | 받은 순서·철자 그대로. 값 타입·단위는 내놓지 않음 | 문서 01 §5 L60·L64, 문서 04 §1 L19 |
   | KB 본문과 `source:line` | 본문 그대로, 출처는 식별자일 뿐 파일이 아님. 일부/끝까지/모름 구분 | 문서 01 §5 L62·L63 |
   | 버전 셋 | 각각 따로. 셋이 맞는지는 판정하지 않음 | 문서 01 §5 L66(일치의 뜻은 문서에 없음, HC-158) |

   문서 02 §1 L10·L11·L29에 fixture가 쓴 이름(`SendCanMsgOnce`, `ExpectCanRx`, `WaitTime`)이 실제로 있는 것도 확인했다.
2. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `1ddb997d919beb53edbbcd205775c8acb37eeedc`(매니저의 "main 준비됨" 뒤).
   - 기준 확인: `merge-base --is-ancestor 2c5d32e eec2df2` → 참.
   - 2~4단계: `switch --detach 1ddb997` → `merge --no-ff --no-edit eec2df2` 충돌 없음. 시험 병합 커밋은 `3aee9a027ca354a435a556483aadddbce3170c62`, `HEAD^{tree}` = `4b7721152c9e7911f1e9fd8698228f86345ba931`.
   - 5단계: 여유 commit 10.2 GiB를 확인했다(8 GiB 기준). review-2로 이동해 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`), 이어서 main의 `tools\gate.ps1 -Tree $wt -Brief …\T008-catalog\brief.md -ChangeBase 1ddb997…` → PASS(아래 "gate 출력").
   - 6단계: `git diff --stat 1ddb997...eec2df2` → 11개 파일, 전부 지시서 수정 가능 경로 안이다(`crates/hbs_catalog/**`, `docs/interfaces/hbs_catalog.md`, `Cargo.lock`). gate의 Paths도 "11 changed paths authorized".
3. **코드 읽기**(diff 전체): `src/{lib,knowledge,model,search}.rs`, `fixtures/catalog.rs`, `tests/{contract,properties}.rs`, `examples/measure_catalog.rs`, `docs/interfaces/hbs_catalog.md`.
4. **제품 코드의 문자열·휴리스틱 검색.** `src/*.rs`의 문자열 리터럴은 `ContractId::as_str`의 HC 번호 14개와 `unreachable!` 메시지 하나뿐이다. 명령 이름·alias·키 데이터는 없다. `starts_with`는 `search.rs:150`의 부분 일치에만 쓰인다. `to_lowercase`/Unicode 정규화, `std::fs`/`process`/`net`/`env`, `unwrap`/`expect`는 없다.
5. **release 표면과 바이너리.** `cargo build --locked --release -p hbs_catalog` 뒤 `target\release\deps\libhbs_catalog-*.rlib`(208,262 B)를 문자열 검색했다.
   - 없음: `FAKE-RUNNER-T008`, `FAKE-CATALOG-T008`, `FakeRoleX`, `FakeCard:Wait`, `WaitTime`, `SendCanMsgOnce`, `ExpectCanRx`.
   - 있음: `HC-188`(기대대로).
   - `lib.rs`의 모듈 목록에 fixtures가 없다. compile-fail doctest(`use hbs_catalog::fixtures;`)가 gate에서 통과했다.
6. **의존.** `cargo tree --locked -p hbs_catalog -e normal` → `hbs_catalog` 자신뿐이다. dev 의존은 `proptest v1.12.0`.
   - `Cargo.lock`의 변경은 `hbs_catalog` 항목에 `dependencies = ["proptest"]` 3줄뿐이다.
   - 매니페스트는 `=1.12.0`, `default-features = false`, `features = ["std"]`.
7. **변이 시험.** review-2에서 eec2df2에 detached로 서서 `src/search.rs`를 하나씩 틀리게 바꿨다. 매번 `cargo test --locked -p hbs_catalog`를 돌리고 `git checkout`으로 되돌렸다. 시작 전 여유 commit은 10.7 GiB였다. 모두 이 크레이트만 빌드하는 작은 변이라 메모리를 입력 크기에 비례해 쓰지 않는다.

   | 변이 | 바꾼 것 | 결과 |
   |---|---|---|
   | baseline | 없음 | contract 11, properties 2, doctest 1 통과 |
   | unicode_fold | 색인과 질의를 `to_lowercase`(Unicode 접기)로 | 잡힘: `ascii_policy_…`(contract.rs:198). properties만 따로 돌려도 `arbitrary_unicode_matches_scalar_oracle` 실패 |
   | first_match | 모호할 때 첫 후보를 `Unique`로 | 잡힘: `collisions_return_every_record_…`(:162) |
   | name_inference | `Catalog::new`가 이름이 `Expect`로 시작하면 분류를 Expect로 채움 | 잡힘: `no_semantic_inference_…`(:220) |
   | byte_positions | 일치 위치를 UTF-8 바이트로 | 잡힘: `ascii_policy_…`(:202), `search_reports_all_overlaps_…`(:308). properties만 따로: `long_unicode_…`(:162), 오라클 시험 실패 |
   | empty_as_missing | 제공된 빈 키 목록을 `NotProvided`로 | 잡힘: `every_field_…`(:84), `no_semantic_inference_…`(:249) |
   | hide_hc188 | `matching_evidence`를 `Confirmed`로 | 잡힘: `lookup_preserves_…`(:140), `ascii_policy_…`(:206) |
   | empty_query_all | 빈 검색 질의의 조기 반환 제거 | 잡힘: `search_reports_all_overlaps_…`(:322). properties만 따로: 오라클 시험 실패 |
   | no_grouping | 한 명령의 여러 이름을 후보 하나로 묶지 않음 | 잡힘: `collisions_…`(:164), `empty_snapshot_…`(:335), `search_reports_…`(:295) |

   끝난 뒤 `git status --porcelain`은 비어 있다.
8. **가정 목록 대조.** 코드의 `ContractId` 14개(HC-007~012, 154, 157~162, 188)는 모두 `assumed-contract.md`에 있다. HC-188은 main 1ddb997에서 254행으로 등록됐다. 보드의 T006 행에 있는 "HC-188 등록"은 같은 항목이다(보드 64행). 번호가 겹치지 않는다.

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | `Catalog::new`가 `Versions`와 `Vec<Command>`를 소유한다. 공유 참조(`versions()`, `commands()`)만 내준다(`search.rs:65-105`). 수정 API가 없다. `snapshot_owns_input_…`이 원본을 바꿔도 스냅샷이 그대로인 것을 본다. IO 없음(수행한 검증 4) |
| 2 | 확인됨 | `Versions`의 세 `Knowledge<String>`(`model.rs:5-10`). 없으면 `NotProvided`. 일치 판정 API가 없고, 설명 문서 1절 끝·4절·5절에 판정하지 않는다고 적었다 |
| 3 | 확인됨 | `Knowledge<T>` = `NotProvided` / `Provided{value, evidence}`, `status()` = Known/NotProvided/Unverified(`knowledge.rs:76-119`). alias, 키, role·family·context_param, effect, kind, kb_cards가 각각 독립이다. `UnverifiedBasis::contracts()`로 HC ID를 조회한다. `every_field_…`. 변이 empty_as_missing을 잡는다 |
| 4 | 확인됨 | 빈 목록은 `Provided`, 미제공은 `NotProvided`. `contract.rs:98-102, 249-250`. 변이로 확인 |
| 5 | 확인됨 | `Lifecycle`과 effect가 `Knowledge<String>`이다. 모르는 분류는 `CommandKind::Other(String)`. `FakeRoleX`, `FakeFamily가`, `FakeEffect🧪X`가 그대로 나온다 |
| 6 | 확인됨 | `lookup_preserves_…`가 여섯 철자와 원래 철자·`NameSource`를 확인한다. 문서에서 계산한 기대값과 같다 |
| 7 | 확인됨 | `Lookup::{Missing, Unique, Ambiguous}`. 대소문자만 다른 두 이름, alias↔이름 충돌, 한 명령 안의 중복(후보 하나에 NameMatch 셋). 변이 first_match·no_grouping을 잡는다 |
| 8 | 확인됨 | `to_ascii_lowercase`만 쓴다(`search.rs:81, 115, 142`). Ä/ä, É/é, 결합 문자를 구별하고 한글은 보존한다. 모든 결과의 `matching_evidence`와 `Catalog::matching_evidence()`가 HC-188이다. 설명 문서 3절·5절. 변이 unicode_fold·hide_hc188을 잡는다 |
| 9 | 확인됨 | `Command::new`는 kind를 `NotProvided`로 둔다. 이름에서 채우는 코드가 없다. `no_semantic_inference_…`. 변이 name_inference를 잡는다 |
| 10 | 확인됨 | `FakeKeyZ`, `fakeKeyA`, `FakeKeyZ`의 순서·철자·중복이 보존된다 |
| 11 | 확인됨 | 타입·단위·조건부 입력 API가 없다. 설명 문서 5절 "호출자가 가정하면 안 되는 것" |
| 12 | 확인됨 | 본문 바이트 일치(CRLF·한글·🧪), `id`·`sources`가 그대로다. `sources`는 문자열 목록이고 경로로 다루는 코드가 없다(HC-012) |
| 13 | 확인됨 | `coverage: Knowledge<Coverage>`: Complete / Partial / NotProvided(모름). 완독 주장 자체에도 별도 근거가 있다 |
| 14 | 확인됨 | 문자(scalar) 위치. `Fake한글🧪AbAba`에서 `aBa` → `7..10, 9..12`(손으로 계산한 값과 같다). 독립 오라클 속성 시험. 변이 byte_positions를 잡는다 |
| 15 | 확인됨 | 순서는 입력 명령 → 이름 → alias → 시작 위치이고, 빈 질의는 빈 결과다. 설명 문서 3절. 같은 질의의 반복 결과가 같은 것도 단정한다 |
| 16 | 확인됨(F1·F2 참고) | `docs/interfaces/hbs_catalog.md` 1~5절이 요구 항목을 모두 담는다 |
| 17 | 확인됨(다른 크레이트에서 실제로 쓴 예는 아직 없다) | `fixtures/catalog.rs`(`#![cfg(test)]`, 가짜 표시). 설명 문서 6절에 `#[path]` 사용법이 있다. 미제공·미확정 명령과 일부·완독·완독 미상 카드가 섞여 있다 |
| 18 | 확인됨 | 수행한 검증 4·5. fixture 버전은 `FAKE-…-T008`이다 |
| 19 | 확인됨 | `arbitrary_unicode_matches_scalar_oracle`(seed 8008, 256회. 제어 문자·한글·BMP 밖, 구현과 독립인 오라클), `long_unicode_…`(100,006자). panic 없음 이상으로 결과 전체를 비교한다 |
| 20 | 확인됨 | 수행한 검증 6, gate PASS |
| 21 | 확인됨(보고서에 수치와 방법이 있다. 리뷰어는 다시 재지 않았다) | 시간을 단정하는 시험은 없다 |

## 결함

F1 [경미] `docs/interfaces/hbs_catalog.md:85`(4절 "조회 경로와 capabilities" 행)과 `crates/hbs_catalog/src/knowledge.rs:4-21`(`ContractId`). 어긴 요구: 수용 기준 16(공급자가 넘겨야 하는 것과 각 항목이 기대는 HC ID), `assumed-contract.md` 17절.
   실패 방식:
   - **설명 문서의 지시.** 공급자에게 "선택한 조회 경로의 미검증 계약은 공급 값의 근거에 함께 넣는다"고 한다.
   - **공개 표면의 한계.** 근거를 담는 `ContractId`는 닫힌 열거(HC-007~012, 154, 157~162, 188)다. 조회 경로를 정하는 행을 담을 수 없다. CLI 조회 명령 HC-004, `catalog --json`/`KB --json` 구분 HC-075·HC-076, MCP 흐름 `hilbench_command_catalog`·`hilbench_kb_search → kb_get` HC-083·HC-084가 그렇다. 모두 `문서 명시`이고 지금 `확인됨`이 아니다.
   - **결과.** `hbs_hilbench`가 MCP로 catalog를 읽고 이 문서대로 근거를 넣으려 하면 넣을 수 없다. 17절은 값을 읽는 데 쓴 행 가운데 `확인됨`이 아닌 행이 하나라도 있으면 "연동 미검증"이라고 정한다. 그래서 공급자가 상태(미검증)는 맞게 고를 수 있다. 그러나 값에 실린 근거 목록에는 그 행이 빠진다.
   - **기대되는 것.** 설명 문서의 지시와 공개 표면이 서로 맞는 것이다. 공급자가 문서대로 하면 근거를 빠짐없이 실을 수 있어야 한다.

F2 [경미] `docs/interfaces/hbs_catalog.md:66`, `:100`, `crates/hbs_catalog/src/knowledge.rs:19`. 어긴 요구: 수용 기준 16(가정 목록), 정확성.
   실패 방식:
   - **낡은 문장.** 시험 병합 트리(main 1ddb997 위)에서 설명 문서는 "HC-188은 … 아직 가정 대장에는 없다"(:66), "대장 등록 제안"(:100)이라고 적는다. 코드 주석도 "pending register entry"(:19)다.
   - **실제.** main 1ddb997의 `docs/contracts/assumed-contract.md:254`에 HC-188이 `가정`으로 등록되어 있다.
   - **결과.** 병합하면 접점 설명이 사실과 다른 상태로 확정된다.
   - **덧붙임.** 작업의 기준 커밋(2c5d32e)에서는 맞는 문장이었다. 개발자의 오류라기보다 병합 순서에서 생긴 낡음이다. 병합 때 매니저가 `interfaces.md`와 함께 고칠지, 다음 회차로 넘길지 정한다.

## 이전 결함의 상태

1회차라 없다.

## 지시서의 문제

1. **HC 추적 범위가 17절보다 좁다.**
   - 지시서는 "가정 목록의 `가정:`(HC-154, HC-157~HC-162)에 기댄 항목은 호출자가 그 가정 ID를 알 수 있게 한다"(그 밖의 제약)와 수용 기준 3의 "가정에 기대어 채워진 항목"으로 범위를 잡았다.
   - 그러나 `assumed-contract.md` 17절은 `문서 명시` 행도 `확인됨`이 아니면 "연동 미검증"의 근거로 센다.
   - 개발자는 지시서의 범위를 지켰고 일부 문서 명시 행(HC-007~012)까지 넣었다. 하지만 근거 ID를 닫힌 열거로 만들었다. 그래서 다른 행이 필요해질 때마다 이 접점을 바꾸는 별도 작업이 든다(접점은 병합으로 확정된다).
   - 확정 전에 근거 ID의 표현을 이대로 둘지 매니저가 정할 일이다. F1의 원인이기도 하다. 개발자의 결함으로는 F1(문서와 표면의 불일치)만 셌다.
2. **필독의 Instruction-Rev가 머리와 다르다.** 필독은 `AGENTS.md (Instruction-Rev 5)`, 머리는 Rev 6이다. 개발자는 Rev 6으로 일했다고 밝혔다(보고서 "지시서와 다른 점"). 영향은 없다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 hilbench의 catalog·KB 응답, 명령 이름의 실제 비교 규칙(ASCII 밖), 버전 일치의 뜻 | 이 PC에 설치본이 없다. 이 모듈의 동작은 가짜 fixture로만 확인했다. 모든 값은 "연동 미검증"이다(HC-154, 158, 159, 161, 188) |
| 다른 크레이트의 시험이 `#[path]`로 fixture를 포함해 실제로 빌드되는지 | 아직 그런 크레이트가 없다. 설명 문서 6절의 경로(`crates/hbs_plan/tests/` → `../../hbs_catalog/fixtures/catalog.rs`)를 읽어 맞는 것만 확인했다 |
| 2,000개 규모 측정값 | 리뷰어가 다시 재지 않았다(메모리 여유가 적어 필요한 빌드만 했다). 보고서의 수치는 개발자의 측정이다 |
| UI에서 scalar 위치를 UTF-16 위치로 바꾸는 일 | 이 모듈의 범위 밖이다(WU-5). 설명 문서 3절이 단위를 scalar로 밝혔다 |

## gate 출력

```text
FreeVirtualMemory_GiB=10.2
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
[gate] START inputs
> git merge-base --is-ancestor 2c5d32eb4a8becd8111332e6464b71b891648bd6 HEAD
> git merge-base --is-ancestor 1ddb997d919beb53edbbcd205775c8acb37eeedc HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T008-catalog\brief.md; change-base=1ddb997d919beb53edbbcd205775c8acb37eeedc
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking rand_core v0.10.1
    Checking cfg-if v1.0.5
    Checking cpufeatures v0.3.1
    Checking regex-syntax v0.8.11
    Checking core_detect v1.0.0
    Checking bitflags v2.13.2
    Checking unarray v0.1.4
    Checking hbs_doc v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_doc)
    Checking hbs_catalog v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_catalog)
    Checking hbs_rpc v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_rpc)
    Checking num-traits v0.2.19
    Checking getrandom v0.4.3
    Checking rand_xorshift v0.5.0
    Checking chacha20 v0.10.2
    Checking hbs_agent v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_agent)
    Checking hbs_hilbench v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_hilbench)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_plan)
    Checking rand v0.10.4
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_debug)
    Checking proptest v1.12.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.78s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review-2\target
   Compiling hbs_doc v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_doc)
   Compiling hbs_catalog v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_catalog)
   Compiling hbs_rpc v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_rpc)
   Compiling hbs_agent v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_agent)
   Compiling hbs_hilbench v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_hilbench)
   Compiling hbs_plan v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_plan)
   Compiling hbs_debug v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_debug)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 3.96s
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-ddb213f97c9c8b7c.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-432d5f06ff0305f5.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\contract.rs (target\debug\deps\contract-b41212476718b0b3.exe)
running 11 tests
test empty_snapshot_has_no_fallback_and_empty_names_are_preserved ... ok
test ascii_policy_does_not_fold_non_ascii_or_normalize_unicode ... ok
test collisions_return_every_record_without_choosing_a_winner ... ok
test every_field_preserves_known_missing_and_unverified_separately ... ok
test fixture_versions_are_explicitly_fake ... ok
test kb_body_sources_and_completion_are_independent ... ok
test no_semantic_inference_or_metadata_normalization ... ok
test lookup_preserves_original_name_alias_and_evidence ... ok
test snapshot_owns_input_and_versions_without_inventing_compatibility ... ok
test search_reports_all_overlaps_in_scalar_positions_and_input_order ... ok
test shared_fixture_rejects_private_looking_values ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-6a9a5e3029b57313.exe)
running 2 tests
test long_unicode_and_control_inputs_are_not_truncated ... ok
test arbitrary_unicode_matches_scalar_oracle ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.88s
     Running unittests src\lib.rs (target\debug\deps\hbs_debug-15d62dd5c6cc0a47.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_doc-76ada85363dbea87.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-319adc42f018591c.exe)
running 5 tests
test quoted_csv_values_decode_without_normalization ... ok
test arbitrary_bytes_never_panic_and_reject_exactly_non_utf8 ... ok
test arbitrary_utf8_is_lossless ... ok
test generated_records_have_expected_cells_params_and_grouping ... ok
test csv_shaped_utf8_is_lossless ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.63s
     Running tests\read_contract.rs (target\debug\deps\read_contract-fc2016313fd1156c.exe)
running 32 tests
test comments_and_empty_document_are_preserved_without_data ... ok
test conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column ... ok
test absent_header_does_not_consume_the_first_data_row ... ok
test case_only_query_mismatch_is_not_absence_and_carries_a_source_diagnostic ... ok
test broken_rows_are_retained_without_invented_slot_membership ... ok
test document_02_section_1_structure_and_values ... ok
test document_02_section_3_context_structure ... ok
test all_six_input_states_remain_distinct ... ok
test duplicate_keys_do_not_choose_a_value ... ok
test case_variant_keys_are_unresolved_in_input_and_all_related_queries ... ok
test exact_bom_crlf_and_comment_positions ... ok
test ids_are_unique_for_identical_and_broken_rows_and_not_serialized ... ok
test invalid_pairs_leave_valid_neighbors_and_source_locations ... ok
test identity_notations_with_undefined_meaning_are_unresolved ... ok
test every_shared_fixture_roundtrips ... ok
test invalid_utf8_is_typed_and_no_replacement_character_is_inserted ... ok
test mixed_endings_no_bom_and_no_final_newline ... ok
test fixtures_reject_private_looking_values ... ok
test multiline_review_reproduction_does_not_assert_errors_comments_or_blanks ... ok
test non_line_initial_hashes_and_fully_quoted_records_are_readable ... ok
test nonadjacent_slots_and_test_cases_keep_first_occurrence_order ... ok
test noncanonical_headers_are_diagnosed_without_positional_guessing ... ok
test params_first_equal_and_quoted_delimiters ... ok
test quoted_line_break_does_not_gain_unverified_semantics ... ok
test raw_cell_decoded_csv_and_params_are_three_distinct_views ... ok
test registered_assumptions_are_exposed_with_their_hc_ids ... ok
test timeout_is_recognized_but_its_meaning_is_not_assumed ... ok
test surrounding_identity_whitespace_is_unresolved_not_a_decimal_error ... ok
test unicode_params_diagnostics_point_into_original_quoted_csv ... ok
test undefined_params_forms_remain_unresolved ... ok
test whitespace_only_lines_have_their_own_unresolved_classification ... ok
test window_time_is_only_a_digit_reading_not_an_execution_rule ... ok
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-57c1a61d1fd0f79f.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-512f359aa4c9a9db.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_agent
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_catalog
running 1 test
test crates\hbs_catalog\src\lib.rs - (line 7) - compile fail ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
   Doc-tests hbs_debug
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_doc
running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
running 1 test
test crates\hbs_doc\src\model.rs - model::RowId (line 173) - compile fail ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
all doctests ran in 0.62s; merged doctests compilation took 0.40s
   Doc-tests hbs_hilbench
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_plan
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_rpc
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-24d9480c614b4e3b99af6f7077184fbd.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
gate-exit=0
```

(main 1ddb997의 `tools\gate.ps1`을 review-2의 시험 병합 트리에 돌린 출력이다. 빈 줄만 지웠다. 첫 줄의 메모리 값과 마지막 줄의 exit 값은 리뷰어의 호출이 찍은 것이다.)
