# UXR-W3H 검토
- reviewed_commit: d8b8f8d934ccb46612141bebcdd462d1c4a564a8 | base: 8ee29d91564337b6fb7c32bf380575af8d043473 | verdict: 수정 필요

## 수행한 검증
- `brief.md`(「별도 검토의 초점」), `scope.txt`, `report.md`(주도 세션이 줄인 판), `UXR-W/common.md`, `judgment.md`를 읽었다.
- `git diff base...d8b8f8d9`(82 파일)를 읽었다. 안전 렌즈의 네 물음에 닿는 코드는 끝까지 읽었다: `hbs_cli/src/packs/management.rs`의 `template`과 그 시험, `hbs_files`의 `place_in_project`·`stage_and_rename`·`bounded`와 시험, `hbs_wire`의 철자와 `tests/control/template.rs`, `fixtures/s16/control/pack-flow.transcript`, `hbs_workspace`의 `bench_setup.rs`·`setup_write.rs`·`templates.rs`·`registry.rs`, `hbs_view_packs/src/wizard.rs`와 시험, `hbs_view_bench`의 `setup/driver.rs`·`setup/files.rs`·`editor.rs`와 `setup.rs`의 저장·끝 화면·탐색 갈래, `hbstudio/src/assembly_w3h.rs`와 `tests/uxr_w3h`(재생 상대 각본 포함), 계약 문서 열하나, `fixtures/s16/bench_wizard/` 전부.
- 비교를 위해 base와 커밋의 바뀌지 않은 코드도 읽었다: `management.rs`의 `apply`·`act`·`configured_project`, `executable_pack.rs`의 `pin_parents`·`pin`, `assembly_selection.rs`의 `change_wiring`·`apply_wiring`·`choice_prompt`, `assembly_bench.rs`의 `inspect_with_scope`, `hbs_station/src/bench.rs`의 `outgoing_wiring_confirmed`, `hbs_shell`의 `open_prompt`, 설계 7장의 사전 점검, `ux.md` 2.3, `requirements.md` ACC-7.40~7.42, `hbs_bench.md` 33절과 「계약 변경 UXR-C4」.
- worktree가 보고된 커밋에 있고 깨끗함을 확인했다. cargo와 gate는 돌리지 않았다(지시).

### 안전 렌즈의 네 물음
1. **마법사가 쓴 벤치가 무장·확인 없이 실장비에 닿는 길.** 찾지 못했다. 저장(`Saved`)은 조립에서 아무것도 하지 않는다(앞에는 대상을 `Bench`로 골랐다). 끝 화면의 [벤치로 고르기]는 `change_wiring`(배선 변경의 확인 그대로), [사전 점검 시작]은 `bench_action`(설계 7장: 통신을 열지 않음)이고 연결·무장은 따로 사람의 누름과 확인이다. 마법사가 스테이션에 보내는 것은 앞처럼 탐색뿐이고, 「이 PC」 주소 콤보박스는 탐색을 묻지 않고 `Selected`는 칸만 채운다(적용은 Enter). 시험: `wizard_writes_two_layers_in_the_new_order_after_read_only_discovery`의 `rig.peer.next_call().is_none()`. 단, 끝 화면의 [사전 점검 시작]이 다른 벤치를 점검하는 갈래가 있다(F1).
2. **허용이 두 확인을 그대로 거침.** 그렇다. `allow_folder`는 폴더 칸을 채우고 id 칸을 비운 뒤 검사만 청하고, id 입력·[허용]·셸의 확인 물음은 패널의 기존 길이다. 엔진에 가는 `enable`은 검사 답의 `expected`와 친 `confirmation`을 싣는다(재생 각본 `rpc:5`). 시험: `the_wizards_allow_entry_waits_for_the_typed_id_and_its_confirmation`(id를 채우지 않음, 확인 창을 열지 않음, 다른 폴더의 검사에 반응하지 않음), `the_driver_steps_template_is_placed_and_allowed_through_the_pack_manager`(id와 확인 전 요청 셋, 뒤 다섯). AI 조작 통로(`hbs_control_mcp`)에 팩 작업이 없음을 확인했다.
3. **`template`이 설치와 같은 검사를 지나고 덮지 않음.** 그렇다. 받은 경로를 믿지 않고 부모가 정확히 `Install::templates()`인지, 끝이 보통 이름인지, `.`/`..`가 없는지 본다. 읽기는 `Files::for_install_paired`(설치와 같은 한계, 링크 거부), 게시는 `bounded()`(설치 목록·바이트 합계)와 `install_to`와 같은 `stage_and_rename`(덮지 않는 이름 바꾸기, 실패 정리)이다. 자리의 부모는 `pin_parents`가 고정한다. 자리에 무엇이 있으면 `Placed`이고 아무것도 쓰지 않는다(Windows의 대소문자 무시 이름도 `symlink_metadata`가 잡는다). 신뢰 기록을 쓰지 않는다. 시험: `a_shipped_template_is_placed_in_the_project_once_and_is_not_allowed`, `a_pack_is_placed_in_the_project_pack_place_once_and_never_replaced`.
4. **주소와 기대 신원이 공용 층에 새지 않음.** 그렇다. `BenchSetup::texts`는 공용 층에 `driver`만 쓰고, `check_layers`가 엔진의 판독기로 다시 읽어 공용 층의 `address`/`expect`를 거부하고 두 값의 층이 `Local`인지 본다. 더하기도 새 장비에 같은 확인이다. 판 1 벤치의 있는 장비 주소가 공용 층에 남는 것은 `hbs_bench.md`의 계약대로다. 시험: `a_new_bench_is_written_in_two_layers_with_the_address_local`, `the_wizards_hand_layers_keep_this_pcs_values_local`, `a_device_added_to_a_bench_changes_only_its_lines`. fixture의 값은 가짜(`EXAMPLE0001`, `FFFF:0001`, `192.0.2.10`, `C:/example/…`)다.

