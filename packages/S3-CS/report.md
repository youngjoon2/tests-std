# S3-CS 보고
- rev: 14 | package: S3-CS | status: done | 행: CS-a(`34ef86b`), CS-b·c(이 행)
- branch: pkg/S3-CS | commit: 3752af1276b3f18ae1f633b1e7120386952f8745 | gate: PASS

## 변경 요약

### CS-a 규칙과 키

이 행(CS-b·c)이 시작할 때 이 파일은 없었다(CS-a의 보고가 여기에 쓰이지 않았다). 아래는 CS-a의 보고가 아니라 CS-b·c가 커밋 `34ef86bc813c03d5784bda4b0356ebdda7ede1d2`의 차이에서 옮긴 사실뿐이다. CS-a의 물음(R1~R6)과 그 답은 `S3-C\decisions.md` 14절에 있다.

- 커밋 `34ef86bc813c03d5784bda4b0356ebdda7ede1d2`(`S3-CS: CS-a: std가 지나야 하는 규칙과 키(...)`). 그 커밋은 핵심 gate를 지나지 못했다: 새 규칙이 개정 전 std `debugger@1`을 거부했다(판정 14절). 이 행의 커밋에서 지난다.
- 바꾼 것(차이에서): `hbs_catalog`의 안전 동작 규칙 `safe_verb_faults`와 놓는 동작 규칙 `release_faults`(`src/rules.rs`), 키 `released_by`·`span`(`Verb::released_by`, `Verb::spans`, `WriteSpan`), 진단 종류 `safe-verb-invalid`, `RegistryProblem::ReleaseUnfit`, 사례 표 `fixtures::safe_verb_cases()`. `hbs_engine`의 `UnsupportedCause::{SafeVerbRule, StartArguments}`(2단계 `SafeVerbParams`를 대신한다). `hbs_files::image_segments`의 형식 선언 인자와 `ImageError::{FormatUnknown, FormatMismatch}`, `hbs_cli`의 적재(A9)와 글. 문서 `hbs_catalog.md` 26절, `hbs_engine.md` 3절, `hbs_files.md` 22절, `hbs_cli.md` 8.4·20.4·20.9절.

### CS-b·c std 개정과 재발행

- 커밋: `3752af1276b3f18ae1f633b1e7120386952f8745`. 메시지 `S3-CS: CS-b·c: std 팩 개정(0.3.0), std 확인의 기대 표, 사용자 팩 자리, G 쪽 맞춤, 1·2단계 기준 재발행, fixtures/README.md의 3단계 절 머리, 엔진 guard 시험 둘(판정 14절 R1)`.

**한 일.**

