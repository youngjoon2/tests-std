# UXR-WORK 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-WORK | status: blocked(남은 셋은 UXR-FIN) | commit: 12f817563b964806563eb29fc5b20bfdd3fd30fd | gate: PASS

- 목표 1: 셸 `move_panel`·`panel_region`·`run_workbench_command`·`workbench_availability`, 더 보기의 「왼쪽/오른쪽/아래로 옮기기」(지금 영역은 `쓸 수 없음(이미 이 영역에 있음)`), 영역 최대화(`Visibility::BehindMaximized`, 저장 안 함), 「안전 상태로」·상태 표시줄·제목 표시줄은 옮기지 않음.
- 목표 5: 배치 상태 판 2(`places`), UI 상태 파일 판 2(`session.places`, `expansions`, `columns`), 판 1 파일은 받지 않고 `ui-state.rejected-<n>.json`으로 옮기고 알림, 옛 판 옮겨 읽기 없음, `[2]` 같은 배열 판 빈틈 막음.
- 목표 3: 캐럿·스크롤(`SourceView::place`/`restore_place`), 트리 펼침(`ExplorerView::expansion_rows`/`restore_expansion`), 열 폭(키트 `hbs_ui::split::column_extent`, 끌기와 방향 키). 글에 없는 자리는 처음.
- 목표 4: 셸 `WindowActivated` → `Documents::compare_with_disk`(배경), 다르면 알림·탭 툴팁·`StatusKind::ChangedOnDisk`로 알리기만, `파일: 디스크에서 다시 읽기`.
- 목표 2: `탭: 닫은 탭 다시 열기`(이번 실행 32개). 탭 전환기 둘과 다른 탭 닫기는 하지 않음.
- 목표 6: 9 가운데 6 등록. 목표 7: 계약 문서 9개와 `quality-rules.md` ST-1.
- 시험: `uxr_work::a_restarted_app…`, 셸 `work::*`, `a_kept_place_the_text_no_longer_has_is_the_start`, `a_ui_state_file_of_version_1_is_kept_aside_and_said`, workspace `ui_state::*`, `an_outside_change_is_said…`, `a_closed_tab_reopens…`.
- 앞선 gate 하나에서 `lang::commands::the_run_more_menu_gives_stop_and_rerun_the_buttons_reasons`가 한 번 패닉(「Shell을 고치는 중에 읽음」), 재현 안 됨, 원인 못 찾음.
- 남은 것: 탭 전환기(Ctrl+Tab, Ctrl+Shift+Tab), 다른 탭 닫기(Ctrl+Shift+Alt+T), 바깥 변경 표시는 툴팁 첫 줄에 이음, 다시 읽기의 「같음」은 돈 뒤 알림, 결과 이력 열 폭은 패널의 반까지. GUI 그림 없음.
- 문서에 고칠 것: 설명서, 기능 사양서, 코드 지도(`shell_work.rs`, `assembly_work.rs`, `layout_text_v2.json`), `ux.md` 4.7(툴팁 꼴, `No file on disk`)과 1절(떠난 영역의 [출발점]).
- 요청: 1 남은 셋을 후속으로, 2 새 낱말, 3 툴팁 첫 줄의 꼴.

REPORT UXR-WORK 12f817563b964806563eb29fc5b20bfdd3fd30fd gate=PASS
