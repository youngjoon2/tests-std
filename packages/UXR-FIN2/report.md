# UXR-FIN2 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-FIN2 | status: done | commit: 7b22b4388c1327f128c3d7aec5d66f128f311fc5 | gate: PASS, `tools\test-gate.ps1` 698 PASS

- 1 재진입 패닉: 실행 패널 머리가 그릴 때 조립 클로저로 셸을 읽던 것을 값 `StartReasons`로(`Assembly::give_start_reasons`, `Shell::command_refusals`, `RunPanel::set_start_reasons`). 시험 `uxr_fin2::the_run_head_draws_while_the_shell_is_in_its_update`(고치기 전 코드로 `cannot read hbs_shell::shell::Shell while it is already being updated` 패닉을 확인).
- 2 탭 전환기(최근 사용 차례, Ctrl 떼기 확정은 `ModifiersChangedEvent`로 시험, 팔레트로 연 것은 떼기로 고르지 않음, 글자 거르기)와 다른 탭 닫기(창 닫기와 같은 확인, 모두 저장은 저장된 탭만 닫음). `NOT_YET_REGISTERED` 지움, Help의 `아직 없음` 없음.
- 3 지적의 글은 비공개 `words: LocalizedText`(`message_in`, `words()`), 리터럴은 크레이트 밖에서 컴파일 안 됨(문서 시험 `compile_fail,E0451`), `FIELD_BOUND_TESTS` 지움. 함께 바뀐 제품 코드 넷(`hbs_plan` `descriptor/check.rs`·`value.rs`, `hbs_workspace` `analysis.rs`·`review_delta.rs`).
- 4 대화 패널 통로 끝 `channel_end_in`(운영체제 원문), `FindProjectError::Read` 표지.
- 5 끊긴 줄의 `미평가` 뜻, 찾기·탐색 글(`Line {n}`, `줄 {n}개`, 해요체 요청, `태그를 읽지 못함`, 소문자 이유), 단수 검사가 수 앞 명사를 봄(`PLURAL_KEPT`에 넷과 범위 밖 `hbs_transport` `{stop} stop bits`), 프로필 여럿의 실패만 다시(프로필마다, 벤치·대상 없음은 거절, 끝나면 프로필 되돌림), 시험 없던 갈래 시험, 7.4절과 `ONE_FORM` 대조, 시험 이름.
- 6 gate 정책 `runReads.map`(`hbs_cli: [docs/spec/glossary.md]`), core가 선언한 파일 변경에서 그 크레이트를 고름, `[gate] Run-time reads` 줄, `tools/README.md` 결정 43, 자체 시험 둘.
- 7 계약 문서 13개.
- 남은 것과 요청: `hbs_transport` `1 stop bits`, `hbs_runs` `control.rs` 대문자 이유, 새 낱말(전환기 두 글, `줄 {n}개`, 두 이유)을 `ux.md`에, 탐색 행 `StartJudge`와 실행 표지 `marker_judge`도 그릴 때 조립 클로저로 실행 패널·문맥을 읽음(같은 꼴의 위험), Ctrl 떼기와 전환기 모양을 ACC-7.39에.
- 문서에 고칠 것: `ux.md` 2.1.1·4.9·7·7.1, 용어집 3장·7.4, `hbs_keymap.md` 12.5, `hbs_view_conversation.md`, 설명서, 기능 사양서, 코드 지도.

REPORT UXR-FIN2 7b22b4388c1327f128c3d7aec5d66f128f311fc5 gate=PASS
