# S3-CS 검토
- reviewed_commit: 3752af1276b3f18ae1f633b1e7120386952f8745 | base: 099050fda8e176fc5b607faa2dd9607b6a00cf5a | verdict: 수정 필요

세 렌즈(계약, 정직성·안전, 계층)의 검토를 묶었다. 렌즈 사이에 어긋난 곳(F1의 등급, F3, F7, 계약의 문제 C3)은 diff와 커밋 뒤 본문을 다시 읽고 정했다.

## 수행한 검증
- 읽은 것:
  - `brief.md`(끝의 "주도 세션의 결정" 포함), `scope.txt`, `report.md`.
  - `S3-C\decisions.md`의 1, 2, 4, 6, 14, 19절. S2-C 결정 55절의 2, 57절의 3.
  - `plan.md`의 OD-10, 11, 12, 33, 34, 36. `part-engine.md`의 1.7, 3.3, 4절과 F-4~F-7. ADR 0032 F, G, H, S.
  - 설계 3장의 `debugger@1` 행, "안전 동작의 규칙", "놓는 동작".
  - `git diff 099050f...3752af1`: 두 커밋 34ef86b, 3752af1, 137 경로, 9627줄. 렌즈마다 끝까지 읽었다.
  - 안전에 닿는 파일은 커밋 뒤의 본문까지 읽었다: `hbs_catalog`의 rules, decode, members, build, `hbs_engine`의 fit, engine과 그 시험, `hbs_files`의 discover, load, product, image, places, `hbs_cli`의 main, loader, load_text, text, install, std 팩 세 파일.
- worktree `D:\hbstudio-wt\g2`의 HEAD는 3752af1이고 작업 트리는 깨끗하다.
- std 0.3.0은 설계 3장, OD-10, OD-11, OD-33 (a), F-5에 맞는다.
  - `clear_trip`에 `requires_fresh = ["setpoint"]`가 있다.
  - `halt`와 `disconnect`는 `{ toward_safe = "de_energize", otherwise = "stimulate" }`다.
  - `power_on`은 `released_by = "power_off"`다. `power_off`는 같은 그룹 `target_power`에 있고, `de_energize`이며, 매개변수가 없다.
  - `write8`~`write64`의 `addr`은 `span = 1, 2, 4, 8`(바이트)이다.
  - `license`는 그대로다. `relay`, `console`, `can`, `raw`의 바이트는 base와 같다(`git show`로 견줬다).
- 안전 동작의 규칙은 `hbs_catalog::safe_verb_faults` 하나이고 fail-closed다.
  - 부르는 곳은 둘이다: 복호기의 `safe_rule`과 `fit::unsupported`. `Engine::new`와 `roles_to_open`은 같은 `fit`를 쓴다.
  - 엔진은 역할이 고른 위치만 보지 않고 타입의 모든 안전 상태를 본다. 기본값이 있는 매개변수도 거부한다.
  - 놓는 동작의 규칙 `release_faults`는 `Registry::build`의 6단계에만 있다. 복호기와 `Registry::new`에는 없다.
- 인자를 단 `start`는 `UnsupportedCause::StartArguments`로 거부된다. 계획기가 채운 기본값도 인자로 센다. 글은 `text.rs`에 있다.
- 제품 팩 확인:
  - `product_state`는 표의 id, 판, 다이제스트를 바이트로 견준다. 다이제스트가 `None`이면 `ProductUnverified`다.
  - 부르는 곳은 `load_registry` 하나다.
  - 묶는 쪽이 커밋 뒤의 `crates/hbs_files/src/load.rs:264`와 `tests/load_cases`의 `the_states_and_the_pins_are_the_given_ones`를 다시 읽었다. 그 결과 `states`가 이 확인보다 앞선다(F1).
- 사용자 자리의 고르기:
  - 고정한 id의 조각만 다른 자리의 조각과 함께 고려된다. 맞는 판이 둘이면 그 id의 모든 조각이 `selected: false`이고 `PackPinAmbiguous` 하나가 나온다.
  - 고정하지 않은 팩은 id 폴더 이름으로 가른다. 매니페스트는 복호하지 않고, 나열된 파일도 읽지 않는다.
  - 자리와 id 폴더의 항목은 `is_symlink`를 먼저 묻는다.
  - 묶는 쪽이 `discover.rs`의 `folders_of`와 `look_in`을 base 판과 견주어 다시 읽었다(F3, F4).
