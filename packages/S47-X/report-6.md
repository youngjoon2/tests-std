# S47-X 6단계 보고

- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: 6d48d88de32ced0732d5c2db74c4c1759ead17cb | gate: PASS

## 변경 요약

S6-D1에서 AST와 수용 기준의 관계, Claude와 Copilot 실행 파일의 대상, Codex 전용 로그인 안내를 정리했다. 사용량이 없을 때의 문구를 판정 64절 K22와 ux 8.1절에 맞췄다.

- **C1 고침.** 실행 확인 단추, 모니터의 수동 폼, 기록 삭제 거부가 원인을 한 번만 감싼다. disconnected_bench_keeps_one_unavailable_reason_on_confirmation, typed_verb_uses_the_current_revision_and_an_old_button_cannot_send, clicking_the_visible_history_row_while_its_replacement_is_being_built_opens_its_folder가 두 번 감싸는 변이를 검출한다.
- **C2 철회(83.1).** 현 계약의 검증 수준은 declared와 self_simulated다. 미지 철자는 원문을 표시한다. 실장비 두 수준의 생산자가 생기면 철자·기록·화면 대응을 한 커밋에 넣는다. 이 한계를 hbs_record.md의 VerificationLevel 표에 붙였다.
- **C3 고침.** 팩의 미지 철자는 원문 앞 공백 하나로, 확인된 내용 허용은 명시 허용으로 그린다. known_grant_and_unknown_pack_state_have_separate_labels가 두 경우의 오표시를 검출한다.
- **C4 고침.** 벤치 패널에서 통전 기록부를 읽어 남은 채널과 역할을 표시한다. 다시 읽기와 읽기 실패 이유도 표시한다. ledger_lists_saved_channel_names_without_connecting_and_keeps_read_failures_visible가 연결 전 채널 누락과 손상된 파일을 빈 장부로 보이는 경우를 검출한다. 기계 저장소 시험에서 남은 이미지 의도를 채널로 세지 않는지도 확인한다.
- **C5 고침.** 오른쪽 DUT·벤치·대상 고르기 세 단추는 세션이 선택을 막는 이유를 각각 표시한다. status_pickers_inspect_saved_inputs_and_changing_live_wiring_requires_a_human이 표시 글과 활성 여부를 확인한다.
- **C6 계약 확인.** 벤치 근거 응답은 시계 이름만 담고 개별 값을 읽은 시각이 없다. 세션의 유휴 기한은 개별 값의 측정 시각이 아니다. 채널 행에는 시계도 없다. hbs_view_bench.md에 이 제약을 기록했고, rendered_connection_device_and_unwired_channel_keep_their_origin_and_authority가 엔진 시계 이름만으로 나이를 계산하는 변이를 검출한다. 모니터의 시각 있는 표본은 별도 경로에서 나이를 계산한다.

2절의 실행·디버그 패널명, 여덟 명령의 이름공간, 두 양식의 Escape와 상태 표시줄의 오른쪽 배치를 수정했다. 나머지 행의 판단과 요청은 아래에 있다.

계약 41에서 지식 통로를 제품 작업공간으로 가져왔다. 서버의 줄 읽기·종료·초기화·식별자 보존을 건지고, 카탈로그 판 1의 도구를 판 2의 고정된 입력과 쪽 조회로 교체했다. S6-N4에서 check와 plan의 정적 계산을 연결했다.

계약 42에서 hbs_agent를 옮기고 ACP의 턴·취소·권한 사건, 띄우기 경로와 인수, 프로세스 소유를 이어받았다. 사본의 Windows 핸들 기능은 판정 83.2에서 승인했다. 계약 13·23·25는 원래 판을 요구하는 편집 묶음, 변경 전후의 DUT 키 경로와 보호 분류, 전개된 계획에 귀속할 영향과 미해석 위치를 정의했다.

