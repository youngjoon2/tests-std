# S3-CS 보고
- rev: 15 | package: S3-CS | status: done | 행: CS-a(`34ef86b`), CS-b·c(`3752af1`), 수정 회차(`38c3ff7`)
- branch: pkg/S3-CS | commit: 38c3ff79620686379d819b873ff334304b7674d8 | gate: PASS

## 변경 요약

### 수정 회차(판정 20절)

- 커밋: `38c3ff79620686379d819b873ff334304b7674d8`. 메시지 `S3-CS: 수정 회차(판정 20절): 제품 자리는 std 확인이 앞섬(fail-closed), 사용자 자리 한도와 깨진 판, 링크 보장, 띠의 확인됨 모양, 경미`. 앞의 두 커밋은 다시 쓰지 않았다.
- 근거: `fix.md`, `review.md`의 같은 번호, `S3-C\decisions.md` 20절. 범위는 `scope.txt`(이 회차에 `crates/hbs_view_source/src/language.rs`가 더해졌다). 범위 밖은 고치지 않았다.

**결함과 C마다 한 일.**

- **F1·C1(고침, 안전).** 제품 자리의 팩은 std 확인(`product_state`)의 답만 상태로 가진다. `states`(허용 기록)는 사용자 자리와 프로젝트 자리에만 적용된다(`crates/hbs_files/src/load.rs`의 `pack_part`). 그래서 한 바이트를 바꾼 std는 `states`가 `std`를 `Product`, `Enabled`, `Changed`, `Development`로 이름 지어도 `ProductUnverified`이고, 바꾸지 않은 std는 `states`가 `NotEnabled`로 이름 지어도 `Product`다. C1의 둘째 물음(`states`가 자리를 묻지 않고 id로만 맞춤)은 이제 제품 자리에 닿지 않는다: 사용자 자리 팩이 id `std`를 선언해도 그 상태는 그 사용자 조각의 것이고 제품 자리의 확인을 바꾸지 않는다.
  - 문서: `hbs_files.md` 29.1절의 4, 29.7절 보장 3과 "가정하면 안 되는 것", 33절의 "부르는 곳"·시험·보장, 34절의 7(처음의 읽기를 바꿨다고 적었다), `hbs_catalog.md` 23.3절.
  - 시험: `hbs_files` `tests/product_check`의 `no_state_given_stands_in_for_the_check_of_a_product_pack`(새). `tests/user_place`의 `the_states_name_a_pinned_user_pack`(새). `tests/load_cases`의 `the_states_and_the_pins_are_the_given_ones`는 이 규칙 자체를 고정한 2단계 시험이라 기대를 바꿨다(지시서 "계약과 접점"의 예외): 기대 표에 없는 제품 자리의 `acme.x`는 `states`의 `Changed`와 상관없이 `ProductUnverified`, 프로젝트 자리는 `Changed`.
