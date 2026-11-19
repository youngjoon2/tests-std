# T119 r1 리뷰
- task: T119-run-panel-2 | round: 1 | reviewed_commit: 8d012a63972e74102ee2fa14cfd0e9587734e7ca
- main_at_review: 32803c921052543bdce58764bc4d270884dce7e9 | merge_tree: f1f7d7fdc3499fdec78f72d67b57dbe6d5199d60
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief.md`). 지시서 초안은 reviewer-hbstudio-1이 썼다.

지시서의 기준은 4cc279b다. 요청 때 main은 b39fb30(T117·T118 병합 뒤)이었고 그 위에서 시험 병합·gate·변이를 했다. 그 뒤 T120이 병합되어(main 32803c9) 매니저의 요청대로 그 위에서 다시 병합하고 gate를 돌렸다. 판정은 32803c9 위의 결과로 한다. 두 병합 모두 충돌이 없었다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 44.9 GiB, 다른 cargo 빌드 없음 |
| 1~2 | 처음 main = b39fb308872f65cc5b106450ff63cba813e441ac, 다시 한 main = 32803c921052543bdce58764bc4d270884dce7e9. 보고된 커밋의 부모는 지시서의 기준 4cc279b다. 브랜치 `task/T119-run-panel-2`가 8d012a6을 가리킨다 |
| 3 | 두 main 위에서 `git merge --no-ff --no-edit 8d012a6` 충돌 없음 |
| 4 | merge_tree: b39fb30 위 dd106d02de0f442ba121a08880b1ab5b952d465c, **32803c9 위 f1f7d7fdc3499fdec78f72d67b57dbe6d5199d60**(판정) |
| 5 | main의 gate 사본, 두 번. b39fb30 위: 통과(488초. 다른 세션의 빌드와 겹쳐 길었다), 시험 결과 묶음 148개, 통과 1,597. 32803c9 위: `hbstudio env OK`, 통과(322초), 시험 결과 묶음 148개, 통과 1,600, 실패 0. 두 번 모두 `hbs_view_run` 28(기존 13, 결과 14, 짧은 패널 1)과 견본 `run` 2가 통과했다. PowerShell 도구에서 직접 돌렸다 |
| 6 | `git diff b39fb30...8d012a6`를 처음부터 끝까지 읽었다. 바뀐 경로 11개: `Cargo.lock`(`hbs_view_run` 의존 목록에 `hbs_doc` 한 줄), `crates/hbs_view_run/Cargo.toml`(일반 의존 `hbs_doc.workspace = true` 한 줄), `crates/hbs_view_run/{README.md, examples/run.rs, examples/support/mod.rs, src/lib.rs, src/panel.rs, src/result_panel.rs(새), src/result_tests.rs(새), src/result_text.rs(새), src/tests.rs}`. 모두 수정 가능 경로와 허용한 보호 경로 안이다 |
| 7 | 변이 열넷(아래) |

- grep(수용 기준 1): `crates/hbs_view_run/src`에 `hbs_rpc`·`hbs_hilbench` 글자와 `{:?}`가 없다. 파일 IO(`std::fs`)는 시험 파일(`result_tests.rs`, `tests.rs`)에만 있다. 견본의 파일 쓰기·지우기는 견본 폴더 안의 가짜 RESULT다.
- 가르는 타입(결정 2): `result_text.rs`·`result_panel.rs`가 가르는 것은 `TextStage`, `PartText`, `ResultFileState`(`Read(links)`를 꺼낼 때만), `RowLink`, `IndexedRowLookup`, `ResultAction`, `ResultActionState`, `ResultFileDisplay`, `CurrentDocument`(같음 비교)다. 20.6절이 가르지 말라고 적은 IO 유래 타입을 가르지 않는다. `Unlinked` 안쪽은 묶지 않고 준비 문구(`LineText.link`)를 보인다.
- `is_authoring`을 패널 안에 따로 두었다. `hbs_project::authoring::is_authoring`이 pub(crate)라 뷰가 쓸 수 없기 때문이다(확장자 `hbtc` 비교, 같은 규칙).
- 모델·공유 fixture·접점 문서·실행 파일은 diff에 없다. 공유 fixture는 `#[path]`로 넣기만 한다(`tests.rs`의 모듈을 `pub(crate)`로 바꾼 것은 `result_tests.rs`가 함께 쓰기 위해서다).