계약 42·49·36에서 옛 대화 패널을 옮겼고, 대화·검토가 읽는 공유 모델과 검토 뷰를 작업공간에 넣었다. 띄우기 확인은 그 창에서 본 프로그램·인수·격리 옵션이 든 실행 줄 하나에 묶인다. 계약 49의 조립 입력은 설치한 엔진 옆의 지식 실행 파일과 Local AppData의 대화 상위 폴더를 정한다. 계약 36은 사람이 수락한 위험 줄과 실행 입력의 파일·다이제스트 대조를 제공한다.

S6-N2가 두 실행 계획의 전개된 줄에서 통전·피크·감시 약화·자원 해제 누락·비가드/벤더 호출을 비교한다. 단위가 동등하거나 관측이 강화된 반대 사례, 원인이 되는 줄과 미해석 위치도 검사했다. 판정 84절의 언어·작성 작업 순서와 두 언어의 고정 어휘 제안을 plan-6.md에 더했다.

S6-N3(7888c054)에서 원문 줄 조각을 선택한 결과와 한 번 되돌린 결과를 손 바이트와 대조했다. 혼합 줄 끝·BOM·문서 끝의 개행 변화도 범위에 포함한다. S6-C-LANG(c588d095)은 설정 10 language, 처음과 비어 있을 때의 en, ko 선택·저장·되돌림, 두 언어의 고정 어휘와 CLI 언어 선택 계약을 추가했다. 두 커밋 모두 핵심 gate를 통과했다.

S6-G-LANG(1b8a3d87)은 두 창이 같은 설정 판을 받아 모양의 첫 항목과 열린 명령 팔레트, 새 대화의 띄우기 확인과 검토 화면의 글을 같은 표시 언어로 그린다. 기존 화면 전체와 CLI는 S7-G-LANG·S7-N-LANG에서 마감한다.

S6-G1(b457f4ff)은 대화 열기와 턴을 각각 한 번 쓰는 표에 묶었다. 사용량 미제공·실제 제공, 취소 요청·확정, 한 번 권한과 에이전트가 기억하는 선택을 구분하고, 양쪽 언어의 표제와 사용자가 쓴 글·상대 원문을 분리한다. 대화 이력은 256행·2 MiB 안에서 온전한 행 단위로 보관하고 생략 수를 남긴다.

S6-N4의 조회 경로는 레지스트리와 선택한 DUT에서 공개 선언만 스냅샷으로 보낸다. 역할 결합은 결합됨, 결합 안 됨, 정보 없음의 세 값이다. 조회 커밋의 핵심 gate가 통과했다.

S6-N5에서 승인된 Windows 바인딩으로 편집 사본과 지식 스냅샷을 분리하고 턴이 끝난 뒤 원본과 대조한다. 프로세스 회수가 확인된 뒤 소유한 사본과 스냅샷을 정리한다. Windows의 HRESULT에서 원래 Win32 오류 번호를 꺼내 빈 디렉터리 열거가 정상 종료되도록 했다.

S6-G2는 공통 줄 사이의 변경을 앞뒤 의미 단위에 연결한다. DUT의 보호된 키와 여러 줄 값, 명시한 벤치 한 장비의 드라이버 값, 낡은 문서 판을 검사한다. 벤치 사본에는 선택한 장비의 드라이버만 내보내고 수락 시 원본 드라이버 값 토큰만 교체한다.

S6-G3에서 대화 입력·권한·취소와 상대가 내놓은 설정 선택지를 연결했다. 선택지가 없거나 알 수 없는 형식이면 원문과 상태를 남긴다.

S6-G4는 가상화한 조각 목록과 선택한 조각의 원문·제안·위험·거부 이유를 보인다. 위험 조각 확인, 취소, 개별·전체 거절과 남은 안전 조각의 모두 수락은 같은 검토 판에 묶인다.

S6-G5는 수락한 통전 추가·최고 설정 증가의 변경 줄을 다음 실행 설정에 표시한다. 사용자가 취소하면 확인을 폐기하고 해당 변경의 확인 의무는 남긴다. 판정 83.3의 팔레트 키는 처음 연 문맥의 실제 GPUI 키 바인딩을 읽어 표시한다.

