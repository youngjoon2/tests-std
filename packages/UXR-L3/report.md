# UXR-L3 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-L3 | status: done
- branch: pkg/UXR-L3 | commit: 789ebd611dd8c66b1de64196643df91f16e40df5 | gate: PASS (자체 시험 696 PASS)

- 목표 1: 지적의 문을 `Diagnostic::paired` 하나로(`Diagnostic::raw` 지움, `Diagnostic::reword` 더함). 밖의 글은 `LocalizedText::raw`/`raw_marked`가 나름. 생산자 모두 `message`=영어, `translation`=한국어. 필드 공개는 그대로(범위 밖 시험 여섯 파일과 `hbs_wire` 제품 코드가 필드에 묶임). 시험 `product_code_makes_findings_only_in_both_languages`(변이 확인).
- 목표 2: `hbs_workspace::document_words::system_text_in`(`운영체제 원문: …`), `SystemWords`와 `…_with` 함수들. 표지를 붙인 자리: `hbstudio` 49.14 알림 글, 탐색 `failure_note`, `hbs_workspace`의 일곱 파일, `hbs_assist` `io_cause_in`. 남은 자리: 범위 밖 뷰 다섯(bench, dut, problems, run, settings)의 일곱 파일과 `hbs_workspace` `analysis.rs` — 손 목록 `BARE_SYSTEM_TEXT_PLACES`(늘면 실패).
- 목표 3: `hbs_assist`의 `통신 원문` 없앰(엔진 원문 표지), `{n} B` → `byte_size`, `Impact.subject`가 `LocalizedText`, 면제 줄 지움.
- 목표 4: `boot.messages` 판 2, 값 뒤 조사 없앰, 설계 6.9절 같은 글, `PINNED` 지움.
- 목표 5: `unknown pack location`, `자리표시`, 글자로 친 표지를 선언에서(machine_store, plan, driver_std·gdb·t32, simhost, calc). `hbs_transport`는 `hbs_schema` 의존이 없어 선언의 낱말을 그대로 씀.
- 목표 6: `Next steps`/`다음 단계`, `선택됨` 한 꼴(시험 `each_word_of_one_form_has_it_in_every_crate`).
- 목표 7: `tools/policy/layers.json` API 규칙 `one-text-doors`(`same`·`from`을 `hbs_schema`·`hbs_link` 밖에서 막음), 자체 시험 `api-one-text-doors`, 변이로 `FAIL [layers]` 확인.
- 남은 것: 필드 공개, 표지 없는 시스템 글 여덟 파일, `hbs_assist` 통로 오류(`operate/link.rs`·`peer.rs`의 `system_text`가 OS 글과 `{:?}`를 한 글로), `hbs_workspace` fixture의 한국어만 든 손 지적 둘, `hbs_ui` 예제의 `{} B`, 가리지 못한 둘(`hbs_plan` `expand.rs` import 세부, driver_std `PartProblem::Unreadable`).
- 문서에 고칠 것: `ux.md` 1절 47·99줄, 13.1절 1577줄, 용어집 7장(`선택됨`, 넣으면 `vocabulary.rs` `ROWS`도), `fixtures/README.md` 59줄(`hbs-messages 2`), 설명서(177·3675·6899·4496·4497·5449·5452·2198줄), 기능 사양서, 코드 지도, `handover.md` 264줄, `hbs_record.md` 1194줄.
- 리드에게 요청: 필드 닫기 계약 변경, 남은 뷰를 `system_text_in`으로, `hbs_transport`에 `hbs_schema` 의존, `hbs_assist` 통로 오류 짝, `From` 둘과 예외는 3단계 엔진 뒤.

REPORT UXR-L3 789ebd611dd8c66b1de64196643df91f16e40df5 gate=PASS