### 구현을 읽기 전에 정한 기대값(지시서, 접점 2 문서 10.5·18.3·20.6·22.7절, ux.md 2절에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 경계 | `hbs_view_run`과 lock의 그 항목만. `create` 꼴 그대로. 생성자·render에서 키 등록 없음 | 결정 1 |
| 갈래 | `hbs_project` enum과 `IndexedRowLookup`·`IndexedLookupError`만. 20.6절의 IO 유래 타입을 가르거나 `{:?}`로 보이지 않음 | 결정 2 |
| 다섯 단계 | Job → Summary → Result → Timing → Evidence, 준비 문구 그대로. 이유는 원래 차례·중복 그대로. 연관 안내가 늘 보임. 종합 판정·Result 값에 따른 색 없음. Timing은 미확인 | 결정 3 |
| 고르기 | 대화상자 하나(파일 하나, 폴더 아님, 처음 폴더·이름 없음). 취소는 무요청. 경로 그대로 연 때의 기록에 한 번. 오류는 원인. 열린 동안 프로젝트가 바뀌면 보내지 않음. 해소된 기록은 보내지 않거나 모델의 즉시 거절 | 결정 4 |
| 단추 | 가능 여부와 이유는 `record(id)` 그대로. 조건을 더하지 않음. 즉시 거절은 description. `operations`는 기록·동작과 함께, 기록이 없어진 뒤에도 | 결정 5 |
| 네 이름 | 정확 / 모호(후보 목록) / 슬롯까지 / 없음. 오류는 불완전. SourceLine은 정확(P4)과 다른 열·없는 열. 잇지 않은 줄은 이유 | 결정 6, ux.md 2절 |
| 실행 당시 행 | `links.source.row`의 물리 줄과 원문. 모호는 사용자가 고른 후보만, 저절로 고르지 않음. 지금 문서가 없거나 달라도 보임 | 결정 6, 18.3절, FB-8 |
| 공유 선택 | 요청 때 보이던 스냅샷과 지금 게시 스냅샷이 같은 문서·Editor·revision이고 `current_row`(슬롯은 슬롯)가 있을 때만. 그 밖(편집, 다시 읽기, 다른 문서, 형식 문서, 제공 안 됨, 요청 스냅샷 모름)은 바꾸지 않고 이유 | 결정 6, 10.5·18.3절 |
| 실패 줄 | Result 칸을 해석하지 않음. `FAKE_OK` 줄도 같은 이동 | 결정 6, 문서 05 §6 |
| 비용 | render에 IO·정렬 없음. 가상 목록. 모델 Arc를 빌림. job 게시로 줄 자료를 다시 만들지 않음. 타이머 없음 | 결정 7 |
| T115 | 동작과 문구 그대로. 옛 표시의 결과 단추는 보내지 않음. F1·F2를 시험이 잡음 | 결정 9, 수용 기준 9·10 |

구현과 시험은 위와 맞는다. 다른 점은 "결함"에 적는다.

### 읽은 것

- **구조.** `RunPanel`이 자식 엔터티 `ResultPanel`을 만들고, 선택 기록이 바뀔 때 `set_record(id, generation)`을 부른다. `create`의 꼴은 그대로다. 자식은 실행 조작 서비스와 Workspace, 보이는 문서를 관찰한다.
- **준비.** 서비스가 게시하면 백그라운드에서 `Prepared::new(Arc<RunResult>)`가 단계별 사실 행(`before`/`after`)과 단계 위치를 만든다. RESULT 부분은 복제하지 않고 `result.text.result.file.parts`를 같은 Arc로 빌린다. `RunResult`의 Arc가 같으면 앞의 `Prepared`를 다시 쓴다.
  - job 게시마다 `RunResult` Arc는 새로 오므로 `Prepared::new`는 다시 돈다. 그래도 그 비용은 단계 사실·SUMMARY 배열·계약 목록의 크기이고 RESULT 줄 수가 아니다. 줄 자료는 같은 `SelectedResultText` Arc다.
  - 다섯 가상 목록(단계와 줄, 선택 줄 상세, 실행 당시 행·후보, 이유, 요청)은 보이는 행만 그린다.