S6-G6 사용자가 확인한 ACP 세션을 대화·검토 패널에 연결했다. 선택한 원문의 판을 고정하고 사본만 건넨다. 일괄 수락과 개별 위험 확인 뒤에 문서 모델을 통해 편집하고, 다음 실행 전에는 그 줄을 사람이 확인한다.

S6-C-AUTHOR 빈 원문과 선택한 줄의 앞·뒤·자식 위치에 삽입하는 계약, 블록 복제와 한 걸음 되돌리기, 작성 기준 파일을 커밋했다.

S6-G-AUTHOR 원문 줄의 오른쪽 메뉴, 단계 카드, 팔레트를 같은 문서 편집 경로에 연결했다. 선언·타입·단위·범위·DUT 한계를 제시하고 변경 전후 바이트를 확인한 뒤 한 번 반영한다.

S6-N4 85.1에서 허용한 digest만 사용해 같은 파서·계획기의 진단과 시간선을 응답한다.

S6-N4는 공개 선언과 받은 원문으로 같은 정적 계획기를 사용한다. S6-END에서 외부 import의 위치와 사유를 확인하고 대화·검토·실행 경계를 문서화했다.

## 수용 기준별 근거

| 기준 | 결과와 시험 |
|---|---|
| ACC-6.1 | a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation. 한 각본의 권한, 편집 사본, 일반·위험 수락, 저장과 사용자 시뮬레이션 기록을 대조했다. |
| ACC-6.2 | only_public_role_facts_leave_the_profile_and_bindings_stay_three_valued는 가린 표지를 검사한다. typed_snapshot_binds_pack_units_and_dut_limits_after_roundtrip과 child_checks_and_projects_the_exact_submitted_text는 한계·단위·원문 해시·원문 위치·5 ms 길이를 검증한다. line_budget_is_bytes_without_bom_or_crlf_and_missing_declarations_are_named는 없는 선언이나 줄 한도를 무시하는 계산을 잡는다. an_import_outside_the_snapshot_retains_its_exact_source_location은 읽을 수 없는 import를 진단 없이 생략하는 변이를 검출한다. |
| ACC-6.3 | child_serves_the_immutable_page_and_refuses_an_execution_tool과 scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once가 양 프로토콜의 실행 거부를 검증한다. 별칭을 쓴 시험 코드의 read_input도 gate가 knowledge-files-digest 위반으로 거부했다. G6 조립 시험은 사용자가 실행하기 전 실행 모델과 장비 세대를 단언한다. |
| ACC-6.4 | protected_toml_keeps_its_bytes_when_adjacent_variables_are_accepted_and_undone. 보호 키가 수락되지 않고 허용된 편집을 한 번 되돌리면 같은 바이트가 된다. |
| ACC-6.5 | group_body_and_profile_variable_changes_are_attributed_to_the_expanded_line, the_deleted_observer_looser_window_tolerance_and_shortened_discharge_wait_are_marked, an_unreleased_stream_and_a_new_unguarded_call_are_detected_independently. 위험 종류, 위치와 반대 사례를 비교했다. |
| ACC-6.6 | 소유자 화면 확인 필요. 주 창과 설정 창의 언어 전환, 첨부·권한·취소, 한국어 조합, 검토 행의 초점·되돌리기, 빈 프로젝트에서 키보드·값 폼으로 작성 후 저장·실행. |

saved_current_input_opens_one_session_and_reuses_the_selection은 취소 전후 빈 엔진 기록과 확인 뒤 시작 요청 하나, 재실행의 동일한 선택을 검사한다. a_prompt_cannot_be_replayed_after_cancellation_different_inputs_or_a_different_mode는 입력·취소·모드 변경 뒤 이전 확인의 재사용을 검출한다. debug_shortcuts_follow_the_originating_focus_context는 셸 밖에서 가짜 디버그 키를 보이는 변이를 잡는다.

risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk는 위험 개별 확인 생략, 확인 취소 뒤 수락 사건, 제외한 조각의 재등장, 이전 판의 거절이 새 판을 지우는 변이를 검출한다.

korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit은 IME 확정·줄바꿈이 전송으로 바뀌거나 사용자 전송이 두 번 일어나는 변이를 잡는다. config.script는 실제 파이프에서 제안된 값만 요청으로 나가고 명시적인 거부와 뒤따른 선택지 알림이 구분되는지 확인한다. 실제 에이전트 로그인과 화면 실측은 소유자 확인 필요다.

protected_toml_keeps_its_bytes_when_adjacent_variables_are_accepted_and_undone는 보호 한계가 모두 수락에 포함되거나 한 번의 되돌리기로 BOM·혼합 개행이 복원되지 않는 변이를 잡는다. explicit_bench_attachment_maps_only_its_selected_driver_back_to_the_original은 가린 표지 유출·배선 추가·이웃 주석 삭제를 검출한다. all_skips_a_risky_step_and_rechecks_the_combined_text는 위험 조각의 일반 수락과 결합 뒤 정적 검사 생략을 잡는다. an_unresolved_line_blocks_its_own_step_and_repairing_that_step_is_allowed는 한 step으로 묶어야 할 추가·삭제가 분리되거나 별도의 정상 step까지 막히는 변이를 잡는다. 이 시험의 계획 위험 입력은 주입값이다. G6의 조립 시험이 실제 프로젝트의 바인더와 화면을 잇는다.

scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once는 감독한 ACP 자식에게 session/new·한 번 허용·실행 거절·다음 턴 취소를 보내고 실제 요청 전체를 손 대화록과 대조한다. 원본을 고치는 경우, 취소를 거절로 보고하는 경우, 회수 뒤 사본이나 지식 파일이 남는 경우에 실패한다. collection_compares_only_the_copies_with_their_attached_revision은 기준 판 변경, 잘못된 UTF-8·없어진 파일을 수정 제안으로 취급하는 변이를 검출한다.

ACC-6.2의 조회 시험 only_public_role_facts_leave_the_profile_and_bindings_stay_three_valued는 가린 표지 유출과 결합 정보 없음이 false로 바뀌는 변이를 검출한다. child_serves_the_immutable_page_and_refuses_an_execution_tool은 실제 stdio 자식의 손 입력과 응답을 대조해 쪽의 내용 누락과 실행 도구 허용을 검출한다. 받은 원문의 다이제스트, 정적 진단과 시간선은 아래 S6-N4 시험에서 다뤘다.

- only_the_current_turn_can_update_usage_answer_permissions_or_confirm_cancellation은 누락 사용량을 0으로 채우거나 다른 턴의 응답이 되살아나는 변이, 권한의 재사용과 항상 허용을 잡는다. history_bounds_keep_whole_messages_and_the_previous_snapshot은 상한 초과로 글이 중간에 잘리거나 보관하던 이전 판의 내용까지 달라지는 변이를 잡는다.

- choosing_language_updates_both_open_windows_without_translating_the_query는 열린 팔레트에서 영어 명령을 찾은 뒤 설정을 한국어와 영어로 전환한다. 두 창 중 하나만 낡은 글을 보이거나 사용자의 검색어를 지우는 회귀를 잡는다.

- accepting_one_step_preserves_every_other_byte_and_one_undo_restores_its_basis는 선택하지 않은 이웃까지 고치거나 되돌리기가 나뉘는 회귀를 잡는다. accepting_several_fragments_handles_bom_only_eof_and_changed_endings는 BOM뿐인 원문과 마지막 개행의 손실을 잡는다.
- each_word_in_both_ux_tables_has_its_declared_translation은 ux 3절 두 표 전체의 영어·한국어 철자와 순서를 대조한다. language_picker_changes_only_its_root_key_and_default_keeps_invalid_raw_text는 모르는 설정값의 유실과 다른 키·주석·줄끝이 함께 저장되는 회귀를 잡는다. a_font_write_from_the_settings_window_is_painted_by_both_windows는 언어를 앞에 둔 Tab 순서에서 실제 글꼴 편집이 양쪽 창에 반영되는지도 검사한다.