- 기준 재발행은 세 렌즈가 저마다 독립 도구로 다시 셌다.
  - 도구: Git Bash `sha256sum`, Python `hashlib`, node `crypto`.
  - std 파일 일곱이 `std.txt`의 값과 같다. `pack std 0.3.0`은 `c3af9032…dbe3c`이고, `registry std`도 맞는다.
  - `registry.txt`, `demo.txt`, `runs.txt`의 블록 27개를 다시 셌다. 블록 본문에서 앞 두 칸을 빼고 LF로 끝낸 바이트다. 모두 적힌 값과 같고, `PRODUCT_PACK_TABLE`의 값도 그 블록과 같다.
  - 기록 17개는 머리를 JSON으로 풀어 필드마다 견줬다. 바뀐 것은 다음뿐이다:
    - `registry`, `input_digest`
    - 타입 입력의 `in`(supply와 debugger만)
    - std 항목: 0.3.0, 새 다이제스트, `product`
    - `{"place":"user","state":"not_read"}`의 삭제
  - 기록의 본문 줄, 줄 수, LF는 그대로이고 CR은 없다. 파일마다 -47바이트다.
  - 대화록 16개는 `manifest_sha256` 두 줄을 가리면 base와 바이트가 같다.
  - 머리의 `input_digest`와 `registry`는 `runs.txt`의 값과 같다. 대화록의 `manifest_sha256`은 `types` 블록 값과 같다.
  - 판 줄(`record`, `hbs-transcript 1 bundle B`, `hbs-digests 1`)은 그대로다.
  - `fixtures/s1/**`와 "그대로인 기준"은 diff에 없다. 옛 다이제스트(전체 값과 앞 8자)는 docs와 crates에 남아 있지 않다. 남은 것은 `hbs_wire/tests/widened/mod.rs`의 손 견본뿐이고, 의도된 것이다.
- 덧붙인 줄에 사설 값(사용자 경로, 포트, 주소)이 없다.
- cargo와 gate는 돌리지 않았다(지시대로). 도움 스크립트는 scratchpad에만 두었고 worktree는 고치지 않았다.

## 수용 기준 대조
1. 충족.
   - `tests/gate_rules`: 사례 13개마다 손으로 지은 타입의 `safe_verb_faults`가 표의 잘못과 같다. 글은 잘못마다 `safe-verb-invalid` 하나로 복호된다.
   - `hbs_engine` `declarations.rs`: 같은 표에서 `Engine::new`와 `roles_to_open`이 같은 답을 준다.
   - std 타입 여섯은 `std_decode`와 `registry_load`에서 진단 없이 든다.
2. 충족.
   - `tests/build`와 `gate_rules`가 놓는 동작의 조건마다 본다.
   - `Registry::new`와 복호기가 이 규칙을 보지 않는다는 것은 1단계 `supply@1`로 고정했다.
3. 충족. `Verb::spans`가 있다. 선언이 없으면 항목이 없고 기본값으로 채우지 않는다. std 값은 손 fixture와 같다. 너비가 없는 동작은 판정 14절 R4대로 레지스트리가 받는다.
4. 충족.
   - 원시 이진은 `format = "binary"`를 선언했을 때만 읽는다. 선언이 없으면 `FormatUnknown`, 어긋나면 `FormatMismatch`다.
   - A9의 채택은 `loader_cases`가 본다. `s2_flash` 기준은 그대로다.
   - `hbs check`의 문구는 판정 14절 R5가 고쳤다.
5. 충족. `streams.rs`에 `a_start_with_arguments_is_not_run_and_one_without_runs`가 있고, `text.rs`의 시험이 글을 본다.
6. 충족(위 검증).
7. 조건부로만 충족(F1). 함수와 표는 바이트로 견준다. 표의 자기 시험은 손으로 센 `registry.txt` 값과 견준다. 그러나 `states`가 id를 이름 지으면 확인을 건너뛴다.
8. 대체로 충족.
   - `tests/user_place`, `tests/discovery`, `tests/places`, `tests/build`, `loader_cases`가 본다.
   - 고정 `=0.1.0`이 판을 고른다. 고정하지 않은 팩은 문제 하나다. 같은 바이트는 팩 하나이고, 다른 바이트는 충돌이다.
   - "다이제스트는 고정하지 않은 사용자 팩이 있든 없든 같다"는 자리 한도에서 깨진다(F3).