- **네 이름**(`result_text::link_name`): Exact "정확", Ambiguous "모호(후보 목록)", SlotOnly "슬롯까지", NotFound "없음", `Lookup(Err)` "불완전(부분 관찰은 이동하지 않음)", SourceLine "정확(P4 줄 번호)", Unlinked는 줄 종류 문구. 상세에는 Lookup(Ok)가 아니면 모델의 `LineText.link`를 "연결 설명"으로 함께 보인다.
- **실행 당시 행**(`Rows`): Exact·SourceLine은 그 행 하나, Ambiguous는 후보 Arc(자동 선택 없음), SlotOnly는 슬롯 행들과 대상 `SelectionTarget::Slot`. 오류·잇지 않음은 없음. 원문은 `links.source.row(id)`의 물리 줄과 원문이다.
- **공유 선택**(`ResultPanel::selection`).
  - 요청을 보낼 때(`submit`), 그 호출 직전에 보이는 문서가 실행 소스 경로와 같고 형식 문서가 아니면 그 게시 stamp를 잡는다. 같은 기록에 끝나지 않은 요청이 있으면 잡지 않는다.
  - 완료 뒤, 그 요청이 새로 낸 Applied 조작이 하나뿐이고 기록의 선택 Arc가 앞과 다를 때만 그 Arc에 stamp를 잇는다(`origins`). 선택 Arc가 바뀌면 그 연결을 버린다.
  - 고를 때는 차례로 본다: 연결된 요청 없음("이 패널이 요청 당시 스냅샷을 모름"), 보이는 문서 없음, 형식 문서, 다른 경로, stamp 없음, 문서·Editor·revision 각각의 차이, `CurrentDocument::SameBytes` 아님, 그리고 대상(정확은 `current_row`, 모호는 고른 후보의 `current_row`, 슬롯까지는 슬롯). 모두 통과할 때만 `SelectionModel::select(지금 stamp, 지금 document, target)`을 부른다.
- **고르기**(`activate`): 그린 표시의 토큰(프로젝트 세대·두 스냅샷 Arc·기록)이 지금과 다르면 보내지 않는다. 대화상자는 `files: true, directories: false, multiple: false`, 처음 폴더 없음. 열린 동안 고르기 단추는 비활성이다. 응답은 연 때의 기록으로, 프로젝트 세대가 같을 때만 `submit`한다. 취소는 아무것도 하지 않고, 대화상자 오류와 경로 둘 이상은 원인 글이다.
- **단추**: 세 단추의 비활성과 이유는 `result_snapshot().record(id)`의 것이다. 패널이 더하는 조건은 그린 표시가 낡음과 대화상자 열림뿐이다.
- **T115 쪽**: `panel.rs`는 자식 엔터티와 포커스 때의 스크롤, 머리 안내의 `debug_selector`를 더했을 뿐이다. 시작·입력·기록·조작 코드는 그대로다.

### 변이 (시험 병합 트리에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_view_run --lib --no-fail-fast`를 돌린 뒤 되돌렸다)

변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37). U1·U2 앞에서 다른 빌드가 둘·셋이라 여러 번 기다렸다. 변이는 b39fb30 위의 첫 시험 병합 트리에서 돌렸다. 그 뒤 main에 들어온 T120은 `hbs_project`의 결과 모듈과 접점 문서만 바꿨고 이 패키지의 코드는 같다.

