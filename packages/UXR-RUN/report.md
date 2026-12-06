# UXR-RUN 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-RUN | status: done
- branch: pkg/UXR-RUN | commit: 3fda2277485dc6043570f41dca72a66305729f08 | gate: PASS
- 커밋: 0c9bbb9d(첫 회차), 3fda2277(수정 회차 1, F1).

## 변경 요약
- **A 실행 입구(끝).** F5 = 셸이 선언한 동작 `hbstudio.debug.start_or_continue`(정책 확인이 뒤따름), 조립이 `Registry::add_key_route`로 길을 줌: 걸을 것(진행 중 실행, 결과 포커스의 기록, 열린 재생)이 있으면 `디버그: 계속`, 없으면 `디버그: 디버그 시작`. 새 명령 `디버그: 디버그 시작`, `실행: 디버그 없이 실행`(Ctrl+F5), `디버그: 계획 재생`. 직행 시작 판단(`assembly_direct.rs`): 실행 패널 시작 판단 → `.hbt` 테스트 탭 → DUT 프로필 → 대상, 저절로 고르지 않음, 벤치·저장 안 된 입력은 디버그 선택을 채운 실행 설정 창, 그 밖은 `RunPanel::start_direct`(시뮬레이션만, 저장 안 함, `hbs_view_run`에서도 벤치·미저장을 거절하는 이중 방어). 디버그 키는 새 재생을 열지 않음(`Walker::NewReplay` 삭제), AI `replay_plan`은 계획 재생 명령의 판단. 패널 머리 끝에 [실행]·[디버그]. 12.5절 키 스물넷(B·C·E 명령 스물은 선언만, `NOT_YET_REGISTERED`). 꺼진 명령의 키 알림 `{제목}: 쓸 수 없음({이유})`(`ShellNotice::KeyRefused`, 같은 글이 아직 보지 않은 가장 새 알림이면 쌓지 않음 — 키 알림에만).
- **D 결과(일부).** 끝 사실을 요약 열로(탭과 상관없이), 깨끗하지 않은 끝에만 결과를 앞으로(포커스 그대로), Alt+F8/Shift+Alt+F8 다음·앞 실패와 그 줄로, 이력 행 `{YYYY-MM-DD} {hh:mm} UTC · {테스트 파일} · {원천} · {DUT}`(여럿이면 `외 {n}개`, 묶음이면 묶음 파일 이름).
- **F1(수정 회차 1).** 셸 `PanelHeader::more_commands(&[(제목, id)])`: 더 보기 메뉴가 열릴 때 셸이 등록된 명령을 팔레트와 같은 판단(`command_reason`)으로 꺼진 항목(`쓸 수 없음(이유)`)으로 짓고, 고르면 명령의 길로 돌고 거부는 키 알림 꼴. 시험 `uxr_run::the_more_menus_start_entries_are_off_with_the_buttons_reason`.
- **넘긴 것(UXR-RUN2).** G 전체, D의 판정 한 줄 뜻·기대/관측 칸·좁은 폭 줄임, `사라짐` 줄의 실패 키 전용 시험.

## 수용 기준별 근거
- ACC-7.30: `uxr_run::sim::ctrl_f5_runs_and_f5_debugs_the_file_without_the_settings`(실제 엔진), `uxr_run::a_direct_start_picks_no_profile…`.
- ACC-7.31(안전): `uxr_run::a_direct_start_picks_no_profile_and_opens_the_settings_for_a_bench_or_unsaved_input`, `uxr_run::keys::the_start_actions_follow_a_confirmation_and_no_binding_uses_the_locked_key`, `key_g1::locked::*`.
- ACC-7.32: `uxr_run::the_debug_keys_open_no_replay_and_the_replay_command_does`, 고친 `fx_replay::*`.
- ACC-7.36(일부): `uxr_run::sim::only_an_unclean_end_brings_the_results_forward_and_alt_f8_selects_the_failure`, `fx_ui2d::the_end_facts_stand_in_the_summary_whatever_the_tab`, `words::the_history_rows_time_and_test_file`.
- ACC-7.38(키 부분): `uxr_run::keys::the_bindings_of_12_5_are_the_contracts_and_the_references`, `key_g1::catalog::*`.
- 새 시험마다 잡는 변이는 보고 원문(첫 회차)의 목록. 핵심 gate PASS.

## 계약과 다른 점, 남은 것
- 직행 시작의 범위는 활성 탭의 파일뿐(탐색 트리의 고른 행은 묶음 B).
- B·C·E 명령의 키는 등록됐지만 아무 일도 하지 않음, Help 키 목록에 제목 없이 id로 보임.
- 머리 버튼 아이콘 `Run`, `StepInto`(견본 대조는 소유자 확인). GUI 그림 없음.
- 고친 계약 문서: `hbs_view_run.md`, `hbs_view_results.md`, `hbs_shell.md`, `hbstudio.md`, `hbs_debug.md`, `hbs_keymap.md`(12.1·12.3 표를 코드에 맞춤).
- 기존 시험 `key_g1::rerun`(결과가 앞으로 와서 실행 패널을 다시 냄), `aic_f::breakpoints`(재생 판단)를 고침.

## 문서에 고칠 것
기능 사양서(실행 입구, 결과, 실패 키, 이력 행), 설명서(F5의 뜻, Ctrl+F5, 계획 재생 메뉴, 새 키), 코드 지도(`assembly_direct.rs`, `Registry::add_key_route`, `ShellNotice::KeyRefused`, `PanelHeader::more_commands`), 이어받기 안내(B·C·E 키가 이미 묶임).

REPORT UXR-RUN 3fda2277485dc6043570f41dca72a66305729f08 gate=PASS

## 수정 회차 2 (주도 세션이 옮김)

- 끝 0891e450. F1: `review_for_rerun = operation.is_some() || choice.direct`, 직행 시작의 확인이 패널에(처음 포커스 [취소]), 시험 `uxr_run::fix2::a_direct_starts_review_is_on_the_panel_and_answered_there`. F2: `Launch::direct_moved`(대상이 시뮬레이션이 아니거나 벤치 요청, 프로필 바뀜, 벤치 연결·대기·낡음, 실행 입력 바뀜)를 중단점 풀이 앞·확인 앞·세션이 열린 때·`start_now` 앞에서 봄, 알림 `직행 시작이 시작 요청 없이 끝남 · {까닭}`, 시험 `fix2::a_direct_start_whose_target_or_profile_moved_ends_with_no_request`. F3: 벤치 거절과 시뮬레이션 판단을 `Launch::start_direct` 안으로, 시험 `fix2::the_panels_direct_start_refuses_the_bench_and_saves_nothing`. F4~F6 고침. 남은 요청: 준비 중 꺼진 이유 `다른 실행이 진행 중임`을 가를지(fixture `fixtures/s10/control/unavailable.operate`와 `aic_p` 시험이 걸림).