9. 일부 충족.
   - 자리와 id 폴더의 항목은 따라가지 않는다.
   - 실제 junction 시험은 없다. 판정 19절의 1이 이름 붙은 틈으로 받았다.
   - 링크를 만들지 못하고 말없이 통과하는 시험은 없다(`junction`, `symlink`, `Linked`로 훑었다).
   - 그러나 `folders_of`의 `Entry::Link` 갈래, `place_problem`의 `Linked` 갈래, `Linked`의 사용자 자리 이름표(`folder_label`)를 지나는 시험도 없다. 단위 시험은 `entry_of`만 본다(확인하지 못한 것).
   - 팩 폴더 아래의 링크는 따라간다(F2).
10. 충족. 앱의 길(`user: None`)과 `Install::beside`에만 남는다(판정 6절의 3, 19절의 2).
11. 충족(위의 독립 확인).
12. 시험의 기대값은 허용된 칸이나 예외 안에서만 바뀌었다. 다만 CS-a 몫의 근거가 보고서에 없다(F6).
13. 충족.
    - (가) 넷은 `Product`를 기대한다. (나)의 손 fixture는 diff에 없다. (마)는 고치지 않았다.
    - `제품 자리(확인됨)`은 진단 띠에만 보이고 완성 항목에는 붙지 않는다.
    - 띠의 색조는 계약의 문제 C2를 보라.
14. 대체로 충족. 코드보다 넓은 보장이 셋 있다: F1의 33절, F2의 29.7절 2, F3의 29.1절과 23.14절.
15. 보고서의 gate는 `[gate] PASS`다. 다시 돌리지 않았다.

새 시험이 잡는 변이는 하나씩 댈 수 있다(예외는 F5).
- `gate_rules`의 사례 시험: `otherwise`를 안전 쪽 등급으로 읽는 변이.
- 엔진 사례 표 시험: 역할이 고른 위치만 보는 변이.
- `a_safe_verb_with_a_parameter_is_not_run`: 기본값이 있는 매개변수를 통과시키는 변이.
- `a_start_with_arguments…`: 기본값을 인자 없음으로 세는 변이.
- guard의 둘: 선택된 테스트에만 거부하는 변이, `roles_to_open`이 역할을 여는 변이.
- `product_check`: 판 비교를 빼는 변이, 다이제스트 없음을 확인됨으로 보는 변이, 바이트 대신 폴더를 보는 변이.
- `user_place`:
  - 첫 판이나 가장 높은 판을 고르는 변이.
  - 고정하지 않은 팩이 내용 다이제스트에 드는 변이.
  - 같은 바이트를 충돌로 보는 변이.
  - 판 폴더 이름을 기대 id로 쓰는 변이.
- `discovery`: 한 층만 읽는 변이, 없는 사용자 자리를 읽지 못함으로 보는 변이, 한도가 판 폴더를 세지 않는 변이.
- `install`, `main`, `places`: 자리를 다른 곳에 짓는 변이, 폴더나 코드를 글에서 빼는 변이.

