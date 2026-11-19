# T124 r1 보고
- Instruction-Rev: 13
- task: T124-review-panel | round: 1 | status: done
- branch: task/T124-review-panel | commit: 05f93b867e92b136e5182e6d89b43d004f802242 | gate: PASS

## 변경 요약

새 `hbs_view_review`에 변경 검토 패널, 공개 생성·키 등록 함수, 가짜 자료 견본과 창 없는 시험을 추가했다. 검토 단위별 수락·거절은 화면 상태이며 명시적인 반영이 한 번의 문서 편집을 보낸다. 미확정 단위는 수락할 수 없고, 낡거나 닫힌 제안은 읽기만 할 수 있다.

변경은 새 패키지, 루트 members 한 줄, lock의 새 패키지 항목뿐이다. 실행 파일 조립과 대화 패널은 범위 밖으로 남겼다.

## 수용 기준별 근거

시험 이름은 새 패키지 안의 이름이다. 화면 문구 시험은 GPUI TestPlatform에서 해당 행을 보이게 한 다음 로컬 텍스트 Element의 실제 paint와 StyledText layout 문자열 및 양의 크기를 확인한다. 준비된 목록만 검사하지 않으며, 말줄임은 원문 접두사와 대조한다. 실제 데스크톱은 읽거나 조작하지 않았다.

| 기준 | 근거 |
|---|---|
| 1 경계 | gate 경로·의존 검사. 새 소스의 금지 모듈 문자열·디버그 서식 검색 0건. IO 유래 결과는 모델 문구 함수로 표시한다. |
| 2 목록 | `collection_outcomes_extras_and_cancelled_proposal_are_painted`: 불변·없어짐·UTF-8 오류의 16진수 발췌·크기 한도·제안 밖 파일/폴더·취소. `multiple_attachments_use_user_paths_and_keep_apply_result_at_the_right_proposal`: 두 사용자 경로와 제안별 결과. `failed_turn_and_uncollected_listing_are_painted_without_inventing_documents`: 실패와 미수집. `dropped_turn_count_and_newest_first_order_survive_service_notifications`: 완료 10턴 중 보관 8턴·잘림 2턴과 최근 순서. |
| 3 현재성 | `edit_reload_close_and_project_replacement_invalidate_without_timers`: 편집·재읽기·닫기·교체와 반영 비활성. `idle_clock_and_keys_outside_the_panel_do_not_change_marks_or_render`: 가짜 시각 120초 후 render 수 불변. |
| 4 단위 | `rendered_units_keep_model_numbers_slots_raw_reasons_and_block_buttons_and_keys`: 모델 단위·양쪽 슬롯·여러 슬롯 안내·BOM/주석의 슬롯 없음·이유 원문/깨진 표시·단추/키 차단·전체 수락 건너뜀·표시만으로 revision 불변. |
| 5 번호 | 위 단위 시험과 `unconfirmed_result_text_uses_exact_model_unit_mapping_and_stays_at_its_proposal`: 모델 문구 `구간 5 (검토 단위 4)`를 그대로 그리며, 구간과 단위의 대응이 모델과 같다. |
| 6 반영 | `two_units_submit_once_sorted_preserve_rejected_bytes_and_one_document_undo`: 단위 1·5 수락, 단위 3 거절, 구간 `[1, 2, 6]` 한 번 제출. 결과 전 재요청 차단·선택 밖 바이트 보존·Undo 한 번으로 원래 바이트·해당 제안의 결과/요청 단위/낡음 표시. 여러 첨부 시험도 결과 귀속을 검증한다. |
| 7 원문 | `raw_source_slices_keep_crlf_bom_quotes_whitespace_and_marker_locations`: 조각을 이어 원문 바이트와 같음, CRLF·BOM·공백·인용·미확정 구간의 위치 표기와 paint 확인. 기준 2·4·5·6 문구도 paint 경로를 확인한다. |
| 8 비용 | `ten_thousand_lines_virtualize_and_same_arc_is_prepared_once`: 1만 행·준비 행 2만 이상에서도 보이는 행만 구성(100 미만), 같은 제안 Arc의 모델 prepare 1회. |
| 9 키보드 | `tab_enter_space_reaches_navigation_marks_expand_apply_and_pages`: Tab·Enter·Space 탐색/선택/펼침/표시/반영/페이지. 단위 시험의 네 문맥 키와 유휴 시험의 패널 밖 키 무효. |
| 10 견본 | `all_menu_scenes_collect_without_processes_and_document_undo_restores_bytes`: 메뉴 9장면의 실제 ScriptBackend/Collect 수집, 낡음·닫힘, 문서 Undo. `test = true`이며 gate에서 컴파일·시험한다. |
| 11 시각 확인 | 사용자 확인 필요. README에 10분 점검표를 남겼다. 견본 창을 실행하지 않았다. |
| 12 보고 | 아래 배치·문구·관찰·조립 함수·검증 시간을 기록했다. 최종 gate 출력과 커밋을 포함한다. |

