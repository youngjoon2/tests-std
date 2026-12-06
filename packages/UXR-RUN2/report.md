# UXR-RUN2 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-RUN2 | status: done
- branch: pkg/UXR-RUN2 | commit: 08b88d216044fdabf8c475b21440ca4b932d0fc4 | gate: PASS(범위 파일 3줄을 `path`로 고친 사본으로. 주도 세션의 범위 파일 실수: `protected`로 적었다. 고쳤다)

- **G.** 편집기 도구 줄은 경로와 캐럿 범위만(보기 고르기·[실행]은 셸 도구 줄). `SourceView::status_facts`가 검사 상태·팩 항목·중단점 알림(그리고 계획 재생의 자리)을 같은 글과 아이콘으로, 셸 새 칸 `Slot::DocumentFacts`(진단 수 뒤, 가변 빈칸 앞), `Shell::set_document_facts`. 진단 수는 셸 진단 칸 하나. J86·J88 자리 시험 다시 씀.
- **D 나머지.** `hbs_runs::verdict_meaning_in`(용어집 3장 한 줄 뜻과 영어 짝), 상세 맨 위 `뜻`/`Meaning`, 기대(그 줄의 원문, 바이트 없으면 `쓸 수 없음(실행한 바이트 없음)`)·관측(값·단위·사람의 답, 없으면 `알 수 없음`), [실패만 보기] 툴팁(`record::FAILING`), 좁은 이력 행은 키트 `TreeLabelStyle::ShrinkingNames`로 파일·DUT 이름만 줄임, `사라짐` 줄의 실패 키 시험.
- **준비 중 이유.** `RunStartBlock::Preparing` = `실행 시작을 준비하는 중`/`Preparing to start the run`(`panel::PREPARING` 한 상수). 함께 고친 결함: 실행 전 확인 단계에서 단추 상태를 다시 짓지 않아 [시작]·`shell.run.start`가 켜진 채였다.
- **UXR-TEST 남은 것.** 벤치 다시 실행 확인 창의 「다시 돌릴 테스트」 줄과 이름(20개까지, `외 {n}개`), 확인의 길·[시작] 조건·처음 포커스 [취소] 그대로. 탐색 판정 `낡음`은 `Refresh`, 견주지 못한 판정은 `Warning`. 판정 툴팁의 `{역할} · {능력} · {검증 수준}`(보고 없으면 `검증 수준 알 수 없음`). `test` 표지 툴팁(키트 `set_run_mark_tooltip`, `mouse_move`에서 한 번 물음).
- **시험(대표).** `uxr_run::run2::the_toolbars_facts_stand_in_the_status_bars_document_group`, `a_verdict_row_says_its_meaning_and_what_it_compared`, `a_narrow_history_row_shortens_its_names_first`, `the_meanings_of_the_verdict_words_are_the_glossarys_in_both_languages`, `a_rerun_of_the_failed_tests_shows_its_line_and_names_and_still_waits`, `aic_p::runs::a_start_being_prepared_says_so_on_the_panel_the_palette_and_to_the_agent`(엔진 요청 없음, 손 줄 `c-start-preparing`/`r-start-preparing`).
- **남은 것.** `unavailable.operate`는 바꾸지 않음(그 장면은 실제로 실행 중이라 낱말이 맞음). `미평가` 뜻은 실행의 끝이 끊은 줄에는 보이지 않음. 계획 재생 자리를 문서 묶음 끝으로(`ux.md` 1절은 넷만 듦). 기본 이력 열 330 DIP에서 판정 칩이 서면 DUT 이름이 가려짐(툴팁에 전체). GUI 그림 없음.
- **의존성.** 없음(`hbs_runs`가 `hbs_record`의 타입 넷을 다시 내보냄).
- **문서에 고칠 것.** 기능 사양서, 설명서(1765·4768·4849·4865행 근처), 코드 지도, `hbs_control_mcp.md` 197행, `ux.md`(직행 시작의 준비 중 낱말, 문서 묶음의 계획 재생, 이력 행 한계), 용어집 `미평가`.

REPORT UXR-RUN2 08b88d216044fdabf8c475b21440ca4b932d0fc4 gate=PASS