## 수용 기준 대조
1. ACC-7.40: `hbs_workspace` `tests/bench_wizard`(두 층의 바이트, 공용 층에 주소·`expect` 없음, `layered.cases`의 층, 기대 신원 없으면 키 없음), `hbs_view_bench` `tests/setup`(걸음 차례, 미리 보기 = 저장한 바이트, `.gitignore` 경고와 쓰지 않음). 충족.
   ACC-7.41: 드라이버 걸음의 이유와 타입을 선언한 템플릿만(`the_driver_step_lists_the_templates_of_the_type_and_asks_to_place_and_allow`), `template` 요청과 행의 답·거부(조립 시험), 허용 전 요청 없음, 허용 뒤 드라이버 걸음에 남음(조립 시험은 걸음만, 드라이버가 목록에 있음은 뷰 시험), 엔진의 실제 두기(`hbs_cli`). 충족.
   ACC-7.42: 더하기의 바이트와 있는 줄(`add/`, `add-layered/`), 판을 올리는 줄과 한 줄 알림, 있는 장비·배선된 역할 거부, 저장 안 하면 그대로, 닫기 물음과 [취소] 처음, 버릴 것 없으면 묻지 않음. 충족.
   보고가 줄여져 문장마다의 대응표 원문은 보지 못했다(아래 「확인하지 못한 것」).
2. 안전: 공용 층에 주소 없음, 허용 두 확인, 덮지 않음과 검사 실패 템플릿 두지 않음(`broken` 매니페스트, 자리 생기지 않음), 마법사 뒤 엔진 요청 없음. 충족. 끝 화면 [벤치로 고르기]·[사전 점검 시작]의 조립 갈래에는 시험이 없다(F1, F2).
3. 전송: `a_template_placed_in_the_project_crosses_with_its_bytes`(줄마다 값과 `check`로 같은 바이트, 다른 철자는 `Unrecognized`), 철자 표 시험. 충족.
4. 새 글은 짝으로 지었다. 언어 원본·전수 시험의 통과는 gate PASS 보고에 기댄다.
5. gate PASS(보고).

범위: 바뀐 파일은 모두 `scope.txt`의 `path` 안이다. `protected` 두 정책 파일은 바뀌지 않았다(작업 철자는 필드 이름이 아니라는 근거, `hbs_wire.md`에 적힘. 받아들일 만하다). `Cargo.toml`·`Cargo.lock` 변경 없음.

## 결함
F1 [주요] `crates/hbstudio/src/assembly_w3h.rs` `SetupWizardEvent::Preflight` 갈래, `crates/hbs_view_bench/src/setup.rs` `act_reason(Act::Preflight)`. 정직성(2절 4·6, `ux.md` 2.3 「저장 뒤」: 끝 화면은 저장한 파일과 그 다음 할 일을 보인다).
   실패 방식: 상태 표시줄에 벤치 A와 DUT 프로필이 골라진 채 새 벤치 마법사로 벤치 B를 저장하고 끝 화면의 [사전 점검 시작]을 누르면, 마법사가 닫히고 `bench_action(Preflight)`가 문맥의 벤치 A로 사전 점검을 청한다. 단추는 스테이션 상태로만 켜지므로(`BenchAction::Preflight.unavailable`) 저장한 B가 골라지지 않았다는 까닭 없이 켜져 있다. 사람은 방금 쓴 B를 점검했다고 읽을 수 있다. 기대: 끝 화면의 사전 점검은 그 화면이 말하는 벤치(B)의 점검이거나, B가 골라지기 전에는 까닭과 함께 꺼진다(벤치 쪽 [사전 점검 시작]은 그 문서를 벤치로 고르는 사람의 결정을 먼저 거친다, FX-WIZ). 더하기 갈래는 문맥의 벤치가 곧 그 벤치라 해당 없다. 이 조립 갈래에는 시험이 없다.