| # | 변이 | 결과 |
|---|---|---|
| U1 | 제출 안내를 "완료"로 (T115 F1, 기준 10) | 잡힘: 셋(`empty_defaults_…`, `cancellation_…`, `stop_resume_…`) |
| U2 | 머리의 연동 미검증 안내를 그리지 않는다 (T115 F2, 기준 10) | 잡힘: `lost_start_retains_unknown_and_notices_without_resending` |
| U3 | 슬롯까지를 "정확"으로 (결정 6) | 잡힘: `all_lookup_outcomes_original_cells_candidates_and_shared_selection` |
| U4 | 모호에서 후보를 고르지 않았으면 첫 후보로 (결정 6, FB-8) | **살아남음**(28개 통과). F1 |
| U5 | 불완전 조회를 "정확"으로 (결정 6) | **살아남음**(28개 통과). F2 |
| U6 | 요청 뒤 편집 검사(stamp 전체 비교)를 지운다 (결정 6) | 잡힘: 둘(`reload_never_reuses_…`, `edit_reload_other_document_…`) |
| U7 | SameBytes 검사를 지운다 (결정 6) | 잡힘: `edit_reload_other_document_…` |
| U8 | 대화상자가 열린 동안 프로젝트가 바뀌어도 보낸다 (결정 4) | 잡힘: `picker_retains_record_and_rejects_replaced_project_and_forgotten_record` |
| U9 | 세 단추가 모델의 가능 여부를 무시하고 켜진다 (결정 5) | **살아남음**(28개 통과). F3 |
| U10 | 연관 안내를 빈 글로 그린다 (결정 3) | 잡힘: 둘(`picker_cancel_…`, `stages_…`) |
| U11 | 그린 표시가 낡아도 결과 단추를 보낸다 (결정 9) | 잡힘: `stale_button_token_does_not_send_to_new_snapshot_or_project` |
| U12 | 대화상자 취소에도 빈 경로를 보낸다 (결정 4) | 잡힘: `picker_cancel_…` |
| U13 | 이유 목록을 앞 셋만 보인다 (결정 3) | 잡힘: `stages_…` |
| U14 | 요청 연결의 "새 Applied 조작 하나" 조건을 지운다 | 살아남음. 관찰 1 |
| U15 | Job 단계의 status 칸에 종료 코드 문구를 넣는다 (결정 3, 기준 2) | **살아남음**(28개 통과). F4 |
| U16 | 단계 이름 Timing과 Evidence를 바꾼다 (결정 3, 기준 2) | **살아남음**(28개 통과). F4 |