S6-N1의 the_hand_snapshot_has_one_encoding_and_exact_typed_values는 손 값과 손 바이트를 양방향으로 대조한다. a_page_cannot_drop_an_entry_or_lose_its_snapshot_identity는 130개를 64·64·2로 읽어 같은 머리와 정확한 전체 순서를 단언한다. an_unknown_binding_is_distinct_from_an_unbound_role_and_an_unselected_profile은 미선택·미확인·미결합이 섞이는 회귀를, structural_private_fields_a_duplicate_or_an_unknown_version_are_refused는 비공개 필드·중복·다른 판·잘못된 해시의 수락을 잡는다.

- a_replaced_dismissed_or_consumed_launch_ticket_cannot_open_a_session은 변경·취소·재사용한 확인으로 실행 줄을 얻는 변이와 확인 뒤 실행 줄을 다시 조립하는 변이를 잡는다.
- changed_or_contradictory_bytes_cannot_reuse_the_review_of_an_imported_file은 가져온 파일을 목록에서 빼거나 같은 경로의 충돌하는 다이제스트 가운데 첫 값만 비교하는 변이를 잡는다.
- the_knowledge_server_follows_the_installed_engine_and_copies_follow_local_app_data는 엔진과 다른 곳에서 지식 실행 파일을 찾거나 대화 사본을 Roaming에 두는 변이를 잡는다. 설치 위치 누락, Local AppData 조회 실패와 상대 경로도 각각 확인한다.

hand_turn_retains_speaker_content_and_rejects_execute_even_with_a_permission_card는 ACP 발화자와 내용 누락, 권한 카드로 실행 요청을 허용하는 변이를 검출한다. profile_edits_check_both_paths_even_for_renames_and_mixed_selections는 변수 이름 변경·테이블 이동·보호 한계의 삭제와 다중 행 features 변경을 실제 TOML에서 검사한다. 바뀐 값만 보고 삭제된 보호 키를 놓치거나 주석의 글을 설정으로 잘못 읽으면 실패한다.

tools_require_initialization_and_only_reveal_the_requested_declarations는 악수 전 도구 수락, 쪽 위치 무시, execute 추가를 검출한다. malformed_snapshot_refuses_the_handshake_and_keeps_the_cause는 읽기 실패 때 악수가 성공하거나 원인이 사라지는 변이를 검출한다. 자동 수용 근거는 위 표에 모았다.

a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation은 각본 상대가 권한을 청한 동안 사본에만 변경한 두 step을 실제 앱에서 검토한다. 안전한 조각과 통전 조각의 분리, 원본 저장 전후의 손 기준 바이트, 한 번 되돌리기, 사용자 시뮬레이션 기록, 대화 폴더 정리 누락을 잡는다. closing_one_session_keeps_another_and_refuses_a_replaced_directory는 이름이 같은 교체 디렉터리나 다른 세션이 지워지는 변이를 잡는다.

구조 편집 시험 27개가 통과했다. BOM, 혼합 개행, 마지막 개행 없음, 주석 소유를 바꾸거나 이름이 같은 테스트를 복제해도 성공시키는 변이를 잡는다.

keyboard_authoring_from_empty_project_matches_the_handwritten_scenario는 빈 프로젝트에서 실제 키보드 사건으로 기준 원문을 만들고 단위 없는 값 거부, 취소·복제·이동·삭제, 저장 전후와 한 걸음 되돌리기를 단언한다.

child_checks_and_projects_the_exact_submitted_text가 CRLF 원문 해시·5 ms 계획 시간과 미해석 원문을 실제 자식 프로세스에서 대조했다. 별칭을 통한 read_input 호출도 layers gate에서 거부되었다.

## 설계 결정과 이유

carry-5.md의 화면 결함은 판정 82·83절에서 결정한 코드 변경과 UX 문서 정정 분담에 따랐다.

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

S6-END를 포함한 각 구현 커밋의 핵심 gate가 위 마지막 줄로 끝났다.

## 계약과 다른 점, 남은 것