## 설계 결정과 이유

- 배치: 머리에 변경 제안과 도구 카드 diff의 구분, 번호 안내, 현재 단위, 조작 단추를 둔다. 아래 고정 높이 가상 목록 하나에 최근 완료 턴부터 문서·요약·현재성·검토 단위·제안 밖 관찰을 둔다. 단위를 펼치면 기준/대상 원문이 나온다.
- 번호: 단위 머리, 구간 머리, 미확정 위치, 요청한 단위 목록은 모델의 0부터 번호다. 머리에 `검토 단위·구간 번호는 0부터 · 물리 행은 1부터`를 표시한다. 모델 결과 문구를 재번호화하지 않는다.
- 현재성: Workspace의 프로젝트 교체, 현재 Project의 열린 문서 목록, 모든 열린 문서 엔터티를 관찰한다. Workspace만으로는 보이지 않는 문서의 닫힘 알림을 받지 못해 Project 직접 관찰을 더했다. 반영 직전에도 서비스에 재확인한다. 타이머·폴링은 없다.
- 자료 준비: 한 백그라운드 작업과 최신 대기 입력 하나를 유지한다. 같은 제안 Arc의 모델 prepare·원문 조각·문구는 캐시하고, 오래된 입력의 표시 결과는 게시하지 않는다. render는 준비된 문자열과 보이는 행만 쓴다.
- 반영: `(턴, 첨부)`에 표시·진행 중·결과·요청한 단위를 귀속한다. 수락한 단위의 changes를 정렬·중복 제거해 apply 한 번만 호출하고 반환 Task의 결과에 해당 ProposalReview를 전달한다. 출처 없는 last_apply는 사용하지 않는다. 패널 Undo는 없다.
- 원문: 80 Unicode scalar/LF/미확정 경계에서 원문을 정확히 나눈다. 별도 표기 열에 `[CR]`, `[LF]`, `[BOM]`, `[TAB]`, 공백 `·`, 바이트 범위와 `⚠ 미확정 표시 원문`을 둔다. 원문과 툴팁 자체를 다듬지 않는다.

문구 표(접점 2 §17.5, §23.1~3):

| 화면 | 출처 |
|---|---|
| 첨부 수집 결과·원시 발췌·제안 밖 목록/묶음 | `collection_text`; 발췌는 16진수. 원본 목록 수만 표시해 같은 관찰을 이중 집계하지 않는다. |
| 제안 밖 자료 안내 | `EXTRA_NOTICE`, `EXTRA_ORIGIN`; 미수집/실패에도 표시한다. |
| 슬롯·행·단위·미확정 요약과 이유 | `ReviewSummary.description`, `ReviewSlot.description`, `ReviewUnit.row_description/slot_notice/blocked_reason`, `MarkerText`. |
| 지금·낡음·닫힘 | `availability_description`. |
| 반영 결과 | `apply_result_description(result, Some(review))`; 해당 제안의 검토 자료를 전달한다. |
| 턴 실패·취소 | `TurnFailure::description`, 완료 턴의 `cancellation_confirmed`. |
| 문서 이름·변경 원문 | 첨부 stamp의 문서 ID로 찾은 사용자 경로, 닫혔으면 그 사실과 작업공간 이름. 구간 원문은 그대로. |

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T124-review-panel\brief.md`.

최종 시도 8: PASS, 종료 코드 0. 전체 성공 시험 수 합계 1,626개, 실패/무시 0개. 새 패널 12개 1.63초, 견본 1개 1.02초(9개 메뉴 장면 포함). 시험 묶음 출력 시간 합계 159.68초, gate 실제 경과 209.3026594초다. 앞선 시도 1·2의 전체 경과는 따로 계측하지 않았고, 시도 3~7의 경과는 아래 원출력에 있다.

새 패키지의 시험 결과 원출력:

```text
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.63s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s
```

최종 요약 원출력:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 26 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-b02fd7e5798d4688adde658162995cde.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 12 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
Elapsed seconds: 209.3026594
```

