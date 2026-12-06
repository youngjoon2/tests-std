# UXR-FIN 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-FIN | status: blocked(남은 셋은 UXR-FIN2) | commit: 4509707227aa4b61441f9d62b09bb22850151a0b | gate: PASS, `tools\test-gate.ps1` 696 PASS

- 0: `assembly_work.rs`의 알림 두 자리를 `system_text_in`으로(e4fdcbbe).
- 1(일부): 범위 안의 필드 리터럴을 `Diagnostic::paired`/`reword`로, `hbs_wire` `device.rs`는 `message_in(English)`(같은 바이트), `hbs_workspace` fixture의 한국어만 든 손 지적을 짝으로. 필드는 닫지 못함(`hbs_bench`, `hbs_catalog`, `hbs_plan`, `hbs_script`의 시험이 리터럴로 지음) → 손 목록 시험 `only_the_listed_crates_make_findings_by_their_fields`(`FIELD_BOUND_TESTS`).
- 2: `document_words`에 표지 붙은 꼴만(`system_text_in` 등), 옛 이름과 `SystemWords` 지움, 여덟 파일과 `hbs_view_settings` 여섯 자리를 옮김, 시험 `the_systems_text_is_never_bare`(손 목록 없음).
- 3: `hbs_transport`가 `hbs_schema`에 의존(`layers.json`의 `@pure_data`가 허락), `RawSource`로 표지, `WRITES_MARKERS` 지움. `Cargo.lock` 한 줄, vendor·third-party 그대로.
- 4: `hbs_assist` `link::channel_error_in`(운영체제 원문, 대화 패널 낱말, 코덱 글은 `엔진 원문:` 뒤), `peer.rs`의 한 글 지움.
- 5: F1 시험 `key_g1::rerun::a_bench_rerun_of_the_failed_tests_shows_its_line_and_names`, F2 `DocumentEditor::refresh_run_mark_tooltip`·`RunMarkTip`.
- 6: 견주지 못한 판정은 `Search`.
- 7: 빠른 수정 `선언된 이름에서 고르기…`(`FixState::ChooseDeclared`, `replace_declared_name` 편집 하나, 사람이 고름), 상태 표시줄 줄·열 단추 → `EDITOR_GO_TO_LINE`.
- 8: 갤러리 `{}바이트`, `fixtures/README.md` `hbs-messages 2`.
- 10: 하지 않음. 11: 원인 못 찾음 — 후보 (a) `hbs_view_run` `RunTools::render` → `start_entry_reason` → 조립 클로저(`assembly_window.rs` `set_start_reason`)가 `shell.read(cx).command_refusal`. 셸이 빌려진 동안 그려지면 패닉(gpui는 창이 더러우면 `dispatch_key_event` 안에서 그림).
- 남은 것: 대화 패널(범위 밖)은 `ChannelEnd::Io` 글을 표지 없이, `FindProjectError::Read { detail }`은 표지 없음. 그림 없음.
- 시험과 변이: 보고 원문 표.
- 문서에 고칠 것: `ux.md` 4.9 빠른 수정과 알림 둘, 1절 줄·열 단추, 3절 `찾는 중`; 기능 사양서, 코드 지도, 설명서, 설계 11장 의존 표(transport → schema).
- 요청: 1 필드 마무리(네 크레이트의 시험을 범위로), 2 목표 10, 3 목표 11의 (a)를 고치기, 4 `hbs_view_settings` 여섯 자리.

REPORT UXR-FIN 4509707227aa4b61441f9d62b09bb22850151a0b gate=PASS