실제 에이전트 연동·로그인·MCP 상속은 소유자 확인 필요다. Windows 화면과 한글 IME는 소유자 확인 필요, 실제 벤치는 실장비 미검증이다.

## 의존성과 lock 변경

S6-N4에서 승인된 hbs_files::digest와 기존 순수 크레이트를 연결하고 작업공간 Cargo.lock을 갱신했다. 외부 패키지 추가는 없다.

S6-G6는 기존 hbs_wire에 가린 지식 투영을 모아 앱과 서버가 같은 값을 사용한다. 작업공간·검토 모델·뷰와 앱의 내부 크레이트 의존이 바뀌어 Cargo.lock도 갱신했다. 추가 외부 패키지는 없다.

S6-N5의 hbs_agent는 83.2의 Windows 기능 일곱과 기존 hbs_text를 사용한다. 감독 시험에 작업공간의 hbs_testkit 및 futures executor 개발 의존을 사용한다. 새 외부 패키지나 판 변경은 없다.

계약 41은 기존 hbs_wire·hbs_rpc와 작업공간의 serde_json을 쓴다. hbs_wire의 기존 serde에서 derive 기능을 쓴다. Cargo.lock에 복귀한 hbs_knowledge_mcp 작업공간 패키지가 추가되었다. 외부 패키지 판은 바뀌지 않았다. 계약 42는 복귀한 hbs_agent를 작업공간에 더하고 이미 고정된 hbs_rpc·hbs_wire와 serde_json을 사용한다.

복귀한 대화 뷰와 새 검토 뷰는 기존 gpui와 hbs_ui 및 공유 모델을 쓴다. 새 hbs_assist는 gpui와 hbs_agent를 쓴다. 가져온 세 크레이트의 원천은 같은 저장소의 legacy/crates와 pre-pivot 이력이다. 이 계약들에서 외부 구현을 새로 복사하지 않았다.

## 리드에게 요청

판정 85.1에서 hbs_files::digest 의존을 승인했다. 새 뿌리 표면을 추가할 때 knowledge-files-digest의 금지 목록도 함께 늘린다.

아래 UX 제안은 83.3에서 판정했다. 실행·디버그 이름, 오른쪽 선택기와 꺼진 이유, 여덟 팔레트 이름과 문맥에 맞는 키, 두 모달의 Escape 및 명시 허용은 코드 몫이다. 나머지 UX 글과 설계 16장의 사용량은 병합 때 주도 세션 몫이다.


