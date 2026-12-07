# UXR-W3M 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-W3M | status: done | commit: 0fd93f0bf36b14b893ded5b91cc970100ab12ceb | gate: PASS

- 0 걷기의 포커스: 걸음이 다른 문서의 탭을 앞으로 내면 숨은 편집기에 포커스를 되돌리지 않음(`assembly_walk.rs` `focus_before_show`), 시험 `uxr_w3k::a_walk_step_to_another_document_leaves_no_focus_in_a_hidden_editor`(변이로 확인).
- 1 프로젝트 단위 유지: `Documents`가 (줄 번호, 글, 켬·끔)으로 지님(`breakpoints/kept.rs`), 엄격한 다시 붙이기, 붙지 않은 것은 `중단점 위치 잃음`으로 남음, UI 상태 판 3 `breakpoints`(`assembly_kept.rs`), 판 2 파일은 받지 않고 옮기고 알림.
- 2 닫힌 입력 파일의 켜진 중단점을 디스크의 글에 붙여 디버그·재생이 씀, `RunBreakpoints::lost`와 알림 `위치를 잃은 중단점 {n}개는 멈추지 않음`(디버그 시작만).
- 3 `Breakpoint::Off`·`is_on`·`set_enabled`·`Resolution::Off`, 목록 Space·[켜기]/[끄기]·팔레트·원문 문맥 메뉴, 빈 표식, 꺼 둔 것은 엔진에 안 감, F9는 꺼 둔 줄의 중단점을 지움.
- 4 `중단점 꺼 둠`/`Breakpoint off`를 `ux.md` 3절 표와 `StatusWord::BreakpointOff`에.
- 5 `hbstudio.breakpoints.toggle`(자유, 키 없음), `hbs_keymap.md` 12.7.
- 그 밖: `UiStateLoad::Loaded`가 `Box<UiState>`, 실행 중 같은 노드면 교체 요청 안 보냄(F5가 `debug_control_pending`으로 거절되던 것), AI `set_breakpoint`의 `on`이 꺼 둔 줄을 그 자리에서 켬.
- 시험: ACC-7.47 문장마다(보고 원문 표), 실제 엔진 `fx_brk::debug::a_closed_group_files_breakpoint_stops_and_one_turned_off_does_not`, 속성 시험 `any_toggling_keeps_the_order_and_one_entry_per_line`, `ui_state::a_version_2_file_is_kept_aside_since_version_3`.
- 남은 것: 재생은 위치 잃음 알림 없음, 문맥 메뉴는 원문 메뉴(키트 범위 밖), 꺼 둔 것만의 표식 없음, 그림 없음.
- 요청: 키트의 꺼 둔 표식과 gutter 메뉴 사건, 재생 앞 알림, 상한(폴더 4·128·256 바이트), `hbs_control_mcp.md`의 `set_breakpoint` 한 줄.
- 문서에 고칠 것: 기능 사양서 FS-DEB, 코드 지도, 설명서, `hbs_control_mcp.md`, ACC-7.47 상태, `hbs_workspace.md` 27.8 본문.

REPORT UXR-W3M 0fd93f0bf36b14b893ded5b91cc970100ab12ceb gate=PASS