모두 컴파일되었고 잡힌 것은 시험의 단정에서 실패했다. 살아남은 변이의 실행이 변이 밖의 시험 28개 통과를 함께 보였다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 바뀐 경로 11개, 매니페스트·lock 각 한 줄, grep, 가르는 타입(위). gate paths 통과 |
| 2 다섯 단계 | 확인됨(시험 공백 하나) | `stages_reasons_original_evidence_and_association_are_painted_in_model_order`(active 뒤 cancelled 기록, 단계 위치가 늘어나는 차례, 이유는 `text.reasons`와 하나씩, Timing 미확인, 연관 안내 그리기). U10·U13. 단계 안의 값과 단계 이름의 차례는 패널 자신의 투영과 비교한다(F4) |
| 3 고르기 | 확인됨 | `picker_cancel_single_exact_path_missing_file_and_disconnected_read`(옵션 파일 하나·폴더 아님·다중 아님, 취소 무요청, 한글·공백 경로가 받은 그대로, 요청 하나, 원격 요청 수 그대로, 없는 파일은 결과의 읽기 실패), `picker_retains_record_and_rejects_replaced_project_and_forgotten_record`(열린 동안 대화상자 하나, 프로젝트 교체 뒤 무요청과 안내, 해소된 기록은 모델의 즉시 거절). U8·U12 |
| 4 다시 읽기·다시 잇기와 가능 여부 | 확인됨(시험 공백 하나) | `reread_is_explicit_relink_retains_deleted_file_bytes_and_job_updates_reuse_rows`, `restored_unconnected_results_and_non_data_shapes_remain_inspectable`, `unchosen_and_failed_file_actions_have_model_availability_in_the_view`. 단추의 비활성과 이유 글은 시험이 보지 않는다(F3) |
| 5 거절과 대기 | 확인됨 | `waiting_superseded_late_missing_and_immediate_rejections_keep_descriptions`(대기 문구와 기록·동작, 밀림, 앞 완료가 뒤 선택을 덮지 않음, 해소 뒤 늦은 거절, 즉시 거절) |
| 6 행과 증거 | 확인됨(시험 공백 둘) | `all_lookup_outcomes_…`(네 이름과 원문, `FAKE_OK` 줄의 같은 이동, 후보 둘의 파일 차례, 후보를 고른 뒤 원문과 공유 선택, 정확·슬롯까지의 공유 선택, 잇지 않은 줄의 이유), `edit_reload_other_document_missing_document_and_unknown_origin_block_selection`(편집, 편집 뒤 다시 잇기의 다름, 다른 문서, 문서 없음, 패널 밖 요청), `reload_never_reuses_matching_row_numbers_and_pending_edits_keep_old_source`(대기 중 편집, 다시 읽기 두 번, 다른 바이트로 다시 읽어도 선택 그대로와 실행 당시 원문), `overlapping_requests_require_relink_before_current_selection`. U3·U6·U7. 모호에서 후보 없이 고르기(F1)와 불완전 갈래(F2)는 시험이 보지 않는다 |
| 7 비용 | 확인됨 | `ten_thousand_parts_are_virtual_and_keep_the_model_arc`(1만 줄에서 만든 행 20 미만, 그린 행 9 이하, 가짜 1시간 뒤 그리기·원격 요청 그대로, job 게시 뒤 같은 줄 Arc). render에 IO·정렬 없음(읽기) |
| 8 키보드 | 확인됨 | `tab_enter_space_reach_actions_parts_candidates_and_current_selection`, `embedded_result_actions_are_reachable_in_a_short_panel`. 새 앱 바인딩 없음(grep: `bind_keys`·`KeyBinding` 없음) |
| 9 T115의 것 | 확인됨 | T115 시험 13개의 단정이 그대로 통과한다(`tests.rs`의 바뀐 줄은 단정 추가와 모듈 공개뿐). `stale_button_token_does_not_send_to_new_snapshot_or_project`. U11 |
| 10 T115 r2의 F1·F2 | 해결 | U1·U2가 이제 잡힌다(제출 안내 글 단정 셋, 머리 안내의 그려진 크기 단정) |
| 11 견본 | 확인됨 | 견본 시험 2개 통과. 메뉴 20개(결과 장면 여섯: 혼합 줄과 네 연결, 1만 줄 읽기, 머리 없음, 닫히지 않은 인용, 지운 파일의 다시 읽기, 편집 뒤 다름). 고르지 않음은 기록을 고른 첫 상태다. P4 장면은 공개 Backend로 만들 수 없어 넣지 않았다(보고서·README) |
| 12 견본 점검표 | 확인됨 | README의 10분 점검표 |
| 13 보고 | 확인됨 | 보고서에 배치, 문구 표, 네 이름, 공유 선택 조건, 대화상자 흐름, `hbs_doc` 의존, 조립 5차가 할 일, 시험 수·시간, gate 시간이 있다 |

## 결함

차단·주요 없음. 아래 넷은 모두 지금 코드가 맞고 시험이 그 동작을 잡지 못하는 것이다(읽어서 확인).

F1 [경미] `crates/hbs_view_run/src/result_tests.rs`(시험 공백), 대상 코드 `src/result_panel.rs`의 `selection`(모호 갈래). 어긴 요구: 결정 6("모호의 후보는 … 하나도 저절로 고르지 않는다"), 수용 기준 6, FB-8, TS-1.
   실패 방식: 모호한 줄에서 후보를 고르기 전에 "지금 문서에서 고르기"가 첫 후보를 공유 선택으로 고르는 구현이 시험을 통과한다.
   - 변이 U4: 고른 후보가 없으면 첫 후보(`candidate.or(Some(0))`)를 쓰게 했다. 그러면 단추가 켜지고, 누르면 파일 차례의 첫 후보 행이 지금 문서에서 선택된다. 그래도 28개가 통과한다.
   - 시험(`all_lookup_outcomes_…`, `tab_enter_space_…`)은 모호한 줄을 고른 직후 공유 선택이 그대로임을 보지만, 그때 "지금 문서에서 고르기"를 누르지 않는다. 후보를 고른 뒤에만 누른다.