## 결함
F1 [주요] `crates/hbs_files/src/load.rs:264`, `docs/interfaces/hbs_files.md:848`(33절 보장), `:668`(29.1절의 4), `:864`(34절의 7).
   어긴 요구: 지시서 수용 7("나열된 파일 하나의 바이트라도 다르거나 id나 판이 다르면 `ProductUnverified`"), 33절의 보장, OD-36 (a), 관문 I4의 fail-closed.
   실패 방식:
   - 입력: `load_registry(제품 자리 = 나열 파일 하나에 1바이트를 더한 std 사본, None, &[(std, PackState::Product)])`.
     - 관찰: 그 조각의 상태는 `Product`다. `product_state`는 불리지 않는다.
     - `(std, Enabled)`를 주면 `Enabled`다. 이 값은 `hbs_plan` 사전 점검이 허용하는 `Product | Enabled`를 지난다.
   - `states`는 자리를 묻지 않고 id로만 맞춘다. 그래서 다른 자리의 팩을 위해 지은 신뢰 줄도 제품 자리의 확인을 건너뛰게 한다. 2단계 시험 `load_cases::the_states_and_the_pins_are_the_given_ones`가 이 동작을 고정한다: 제품 자리와 프로젝트 자리가 모두 `Changed`다.
   - 기대: 수용 7과 33절의 조건 없는 보장("표와 한 바이트라도 다른 팩은 `Product`가 되지 않는다")대로 `ProductUnverified`다.
   - 문서 안에서도 어긋난다. 29.1절의 4와 34절의 7은 같은 입력에 `states`의 값을 준다고 적는다.
   - 지금 부르는 쪽 둘(`hbs_cli` `loader.rs`, `hbs_workspace` `registry.rs`)은 `&[]`를 주므로 지금은 드러나지 않는다.
   - S3-N6이 신뢰 기록에서 `states`를 지으면 I4(무장과 프로세스 시작에서 `ProductUnverified` 거부, S3-N2·S3-N4l)는 "신뢰 기록은 제품 팩을 이름 짓지 않는다"는 가정에 기댄다. 이 가정은 34절 7의 까닭 칸에만 있고, 강제하는 코드는 없다.
   - 34절의 7은 판정 19절이 답하지 않은 항목이다(C1).

F2 [경미] `docs/interfaces/hbs_files.md:757`(29.7절 보장 2의 "링크를 따라가지 않는다"), `:444`(19절의 "준 자리 밖을 읽지 않는다"), `crates/hbs_files/src/discover.rs:4`, `:97`(문서 주석).
   어긴 요구: 계약 문서의 보장은 코드가 지키는 만큼만 적는다(수용 14, AGENTS 2의 1).
   실패 방식: 코드가 링크로 가르는 것은 자리 안의 항목과 사용자 자리 id 폴더 안의 항목뿐이다. 그 밖의 경우는 다음과 같다.
   - 프로젝트 자리 `acme\types`가 자리 밖 폴더를 가리키는 junction이고 매니페스트가 `types/x.type.toml`을 나열한다.
     - 관찰: `load_registry`가 `read_input`(`fs::read`)으로 링크 너머의 바이트를 읽고, 복호하고, 다이제스트를 짓는다. `Linked`는 없다.
   - 자리 폴더 자체(예: 사용자 자리 `packs`)가 junction이다.
     - 관찰: `fs::read_dir`가 따라가 그 안을 나열한다.
   - 팩 폴더의 `pack.toml`이 링크다.
     - 관찰: 제품·사용자 자리에서는 `ManifestMissing`("pack.toml이 없다")이 나오고, 프로젝트 자리에서는 아무 줄도 없다.
   - 기대: 문서의 보장과 코드의 동작이 같다. 수용 9의 범위(자리 안의 팩 폴더 항목)는 코드가 지킨다.

F3 [경미] `crates/hbs_files/src/discover.rs:237`(`TooMany`를 세는 자리), `docs/interfaces/hbs_files.md:440`(19절 한도), `:658`(29.1절 "사용자 자리의 고정"), `docs/interfaces/hbs_catalog.md:1419`(23.14절 보장).
   어긴 요구: ADR 0032 H, 수용 8("레지스트리 다이제스트는 고정하지 않은 사용자 팩이 있든 없든 같다"), 29.1절과 23.14절의 같은 보장.
   실패 방식:
   - 사용자 자리의 한도 256은 고정하지 않은 팩의 판 폴더까지 함께 센다. 넘으면 그 자리의 모든 팩이 빠진다.
   - 입력: 프로젝트가 `beta = "=1.0.0"`을 고정했다. 사용자 자리에는 `beta\1.0.0`과, 고정하지 않은 id들의 판 폴더 256개가 있다.
   - 관찰: `TooMany { User }` 하나가 나오고 `beta`는 레지스트리에 없다(`PackPinUnsatisfied`). 레지스트리와 내용 다이제스트가, 고정하지 않은 팩이 없을 때와 다르다.
   - 기대: 고정하지 않은 사용자 팩이 있든 없든 같은 레지스트리와 다이제스트다.
   - 19절은 "모든 id의 판 폴더를 함께 센다"고 적는다. 그래서 문서 안에서 19절과 29.1절·23.14절의 보장이 어긋난다.