F2 [경미] `crates/hbstudio/src/assembly_w3h.rs` `SetupWizardEvent::ChooseBench`(`change_wiring`을 DUT, 벤치 차례로 두 번 부름).
   실패 방식: `outgoing_wiring_confirmed()`가 거짓인 상태(벤치 연결의 채널을 안전 확인하지 못함, 또는 `stale`/`pending`)에서 [벤치로 고르기]를 누르면, 첫 부름이 셸의 `hbstudio.leave-wiring` 물음을 열고 DUT 변경만 쥐며, 둘째 부름의 물음은 `OverlayOpen`으로 열리지 않아 알림만 남고 벤치 변경은 버려진다. [켜진 채 둠]에 답하면 문맥은 새 DUT 프로필과 앞 벤치의 짝이 된다. 기대: 한 번의 [벤치로 고르기]가 한 번의 확인으로 두 파일을 함께 고르거나, 고르지 못한 쪽을 까닭과 함께 보인다. 시험 없음.

F3 [경미] `crates/hbs_view_packs/src/wizard.rs` `place_template`(`pending_template` 한 칸).
   실패 방식: 엔진 세션이 아직 준비되지 않은 동안(첫 요청이 세션을 여는 중) 같은 타입의 템플릿 행 둘을 차례로 [프로젝트에 두기]하면, 둘째가 `pending_template`을 덮어써 세션이 준비된 뒤 둘째만 보내진다. 첫째 행은 `응답 대기 중`과 꺼진 단추로 남고 답이 오지 않는다(보내지 않은 요청을 기다리는 것으로 보임). 기대: 보내지 않은 요청은 기다림으로 보이지 않는다(거부와 까닭, 또는 차례대로 보냄). 아울러 `pending_read`와 `pending_template`이 같은 준비 사건에서 둘 다 나가면 `busy`가 먼저 끝난 답에서 풀린다.

F4 [경미] `crates/hbstudio/src/assembly_w3h.rs` `open_setup`.
   실패 방식: 마법사가 허용 흐름이나 [팩 관리자에서 …] 때문에 층에서 내려가 있는 동안(적용한 역할이 있음) 다른 갈래의 마법사를 열면(`벤치 설정…` ↔ `벤치: 장비 더하기…`, 또는 다른 벤치의 더하기), 숨은 마법사가 `ux.md` 2.3 「닫기」의 물음 없이 버려지고 새 마법사로 바뀐다. 숨어 있는 동안 마법사가 남아 있다는 표시도 없다. 기대: 버릴 것이 있는 마법사는 물음 없이 버려지지 않는다.

## 계약의 문제
- `ux.md` 2.3 「저장 뒤」는 [사전 점검 시작]을 "벤치 패널의 같은 요청이고 같은 이유로 꺼진다"고만 적어, 새 벤치를 저장했지만 고르지 않은 때의 대상이 정해져 있지 않다. 구현은 글자 그대로 문맥의 벤치를 쓴다(F1). 계약이 그 대상(저장한 벤치를 고른 뒤, 또는 고르기 전 꺼짐)을 적어야 한다.
- `hbs_keymap.md` 12.9와 `hbstudio.md`는 `벤치: 장비 더하기…`의 자리로 "벤치 패널 머리의 더 보기"를 든다. 코드에서는 메뉴(`assembly_menu.rs`), 팔레트, `assembly_register.rs`의 Bench 무리에 더한 것을 보았고, 그 무리가 벤치 패널 머리의 더 보기인지는 확인하지 못했다.

## 확인하지 못한 것
- `report.md`는 주도 세션이 줄인 판이라 ACC-7.40~7.42 문장별 시험 대응표와 "새 시험마다 잡을 변이"의 원문, gate 출력 원문을 보지 못했다. 새 시험의 doc 주석마다 "Catches …"가 있음은 확인했다.
- cargo와 gate를 돌리지 않았다. 시험의 통과는 보고의 gate PASS에 기댄다.
- 그림이 없다(보고). 마법사·끝 화면·주소 콤보박스의 배치는 소유자 확인이다.
- 기존 신뢰 기록(`pack_states_in_project`)이 다른 프로젝트에서 같은 id·판·다이제스트를 허용한 적이 있을 때 새로 둔 템플릿이 곧바로 `enabled`로 보일 수 있는지는 이 꾸러미가 바꾸지 않은 신뢰 모델의 몫이라 따지지 않았다.

REVIEW UXR-W3H d8b8f8d934ccb46612141bebcdd462d1c4a564a8 verdict=수정 필요