F2 [경미] 같은 파일(시험 공백), 대상 코드 `src/result_text.rs`의 `link_name`. 어긴 요구: 결정 6("`IndexedLookupError`는 불완전으로 보인다. 부분 관찰을 완전한 답으로 쓰지 않는다"), 추측 금지("불완전을 완전한 답으로 쓰지 않는다"), TS-1.
   실패 방식: 미확정 행 때문에 부분 관찰만 있는 줄을 "정확"이라고 보여도 시험이 통과한다.
   - 변이 U5: `RowLink::Lookup(Err(_))`의 이름을 "정확"으로 바꿨다. 그래도 28개가 통과한다.
   - 시험의 RESULT와 실행 소스(`samples::SOURCE`, `MIXED_LINES`)에는 조회 오류가 나는 줄이 없다. 그래서 불완전 갈래의 이름과 실행 당시 행·공유 선택이 없다는 것을 보는 시험이 없다.

F3 [경미] 같은 파일(시험 공백), 대상 코드 `src/result_panel.rs` render의 세 단추. 어긴 요구: 수용 기준 4("세 단추의 활성과 이유가 `record(id)`와 같다. 고르기 전: 다시 읽기·다시 잇기가 비활성이고 'RESULT 고르지 않음' 문구다. 읽기 실패 뒤: 다시 잇기가 비활성이고 '읽은 RESULT 바이트 없음' 문구다"), 결정 5, TS-1.
   실패 방식: 세 단추가 모델의 가능 여부와 상관없이 늘 켜져 있어도 시험이 통과한다.
   - 변이 U9: 단추의 비활성 조건에서 모델의 이유를 뺐다. 그러면 고르기 전의 다시 읽기·다시 잇기가 켜진 채 보인다. 그래도 28개가 통과한다.
   - `unchosen_and_failed_file_actions_have_model_availability_in_the_view`는 눌렀을 때 요청이 늘지 않음과 즉시 거절 문구만 본다. 켜진 단추를 눌러도 모델이 즉시 거절하므로 같은 결과가 된다. 단추의 비활성과 곁의 이유 글(`result-availability`)을 보는 단정이 없다.

F4 [경미] 같은 파일(시험 공백), 대상 코드 `src/result_text.rs`의 `Prepared::new`와 `STAGES`. 어긴 요구: 수용 기준 2("다섯 단계가 Job → Summary → Result → Timing → Evidence 차례로 보이고, 각 단계의 준비 문구가 바이트 그대로다"), TS-1("구현을 그대로 되풀이한 기대값이 아닌가").
   실패 방식: 단계 안의 값을 다른 준비 문구로 바꾸거나 단계 이름의 차례를 바꿔도 시험이 통과한다.
   - 변이 U15: Job 단계의 "status" 칸에 `job.status` 대신 `job.exit_code`를 넣었다. 변이 U16: 단계 이름 상수의 Timing과 Evidence를 바꿨다(Timing 사실 위에 "Evidence"가 붙는다). 둘 다 28개가 통과한다.
   - `stages_reasons_original_evidence_and_association_are_painted_in_model_order`의 기대값은 패널 자신의 투영(`prepared.fact(i)`, `STAGES`)이다. 그 투영이 모델 문구를 잘못 옮겨도 그린 것과 투영은 같다. 모델 값과 직접 맞대는 단정은 SUMMARY 응답 원문과 `fake_absent` 두 곳뿐이다. 이유 목록은 모델(`text.reasons`)과 직접 맞대므로 이 결함에 들지 않는다.

## 이전 결함의 상태

첫 회차라 없음. T115 r2 리뷰의 경미 F1·F2는 이 작업의 수용 기준 10이다(아래 표와 변이 U1·U2).

## 지시서의 문제

없음.