F4 [경미] `crates/hbs_files/src/discover.rs:169-213`(`folders_of`), `:217-246`(`look_in`).
   어긴 요구: AGENTS 11("상한은 코드 상수다"), `hbs_files.md` 19절의 한도("자리마다 팩 폴더 `PLACE_PACKS_MAX`개 … 말없이 자르지 않는다"), 요구하지 않은 동작 변경.
   실패 방식:
   - base의 `look_in`은 257번째 폴더에서 나열을 멈췄다. 지금은 `folders_of`가 자리의 모든 폴더를 먼저 `Vec`에 모아 정렬한 뒤에 한도를 본다. 사용자 자리에서는 id 폴더마다 판 폴더를 모두 나열한다.
   - 링크 항목은 한도에 세지 않는다. 항목마다 `Linked` 문제가 하나씩 쌓인다.
   - 관찰: 링크 N개가 있는 자리는 `hbs.exe`의 stderr에 N줄을 낸다. 팩 폴더가 257개를 넘어 `TooMany`가 나와도 그 N줄은 다 남는다.
   - 기대: 자리 하나에 대한 답과 일의 양이 코드 상수로 묶인다.

F5 [경미] `crates/hbs_cli/src/load_text.rs:1055`, `:1057`.
   어긴 요구: AGENTS 12("시험은 동작이 깨지면 실패해야 한다"), TS-1, `hbs_catalog.md` 23.14절(`NotPinned`의 `folder`는 `<id>\<version>`).
   실패 방식:
   - Rust 일반 문자열 `"demo\0.2.0"`의 `\0`은 U+0000이다. 그래서 값은 `demo`, NUL, `.2.0`이다.
   - `NotPinned` 글의 시험은 역슬래시 대신 NUL이 든 폴더를 넣고, 같은 NUL이 든 글을 기대한다. 그래서 폴더 글의 `\`를 다르게 보이는 변경(겹쳐 쓰기, 바꿔 쓰기)이 있어도 이 사례는 통과한다. 이 사례는 문서의 꼴 `hbs: 팩 자리 user: demo\0.2.0: …`을 한 번도 보이지 않는다.
   - 다른 시험은 `"demo\\0.2.0"`로 쓴다(`hbs_files` `tests/user_place`, `loader_cases.rs`의 `gamma\\2.0.0`).
   - 기대: 폴더 값이 역슬래시가 든 `demo\0.2.0`이고, 줄이 그것을 그대로 보인다.

F6 [경미] `D:\hbstudio-wt\coord\packages\S3-CS\report.md`의 "기대를 바꾼 시험과 근거", `docs/interfaces/hbs_cli.md:1424`("그 밖의 기대는 바뀌지 않았다").
   어긴 요구: 지시서 "보고"(기대를 바꾼 시험마다 근거), "계약과 접점"(예외는 시험마다 근거를 보고서에 적는다), 수용 12.
   실패 방식: CS-a 커밋(34ef86b)이 바꾼 시험 가운데 아래의 근거가 보고서에 없다.
   - `hbs_files`:
     - `tests/images`: `a_raw_binary_is_one_segment_at_its_base`가 선언한 이진으로 바뀌었고, 새 거부가 더해졌다.
     - `tests/skeleton`: `the_image_reader_reads_the_example_elf_and_a_raw_binary`.
   - `hbs_cli` `src/loader_cases.rs`:
     - `each_image_of_the_profile_has_its_fact`: `present`와 `nobase`가 `format = "binary"`를 선언한다. 사례가 6에서 8로 늘었다.
     - 레지스트리를 거치는 손 타입 네 자리가 `effect = "energize"`에서 `"stimulate"`로 바뀌었다(놓는 동작 규칙): `the_registry_comes_from_the_product_and_the_project_place`, `unit_type`, `cli-problem-duptype`, `a_role_no_line_names_whose_type_the_registry_does_not_find_stops_a11`(`beta.y@1`과 `@2`를 짓는 닫힘 하나).
   - `hbs_catalog`(`tests/schema`의 `BASE`, `tests/decode`의 `every_type_word_of_stage_one_is_its_value_type`, `tests/build`의 `FAN`)과 `hbs_engine`(`declarations.rs`의 `a_safe_verb_with_a_parameter_is_not_run`)의 근거는 `hbs_catalog.md` 26.6절에만 있다.
   - `hbs_cli`와 `hbs_files`의 근거는 어디에도 없다. 그런데 보고서와 `hbs_cli.md`는 "그 밖의 기대는 바뀌지 않았다"고 적는다. 보고서는 R1의 guard 시험 둘만 예외로 든다.
   - 관찰: 보고서만 읽는 사람은 위 시험이 바뀐 것을 모른다. 그것이 허용된 예외("원시 이진의 옛 규칙", "레지스트리를 거치는 손 타입")인지 발견인지도 가를 수 없다.
   - 기대: 시험마다 수용 12의 칸이나 예외와 그 근거가 보고서에 있다.

F7 [경미] `crates/hbs_cli/src/load_text.rs:434`(20.9절의 `Linked` 글).
   어긴 요구: AGENTS 2의 1. 34절의 5는 파일을 가리키는 링크도 `Linked`라고 적었다.
   실패 방식:
   - 입력: 자리 안에 파일을 가리키는 심볼릭 링크 `x`가 있다.
   - 관찰: `hbs: 팩 자리 project: x: 쓸 수 없음(링크한 폴더는 따라가지 않음)`.
   - 기대: 글이 폴더가 아닌 항목을 "폴더"라고 이름 짓지 않는다.
   - 새 글은 판정 19절의 4대로 [출발점]이고, 3단계 끝의 화면 확인에서 본다.

F8 [경미] `crates/hbs_engine/tests/stage_two/guard.rs:933`(`a_destructive_release_reads_the_identity_first`), `:958`(`an_identity_mismatch_before_a_release_stops_the_run`).
   어긴 요구: 판정 14절 R1(두 시험을 "destructive 안전 동작을 단 타입은 `Engine::new`가 거부한다"로 바꾼다).
   실패 방식:
   - 본문은 거부만 보고, 신원을 읽지 않는다.
   - 그런데 이름은 "해제 앞에 신원을 읽는다", "불일치가 실행을 멈춘다"고 말한다.
   - 관찰: 이 시험이 실패하면 출력은 엔진에 더는 없는 동작의 이름을 댄다.
   - 기대: 이름이 지금 보는 동작을 말한다.

F9 [경미] `crates/hbs_cli/src/loader_cases.rs:947-953`(`each_registry_problem_row_shows_its_line`의 문서 주석).
   어긴 요구: AGENTS 12. 시험이 주장하는 범위와 실제 범위가 같아야 한다.
   실패 방식:
   - 주석은 아직 "the line follows the user place's line, which is always first"와 "Slips: … the user place's line missing"이라고 한다. 이제 그 줄은 없고, 시험도 그것을 보지 않는다.
   - 주석은 "Every registry problem row of 20.9 that a load can meet, one case each"라고 한다. 그러나 이 꾸러미가 20.9절에 더한 행 가운데 적재가 만날 수 있는 `ReleaseUnfit`과 `PackPinAmbiguous`는 이 표에 사례가 없다. 둘의 글은 `load_text`의 단위 시험에만 있고, `NotPinned`는 다른 시험에 있다.
   - 기대: 주석이 시험의 실제 범위를 말한다.

## 계약의 문제
C1. 제품 자리에서 `states`와 제품 팩 확인의 차례(F1). `hbs_files.md` 34절의 7은 주도 세션의 확인을 기다리고, 판정 19절은 이 항목에 답하지 않았다. 정할 것은 둘이다.
   - 제품 자리에서 `states`가 확인보다 앞서도 되는가.
   - `states`가 자리를 묻지 않고 id로만 맞춰도 되는가. 신뢰 기록은 id로 짓고, 사용자 자리 팩도 이름공간 예외로 id `std`를 선언할 수 있다.
   - fail-closed(I4)로 읽으면 앞서면 안 된다. 앞서게 둔다면 수용 7과 33절의 보장이 그만큼 좁아진다. S3-N6의 지시서가 이 답에 기댄다.

C2. 진단 띠의 `제품 자리(확인됨)`이 경고로 그려진다.
   - 이 꾸러미는 `Product`를 `pack_notes`와 `StripKind::Pack`으로 보냈다(판정 6절의 3: 미검증이 보이던 자리에 같은 꼴로).
   - 범위 밖의 `crates/hbs_view_source/src/language.rs:190`은 `StripKind::Pack`을 `(Icon::Warning, StatusTone::Warning)`으로 그린다(`hbs_view_source.md:634` "팩의 표시는 `Warning`과 `Warning`" [출발점]).
   - 그래서 확인된 std를 쓰는 모든 문서의 띠에 경고 아이콘과 경고 색조로 `std: 제품 자리(확인됨)`이 보인다. 확인된 상태가 경고 모양이다.
   - `ux.md` 3절은 "같은 꼴로 보인다"고만 적고 색조는 말하지 않는다. 보고서는 이 점을 적지 않았다.
   - 눈으로 볼 몫은 소유자 확인이 필요하다.

C3. `hbs.exe`가 쓰지 않는 RoamingAppData에도 기댄다(`crates/hbs_files/src/places.rs:79`, `crates/hbs_cli/src/main.rs:149`).
   - `app_places`는 RoamingAppData를 먼저 묻는다. 그 호출만 실패하고 LocalAppData는 되면, `hbs run/check/plan`이 `hbs: 사용자 팩 자리를 알 수 없다: RoamingAppData 폴더를 얻지 못했다(...)`와 종료 2로 멈춘다.
   - 그러나 사용자 팩 자리는 LocalAppData만으로 지어진다. 글이 말하는 "사용자 팩 자리를 알 수 없다"는 그 경우 참이 아니고, 쓰지 않는 폴더 때문에 생기는 실패 길이다.
   - `hbs_cli.md` 8.5절의 글이 `<폴더>`에 `RoamingAppData`를 적고 판정 19절의 3이 멈춤을 받았으므로 결함으로 두지 않는다. 받아도 되는지는 주도 세션이 정한다.

C4. 사용자 자리의 깨진 판 폴더와 고르기.
   - 입력: 고정 `demo = "^0"`. 사용자 자리에 `demo\0.1.0`(정상)과 `demo\0.2.0`(TOML이 아닌 매니페스트)이 있다.
   - 관찰: 0.2.0은 매니페스트가 복호되지 않아 id가 없는 조각이다(23.4절 1). 0.1.0이 고른 팩이 되고, 0.2.0은 문제 줄 하나로만 남는다.
   - 0.2.0이 고정에 맞는지는 모르는 값이다. 그 매니페스트를 고치면 답이 `PackPinAmbiguous`(고르지 않음)로 바뀐다. id 폴더 이름은 알려져 있고, 그 이름이 고정에 걸려 조각이 되었다.
   - FB-8, 추측 금지 6, AGENTS 2의 2에 비추어 이 경우의 답을 계약이 정해야 한다. 지금은 제품·프로젝트 자리의 2단계 전례와 같은 동작이다.

## 확인하지 못한 것
- cargo, 핵심 gate, 전체 gate(gpui worktree)는 돌리지 않았다. 보고서의 `[gate] PASS` 출력에 기댄다. 범위 밖 시험(`tests/streams/safe_order.rs` 등)의 녹색도 보고서를 믿었다.
- 실제 junction에서의 동작은 코드만 읽고 판단했다. 근거는 Windows의 `DirEntry::file_type().is_symlink()`가 name-surrogate 재분석 지점(junction 포함)에 참이라는 std의 규칙이다. 다음 갈래를 지나는 시험이 없다:
  - `folders_of`의 `Entry::Link → DiscoveryProblem::Linked`
  - `place_problem`의 `Linked`
  - `Linked`에 대한 `folder_label`(`<id>\<version>`)
  그래서 링크를 2단계처럼 말없이 넘기는 변이는 잡히지 않는다(판정 19절의 1의 틈).
- 사용자 팩이 있는 PC에서 `run_hbs`가 원인 자리를 이름으로 들며 실패하는지는 실행해 보지 않았다(코드만 읽었다).
- 앱 화면의 `std: 제품 자리(확인됨)` 표시(진단 띠의 아이콘과 색조, C2)는 눈으로 확인하지 않았다(소유자 확인 필요). 단위 시험만 보았다.
- 묶는 쪽은 다이제스트를 다시 세지 않았다. 세 렌즈가 저마다 독립 도구로 센 결과(모두 같음)를 옮겼다.

REVIEW S3-CS 3752af1276b3f18ae1f633b1e7120386952f8745 verdict=수정 필요