- **패널 이름.** 현재 실행 패널의 디버그 동작은 실행 상태에 따라 같은 자리에서 바뀐다. 실행 패널 이름은 `실행·디버그`로 맞추고, 명령 도움말·인자 폼은 같은 선택과 폼을 공유하는 오른쪽 `명령` 패널의 두 내용으로 ux 표에 적기를 제안한다.
- **벤치·DUT 편집.** 두 파일의 원문과 `설정 항목`이 같은 문서 판·저장·되돌리기를 공유한다. ux의 가운데 탭을 ‘가운데 문서 탭의 하위 보기’로 명시하고, DUT의 레일·한계·역할은 한 목록에서 구분해 보이는 형태를 허용하기를 제안한다.
- **상태 표시줄.** 대상 선택 3개를 오른쪽에 두고 꺼지는 이유를 표시하는 코드 변경 대상으로 두었다.
- **명령 팔레트.** 여덟 명령에는 소속 기능의 이름을 붙이고, 문서의 키 표시는 키맵에 실제 바인딩이 있는 명령의 현재 문맥에서 제공하도록 제안한다. 초점이나 실행 위치에 따라 효력이 다른 디버거 키를 탭 명령의 전역 단축키처럼 안내하지 않아야 한다.
- **벤치 패널과 신원.** 연결·무장·안전 명령은 세션 전체에 적용되므로 단추 줄을 유지하는 편이 적용 범위를 정확히 보인다. 마법사는 기대 신원 입력, 실제 관찰과 대조는 연결 후 근거 행에서 수행한다고 UX의 두 단계를 구분하기를 제안한다.
- **두 양식의 Escape.** 실행 설정과 벤치 설정 마법사에서 각각 기존 닫기와 취소 사건으로 보내는 코드 변경 대상으로 두었다.
- **정지 표시.** 벤치 기한이 보고된 경우만 카운트다운을 표시하고, 기한이 없는 가상 시계 정지는 시계·위치만 보이도록 ux 7.1을 명시하기를 제안한다. 원문 줄 전체의 배경은 선택·진단 배경과 혼동될 수 있으므로 현재 위치의 `▶` 표식을 기본으로 두기를 제안한다.
- **수동 개입.** 결과의 기록 행은 영속 증거이고 모니터는 마지막 요청의 결과와 사건 번호를 보인다. 모니터·실행 패널의 ‘수동 개입’은 기록 사건의 수신 이후에만 해당 상황을 가리킨다고 구분하기를 제안한다.
- **다이어그램.** 반복 회차는 계획의 반복 노드와 실제 정지·기록 프레임에서 구별해야 한다. 시작 지연을 보이는 레인의 `창 이전` 표기와 `정격 하한 미만` 진단은 실제 시간 창·하한 비교 근거가 있는 자리에 한정하도록 ux에 명시하기를 제안한다. 정격 하한을 선언했다는 사실만으로 하한 위반 상태를 표시할 수 없다.
- **팩 폴더.** 절대 경로 입력을 명시적인 폴더 선택 방법으로 문서화하기를 제안한다. 시스템 경로 창에서 안전 키를 받을 수 없는 문제와 별개로, 입력한 폴더와 다이제스트를 검사하고 다시 확인하는 기존 절차가 필요하다.
- **상태 낱말.** 팩의 현재 내용과 허용 핀이 일치하는 경우 ux 3절 ‘허용되지 않은 팩’ 문단의 `명시 허용`을 사용한다. 이를 같은 절의 팩 상태 표에도 포함하기를 제안한다. 설계 16장의 사용량 없음 표기는 판정 64절 K22에 맞게 `알 수 없음`으로 조정할 필요가 있다.

### 계약 42의 승인된 Windows 기능 (83.2)

- 대상은 hbs_agent의 Windows 대상 의존 windows =0.62.2(MIT OR Apache-2.0)이다. 복귀한 사본 소유·정리 코드와 시험에 직접 extern/link 선언이 다섯 곳 있다. 핵심 gate가 ffi 규칙으로 이를 거부했고, 사본과 ACP의 별도 크레이트 시험 58개는 통과했다.
- Wdk_Storage_FileSystem 및 Wdk_Foundation은 부모 디렉터리의 열린 핸들에 상대적으로 NtOpenFile·NtCreateFile을 호출하는 데 필요하다. windows 크레이트의 두 함수에 Win32_Security, Win32_Storage_FileSystem, Win32_System_IO가 기능 전제로 적혀 있다. Win32_Foundation은 핸들과 NTSTATUS 변환, Win32_Globalization은 Windows 이름의 ordinal 대소문자 비교에 사용한다. 시험의 재분석 지점 제어도 Win32_System_IO를 사용한다.
- windows 크레이트의 이미 고정된 판을 쓰므로 Windows 그래프에 새 외부 패키지는 없다. 열린 객체의 신원을 고정한 채 생성·조회·정리하는 기존 보장을 지키기 위해 판정 83.2에서 이 일곱 기능을 승인했다. 의존성 대장 반영은 병합 때 주도 세션이 한다.

## 단계 경계

S6-END 핵심 gate의 단계 오류 표지는 두 종류 모두 0건이었다. 실제 에이전트의 계정·MCP 상속, 실물 창과 장비를 통한 확인은 수행하지 않았다. 85.4대로 S7-CX는 이 단계의 병합에 포함되고 7단계에서 검토한다. 전체 gate와 프로토콜·AI 경계 검토, UX 문서 몫은 주도 세션에 남긴다.

REPORT S47-X 6d48d88de32ced0732d5c2db74c4c1759ead17cb gate=PASS stage=6