앞선 실패와 조치: 시도 1은 lock의 새 패키지 항목을 정식 metadata 생성으로 반영했다. 시도 2는 공개 Tooltip 재내보내기를 사용하고 행 높이를 지정해 import를 정리했다. 시도 3은 보이지 않는 문서의 닫힘도 받도록 Project 직접 관찰을 추가했다. 시도 4는 ScriptBackend가 범위 검증을 한다는 잘못된 시험 가정을 제거하고 명시적인 실패 주입으로 바꿨다. 시도 5는 시험 구성의 중복 unwrap을 고쳤다. 시도 6·7은 메모리 전용 장면에 Collect용 종료 assertion을 사용한 오류이며, 작업공간을 만들지 않은 사실과 정상 서비스 종료를 검사하도록 고쳤다. 제품의 오류를 숨기거나 ignore하지 않았다.

시도 1의 실패 출력:

```text
powershell : error: cannot update the lock file D:\hbstudio-wt\dev-b\Cargo.lock because --locked was passed to prevent 
this
위치 줄:5 문자:1
+ powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -B ...
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (error: cannot u...to prevent this:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
help: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.
[gate] FAIL [clippy]: cargo failed (exit 101)
```

시도 2의 실패 출력:

```text
error[E0603]: module `tooltip` is private
  --> crates\hbs_view_review\src\text.rs:8:28
   |
 8 | use hbs_ui::{UiAppearance, tooltip::Tooltip};
   |                            ^^^^^^^  ------- struct `Tooltip` is not publicly re-exported
   |                            |
   |                            private module
   |
note: the module `tooltip` is defined here
  --> crates\hbs_ui\src\lib.rs:21:1
   |
21 | mod tooltip;
   | ^^^^^^^^^^^

error: unused import: `px`
 --> crates\hbs_view_review\src\panel.rs:4:30
  |
4 |     Window, div, prelude::*, px,
  |                              ^^
  |
  = note: `-D unused-imports` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(unused_imports)]`

For more information about this error, try `rustc --explain E0603`.
error: could not compile `hbs_view_review` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

시도 3의 실패 출력:

```text
---- tests::edit_reload_close_and_project_replacement_invalidate_without_timers stdout ----

thread 'tests::edit_reload_close_and_project_replacement_invalidate_without_timers' (41484) panicked at crates\hbs_view_review\src\tests.rs:83:9:
text was not painted: 반영 불가: 문서가 닫힘
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::edit_reload_close_and_project_replacement_invalidate_without_timers

test result: FAILED. 7 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.25s

error: test failed, to rerun pass `-p hbs_view_review --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
Elapsed seconds: 487.6518552
```

시도 4의 실패 출력:

```text
---- tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents stdout ----

thread 'tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents' (21012) panicked at crates\hbs_view_review\src\tests.rs:87:9:
text was not painted: TC 99가 없습니다
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents

test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.69s

error: test failed, to rerun pass `-p hbs_view_review --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
Elapsed seconds: 149.8180166
```

시도 5의 실패 출력:

```text
error[E0599]: no method named `unwrap` found for unit type `()` in the current scope
   --> crates\hbs_view_review\src\additional_tests.rs:161:10
    |
157 |       let turn = scene
    |  ________________-
158 | |         .control
159 | |         .push(script::ScriptStep::Finish(fixture::RESPONSE.into()))
    | |          ---------------------------------------------------------- method `unwrap` is available on `std::resul
t::Result<(), futures::futures_channel::mpsc::TrySendError<hbs_project::conversation::script::ScriptStep>>`
160 | |         .unwrap()
161 | |         .unwrap();
    | |         -^^^^^^ method not found in `()`
    | |_________|
    |

For more information about this error, try `rustc --explain E0599`.
error: could not compile `hbs_view_review` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
Elapsed seconds: 7.8609558
```