관찰(결함 아님)
1. 변이 U14(요청 연결의 "그 기록에 새로 생긴 조작이 하나뿐" 조건 삭제)가 살아남는다. 같은 기록에 끝나지 않은 요청이 있으면 `submit`이 stamp를 잡지 않으므로, 겹친 요청은 이 조건이 없어도 "요청 때 문서 스냅샷 미확정"으로 막힌다. 두 번째 방어선이다. 패널 밖의 요청(fixture의 직접 호출)이 섞인 경우는 `edit_reload_other_document_…`의 마지막 장면이 "이 패널이 요청 당시 스냅샷을 모름"으로 확인한다.
2. job 조회 게시마다 `RunResult`의 Arc가 새로 오므로 선택 기록의 `Prepared::new`가 백그라운드에서 다시 돈다. 그 비용은 단계 사실과 SUMMARY 배열(warnings, test_cases, files), 계약 목록의 크기이고 RESULT 줄 수가 아니다. 줄 자료는 같은 `SelectedResultText` Arc를 빌린다(`ten_thousand_parts_are_virtual_and_keep_the_model_arc`). 결정 7의 "줄 자료를 다시 만들거나 복사하지 않는다"에 맞는다.
3. 줄 목록의 행 콜백(render 때)은 보이는 행마다 `Fact`를 만들며 원문을 `SharedString`으로 복사한다. 보이는 행 수에 비례하는 일이고 IO·정렬·전체 복제는 없다.
4. `RunPanel`의 포커스 스크롤(`on_focus_in`)과 `ResultPanel`의 단추별 스크롤 자리는 render의 자식 차례를 숫자(예: `10 + … + 21`)로 적는다. 배치가 바뀌면 스크롤 자리가 어긋날 수 있다. 시험은 짧은 패널에서 결과 단추에 닿는 것(`embedded_result_actions_are_reachable_in_a_short_panel`)만 본다.
5. T120(main 32803c9)이 모델의 행 잇기 문구(`LineText.link`)를 ux 2절 낱말로 바꿨다. 이 패널은 Lookup(Ok)의 이름을 스스로 붙이고 모델 문구는 그 밖의 갈래에서만 "연결 설명"으로 보이므로, 그 변경과 겹치지 않는다(새 main 위 gate 통과).

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 파일 대화상자(취소, 한글·공백 경로), 배치, 긴 줄의 말줄임과 툴팁, 높은 DPI와 좁은 패널 | 시험 플랫폼의 경로 대화상자 응답과 창 없는 그리기만 썼다. 견본을 띄우지 않았다. README의 10분 점검표가 사용자 확인 필요로 넘긴다 |
| P4(SourceLine) 연결의 화면 | 공개 Backend로 만들 수 없다(RunService의 RESULT 잇기는 availability None, 20.4절). `link_name`과 `Rows::new`의 SourceLine 갈래는 코드로만 읽었다 |
| 실제 hilbench의 요약·RESULT·job 응답 | 메모리 상대와 손으로 쓴 fixture만 썼다. 연동 미검증이다(HC-215~225) |
| 실행 파일 등록 뒤의 동작 | 조립 5차의 범위다 |
| 성능 목표 | 재지 않았다. 1만 줄에서 만든 행 수와 그린 행 수만 시험으로 봤다 |

## gate 출력

판정에 쓰는 것은 시험 병합 트리(main 32803c9 위)에서 돌린 main의 gate 사본이다. 로그는 review worktree의 `target\t119-r1-gate2.log`다. 머리, 이 작업의 패키지 시험, 끝부분이다. b39fb30 위의 첫 gate(통과, 488초, 통과 1,597)는 `target\t119-r1-gate.log`다.

```text
[gate] START inputs
> git merge-base --is-ancestor 4cc279b5ec6ae5dbef27ada922b7fcbc55d05a60 HEAD
> git merge-base --is-ancestor 32803c921052543bdce58764bc4d270884dce7e9 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T119-run-panel-2\brief.md; change-base=32803c921052543bdce58764bc4d270884dce7e9
...
Running unittests src\lib.rs (target\debug\deps\hbs_view_run-56c2292ee2dc4dbb.exe)
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.91s
Running unittests examples\run.rs (target\debug\examples\run-28cf78b858cb75f4.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.26s
...
[gate] START dependencies
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-d7cf59fb4ee44e5ba3dca7555c7794dd.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 11 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`, `gate exit 0 seconds 322.1`.
