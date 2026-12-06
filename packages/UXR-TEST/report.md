# UXR-TEST 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-TEST | status: done
- branch: pkg/UXR-TEST | commit: b20e938b3f8fc8e7763779d2628b787b766cb19d | gate: PASS

- **B 마지막 판정.** `StatusWord::NoRecord`(`기록 없음`/`No record`)와 `ux.md` 3절 표. `hbs_runs`의 `RunEntry::tests`, `last_records`(DUT 프로필·대상마다, 끝나지 않은 기록은 `Unfolded`로 앞 기록을 채우지 않음), `ProjectSnapshot::saved_digest`, 조립 `assembly_marks.rs`가 배경에서 `{판정} · {단계 낱말}`, `· 낡음`, `· 쓸 수 없음(이유)`, `기록 미완`, `실행 중`, `기록 없음`을 지어 탐색이 행 끝 상태로 그림.
- **B 행·표지·커서.** 행 단추 [실행]·[디버그]와 문맥 메뉴, `.hbt` `test` 줄 gutter의 `▷`, 명령 `실행: 커서의 테스트 실행`·`디버그: 커서의 테스트 디버그`, 탐색 포커스의 F5·Ctrl+F5가 고른 행을 범위로. 모든 입구가 UXR-RUN의 직행 시작 한 길(벤치·저장 안 됨은 `RunSettingsView::preset`으로 창만). 결과로 가기 `ResultsView::reveal`.
- **B 실패만 다시.** `실행: 실패한 것만 다시 실행`(실패·판정 불가·오류, 지금 파일에 있는 이름만), `RunScope::Tests`와 `RunPanel::rerun_failed`(= [마지막 실행 다시]의 길, 벤치는 같은 확인), 시작 앞 알림에 수.
- **F.** 키트 트리·`VirtualList`의 오른쪽 단추·`Shift+F10`·메뉴 키, `Menu::context`/`open_at`. 메뉴: 탐색, 결과 이력, 문제, 팩 목록(같은 이유, 같은 길). 팔레트 두 언어와 계약의 차례. Help 키 목록의 등록 전 명령 열일곱은 제목과 `· 아직 없음`.
- **시험(대표).** `uxr_test::a_test_rows_last_verdict_is_of_the_chosen_profile_and_target`, `assembly_marks::tests`, `hbs_runs results::uxr_test`, `uxr_test::the_rows_markers_and_cursor_open_the_settings_with_their_test_on_the_bench`(벤치에서 시작 없음), `assembly_rerun_failed::tests`, `key_g1::a_bench_rerun_of_the_failed_tests_waits_for_the_persons_confirmation`, 팔레트 단위 시험과 `uxr_test::the_palette_finds_a_command_by_its_other_languages_title`, 트리·메뉴 시험. UXR-RUN `fix2::*` 그대로 통과.
- **남은 것.** 프로필 여럿의 실패만 다시는 이유와 함께 꺼짐, 벤치 확인 창의 「다시 돌릴 테스트」 줄 없음(알림으로), 표지 툴팁 없음, 판정 툴팁의 검증 수준 없음, `낡음` 아이콘이 판정 아이콘 그대로(계약은 `Refresh`), 머리를 읽지 못한 기록은 마지막 기록에서 빠짐, 팔레트의 다른 언어 제목은 이름 줄에 `·`로 이음([출발점]), 창 없는 시험이 없는 것(문제 패널 메뉴, `VirtualList` 오른쪽 단추 경로, 이력 메뉴 삭제가 확인 창까지). GUI 그림 없음.
- **문서에 고칠 것.** 기능 사양서, 설명서(오른쪽 단추·Shift+F10, 표지, F5가 탐색의 고른 행), 코드 지도(`recorded.rs`, `marks.rs`, `marker.rs`, `assembly_marks.rs`, `assembly_rerun_failed.rs`), 요구 ACC-7.33·7.34 상태, `hbs_keymap.md` 12.5(묶음 B 명령 등록됨).

REPORT UXR-TEST b20e938b3f8fc8e7763779d2628b787b766cb19d gate=PASS