1. **std 팩 개정 0.3.0**(`packs/std/`). `pack.toml`의 `version = "0.3.0"`(라이선스 `LicenseRef-hbstudio` 그대로). `supply.type.toml`의 `clear_trip`에 `requires_fresh = ["setpoint"]`(I11). `debugger.type.toml`의 `disconnect`, `halt`가 `effect = { toward_safe = "de_energize", otherwise = "stimulate" }`(I3), `write8`~`write64`의 `addr`에 `span = 1, 2, 4, 8`(I9), `power_on`에 `released_by = "power_off"`(I1). `relay`, `console`, `can`, `raw`의 바이트는 그대로다. 손 fixture `std_supply_v1()`, `std_debugger_v1()`, 다이제스트 상수, `std_pack_entry()`(0.3.0, `Product`)를 손으로 고쳤다.
2. **std 확인**(I4, OD-36 (a)). `hbs_files::{ExpectedPack, PRODUCT_PACK_TABLE, product_state}`(`src/product.rs`, `hbs_files.md` 33절). 표는 `std 0.3.0 sha256:c3af9032…dbe3c` 한 줄이고, `load_registry`가 제품 자리의 팩마다(`states`가 이름 짓지 않을 때) 부른다. 명령줄과 앱이 같은 적재기로 부르므로 함수 하나, 부르는 곳 둘(T-7). 명령줄의 기록 머리와 앱의 레지스트리가 같은 std에 `Product`다.
3. **사용자 팩 자리**(OD-12 (a), ADR 0032 H). `AppFolders::user_packs`(`<로컬>\hbstudio\packs`, `USER_PACKS`), `PackPlaces::user`, `Discovery::user`(두 층 `<id>\<판>\`), `DiscoveryProblem::Linked`·`PlaceProblem::Linked`(링크는 따라가지 않는다), `PlaceProblem::NotPinned`(고정하지 않은 사용자 팩), `RegistryProblem::PackPinAmbiguous`(고정이 두 판에 맞음). `Registry::build`의 고르기(`hbs_catalog.md` 23.4절 2, 23.14절). `hbs_cli`의 `Install::with_user_packs`/`user_packs`, `main`이 `app_places`의 자리를 준다(얻지 못하면 8.5절의 글로 종료 2), 적재 A3이 그 자리를 준다, 새 글 넷(20.9절).
4. **G 쪽 맞춤**(OD-84 (i)(iii), 판정 6절의 3). (가) 실제 std를 읽는 시험이 `Product`를 기대한다(`hbs_workspace` `tests/registry/places.rs`, `tests/derived/packs.rs`, `tests/analysis/complete.rs`, `hbs_view_source` `tests/part2/completion.rs`). (다) `pack_state_word(Product)` = `제품 자리(확인됨)`, 진단 띠의 `pack_notes`가 `Product`도 싣고(`derived.rs`), 완성 항목의 `item_note`는 `Product`에 낱말을 붙이지 않는다(`strip.rs`), `tests/surface/part2.rs` 171행. (라) `src/registry.rs`(`PackPlaces { user: None, .. }`와 주석), `src/folders.rs`의 시험 모듈(`user_packs`). (나)의 손 fixture는 고치지 않았다. (마) `tests/derived/toml.rs`는 고치지 않고 녹색이다.
5. **재발행 37개**(T-6 (i)). Step 0 2.1절의 목록 그대로: 기록 15, 데모 기록 2, 대화록 15, 데모 대화록 1, 다이제스트 4. 기록은 머리 줄만(`registry`, `input_digest`, std 타입 입력의 `in`, std 항목 `0.3.0`·새 다이제스트·`product`, 사용자 자리 `not_read` 항목 없앰), 대화록은 `initialize` 두 줄의 `manifest_sha256`만. 판 줄은 그대로다. 같은 값을 담은 N 코드: `hbs_record`의 `src/fixtures/records_b.rs`, `src/fixtures/stage2.rs`, `tests/stage_two_records/mod.rs`, `hbs_wire`의 `tests/reissues/mod.rs`, `tests/stage_two_transcripts/data.rs`, `hbs_cli`의 `src/link.rs`, `src/session.rs`, `tests/scenarios/peer.rs`. `hbs_wire/tests/widened/mod.rs`는 다시 낸 기준을 읽지 않아(손 견본) 고치지 않았다.
6. **`fixtures/README.md`**(T-11). 2단계 절의 재발행 주("다이제스트 파일의 두 꼴"의 재발행 글머리, 덧붙임 6의 고침, 새 덧붙임 7), 3단계 절 `## 3단계 (fixtures/s3/)`의 머리와 소절 머리 아홉(control, transcripts, runs, gate, descriptors, conformance, templates, demo, user. 소절마다 "이 소절은 <행>이 쓴다").
7. **엔진 guard 시험 둘**(판정 14절 R1). `a_destructive_release_reads_the_identity_first`는 `Engine::new`가 `destructive` 안전 동작의 타입을 선택과 상관없이 `Unsupported { role: main, member: off, cause: SafeVerbRule }`로 거부함을, `an_identity_mismatch_before_a_release_stops_the_run`은 `roles_to_open`이 같은 답으로 열기 전에 거부함을 본다.
8. **문서.** `hbs_catalog.md`(17.1~17.4, 23.1~23.4, 23.10, 새 23.14, 26절의 CS-b 글), `hbs_files.md`(머리, 14절, 14.2, 19, 26.2, 29.1, 29.4, 29.5, 29.7, 30, 새 33, 34), `hbs_cli.md`(2.1, 4, 8.5, 20.4 A3, 20.8 `packs`, 20.9, 20.12·20.15의 해당 줄, 새 20.21), `hbs_engine.md`(guard 시험의 R1), `hbs_record.md`, `hbs_wire.md`, `demo-pack.md`의 값과 문장, `hbs_workspace.md`, `hbs_view_source.md`의 G 맞춤 문장.

**고친 파일(크레이트마다).**

- `packs/std`: `pack.toml`, `types/supply.type.toml`, `types/debugger.type.toml`.
- `hbs_catalog`: `src/build.rs`, `src/parts.rs`, `src/registry.rs`, `src/fixtures/{std_pack,registry,demo,mod}.rs`, `tests/{build,demo_pack,pack_fixtures,std_files}/mod.rs`.
- `hbs_files`: `src/{discover,load,places,product,lib}.rs`, `tests/{discovery,load_cases,places,registry_load,registry_digests,skeleton,surface,data_files,demo_files}/mod.rs`, 새 `tests/{user_place,product_check}/mod.rs`, `tests/hbs_files.rs`.
- `hbs_engine`: `tests/stage_two/guard.rs`.
- `hbs_cli`: `src/{install,main,loader,load_text,loader_cases,link,session}.rs`, `tests/check/{mod,acceptance,calls}.rs`, `tests/{headers,install,load,support}/mod.rs`, `tests/scenarios/{peer,real}.rs`, `tests/streams/{aborted,example,lost,messages,mod,watermark}.rs`.
- `hbs_record`: `src/fixtures/{records_b,stage2}.rs`, `tests/stage_two_records/mod.rs`.
- `hbs_wire`: `tests/reissues/mod.rs`, `tests/stage_two_transcripts/data.rs`.
- `hbs_workspace`: `src/{registry,folders,derived}.rs`, `tests/registry/places.rs`, `tests/derived/packs.rs`, `tests/analysis/complete.rs`.
- `hbs_view_source`: `src/strip.rs`, `tests/part2/completion.rs`, `tests/surface/part2.rs`.
- `fixtures`: 37개와 `README.md`. `docs/interfaces`: 아홉 문서.

**계획과 달라진 곳과 그 이유.**

- **`PlaceNotRead { User }`는 갈래로 남았다.** 계획(부록 1 1.7절 CS-b의 3)은 "없어진다"였으나 판정 6절의 3이 앱의 길로 남기라고 했다. 적재기에 사용자 자리를 주지 않으면(`PackPlaces::user = None`, 앱과 `Install::beside`) `not_read: [User]`이고, `hbs.exe`는 언제나 준다. 그래서 1·2단계 기준과 명령줄의 출력에서는 없어졌다. 명령줄의 그 줄의 글은 `쓸 수 없음(이 단계에서 읽지 않음)`에서 `쓸 수 없음(읽지 않음)`으로 바꿨다("이 단계에서"는 3단계에 맞지 않다).
- **링크한 팩 폴더의 시험은 실제 junction으로 하지 못했다**(아래 요청 1). 규칙(항목의 종류)은 `src/discover.rs`의 단위 시험이 손으로 지은 파일 종류로 본다.
- **`tests/streams/lost.rs`의 틀은 사용자 자리를 주지 않는다**(`Install::beside` 그대로). 범위 밖의 `tests/streams/safe_order.rs`가 그 틀의 stderr 줄 수(4)에 사용자 자리의 줄을 넣어 세기 때문이다. 그 시험을 고치지 않고 녹색으로 두는 길이고, 줄의 글만 바뀌었다(수용 12의 "사용자 자리의 줄").
- **알 수 없는 사용자 자리**(추측 금지 4). known-folder 호출이 실패하면 `hbs.exe`는 아무것도 읽기 전에 종료 2와 `hbs: 사용자 팩 자리를 알 수 없다: <폴더> 폴더를 얻지 못했다(<코드>): <글>`이다(8.5절, 자기 경로를 모를 때와 같은 꼴). 사용자 자리 없이 도는 실행은 프로젝트가 고정한 사용자 팩이 빠진 실행이라 돌지 않는다. 기록 머리에 `NotRead { User }`는 남지 않는다. 없는 사용자 자리 폴더는 팩이 없는 자리이고 문제가 아니다(다시 낸 기준이 그 PC의 답).

**추측 금지에서 정하거나 남긴 것.**

1. 키의 철자: CS-a가 `released_by`, `span`(가칭 그대로)을 골랐고 판정 14절 R3이 확정했다. 이 행이 고른 이름: `PlaceProblem::{Linked, NotPinned}`, `DiscoveryProblem::Linked`, `RegistryProblem::PackPinAmbiguous`, `AppFolders::user_packs`, `USER_PACKS`, `ExpectedPack`, `PRODUCT_PACK_TABLE`, `product_state`, `Install::{with_user_packs, user_packs}`. 기록과 전송에 나가는 철자는 없다(`tools/policy/wire-fields.txt`와 겹치지 않는다).
2. 너비가 없는 `destructive` 동작: 판정 14절 R4대로 레지스트리는 받는다(CS-a).
3. `clear_trip`의 쌍둥이: 16.9절의 완전성은 `requires_fresh`의 읽기에 쌍둥이 항목을 요구하고, `[twin.reading.setpoint]`은 `on` 때문에 이미 있다. 더할 것이 없었다(`hbs_catalog.md` 17.4절).
4. 사용자 자리가 없을 때와 얻지 못할 때: 위 "알 수 없는 사용자 자리".
5. 링크를 만드는 수단: 없다(요청 1). `.cmd`, `mklink`, 심볼릭 링크는 쓰지 않았다. 링크를 만들지 못하고 넘기는 시험은 없다.
6. 한 id의 두 판에 맞는 고정: `PackPinAmbiguous`, 어느 판도 고르지 않는다. 같은 판의 두 폴더도 그렇다(판 폴더의 이름은 판으로 읽지 않는다).
7. 새 글(주도 세션이 볼 것): `hbs: 팩 자리 <자리>: <folder>: 쓸 수 없음(링크한 폴더는 따라가지 않음)`, `hbs: 팩 자리 <자리>: <folder>: 쓸 수 없음(프로젝트가 고정하지 않은 팩)`, `hbs: 팩 <id>: 고정에 맞는 사용자 자리의 판이 둘 이상이다(<판들>). 어느 쪽도 쓰지 않는다`, `hbs: 팩 자리 <자리>: 쓸 수 없음(읽지 않음)`, `hbs: 사용자 팩 자리를 알 수 없다: …`(8.5절). 상태 문구는 `ux.md` 3절의 `쓸 수 없음(<이유>)` 꼴이고, 새 상태 낱말은 없다.
8. S3-GW2 전의 앱: 지금처럼 `PlaceNotRead { User }`를 받는다(앱의 길). 새 문제 `Linked`, `NotPinned`, `PackPinAmbiguous`의 앱 글은 G 행 b1, b2의 것이다. 앱은 사용자 자리를 읽지 않으므로 지금은 `Linked`(제품 자리 안의 링크)만 앱에 닿을 수 있다.
9. `Product`의 낱말: base의 `ux.md` 3절이 `제품 자리(확인됨)`과 그 자리를 말한다. 그대로 맞췄다.
10. 범위 밖의 깨짐: `tests/streams/safe_order.rs`(위). 그 밖에는 없었다(`hbs_plan`, `hbs_sim`, `hbs_bench`, `hbs_engine`의 다른 시험, `hbs_simhost`, `hbstudio`가 고치지 않고 녹색).

**다이제스트를 계산한 명령(두 도구).**

- 파일: Git Bash `sha256sum packs/std/pack.toml packs/std/types/*.toml`과 PowerShell `Get-FileHash -Algorithm SHA256 -LiteralPath <파일>`. 같았다: `pack.toml` `71b2e2e9…09e01`(530바이트 31줄), `supply.type.toml` `9325d513…6b811b`(3247, 144), `debugger.type.toml` `18129ff2…6f4c83`(4953, 248). 나머지 넷은 그대로다.
- 블록: 해시한 글(블록의 줄에서 앞의 두 칸을 빼고 LF로 이은 바이트)을 `target\cs-digests\blocks\` 아래 파일에 써서 `sha256sum <파일>`로 셌다(작은 스크립트, 커밋하지 않았다). 그다음 PowerShell이 다이제스트 파일을 따로 읽어 블록마다 같은 바이트를 `[IO.File]::WriteAllBytes`로 쓰고 `Get-FileHash -Algorithm SHA256`으로 세어 적힌 값과 견줬다: 스물일곱 블록 모두 같았다. `std.txt`의 일곱 줄도 `Get-FileHash`로 견줬다.
- 다시 낸 값: `pack std 0.3.0` `c3af90327b9666280b4a2224993647ef9e2b1c900bff1ff4f48a7cc53cfdbe3c`, `registry std` `99db3013…7e30`, `registry example` `a77867f0…7b1e`, `registry demo` `6c2e83c6…56d7`, `types ecu_a` `ed7106b5…e821`, `types rig_a` `d5438008…16e9`, `types board_a` `d299cea6…6064`, `run` 블록 열일곱(`runs.txt`).

**기대를 바꾼 시험과 근거(수용 12의 칸, 또는 예외).**

- 다이제스트: `hbs_catalog` `tests/build`(내용 다이제스트의 줄 `pack std 0.3.0`), `tests/demo_pack`, `tests/pack_fixtures`, `tests/std_files`(바이트·줄 수, 판 줄), `hbs_files` `tests/registry_digests`, `tests/registry_load`, `tests/demo_files`, `tests/data_files`(매니페스트 판), `hbs_record` `tests/stage_two_records`, `hbs_wire` `tests/reissues`, `tests/stage_two_transcripts/data.rs`, `hbs_cli` `src/link.rs`, `src/session.rs`, `tests/scenarios/peer.rs`의 타입 집합 상수.
- std의 판·다이제스트·상태: 위의 `std_part()`/`std_pack_entry()`(`Product`), G의 (가) 시험 넷과 (다)의 `tests/surface/part2.rs` 171행(`Product`의 낱말, 그 상태가 std 알림의 낱말을 바꾼다).
- 사용자 자리의 항목과 줄: `hbs_files` `tests/discovery`·`tests/load_cases`·`tests/skeleton`·`tests/surface`·`tests/places`(새 멤버 `user`, `user_packs`), `hbs_cli`의 열넷(`src/load_text.rs`, `src/loader_cases.rs`, `tests/check/{mod,acceptance,calls}.rs`, `tests/load/mod.rs`, `tests/scenarios/{peer,real}.rs`, `tests/streams/{aborted,example,lost,messages,mod,watermark}.rs`)과 `tests/headers/mod.rs`(배치에 스크래치 사용자 자리).
- 예외(이 꾸러미가 바꾸는 규칙 자체): `hbs_engine` `tests/stage_two/guard.rs`의 둘(판정 14절 R1: `destructive` 안전 동작의 타입은 이제 `Engine::new`가 거부한다).
- 새 시험(기대를 바꾼 것이 아니다): `hbs_catalog` `tests/build::in_the_user_place_the_pin_chooses_the_version`, `hbs_files` `tests/user_place`(여섯), `tests/product_check`(넷), `tests/discovery`의 셋, `src/discover.rs`의 단위 시험, `hbs_cli` `src/main.rs`의 `an_unknown_user_place_has_the_words_of_8_5`, `src/loader_cases.rs`의 `the_user_place_gives_the_packs_the_project_pins`, `tests/install`의 `the_user_pack_place_is_the_one_given_and_beside_gives_none`.

**남는 기계 의존.** 실제 `hbs.exe`를 띄우는 프로세스 시험(`tests/check/acceptance.rs`, `tests/scenarios/real.rs`, `tests/streams/{mod,example}.rs`)은 `tests/support`의 `run_hbs`로 띄운다. 그 함수는 띄우기 전에 이 PC의 사용자 팩 자리(`hbs_files::app_places`, 읽기만)를 보고 항목이 있으면 실패하며, 글이 `%LOCALAPPDATA%\hbstudio\packs`를 이름으로 든다(이 PC의 경로는 넣지 않는다). 이 PC에는 그 자리가 없다(gate가 녹색). 범위 밖의 `tests/binary/mod.rs`, `tests/fmt/mod.rs`는 `run_bounded`를 그대로 쓴다: 둘 다 레지스트리에 닿기 전에 끝나는 사례다.

## 수용 기준별 근거

1. 안전 동작의 규칙(CS-a). 개정한 std 타입 여섯이 진단 없이 든다: `hbs_catalog` `tests/std_decode`, `tests/std_types`, `hbs_files` `tests/data_files`, `tests/registry_load`(std 레지스트리 = 손 fixture).
2. 놓는 동작(CS-a). std `power_on`이 `released_by = "power_off"`로 레지스트리에 든다(`tests/registry_load`의 레지스트리가 손 fixture와 같다).
3. 쓰기 너비(CS-a). std `write8`~`write64`의 `spans`가 1, 2, 4, 8(손 fixture `std_debugger_v1()`과 복호가 같다).
4. 이미지 형식(CS-a). `s2_flash`의 기준은 그대로 통과한다(`hbs_cli` `tests/streams`, `tests/headers`).
5. 인자를 단 `start`(CS-a). 2단계 스트림 시험이 그대로 통과한다.
6. std 개정: 위 "한 일" 1. `hbs_catalog` `tests/std_files`(바이트, 줄, 판 줄, 라이선스), `tests/std_decode`(손 값과 같다). `relay`, `console`, `can`, `raw`와 `std.txt`의 그 줄은 그대로다.
7. std 확인: `hbs_files` `tests/product_check`(표의 자기 시험과 `registry.txt`의 손 값, 함수의 갈래, 스크래치 사본의 한 바이트·판·id). 명령줄 머리(`fixtures/s2/**`의 `product`, `tests/headers`)와 앱의 레지스트리(`hbs_workspace` `tests/registry/places.rs`의 `Product`)가 같다.
8. 사용자 팩 자리: `hbs_files` `tests/places`(꼴만), `tests/discovery`(두 층), `tests/user_place`(고정 `=0.1.0`이 고름, 고정하지 않은 팩은 문제 하나, 내용 다이제스트가 같음, 같은 바이트는 팩 하나, 다른 바이트는 충돌), `hbs_catalog` `tests/build`, `hbs_cli` `src/loader_cases.rs`.
9. 링크한 팩 폴더: 문제 갈래와 글, 발견이 따라가지 않음(`src/discover.rs`의 단위 시험), 글(`src/load_text.rs`의 시험). **실제 junction 시험은 없다**(요청 1). 말없이 통과하는 시험은 없다.
10. `PlaceNotRead { User }`: 1·2단계 기준과 명령줄 시험에서 없어졌다(위의 열넷, `tests/headers`). 앱의 길과 `Install::beside`에만 남는다(위 "계획과 달라진 곳").
11. 재발행: 37개, 판 줄 그대로, 계산 명령은 위. `fixtures/s1/**`와 "그대로인 기준"은 바이트가 그대로다(`git diff --stat`에 없다).
12. 기대는 그대로: 위 "기대를 바꾼 시험과 근거". 그 밖의 1·2단계 시험은 고치지 않고 통과한다.
13. G 쪽: (가) 넷이 `Product`로 통과, (나) 손 fixture 그대로(`ProductUnverified`), (마) 고치지 않고 통과, `제품 자리(확인됨)`은 진단 띠에만 보이고 완성 항목에는 없다(`tests/part2/completion.rs`, `tests/surface/part2.rs`).
14. 문서: 위 "한 일" 8. `fixtures/README.md`의 재발행 주와 3단계 절 머리, 소절 머리 아홉.
15. gate: 아래. 전체 gate는 주도 세션이 돌린다.

## 설계 결정과 이유

- 제품 팩 확인을 적재기 안에 둔 것: 명령줄과 앱이 모두 `load_registry`로 레지스트리를 지으므로, 그 안에서 부르면 두 길이 같은 함수를 부른다(T-7). 따로 부르게 하면 한쪽이 잊는 길이 생긴다. `states`가 이름 지은 상태는 2단계처럼 앞선다(신뢰 기록은 제품 팩을 이름 짓지 않는다).
- 고정은 id 폴더 이름으로 본다: 고정하지 않은 사용자 팩은 "고려하지 않는다"(ADR 0032 H)이므로 그 매니페스트를 복호하지 않는다. 복호하면 그 팩의 지적이 문제 줄로 보이고, 레지스트리가 이 PC의 고정하지 않은 팩에 기대게 된다.
- 판 고르기를 `Registry::build`에 둔 것: 고르기와 "말없이 이기지 않음"은 23.4절의 몫이고 적재기는 고르지 않는다(29.7절의 보장 3).
- 링크는 폴더든 파일이든 문제다: 무엇을 가리키는지 보려면 따라가야 하고, 따라가면 자리 밖을 읽는다.
- `hbs.exe`가 사용자 자리를 모르면 멈춘다: 다른 폴더를 세우지 않고(fallback 금지), 고정한 팩이 빠진 실행을 돌리지 않는다. 자기 경로를 모를 때와 같은 꼴이다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S3-CS\scope.txt base=099050fda8e176fc5b607faa2dd9607b6a00cf5a; 137 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 137 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 357 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1576 files outside legacy/ (1574 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 349 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 18 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_record, hbs_view_source, hbs_wire, hbs_workspace]; crate entries [hbs_catalog, hbs_bench, hbs_files, hbs_plan, hbs_sim, hbs_engine, hbs_simhost, hbs_cli, hbs_run_store, hbs_wire, hbs_record, hbs_workspace, hbs_view_source, hbstudio]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md, fix …(읽는 쪽 목록 줄임)
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1920 file(s) from 70 dep-info file(s); none under legacy/, every .rs file scanned; 491 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 수용 9의 실제 junction 시험이 없다(요청 1).
- 범위 밖의 낡은 주석: `crates/hbs_workspace/src/analysis.rs:305`(`pack_notes`가 "neither `Product` nor `Enabled`"), `crates/hbs_workspace/src/completion.rs:53`(같은 뜻). 동작은 이 행이 `derived.rs`와 `strip.rs`에서 바꿨다. 다음에 그 파일을 가지는 G 행이 고친다.
- `tests/streams/safe_order.rs`(범위 밖)가 사용자 자리의 줄을 세어, `tests/streams/lost.rs`의 틀은 사용자 자리 없이 둔다.
- 설계 3장의 "가칭 `released_by`"와 `write8..64`의 `span`(바이트)은 판정 14절 R3대로 주도 세션이 고친다. 설계 3장의 디버거 표(`halt`, `disconnect`의 등급), 4장 "위치"의 사용자 자리 글은 S3-D0이 이미 고쳤다.

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, 정책을 고치지 않았다.

## 리드에게 요청

1. **링크한 팩 폴더의 실제 junction 시험의 수단.** 판정 6절의 3은 시험 코드가 Win32로 junction을 만들라고 했으나, 범위 안에는 그 수단이 없다: `DeviceIoControl`(`FSCTL_SET_REPARSE_POINT`)은 `windows` 0.62.2의 기능 `Win32_System_IO`에 있고(`CreateFileW`는 `Win32_Storage_FileSystem`) `hbs_files`의 매니페스트는 `Win32_System_Com`, `Win32_UI_Shell`만 켠다. FFI 선언은 `layers.json`의 `ffi` 규칙이 `hbs_files`에 막는다. 툴체인 1.98.1의 `std::os::windows::fs::junction_point`는 안정판이 아니다(`target\cs-probe`에서 `rustc`로 확인: `E0658`, issue 121709). 길 둘: (a) `crates/hbs_files/Cargo.toml`의 dev 의존 `windows`에 `Win32_Storage_FileSystem`, `Win32_System_IO`(필요하면 `Win32_Security`)를 켜는 매니페스트 꾸러미, (b) FFI가 허용된 `hbs_testkit`에 `junction(link, target)`을 더하는 꾸러미. 어느 쪽이든 그 뒤에 `tests/discovery`에 실제 junction 사례(제품·사용자·프로젝트 자리, 사용자 id 폴더 안)를 더한다.
2. 새 글 다섯(위 추측 금지 7)과 `hbs_cli.md` 8.5절의 새 줄의 확인.
3. `hbs_files.md` 34절, `hbs_catalog.md` 23.14절의 읽기(특히 1: `PlaceNotRead { User }`를 앱의 길로 남긴 꼴, 2: 알 수 없는 사용자 자리에서 멈춤)의 확인.
4. 소유자에게 알릴 것(ADR 0032 H): 명령줄이 이제 사용자 팩 자리를 읽고, 프로젝트가 고정하지 않은 사용자 팩은 문제 줄로 보인다. 그 자리에 팩이 있는 PC에서는 프로세스 시험이 그 자리를 이름으로 들며 실패한다.

ROW CS-b·c std 개정과 재발행 3752af1276b3f18ae1f633b1e7120386952f8745 gate=PASS
