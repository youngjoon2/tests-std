# UXR-W3O 검토 (검토 에이전트가 파일을 쓰지 못해 주도 세션이 마지막 메시지에서 옮김)
- reviewed_commit: 8781c080af60326ae28fb4cd86aead6dfa501dc5 | base: 4ee0bcaa47f83275886884f5a05f8d7dccb32f24 | verdict: 수정 필요

## 수행한 검증
코드 읽기(cargo 없음). 안전 초점 넷(두 확인, 실장비·포트를 열지 않음, `실장비 검증 아님`, 옛 허용 기록을 지어내지 않음)에 차단 없음. 범위와 커밋 깨끗함.

## 수용 기준 대조
1 충족(F1의 상태는 어느 시험도 보지 않음), 2 대체로 충족(F2), 3 충족, 4 충족(시험 없는 동작은 F4), 5 보고의 PASS를 받음(확인하지 않음).

## 결함
F1 [주요] `crates/hbs_view_packs/src/manager.rs`의 `action`·`request`, `src/conformance.rs`의 `go_on`·`test_chosen`·`inspect_chosen_button`. 어긴 요구: `hbs_view_packs.md` 「UXR-C4」의 고른 팩, `ux.md` 2.4절.
   실패 방식: 목록에서 팩 A를 고른다. [팩 설치…]에서 다른 폴더 B의 절대 경로를 치거나 [찾아보기…]로 고르고, 검사하지 않고 닫는다. 폴더 칸에는 B가 남고 목록의 선택과 상세 머리의 이름은 A다. A의 행을 다시 눌러도 칸이 A로 돌아오지 않는다. 관찰 1: A의 문맥 메뉴·더 보기·팔레트의 적합성 시험이 B를 검사하고, 확인 없이 B의 적합성 시험을 띄우고, B의 수준을 PC 저장소에 적는다. B가 허용된 코드 팩이면 B의 프로그램이 돈다. 기대는 A의 시험. 관찰 2: A의 이름 아래 [허용]과 [개발 중으로 지정]이 B를 검사하고 B의 id를 치라고 한다(두 확인은 B의 값으로 남아 건너뛰지는 않음). 기대는 A의 흐름. 관찰 3: 남은 글이 상대 경로거나 다이제스트 없는 zip이면 A의 [폴더 검사]가 꺼진다. 기대는 켜져 있음. base에서는 같은 상태의 [허용]이 `선택한 폴더의 검사 결과 필요`로 꺼져 있었다.
F2 [경미] `crates/hbs_cli/tests/bench_run/interactive/conformance.rs`. 수용 기준 2의 "장비나 포트를 열지 않음을 보는 시험".
   실패 방식: 시험의 길이 터널에 더해 다른 주소도 열면 어느 새 시험도 실패하지 않는다.
F3 [경미] `crates/hbs_cli/src/packs/management.rs`의 `Op::Test`. `hbs_wire.md` 「UXR-C4」의 `test` 요청의 `interpreter`, 정직성 규칙 5.
   실패 방식: 인터프리터 X로 허용한 팩에서 칸에 다른 경로 Y를 치고 적합성 시험을 돌린다. 시험은 X로 돌고 답의 실행 줄은 Y를 `적합성 통과`와 함께 보인다. 기대는 실제로 돌린 것과 같은 실행 줄이거나 거부.
F4 [경미] 시험이 없는 새 동작(변이마다 실패하는 시험이 없음): `assembly_stage5.rs`의 `packs_run` 구독을 지움; 시험의 답에서 `current` 조건을 뺌; `inspect_chosen`이 고른 행이 아니라 칸의 폴더를 검사함; `files_unknown`의 빈 `changes` 갈래를 지움; `GRANTED_FILES_MAX`를 없앰.
F5 [경미] `crates/hbs_cli/src/packs/testing.rs`의 `collected`. `hbs_wire.md` 「UXR-C4」의 "호스트의 이유는 두 언어다".
   실패 방식: `hbs_link`가 준비나 벡터를 거부하면 창의 언어와 다른 한 언어의 글이 `엔진 원문:` 뒤에 온다.

## 계약의 문제
코드 명령의 실패 칸은 구현이 정함. `hbs_wire.md` 「UXR-C4」의 「상태」가 "계약만이다". `hbs_keymap.md` 12.10절은 친 폴더를 고른 팩과 같게 본다(F1을 고치면 이 줄도 본다).

## 확인하지 못한 것
gate와 시험의 실행. 구역의 실물 모습. `a_running_conformance_test_is_busy_for_packs_and_holds_back_no_safing`의 빠른 PC에서의 안정성(시험이 두 요청보다 오래 걸린다는 것에 기댐). 시험 도중 세션을 끝낸 경우: 코드로는 `engine.shutdown`이 `busy`로 거부되고 EOF로 닫힌 뒤, 엔진이 시험을 마칠 때까지 세션이 `Ending`에 머문다. 그동안 앱에서 새 세션(안전 상태로 포함)을 열 수 있는지는 돌려 보지 않았다.

REVIEW UXR-W3O 8781c080af60326ae28fb4cd86aead6dfa501dc5 verdict=수정 필요