시도 6의 실패 출력:

```text
---- tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents stdout ----

thread 'tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents' (11224) panicked at crates\hbs_view_review\src\..\..\hbs_project\fixtures\proposal_review.rs:101:9:
assertion failed: matches!(snapshot.close.as_ref().unwrap().workspace,
    agent::Step::Finished(Ok(())))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents

test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.79s

error: test failed, to rerun pass `-p hbs_view_review --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
Elapsed seconds: 140.4079626
```

시도 7의 실패 출력:

```text
---- tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents stdout ----

thread 'tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents' (11212) panicked at crates\hbs_view_review\src\..\..\hbs_project\fixtures\proposal_review.rs:101:9:
assertion failed: matches!(snapshot.close.as_ref().unwrap().workspace,
    agent::Step::Finished(Ok(())))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::additional::failed_turn_and_uncollected_listing_are_painted_without_inventing_documents

test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.60s

error: test failed, to rerun pass `-p hbs_view_review --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
Elapsed seconds: 165.0843831
```


## 접점

공유 접점 변경/제안은 없다. 조립은 `hbs_view_review::install_keymap(&mut App)`을 키트 입력 키맵보다 먼저 한 번 부르고, `create(Entity<Workspace>, Entity<ConversationService>, Entity<UiAppearance>, &mut Window, &mut App) -> Entity<ReviewPanel>`로 기존 창의 서비스를 주입한다. 생성자와 render는 키를 등록하지 않는다. 문맥은 `HbsReview`이며 앱 전역 바인딩을 추가하지 않는다.

README에 조립과 사용자 점검을 기록했다. 공유 fixture는 수정 없이 `hbs_project/fixtures/proposal_review.rs`를 한 번 포함한다. 견본은 별도 가짜 자료를 쓰며 시험 fixture를 제품 견본에 포함하지 않는다.

## 지시서와 다른 점, 남은 것

범위 변경은 없다. 실제 창 실행·화면 확인·데스크톱 입력은 하지 않았다. 높은 DPI, 좁은 하단 패널, 긴 줄 말줄임/툴팁 등 시각 점검은 사용자 확인 필요다. 실행 파일 등록·검토 열기 키·대화 요약 막대는 예정된 후속 작업이다.

공개 ScriptBackend는 선택 TC 범위 검증을 하지 않는다. 실패 턴 표시 시험만 로컬 래퍼의 Updates로 선언된 모델 오류를 주입하며, 이는 실제 에이전트의 범위 검증 근거가 아니다. 이 시험의 메모리 전용 Finish/오류는 작업공간을 만들지 않으므로, 종료 후 Stage::Ended와 작업공간 부재를 검증한다. Collect용 공유 Scene::close의 실제 정리 완료 조건을 적용하지 않는다. 견본에는 이 인공 오류 주입과 대본으로 만들 수 없는 장면을 넣지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 일반 의존 gpui·hbs_ui·hbs_project·hbs_doc, dev 의존 gpui test-support·gpui_platform·futures =0.3.34만 쓴다. 새 외부 패키지는 없다. 루트 members 한 줄과 Cargo.lock의 `hbs_view_review` 항목(12줄)만 추가했다.

로컬 텍스트 Element는 GPUI Element/StyledText API에 위임한다. 참조한 GPUI는 Zed 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`의 `crates/gpui/src/elements/text.rs`, Apache-2.0이다. 출처는 패키지 NOTICE.md에도 적었다. Zed 애플리케이션 UI 구현이나 자산을 가져오지 않았다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정은 없다. 견본의 제목·머리에 가짜 자료를 명시하고 실제 에이전트 연동 미검증을 표시한다. 변경 반영을 TC 유효성·hilbench 검사·HW 결과로 표시하지 않으며, 미확정 표시가 없다고 값이 검증됐다고 말하지 않는다.

## 매니저에게 요청

접점·의존성·수정 범위 확대 요청은 없다. 전체 리뷰와 README의 사용자 시각 점검이 필요하다. 조립 차수에서 공개 생성·키 등록 함수를 사용하면 된다.

## 사용자 지시

> [dev-b] T124 r1: D:\hbstudio-wt\coord\tasks\T124-review-panel\brief.md를 읽고 수행