- **F2(고침, 코드를 보장대로 넓혔다).** 29.7절 보장 2("링크를 따라가지 않는다")를 좁히지 않고 코드가 세 경우를 모두 본다. 고른 까닭: 안전 쪽(fail-closed)이고, 좁히면 자리 밖을 읽는 길이 계약에 남는다. 새 의존은 없다(이미 쓰는 `symlink_metadata`).
  - 자리의 폴더 자체가 링크: `Linked { place, path: <자리> }`이고 그 자리에서는 아무것도 읽지 않는다(`discover.rs`의 `look_in`, `look_in_user`. 사용자 자리면 고정한 id마다 판을 알 수 없다, C4). 글은 `hbs: 팩 자리 <자리>: 쓸 수 없음(링크는 따라가지 않음)`(자리 안 이름이 빈 글).
  - 링크인 `pack.toml`: 모든 자리에서 `Linked { place, path: <팩 폴더>\pack.toml }`(전에는 제품·사용자 자리에서 `ManifestMissing`, 프로젝트 자리에서 말 없음).
  - 팩 폴더 안의 링크: 적재기가 나열된 파일을 읽기 앞에 팩 폴더 아래의 조각마다(첫 폴더부터 파일까지) 따라가지 않고 링크인지 묻고, 링크가 있으면 읽지 않고 새 갈래 `PartProblem::Linked { file }`이다(`load.rs`의 `passes_link`). 그 팩은 다이제스트가 없어 고르지 않는다(제품 자리면 `ProductUnverified`). 글은 `hbs: <경로>: 쓸 수 없음(링크는 따라가지 않음)`.
  - 남는 경계는 문서에 적었다: 자리의 폴더보다 위(조상)의 경로는 부르는 쪽이 준 그대로 시스템이 푼다(19절, 29.7절 보장 2). 검사는 읽기 바로 앞에 조각마다 하고 원자적이지 않다("가정하면 안 되는 것").
  - `PlaceProblem::Linked`의 `folder`는 자리 안 이름(자리 폴더 아래 조각을 `\`로 이은 것: `<id>`, `<id>\pack.toml`, 사용자 자리는 `<id>\<판>`, `<id>\<판>\pack.toml`도. 자리 자체는 빈 글)이다.
  - 문서: `hbs_files.md` 19절(링크), 29.1절의 2(표, 자리 안 이름)와 3(나열된 파일의 경로), 29.7절 보장 2, 31절의 3에 주, 34절의 12. `hbs_catalog.md` 23.14절의 "링크". `hbs_cli.md` 20.9절.
- **F3·F4(고침).** 사용자 자리의 발견을 다시 지었다(`crates/hbs_files/src/discover.rs`).
  - `discover_packs(places, pinned)`가 고정한 id를 받는다(`load_registry`가 `project`의 `[pack]`에서 준다). 고정한 id마다 `<자리>\<id>`를 id로 바로 찾는다(자리를 나열해 찾지 않는다). 그래서 고정하지 않은 항목이 몇 개든, 시스템의 나열 차례가 어떻든 고정한 팩을 가리지 않는다. 찾은 폴더의 디스크 이름은 `fs::canonicalize`의 마지막 이름으로 id와 바이트로 견준다: Windows는 `Beta`를 `beta`로도 찾는데 이름은 대소문자를 가리므로, 다르면 그 id의 폴더가 아니다(전의 "id 폴더 이름이 고정의 id와 바이트로 같을 때만"을 그대로 지킨다).
  - 한도는 고정한 id의 판 폴더(와 그 안의 링크, 읽지 못한 항목)만 모든 고정한 id에 걸쳐 센다. 넘으면 `TooMany { User }` 하나이고 고정한 id마다 판을 알 수 없다(C4).
  - 고정하지 않은 항목(이름이 고정한 id가 아닌 폴더와 그 판 폴더, 링크, 읽지 못한 항목)은 따로 한도 256으로 세고 들여다보지 않는다: 판 폴더마다 `NotPinned`(이제 발견의 문제 `DiscoveryProblem::NotPinned`), 링크는 `Linked`, 경로 차례. 넘으면 하나씩 들지 않고 새 갈래 `NotPinnedTooMany { User, limit }` 하나이고 고정한 팩은 그대로다. `TooMany`를 쓰지 않은 까닭: `TooMany`는 "그 자리의 팩은 없다"이고, 고정한 팩이 쓰이는데 그 글을 보이면 거짓이다.
  - base처럼 한도를 넘는 첫 항목에서 나열을 멈춘다(`bounded`는 한도 다음 하나까지만 받는다). 링크와 읽지 못한 항목도 센다(F4의 "링크 N개가 N줄"). 넘은 자리(또는 쪽)의 다른 문제는 들지 않는다. 자리 안의 문제는 경로 차례로 정렬한다(전에는 나열 중의 문제가 시스템의 나열 차례였다).
  - 고정하지 않은 판 폴더는 매니페스트를 읽지 않는다(전에는 발견이 모든 사용자 판 폴더의 매니페스트를 읽고 적재기가 버렸다): ADR 0032 H의 "고려하지 않는다"에 더 가깝다. 그래서 `pack.toml`이 없는 고정하지 않은 판 폴더도 `NotPinned`다(전에는 `ManifestMissing`).
  - 문서: `hbs_files.md` 14절(표면), 14.2절, 19절(고정한 id, 고정하지 않은 항목, 한도, 차례), 29.1절의 1·2, 29.7절 보장 8, 31절의 4에 주, 34절의 8~10. `hbs_catalog.md` 23.1절, 23.14절. 19절과 29.1절·23.14절의 보장이 이제 같은 것을 말한다.
- **F5(고침).** `crates/hbs_cli/src/load_text.rs`의 `NotPinned` 사례가 `r"demo\0.2.0"`(역슬래시)을 넣고 `r"hbs: 팩 자리 user: demo\0.2.0: 쓸 수 없음(프로젝트가 고정하지 않은 팩)"`을 기대한다. 이 회차의 새 사례도 역슬래시를 raw 글로 썼다. 바뀐 파일 모두에 NUL 바이트가 없음을 바이트로 훑었다.
- **F6(고침).** 아래 CS-a 절의 "CS-a가 기대를 바꾼 시험과 근거"에 CS-a의 바뀐 시험을 시험마다 예외와 근거로 적었다(`hbs_files`의 `tests/images`·`tests/skeleton`, `hbs_cli`의 `loader_cases` 이미지 사례와 손 타입 네 자리, `src/text.rs`, `hbs_catalog`, `hbs_engine`). `hbs_cli.md` 20.21절의 "기대를 바꾼 시험"에 CS-a의 `hbs_cli` 예외와 이 회차의 것을 더해 "그 밖의 기대는 바뀌지 않았다"가 사실이 되게 했다.
- **F7(고침).** `Linked`의 글을 `쓸 수 없음(링크는 따라가지 않음)`으로 바꿨다: 링크의 종류를 말하지 않는다. 따라가지 않으므로 무엇을 가리키는지 읽지 않고, "폴더"라고 이름 짓지 않는다. `ux.md` 3절의 `쓸 수 없음(<이유>)` 꼴이고 새 상태 낱말은 없다. 자리 자체의 링크, 팩 파일의 링크도 같은 이유 글이다. `hbs_cli.md` 20.9절, `hbs_files.md` 34절의 5.
- **F8(고침).** `crates/hbs_engine/tests/stage_two/guard.rs`의 두 시험 이름: `a_type_with_a_destructive_safe_verb_is_refused_by_engine_new`, `roles_to_open_refuses_a_destructive_safe_verb_before_opening_a_role`. 본문은 그대로다. `hbs_engine.md`의 시험 목록과 옛 이름의 주를 맞췄다.
- **F9(고침).** `crates/hbs_cli/src/loader_cases.rs`의 `each_registry_problem_row_shows_its_line` 주석이 실제 범위를 말한다: 2단계 20.9절 행 가운데 제품·프로젝트 자리의 적재가 만나는 것. 사용자 자리의 줄 이야기를 뺐고, 이 꾸러미가 더한 행(`ReleaseUnfit`, `Linked`, `NotPinnedTooMany`, `PinFitUnknown`, `PackPinAmbiguous`, 팩 파일의 `Linked`)은 `load_text`의 시험이 글을 보고, `NotPinned`는 `the_user_place_gives_the_packs_the_project_pins`도 본다고 적었다.
- **C2(고침).** 진단 띠의 `제품 자리(확인됨)`은 경고 모양이 아니다. `StripKind`에 `VerifiedPack`을 더하고(`crates/hbs_view_source/src/strip.rs`: `Product`인 팩 알림은 `VerifiedPack`, 다른 상태는 그대로 `Pack`), `language.rs`의 `badge`가 `VerifiedPack`을 `(Icon::Info, StatusTone::Info)`로 그린다 [출발점]. `제품 자리(미검증)`, `허용 안 됨` 등은 지금대로 `Warning`과 `Warning`이다. `Success`가 아닌 까닭: 확인된 팩은 통과한 시험이 아니다(정직성 규칙 8, `hbs_files.md` 33절 "가정하면 안 되는 것"). `StripKind::Pack`에 상태를 싣지 않은 까닭: `tests/surface/part2.rs`의 343행(`item("std: 제품 자리(미검증)", StripKind::Pack)`)이 고치지 않는 손 값(지시서 (나))이다. 문서: `hbs_view_source.md`의 표면, 9.4절의 2, `pack_note_text` 행. 화면 확인표 2차에 오를 [출발점]이다(소유자 확인 필요).
- **C3(받아들임, 고치지 않음).** `hbs.exe`가 사용자 자리를 알려고 known-folder를 부르는 것은 `hbs_cli.md` 8.5절과 판정 19절 3대로다.
- **C4(고침, fail-closed).** 사용자 자리에서 고정한 id의 폴더 가운데 판을 읽지 못한 것이 있으면 그 고정은 아무것도 고르지 않고, 줄 하나가 그 폴더를 이름 댄다.
  - 적재기가 그런 id마다 새 장소 문제 `PlaceProblem::PinFitUnknown { place: User, id, folders }`(자리 안 이름, 이름 차례) 하나를 발견의 문제 다음에 id 차례로 준다. 판을 읽지 못한 폴더: 매니페스트를 읽지 못하거나 복호하지 못한 사용자 조각(C4 그대로), 그리고 발견의 `Discovery::user_unknown`(판 폴더에 `pack.toml`이 없거나 파일이 아니거나 링크이거나 너무 크거나 읽지 못함, 링크이거나 종류를 읽지 못한 항목, 링크이거나 나열하지 못한 id 폴더, 자리 자체가 링크이거나 고정한 쪽이 `TooMany`일 때의 모든 고정한 id).
  - `Registry::build`의 2단계: `problems`에 그 id의 `PinFitUnknown`이 있으면 그 id의 어느 자리의 어느 조각도 고르지 않는다(모두 `selected: false`인 항목). 그 id에는 `PackPinAmbiguous`도 `PackPinUnsatisfied`(`unmatched_pins`의 것도)도 없다: 그 장소 문제가 한 번 말한다. 깨진 폴더 자체의 문제는 그 다음 줄이다. 글: `hbs: 팩 자리 user: <folders>: 판을 읽지 못해 고정 <id>에 맞는지 모른다. 어느 판도 쓰지 않는다`.
  - 장소 문제로 둔 까닭(새 `RegistryParts` 필드가 아닌): 처음에는 `RegistryParts::unknown_fits` 필드와 `RegistryProblem::PackPinUnknown`으로 지었으나 gate의 clippy가 범위 밖 `crates/hbs_plan/tests/preflight/mod.rs:359`의 `RegistryParts` 리터럴에서 멈췄다. `PackPart`도 같은 파일이 리터럴로 짓는다. 그래서 두 구조의 필드는 바꾸지 않고 `PlaceProblem`의 새 갈래로 `build`에 닿게 했다(`PlaceProblem`을 빠짐없이 가르는 곳은 범위 안의 `hbs_cli` `load_text.rs`와 `hbs_files` 시험뿐이다). 매니페스트가 없는 조각에는 id가 없고, 폴더 이름에서 id를 읽는 것은 이름에서 뜻을 짓는 것이라 쓰지 않았다.
  - 매니페스트가 깨진 판 밖으로 넓힌 까닭: 판을 읽지 못한 까닭이 무엇이든(매니페스트 없음, 링크, 크기) 그 판이 고정에 맞는지는 모르는 값이다(AGENTS 2의 2). 복호 실패만 막으면 같은 폴더의 `pack.toml`을 지우는 것만으로 어느 판이 쓰일지가 말없이 바뀐다.
  - 문서: `hbs_files.md` 19절, 29.1절의 2와 5, 29.7절 보장 9, 34절의 4와 11. `hbs_catalog.md` 23.1, 23.4절 2, 23.14절. `hbs_cli.md` 20.9절.

**새 시험과 그것이 잡는 변이.**

- `hbs_catalog` `tests/build::a_pin_whose_fit_is_not_known_selects_no_part_of_its_id`: 판을 알 수 없는 폴더를 후보에서 빼고 읽힌 판을 고르는 변이, 다른 자리의 같은 바이트를 고르는 변이, 알 수 없는 고정을 `PackPinUnsatisfied`나 `PackPinAmbiguous`로도 말하는 변이.
- `hbs_files` `src/discover.rs` 단위 시험: `the_bound_counts_links_and_unreadable_entries_and_stops_past_it`(링크를 한도에 세지 않는 변이, 나열을 다 모은 뒤 한도를 보는 변이, 시스템의 나열 차례를 두는 변이), `a_link_in_a_listing_is_linked_in_its_place`(나열 속 링크를 말없이 버리는 변이, 다른 자리로 말하는 변이. 검토가 든 `Entry::Link` 갈래).
- `hbs_files` `src/load.rs` 단위 시험: `a_link_and_an_unpinned_folder_are_named_below_their_place`(링크를 다른 자리로 옮기는 변이, 이름을 마지막 조각으로 자르는 변이, 자리 자체를 `packs`로 부르는 변이. 검토가 든 `place_problem`의 `Linked`와 사용자 자리 이름표), `a_link_anywhere_on_a_listed_path_is_found`(파일만 묻거나 첫 폴더만 묻는 변이, 물을 수 없는 조각 뒤를 계속 묻는 변이).
- `hbs_files` `tests/discovery`: `the_user_place_holds_a_version_folder_per_pinned_pack`(고정하지 않은 팩의 매니페스트를 읽는 변이, 판을 알 수 없는 폴더를 빼는 변이), `the_bound_of_the_user_place_counts_the_pinned_version_folders`(고정하지 않은 폴더를 세는 변이, `TooMany`에서 잘린 팩을 주는 변이), `many_unpinned_entries_do_not_hide_a_pinned_pack`(고정한 팩이 많은 고정하지 않은 폴더 뒤에서 빠지는 변이, 한도 뒤에 줄마다 내는 변이), `a_folder_spelled_otherwise_than_the_pin_is_not_pinned`(대소문자를 가리지 않는 찾기를 고정한 폴더로 받는 변이), `a_pinned_version_folder_without_a_manifest_to_read_is_of_unknown_version`(그 폴더를 말없이 후보에서 빼는 변이). `an_absent_user_place_is_empty_and_an_absent_product_place_is_unreadable`은 고정이 있어도 없는 자리는 문제가 아님을 더 본다.
- `hbs_files` `tests/user_place`: `many_unpinned_user_packs_change_neither_the_registry_nor_its_digest`(검토 F3의 사례: 한도가 고정하지 않은 폴더를 세는 변이, 한도 뒤에 줄마다 내는 변이), `a_pinned_version_that_cannot_be_read_leaves_the_pin_choosing_nothing`(검토 C4의 사례 `^0`과 0.1.0·0.2.0: 0.1.0을 고르는 변이, 프로젝트 자리의 사본을 고르는 변이, `pack.toml`이 없는 판을 빼는 변이, 고치면 `PackPinAmbiguous`), `the_states_name_a_pinned_user_pack`.
- `hbs_files` `tests/product_check::no_state_given_stands_in_for_the_check_of_a_product_pack`(F1: 허용 기록이 확인을 대신하는 변이).
- `hbs_cli` `src/load_text.rs`의 글 사례: 자리 자체의 `Linked`, `pack.toml`의 `Linked`, `NotPinnedTooMany`, `PinFitUnknown`, 팩 파일의 `Linked`(글을 바꾸는 변이, 역슬래시를 다르게 보이는 변이).
- `hbs_view_source` `src/language.rs`의 `the_verified_product_pack_is_no_warning_and_the_others_are`(확인된 팩을 경고로나 성공으로 그리는 변이), `tests/surface/part2.rs`의 `the_verified_product_pack_has_its_own_strip_kind`(확인된 팩에 경고의 갈래를 주는 변이, 다른 상태에 확인된 갈래를 주는 변이).
- 넣어 본 변이(`target\cs-fix\mutate.py`로 넣고 그 크레이트의 시험을 돌리고 되돌렸다. 모두 잡혔다): 제품 자리에 `states`가 앞섬(`load_cases`, `product_check`), 디스크 이름 견줌을 뺌(`discovery`), 고정한 쪽 한도를 고정하지 않은 나열과 나눠 씀(`discovery`, `user_place`), 한도 뒤에 고정하지 않은 줄을 냄(`discovery`, `user_place`), 매니페스트 없는 사용자 조각을 알 수 없는 고정에서 뺌(`user_place`), 매니페스트 없는 판 폴더를 알 수 없는 폴더에서 뺌(`discovery` 둘, `user_place`), 나열된 경로의 첫 조각만 물음(`load` 단위 시험), 한도가 링크를 세지 않음(`discover` 단위 시험), `build`가 알 수 없는 고정을 무시함(`build`), 띠의 확인된 팩을 경고로 그림(`language` 단위 시험).

**고친 파일(크레이트마다, 이 회차).**

- `hbs_catalog`: `src/{build,parts}.rs`, `tests/build/mod.rs`.
- `hbs_files`: `src/{discover,load}.rs`, `tests/{discovery,load_cases,product_check,registry_load,skeleton,surface,user_place}/mod.rs`.
- `hbs_engine`: `tests/stage_two/guard.rs`(이름만).
- `hbs_cli`: `src/{load_text,loader_cases}.rs`.
- `hbs_view_source`: `src/{language,strip}.rs`, `tests/surface/part2.rs`(새 시험 하나. 172, 181~185, 343행은 그대로).
- `docs/interfaces`: `hbs_catalog.md`, `hbs_cli.md`, `hbs_engine.md`, `hbs_files.md`, `hbs_view_source.md`.
- 기준(`fixtures/**`), std 팩, 매니페스트, lock, 정책은 고치지 않았다. 다시 낸 기준의 값은 그대로다(사용자 팩이 없는 PC의 답은 바뀌지 않는다).

### CS-a 규칙과 키

이 행(CS-b·c)이 시작할 때 이 파일은 없었다(CS-a의 보고가 여기에 쓰이지 않았다). 아래는 CS-a의 보고가 아니라 CS-b·c가 커밋 `34ef86bc813c03d5784bda4b0356ebdda7ede1d2`의 차이에서 옮긴 사실뿐이다. CS-a의 물음(R1~R6)과 그 답은 `S3-C\decisions.md` 14절에 있다.

- 커밋 `34ef86bc813c03d5784bda4b0356ebdda7ede1d2`(`S3-CS: CS-a: std가 지나야 하는 규칙과 키(...)`). 그 커밋은 핵심 gate를 지나지 못했다: 새 규칙이 개정 전 std `debugger@1`을 거부했다(판정 14절). 뒤의 행에서 지난다.
- 바꾼 것(차이에서): `hbs_catalog`의 안전 동작 규칙 `safe_verb_faults`와 놓는 동작 규칙 `release_faults`(`src/rules.rs`), 키 `released_by`·`span`(`Verb::released_by`, `Verb::spans`, `WriteSpan`), 진단 종류 `safe-verb-invalid`, `RegistryProblem::ReleaseUnfit`, 사례 표 `fixtures::safe_verb_cases()`. `hbs_engine`의 `UnsupportedCause::{SafeVerbRule, StartArguments}`(2단계 `SafeVerbParams`를 대신한다). `hbs_files::image_segments`의 형식 선언 인자와 `ImageError::{FormatUnknown, FormatMismatch}`, `hbs_cli`의 적재(A9)와 글. 문서 `hbs_catalog.md` 26절, `hbs_engine.md` 3절, `hbs_files.md` 22절, `hbs_cli.md` 8.4·20.4·20.9절.

**CS-a가 기대를 바꾼 시험과 근거**(수정 회차가 차이에서 적었다, 검토 F6). 모두 지시서 "계약과 접점"의 예외(이 꾸러미가 바꾸는 규칙 자체를 고정한 시험)다.

- `hbs_files` `tests/images`(예외: 원시 이진의 옛 규칙. 이미지 형식 OD-34 (a)):
  - 모든 `image_segments` 부름에 새 인자 `declared`가 들었다. ELF와 Intel HEX의 사례는 `None`(선언 없음)이고 기대가 그대로다.
  - `a_raw_binary_is_one_segment_at_its_base`가 `a_declared_raw_binary_is_one_segment_at_its_base`가 되었다: 2단계 규칙(`base`만 있으면 무엇이든 원시 이진)이 3단계에 없어서 원시 이진의 사례가 `Some(Binary)`를 선언한다. 구간과 거부의 기대는 그대로다.
  - `Empty`·`TooLarge`의 시험이 `base`를 준 사례에 이진을 선언한다(같은 까닭). 선언 없는 `TooLarge` 사례를 더했다.
  - 새 시험: `bytes_of_no_declared_format_that_are_neither_elf_nor_hex_are_refused`(`FormatUnknown`), `a_declared_format_is_held_against_the_content`(`FormatMismatch`).
- `hbs_files` `tests/skeleton`의 `the_image_reader_reads_the_example_elf_and_a_raw_binary`(같은 예외): 예제 ELF는 `None`으로 그대로, 원시 이진은 `Some(Binary)`를 선언한다.
- `hbs_cli` `src/loader_cases.rs`:
  - `each_image_of_the_profile_has_its_fact`(같은 예외, A9의 채택): `present`와 `nobase`가 `format = "binary"`를 선언한다. 새 규칙의 사례 `unknown`(형식을 알 수 없음)과 `mismatch`(선언과 내용이 다름)를 더해 사례가 6에서 8이 되었다. 앞의 여섯의 기대는 그대로다.
  - 레지스트리를 거치는 손 타입 네 자리(예외: 레지스트리를 거치는 손 타입, Step 0 2.7절, 판정 4절의 3): `the_registry_comes_from_the_product_and_the_project_place`(`beta.y@1`), `unit_type`(단위 사례 다섯이 쓰는 도움 함수), `cli-problem-duptype`(`dup.t@1`), `a_role_no_line_names_whose_type_the_registry_does_not_find_stops_a11`(`beta.y@1`과 `@2`를 짓는 닫힘 하나)의 `effect = "energize"`를 `"stimulate"`로 바꿨다. 놓는 동작의 규칙(`hbs_catalog.md` 26.2절)이 상태 쌍에 들지 않는 `energize` 동작에 `released_by`를 요구하므로 그대로면 레지스트리가 그 타입을 받지 않는다. 그 시험들은 효과의 등급을 보지 않는다.
- `hbs_cli` `src/text.rs`의 엔진 거부 글 시험(예외: 2단계의 `SafeVerbParams` 거부): `SafeVerbParams`의 글(`이 판의 엔진은 필수 매개변수가 있는 안전 동작을 부르지 않는다`)이 안전 동작 규칙 `SafeVerbRule`의 글로 바뀌었다. `StartArguments` 글의 시험이 더해졌다.
- `hbs_engine` `tests/stage_two/declarations.rs`(같은 예외): `a_safe_verb_with_a_required_parameter_is_not_run`이 `a_safe_verb_with_a_parameter_is_not_run`이 되었다: 이제 기본값이 있는 매개변수도 거부된다(`SafeVerbRule`). 새 시험 `the_engine_refuses_each_case_of_the_safe_verb_rule_the_decoder_refuses`. `tests/stage_two/streams.rs`의 `a_start_with_arguments_is_not_run_and_one_without_runs`는 새 시험이다.
- `hbs_catalog`(근거는 `hbs_catalog.md` 26.6절에도 있다. 예외: 규칙이 거부하게 된 손 타입): `tests/schema`의 `BASE`(안전 위치 `low`의 동작 `lower`에 기본값이 있는 매개변수가 있었다: 안전 동작을 매개변수 없는 `rest`로 바꾸고 `lower`는 그대로), `tests/decode`의 `every_type_word_of_stage_one_is_its_value_type`(인자를 안전 동작 `off`가 아니라 `on`에 둔다), `tests/build`의 `FAN`(쌍 없는 `energize` 동작 `spin`을 `stimulate`로), `tests/kind`(진단 종류가 31에서 32: `safe-verb-invalid`), `tests/builders`(새 멤버 `released_by: None`, `spans: []`).

### CS-b·c std 개정과 재발행

- 커밋: `3752af1276b3f18ae1f633b1e7120386952f8745`. 메시지 `S3-CS: CS-b·c: std 팩 개정(0.3.0), std 확인의 기대 표, 사용자 팩 자리, G 쪽 맞춤, 1·2단계 기준 재발행, fixtures/README.md의 3단계 절 머리, 엔진 guard 시험 둘(판정 14절 R1)`.

**한 일.**

1. **std 팩 개정 0.3.0**(`packs/std/`). `pack.toml`의 `version = "0.3.0"`(라이선스 `LicenseRef-hbstudio` 그대로). `supply.type.toml`의 `clear_trip`에 `requires_fresh = ["setpoint"]`(I11). `debugger.type.toml`의 `disconnect`, `halt`가 `effect = { toward_safe = "de_energize", otherwise = "stimulate" }`(I3), `write8`~`write64`의 `addr`에 `span = 1, 2, 4, 8`(I9), `power_on`에 `released_by = "power_off"`(I1). `relay`, `console`, `can`, `raw`의 바이트는 그대로다. 손 fixture `std_supply_v1()`, `std_debugger_v1()`, 다이제스트 상수, `std_pack_entry()`(0.3.0, `Product`)를 손으로 고쳤다.
2. **std 확인**(I4, OD-36 (a)). `hbs_files::{ExpectedPack, PRODUCT_PACK_TABLE, product_state}`(`src/product.rs`, `hbs_files.md` 33절). 표는 `std 0.3.0 sha256:c3af9032…dbe3c` 한 줄이고, `load_registry`가 제품 자리의 팩마다 부른다(수정 회차 뒤로 `states`와 상관없이). 명령줄과 앱이 같은 적재기로 부르므로 함수 하나, 부르는 곳 둘(T-7). 명령줄의 기록 머리와 앱의 레지스트리가 같은 std에 `Product`다.
3. **사용자 팩 자리**(OD-12 (a), ADR 0032 H). `AppFolders::user_packs`(`<로컬>\hbstudio\packs`, `USER_PACKS`), `PackPlaces::user`, `Discovery::user`(두 층 `<id>\<판>\`), `DiscoveryProblem::Linked`·`PlaceProblem::Linked`(링크는 따라가지 않는다), `PlaceProblem::NotPinned`(고정하지 않은 사용자 팩), `RegistryProblem::PackPinAmbiguous`(고정이 두 판에 맞음). `Registry::build`의 고르기(`hbs_catalog.md` 23.4절 2, 23.14절). `hbs_cli`의 `Install::with_user_packs`/`user_packs`, `main`이 `app_places`의 자리를 준다(얻지 못하면 8.5절의 글로 종료 2), 적재 A3이 그 자리를 준다, 새 글 넷(20.9절). 수정 회차가 발견을 고정한 id로 다시 지었다(위).
4. **G 쪽 맞춤**(OD-84 (i)(iii), 판정 6절의 3). (가) 실제 std를 읽는 시험이 `Product`를 기대한다(`hbs_workspace` `tests/registry/places.rs`, `tests/derived/packs.rs`, `tests/analysis/complete.rs`, `hbs_view_source` `tests/part2/completion.rs`). (다) `pack_state_word(Product)` = `제품 자리(확인됨)`, 진단 띠의 `pack_notes`가 `Product`도 싣고(`derived.rs`), 완성 항목의 `item_note`는 `Product`에 낱말을 붙이지 않는다(`strip.rs`), `tests/surface/part2.rs` 171행. (라) `src/registry.rs`(`PackPlaces { user: None, .. }`와 주석), `src/folders.rs`의 시험 모듈(`user_packs`). (나)의 손 fixture는 고치지 않았다. (마) `tests/derived/toml.rs`는 고치지 않고 녹색이다.
5. **재발행 37개**(T-6 (i)). Step 0 2.1절의 목록 그대로: 기록 15, 데모 기록 2, 대화록 15, 데모 대화록 1, 다이제스트 4. 기록은 머리 줄만(`registry`, `input_digest`, std 타입 입력의 `in`, std 항목 `0.3.0`·새 다이제스트·`product`, 사용자 자리 `not_read` 항목 없앰), 대화록은 `initialize` 두 줄의 `manifest_sha256`만. 판 줄은 그대로다. 같은 값을 담은 N 코드: `hbs_record`의 `src/fixtures/records_b.rs`, `src/fixtures/stage2.rs`, `tests/stage_two_records/mod.rs`, `hbs_wire`의 `tests/reissues/mod.rs`, `tests/stage_two_transcripts/data.rs`, `hbs_cli`의 `src/link.rs`, `src/session.rs`, `tests/scenarios/peer.rs`. `hbs_wire/tests/widened/mod.rs`는 다시 낸 기준을 읽지 않아(손 견본) 고치지 않았다.
6. **`fixtures/README.md`**(T-11). 2단계 절의 재발행 주("다이제스트 파일의 두 꼴"의 재발행 글머리, 덧붙임 6의 고침, 새 덧붙임 7), 3단계 절 `## 3단계 (fixtures/s3/)`의 머리와 소절 머리 아홉(control, transcripts, runs, gate, descriptors, conformance, templates, demo, user. 소절마다 "이 소절은 <행>이 쓴다").
7. **엔진 guard 시험 둘**(판정 14절 R1). 첫째(수정 회차의 이름 `a_type_with_a_destructive_safe_verb_is_refused_by_engine_new`)는 `Engine::new`가 `destructive` 안전 동작의 타입을 선택과 상관없이 `Unsupported { role: main, member: off, cause: SafeVerbRule }`로 거부함을, 둘째(`roles_to_open_refuses_a_destructive_safe_verb_before_opening_a_role`)는 `roles_to_open`이 같은 답으로 열기 전에 거부함을 본다.
8. **문서.** `hbs_catalog.md`(17.1~17.4, 23.1~23.4, 23.10, 새 23.14, 26절의 CS-b 글), `hbs_files.md`(머리, 14절, 14.2, 19, 26.2, 29.1, 29.4, 29.5, 29.7, 30, 새 33, 34), `hbs_cli.md`(2.1, 4, 8.5, 20.4 A3, 20.8 `packs`, 20.9, 20.12·20.15의 해당 줄, 새 20.21), `hbs_engine.md`(guard 시험의 R1), `hbs_record.md`, `hbs_wire.md`, `demo-pack.md`의 값과 문장, `hbs_workspace.md`, `hbs_view_source.md`의 G 맞춤 문장.

**고친 파일(크레이트마다, CS-b·c).**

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

- **`PlaceNotRead { User }`는 갈래로 남았다.** 계획(부록 1 1.7절 CS-b의 3)은 "없어진다"였으나 판정 6절의 3이 앱의 길로 남기라고 했다. 적재기에 사용자 자리를 주지 않으면(`PackPlaces::user = None`, 앱과 `Install::beside`) `not_read: [User]`이고, `hbs.exe`는 언제나 준다. 그래서 1·2단계 기준과 명령줄의 출력에서는 없어졌다. 명령줄의 그 줄의 글은 `쓸 수 없음(이 단계에서 읽지 않음)`에서 `쓸 수 없음(읽지 않음)`으로 바꿨다. 판정 19절의 2가 받았다.
- **링크한 팩 폴더의 시험은 실제 junction으로 하지 못했다**(판정 19절의 1). 규칙은 단위 시험이 손으로 지은 값으로 본다.
- **`tests/streams/lost.rs`의 틀은 사용자 자리를 주지 않는다**(`Install::beside` 그대로). 범위 밖의 `tests/streams/safe_order.rs`가 그 틀의 stderr 줄 수(4)에 사용자 자리의 줄을 넣어 세기 때문이다. 줄의 글만 바뀌었다(수용 12의 "사용자 자리의 줄").
- **알 수 없는 사용자 자리**(추측 금지 4). known-folder 호출이 실패하면 `hbs.exe`는 아무것도 읽기 전에 종료 2와 `hbs: 사용자 팩 자리를 알 수 없다: <폴더> 폴더를 얻지 못했다(<코드>): <글>`이다(8.5절). 기록 머리에 `NotRead { User }`는 남지 않는다. 없는 사용자 자리 폴더는 팩이 없는 자리이고 문제가 아니다. 판정 19절의 3이 받았다.

**추측 금지에서 정하거나 남긴 것.**

1. 키의 철자: CS-a가 `released_by`, `span`(가칭 그대로)을 골랐고 판정 14절 R3이 확정했다. CS-b·c가 고른 이름: `PlaceProblem::{Linked, NotPinned}`, `DiscoveryProblem::Linked`, `RegistryProblem::PackPinAmbiguous`, `AppFolders::user_packs`, `USER_PACKS`, `ExpectedPack`, `PRODUCT_PACK_TABLE`, `product_state`, `Install::{with_user_packs, user_packs}`. 수정 회차가 고른 이름: `DiscoveryProblem::{NotPinned, NotPinnedTooMany}`, `Discovery::user_unknown`, `PlaceProblem::{NotPinnedTooMany, PinFitUnknown}`, `PartProblem::Linked`, `StripKind::VerifiedPack`. 기록과 전송에 나가는 철자는 없다(`tools/policy/wire-fields.txt`와 겹치지 않는다).
2. 너비가 없는 `destructive` 동작: 판정 14절 R4대로 레지스트리는 받는다(CS-a).
3. `clear_trip`의 쌍둥이: 16.9절의 완전성은 `requires_fresh`의 읽기에 쌍둥이 항목을 요구하고, `[twin.reading.setpoint]`은 `on` 때문에 이미 있다. 더할 것이 없었다(`hbs_catalog.md` 17.4절).
4. 사용자 자리가 없을 때와 얻지 못할 때: 위 "알 수 없는 사용자 자리".
5. 링크를 만드는 수단: 없다(판정 19절의 1). `.cmd`, `mklink`, 심볼릭 링크는 쓰지 않았다. 링크를 만들지 못하고 넘기는 시험은 없다.
6. 한 id의 두 판에 맞는 고정: `PackPinAmbiguous`, 어느 판도 고르지 않는다. 같은 판의 두 폴더도 그렇다. 판을 알 수 없는 판이 있는 고정: `PinFitUnknown`, 어느 것도 고르지 않는다(수정 회차, C4).
7. 새 글(주도 세션이 볼 것, [출발점]): `hbs: 팩 자리 <자리>: <folder>: 쓸 수 없음(링크는 따라가지 않음)`(수정 회차에 고쳤다), `hbs: 팩 자리 <자리>: 쓸 수 없음(링크는 따라가지 않음)`(자리 자체, 수정 회차), `hbs: <경로>: 쓸 수 없음(링크는 따라가지 않음)`(팩 파일, 수정 회차), `hbs: 팩 자리 <자리>: <folder>: 쓸 수 없음(프로젝트가 고정하지 않은 팩)`, `hbs: 팩 자리 <자리>: 프로젝트가 고정하지 않은 항목이 <limit>개보다 많다. 하나씩 적지 않았다`(수정 회차), `hbs: 팩 자리 <자리>: <folders>: 판을 읽지 못해 고정 <id>에 맞는지 모른다. 어느 판도 쓰지 않는다`(수정 회차), `hbs: 팩 <id>: 고정에 맞는 사용자 자리의 판이 둘 이상이다(<판들>). 어느 쪽도 쓰지 않는다`, `hbs: 팩 자리 <자리>: 쓸 수 없음(읽지 않음)`, `hbs: 사용자 팩 자리를 알 수 없다: …`(8.5절). 상태 문구는 `ux.md` 3절의 `쓸 수 없음(<이유>)` 꼴이고 새 상태 낱말은 없다.
8. S3-GW2 전의 앱: 지금처럼 `PlaceNotRead { User }`를 받는다(앱의 길). 새 문제의 앱 글은 G 행 b1, b2의 것이다. 앱은 사용자 자리를 읽지 않으므로 지금은 제품 자리의 `Linked`(자리 자체, 항목, `pack.toml`)와 팩 파일의 `Linked`만 앱에 닿을 수 있다.
9. `Product`의 낱말: base의 `ux.md` 3절이 `제품 자리(확인됨)`과 그 자리를 말한다. 그대로 맞췄다. 띠의 모양은 수정 회차의 C2(`Info`와 `Info`).
10. 범위 밖의 깨짐: `tests/streams/safe_order.rs`(위). 수정 회차에는 `hbs_plan` `tests/preflight`의 `RegistryParts` 리터럴이 처음 설계를 막아 설계를 바꿨다(C4). 범위 밖 파일은 고치지 않았다.

**다이제스트를 계산한 명령(두 도구, CS-c).**

- 파일: Git Bash `sha256sum packs/std/pack.toml packs/std/types/*.toml`과 PowerShell `Get-FileHash -Algorithm SHA256 -LiteralPath <파일>`. 같았다: `pack.toml` `71b2e2e9…09e01`(530바이트 31줄), `supply.type.toml` `9325d513…6b811b`(3247, 144), `debugger.type.toml` `18129ff2…6f4c83`(4953, 248). 나머지 넷은 그대로다.
- 블록: 해시한 글(블록의 줄에서 앞의 두 칸을 빼고 LF로 이은 바이트)을 `target\cs-digests\blocks\` 아래 파일에 써서 `sha256sum <파일>`로 셌다(작은 스크립트, 커밋하지 않았다). 그다음 PowerShell이 다이제스트 파일을 따로 읽어 블록마다 같은 바이트를 `[IO.File]::WriteAllBytes`로 쓰고 `Get-FileHash -Algorithm SHA256`으로 세어 적힌 값과 견줬다: 스물일곱 블록 모두 같았다. `std.txt`의 일곱 줄도 `Get-FileHash`로 견줬다.
- 다시 낸 값: `pack std 0.3.0` `c3af90327b9666280b4a2224993647ef9e2b1c900bff1ff4f48a7cc53cfdbe3c`, `registry std` `99db3013…7e30`, `registry example` `a77867f0…7b1e`, `registry demo` `6c2e83c6…56d7`, `types ecu_a` `ed7106b5…e821`, `types rig_a` `d5438008…16e9`, `types board_a` `d299cea6…6064`, `run` 블록 열일곱(`runs.txt`). 수정 회차는 이 값들을 바꾸지 않았다.

**기대를 바꾼 시험과 근거(CS-b·c와 수정 회차. 수용 12의 칸, 또는 예외).**

- 다이제스트: `hbs_catalog` `tests/build`(내용 다이제스트의 줄 `pack std 0.3.0`), `tests/demo_pack`, `tests/pack_fixtures`, `tests/std_files`(바이트·줄 수, 판 줄), `hbs_files` `tests/registry_digests`, `tests/registry_load`, `tests/demo_files`, `tests/data_files`(매니페스트 판), `hbs_record` `tests/stage_two_records`, `hbs_wire` `tests/reissues`, `tests/stage_two_transcripts/data.rs`, `hbs_cli` `src/link.rs`, `src/session.rs`, `tests/scenarios/peer.rs`의 타입 집합 상수.
- std의 판·다이제스트·상태: 위의 `std_part()`/`std_pack_entry()`(`Product`), G의 (가) 시험 넷과 (다)의 `tests/surface/part2.rs` 171행(`Product`의 낱말).
- 사용자 자리의 항목과 줄: `hbs_files` `tests/discovery`·`tests/load_cases`·`tests/skeleton`·`tests/surface`·`tests/places`(새 멤버 `user`, `user_packs`), `hbs_cli`의 열넷(`src/load_text.rs`, `src/loader_cases.rs`, `tests/check/{mod,acceptance,calls}.rs`, `tests/load/mod.rs`, `tests/scenarios/{peer,real}.rs`, `tests/streams/{aborted,example,lost,messages,mod,watermark}.rs`)과 `tests/headers/mod.rs`(배치에 스크래치 사용자 자리).
- 예외(이 꾸러미가 바꾸는 규칙 자체): `hbs_engine` `tests/stage_two/guard.rs`의 둘(판정 14절 R1: `destructive` 안전 동작의 타입은 이제 `Engine::new`가 거부한다. 수정 회차에 이름만 바꿨다, F8).
- 수정 회차의 예외(이 꾸러미가 바꾸는 규칙 자체): `hbs_files` `tests/load_cases::the_states_and_the_pins_are_the_given_ones`(F1), `tests/discovery`의 사용자 자리 시험 셋(고정한 id를 받는 발견: 고정하지 않은 판 폴더가 `NotPinned`, 한도가 고정한 쪽만), `tests/surface`(새 갈래의 멤버), `tests/skeleton`(새 인자), `hbs_cli` `src/load_text.rs`의 `Linked`·`NotPinned` 글 사례(F7, F5).
- 새 시험(기대를 바꾼 것이 아니다): CS-b·c의 `hbs_catalog` `tests/build::in_the_user_place_the_pin_chooses_the_version`, `hbs_files` `tests/user_place`(여섯), `tests/product_check`(넷), `tests/discovery`의 셋, `src/discover.rs`의 단위 시험, `hbs_cli` `src/main.rs`의 `an_unknown_user_place_has_the_words_of_8_5`, `src/loader_cases.rs`의 `the_user_place_gives_the_packs_the_project_pins`, `tests/install`의 `the_user_pack_place_is_the_one_given_and_beside_gives_none`. 수정 회차의 새 시험은 위 "새 시험과 그것이 잡는 변이".
- 그 밖의 기대는 바뀌지 않았다.

**남는 기계 의존.** 실제 `hbs.exe`를 띄우는 프로세스 시험(`tests/check/acceptance.rs`, `tests/scenarios/real.rs`, `tests/streams/{mod,example}.rs`)은 `tests/support`의 `run_hbs`로 띄운다. 그 함수는 띄우기 전에 이 PC의 사용자 팩 자리(`hbs_files::app_places`, 읽기만)를 보고 항목이 있으면 실패하며, 글이 `%LOCALAPPDATA%\hbstudio\packs`를 이름으로 든다(이 PC의 경로는 넣지 않는다). 이 PC에는 그 자리가 없다(gate가 녹색). 범위 밖의 `tests/binary/mod.rs`, `tests/fmt/mod.rs`는 `run_bounded`를 그대로 쓴다: 둘 다 레지스트리에 닿기 전에 끝나는 사례다.

## 수용 기준별 근거

1. 안전 동작의 규칙(CS-a). 개정한 std 타입 여섯이 진단 없이 든다: `hbs_catalog` `tests/std_decode`, `tests/std_types`, `hbs_files` `tests/data_files`, `tests/registry_load`(std 레지스트리 = 손 fixture).
2. 놓는 동작(CS-a). std `power_on`이 `released_by = "power_off"`로 레지스트리에 든다(`tests/registry_load`의 레지스트리가 손 fixture와 같다).
3. 쓰기 너비(CS-a). std `write8`~`write64`의 `spans`가 1, 2, 4, 8(손 fixture `std_debugger_v1()`과 복호가 같다).
4. 이미지 형식(CS-a). `s2_flash`의 기준은 그대로 통과한다(`hbs_cli` `tests/streams`, `tests/headers`).
5. 인자를 단 `start`(CS-a). 2단계 스트림 시험이 그대로 통과한다.
6. std 개정: 위 "한 일" 1. `hbs_catalog` `tests/std_files`(바이트, 줄, 판 줄, 라이선스), `tests/std_decode`(손 값과 같다). `relay`, `console`, `can`, `raw`와 `std.txt`의 그 줄은 그대로다.
7. std 확인: `hbs_files` `tests/product_check`(표의 자기 시험과 `registry.txt`의 손 값, 함수의 갈래, 스크래치 사본의 한 바이트·판·id, 수정 회차: `states`가 무엇을 말하든 한 바이트를 바꾼 사본은 `ProductUnverified`). 명령줄 머리(`fixtures/s2/**`의 `product`, `tests/headers`)와 앱의 레지스트리(`hbs_workspace` `tests/registry/places.rs`의 `Product`)가 같다. 검토 F1의 조건(`states`가 확인을 건너뜀)은 수정 회차가 닫았다.
8. 사용자 팩 자리: `hbs_files` `tests/places`(꼴만), `tests/discovery`(두 층, 고정한 id로 찾음, 두 한도), `tests/user_place`(고정 `=0.1.0`이 고름, 고정하지 않은 팩은 문제 하나, 내용 다이제스트가 같음: 고정하지 않은 팩이 한도보다 많아도, 같은 바이트는 팩 하나, 다른 바이트는 충돌, 판을 알 수 없는 판이 있으면 고르지 않음), `hbs_catalog` `tests/build`, `hbs_cli` `src/loader_cases.rs`. 검토 F3의 깨짐은 수정 회차가 닫았다.
9. 링크한 팩 폴더: 규칙과 갈래(나열 속 링크, 한도가 링크를 셈, 자리 안 이름, 나열된 경로의 조각마다의 물음)를 단위 시험이 손으로 지은 값으로 보고, 글은 `load_text`의 시험이 본다. **실제 junction 시험은 없다**(판정 19절의 1). 자리 자체와 `pack.toml`이 링크인 갈래는 실제 링크가 있어야 지나므로 시험이 없다. 말없이 통과하는 시험은 없다. 팩 폴더 아래의 링크(F2)는 수정 회차가 따라가지 않게 했다.
10. `PlaceNotRead { User }`: 1·2단계 기준과 명령줄 시험에서 없어졌다(위의 열넷, `tests/headers`). 앱의 길과 `Install::beside`에만 남는다.
11. 재발행: 37개, 판 줄 그대로, 계산 명령은 위. `fixtures/s1/**`와 "그대로인 기준"은 바이트가 그대로다. 수정 회차는 기준을 고치지 않았다.
12. 기대는 그대로: 위 "기대를 바꾼 시험과 근거"와 "CS-a가 기대를 바꾼 시험과 근거". 그 밖의 1·2단계 시험은 고치지 않고 통과한다.
13. G 쪽: (가) 넷이 `Product`로 통과, (나) 손 fixture 그대로(`ProductUnverified`, `tests/surface/part2.rs`의 172, 181~185, 343행 포함), (마) 고치지 않고 통과, `제품 자리(확인됨)`은 진단 띠에만 보이고 완성 항목에는 없다. 띠에서 그 항목은 `StripKind::VerifiedPack`이고 경고 모양이 아니다(수정 회차, C2).
14. 문서: 위 "한 일" 8과 수정 회차의 문서. 검토가 든 코드보다 넓은 보장 셋(33절, 29.7절 2, 29.1절·23.14절)은 이제 코드와 같다.
15. gate: 아래(수정 회차의 커밋 트리에서 PASS). 전체 gate는 주도 세션이 돌린다.

## 설계 결정과 이유

- 제품 팩 확인을 적재기 안에 둔 것: 명령줄과 앱이 모두 `load_registry`로 레지스트리를 지으므로, 그 안에서 부르면 두 길이 같은 함수를 부른다(T-7).
- (수정 회차) 제품 자리의 상태는 확인의 답뿐이다: 허용 기록의 줄 하나로 확인을 건너뛰는 길을 두지 않는다(판정 20절, fail-closed). 제품 팩은 허용이 필요 없으므로 잃는 것이 없다.
- (수정 회차) 사용자 자리의 고정한 id는 이름으로 바로 찾는다: 한도에서 나열을 멈추면서도 고정한 팩을 잃지 않는 길은 이것이다(시스템의 나열 차례는 약속이 아니다). 디스크의 이름 견줌은 `fs::canonicalize`의 마지막 이름으로 한다: `hbs_files`의 매니페스트에 `FindFirstFileW`(`Win32_Storage_FileSystem`)가 없고, 자리를 나열하지 않고 디스크의 철자를 얻는 표준 길이 그것이다. 링크가 아님을 먼저 보므로 마지막 이름은 그 폴더 자신의 것이다.
- (수정 회차) 고정하지 않은 쪽의 한도를 따로 두고 넘으면 줄을 하나씩 들지 않는다: 줄 수와 일의 양이 묶이고, 고정한 팩은 그것에 상관없다. 한도 안에서는 줄이 모두 경로 차례로 들어 같은 입력은 같은 답이다.
- (수정 회차) 판을 알 수 없는 고정은 장소 문제 `PinFitUnknown`이다: `RegistryParts`와 `PackPart`의 필드를 바꾸면 범위 밖 `hbs_plan` 시험의 리터럴이 깨진다. 매니페스트가 없는 조각의 폴더 이름에서 id를 읽지 않는다(이름에서 뜻을 짓지 않는다). 적재기는 고정한 id를 알므로 그 값을 준다.
- (수정 회차) 링크 검사를 코드로 넓힌 것: 좁히면 자리 밖을 읽는 길이 계약에 남는다.
- 고정은 id 폴더 이름으로 본다: 고정하지 않은 사용자 팩은 "고려하지 않는다"(ADR 0032 H)이므로 그 매니페스트를 복호하지 않는다. 수정 회차부터는 읽지도 않는다.
- 판 고르기를 `Registry::build`에 둔 것: 고르기와 "말없이 이기지 않음"은 23.4절의 몫이고 적재기는 고르지 않는다(29.7절의 보장 3).
- 링크는 폴더든 파일이든 문제다: 무엇을 가리키는지 보려면 따라가야 하고, 따라가면 자리 밖을 읽는다. 그래서 글도 종류를 말하지 않는다(F7).
- `hbs.exe`가 사용자 자리를 모르면 멈춘다: 다른 폴더를 세우지 않고(fallback 금지), 고정한 팩이 빠진 실행을 돌리지 않는다.
- (수정 회차) 띠의 확인된 팩은 `Info`: 경고는 거짓이고, 성공은 확인된 팩을 통과한 시험처럼 보인다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S3-CS\scope.txt base=099050fda8e176fc5b607faa2dd9607b6a00cf5a; 138 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 138 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 357 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1576 files outside legacy/ (1574 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 349 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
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

gate는 커밋 직전의 작업 트리(커밋과 같은 바이트)에서 돌았다. 그 뒤에 고친 것은 없다.

## 계약과 다른 점, 남은 것

- 수용 9의 실제 junction 시험이 없다(판정 19절의 1의 이름 붙은 틈). 자리의 폴더 자체, `pack.toml`, 나열된 파일의 경로가 링크인 갈래는 실제 링크로 지나는 시험이 없다(규칙은 단위 시험이 본다).
- 범위 밖의 낡은 주석: `crates/hbs_workspace/src/analysis.rs:305`, `src/completion.rs:53`(판정 19절의 6: S3-GW1이 고친다).
- `tests/streams/safe_order.rs`(범위 밖)가 사용자 자리의 줄을 세어, `tests/streams/lost.rs`의 틀은 사용자 자리 없이 둔다.
- 설계 3장의 "가칭 `released_by`"와 `write8..64`의 `span`(바이트)은 판정 14절 R3대로 주도 세션이 고친다.
- 새 글과 띠의 모양은 [출발점]이고 3단계 끝의 화면 확인표 2차와 S3-R이 본다(판정 19절의 4). 띠의 `제품 자리(확인됨)` 모양(`Info`와 `Info`)은 소유자 확인 필요.
- `hbs_files.md` 34절은 "주도 세션의 확인을 기다린다"이다: 수정 회차가 바꾼 4, 5, 7과 더한 8~12를 확인해 주기 바란다.
- report.md 파일 쓰기가 이 실행 환경에서 막혀, 이 보고는 마지막 메시지로 냈다.

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, 정책을 고치지 않았다.

## 리드에게 요청

1. 수정 회차의 새 표면과 글의 확인: `discover_packs`의 `pinned` 인자, `DiscoveryProblem::{NotPinned, NotPinnedTooMany}`, `Discovery::user_unknown`, `PlaceProblem::{NotPinnedTooMany, PinFitUnknown}`, `PartProblem::Linked`, `StripKind::VerifiedPack`, 그리고 위 추측 금지 7의 새 글(수정 회차 표시).
2. C4의 넓힘의 확인: 판을 알 수 없는 고정을 매니페스트가 복호되지 않은 판 말고도 발견이 판을 읽지 못한 고정한 폴더(매니페스트 없음, 링크, 너무 큼, 읽지 못함, 링크이거나 나열하지 못한 id 폴더, 링크인 자리와 `TooMany`)에 세웠다(`hbs_files.md` 34절의 11). 그리고 그것을 `RegistryParts`의 필드가 아니라 장소 문제로 둔 것(범위 밖 `hbs_plan` 시험 리터럴 때문). 필드로 두기를 바라면 `crates/hbs_plan/tests/preflight/mod.rs`(한 줄)를 범위에 넣는 꾸러미가 든다.
3. 고정하지 않은 판 폴더를 들여다보지 않게 바꾼 것(`pack.toml`이 없어도 `NotPinned`, 34절의 10)과, 고정한 id의 폴더를 이름으로 찾고 디스크의 철자를 `fs::canonicalize`로 견주는 것(34절의 8)의 확인.
4. 띠의 확인된 팩 모양 `Info`와 `Info`를 화면 확인표 2차에 올려 주기 바란다(소유자 확인 필요).
5. (앞 행에서 남은 것) 소유자에게 알릴 것(ADR 0032 H, 판정 19절의 5): 명령줄이 이제 사용자 팩 자리를 읽는다.
