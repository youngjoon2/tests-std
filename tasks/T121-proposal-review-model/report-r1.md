# T121 r1 보고
- Instruction-Rev: 13
- task: T121-proposal-review-model | round: 1 | status: done
- branch: task/T121-proposal-review-model | commit: cef7f16e2b206332dcd74b026fd16140d613bc74 | gate: PASS

## 변경 요약

AI-2b가 사용할 모델 자료를 추가했다. 제안의 슬롯 연결 성분을 검토 단위로 준비하고, 수집·제안 밖 항목·반영·현재성의 문구를 제공한다. 프로세스 없는 ScriptBackend에 실제 작업공간 수집을 거치는 Collect 단계를 추가했다. 접점 문서에는 새 23절만 붙였다.

기준 커밋은 지시서의 b39fb308872f65cc5b106450ff63cba813e441ac이다. T120 브랜치를 수정하지 않고 별도의 지정 브랜치를 만들었다. 대화 서비스의 apply/proposal_availability, hbs_agent/hbs_doc, 기존 시험, 뷰, 매니페스트와 lock은 바꾸지 않았다.

## 수용 기준별 근거

| 기준 | 시험 또는 확인 |
|---|---|
| 1 경계 | gate paths, git diff. lib.rs는 pub mod 한 줄, 접점 문서는 기존 파일 끝의 새 23절뿐. 제품의 새 문구에 Debug 포맷 없음. 새 대본·시험은 프로세스 호출 없음 |
| 2 슬롯 단위 | public_fixture_builds_slot_components_sides_markers_and_summary: 한 슬롯의 두 구간, 두 슬롯에 걸친 구간, 번호 변경의 양쪽, BOM·비슬롯 구간, 이유 원문의 공백·인용과 깨진 표시, 각 구간의 유일 소속·파일 순서 |
| 2 연결의 전이성 | transitive_slot_bridges_merge_nonadjacent_changes_in_file_order: 뒤 구간이 앞의 서로 다른 두 구간을 연결하면 한 단위 |
| 2 비슬롯·3 행 수 | no_slot_changes_and_asymmetric_physical_line_counts: BOM, 머리, 주석·빈 행, 번호 미확정, 추가·삭제, 비대칭 두 변경의 구간별 max 합 |
| 2 반영·되돌리기 | selected_unit_applies_once_preserves_other_bytes_and_undo_restores_original: 표시 선택 전체 거절, 빈 선택 무변경, 단위의 두 구간만 반영, 나머지 바이트 보존, 낡음, undo 한 번으로 원문 복구 |
| 3 요약 | 공용 BASE/TARGET은 슬롯 7개·물리 행 9개·단위 7개·표시 2개. 단위별/전체 수를 손으로 정한 기대값과 비교 |
| 4 문구 | text/tests.rs 6개 시험. 미수집·전체/개별 준비 실패, 수집 실패, 읽기 실패, 원시 바이트, 제안 밖 네 종류·크기 부재·잘림·오류·앞선 실패, ApplyResult 바깥/안쪽 오류, 모든 ServiceError와 DiffApplyError, 편집 거절 13갈래, T118 Rejection 재사용, 현재성 3갈래 |
| 5 대본 | collection_script_produces_unchanged_missing_invalid_large_and_extras 및 공용 장면: 실제 파일을 수집하여 제안/무변경/Missing/UTF-8 아님/TooLarge/제안 밖 파일·폴더를 구성. 실제 파일 바이트와 제안 원문도 대조 |
| 5 턴 기준 | collection_resync_uses_each_turns_captured_revision_and_cleans_up: 두 번째 턴의 미저장 r1을 새 기준으로 사용하고 옛 첨부를 제거. 현재성 Current 및 명시적 close의 실제 정리 결과 확인 |
| 5 소비자 | tests/proposal_review.rs가 공개 hbs_project 표면과 #[path] 공용 fixture만 사용. 에이전트 peer·대역 프로세스·지식 서버 없음 |
| 6 비용 | ten_thousand_physical_lines_prepare_without_copying_source_per_unit: 1만 행/슬롯의 실제 제안 준비. Arc 동일성과 이유 원문 포인터도 별도 시험으로 확인. 그래프는 각 구간·행·표시를 상수 횟수 방문 |
| 7 기존 | 전체 gate에서 기존 hbs_project 대화·agent_launch·표시 시험, hbs_agent, hbs_view_conversation 포함 |
| 8 문서·보고 | 접점 23.1~23.4와 이 보고서. 허용된 8개 경로만 커밋했고 최종 작업 트리는 깨끗하다. |

## 설계 결정과 이유

슬롯과 변경 구간의 양방향 그래프를 순회한다. 번호 변경의 전후 슬롯과 멀리 떨어진 같은 SlotKey가 전이적으로 연결되어도 정확히 한 단위다. 구간 순서의 마지막 한 번 순회로 단위의 오름차순 구간 목록을 만들기 때문에 정렬이나 단위별 전체 재탐색이 없다. 해시 조회의 기대 시간 기준으로 구간·양쪽 행·표시·출력 크기에 선형이다.

제안 원문은 같은 Arc를 공유한다. 미확정 이유는 제안이 보관한 span을 통해 빌려 주므로 공백·인용을 바꾸지 않고 중첩 이유를 거듭 복사하지 않는다. 표시는 값 확정의 증거가 아니며, 표시가 없는 단위도 TC 유효성이나 실행 가능성을 보장하지 않는다.

요약 슬롯 수는 변경된 양쪽의 서로 다른 SlotKey 합집합이다. 추가는 대상 물리 행 수, 삭제는 기준 물리 행 수, 변경은 각 구간의 max(기준, 대상) 합이다. 전체 행 수는 세 수의 합이고 BOM은 0행이다. CSV 레코드나 양쪽 RowId를 대응시켜 세지 않는다.

대본은 기존 해석·열기·이벤트 처리 경로를 재사용한다. Collect에서만 실제 가짜 작업공간을 만들며 다음 턴은 resync한다. 실제 collect의 결과를 게시하고, Close/대본 채널 종료에서 기존 소유 표시 검사 cleanup의 결과를 남긴다. 기존 Event/Finish/Disconnect만 쓸 때 collection=None과 파일 없는 동작은 그대로다.

## gate 출력

명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T121-proposal-review-model\brief.md
```

전체 gate는 한 번 실행해 PASS, 종료 코드 0, 482.3637122초였다. 로그의 완료 요약 149개를 합하면 1,595 passed / 0 failed / 0 ignored이며 시험 실행 시간의 합은 126.77초다(개별 실행 요약의 합계이며 전체 wall time과 다름). 새 시험은 13개: 소비자 계약 시험 7개는 0.26초, 문구 단위 시험 6개는 hbs_project 유닛 275개/6.81초에 포함된다. 문구 시험의 개별 시간은 별도로 측정하지 않았다. 1만 행 준비 시험은 소비자 7개에 포함되어 통과했다.

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-b983c498535e466898e80c8c733f3e68.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실패한 gate 실행 없음. 상세 로그는 자기 worktree의 target/t121-r1/gate-1.log에 두었으며 커밋하지 않았다. gate에서 검사한 index 내용으로 커밋했고 이후 제품·시험·문서 파일을 바꾸지 않았다.

## 접점

접점 2의 새 23절이다. AI-2b는 아래를 소비한다.

- prepare / ProposalReview::new → units / summary / unit_for_change / marker. ReviewUnit.changes를 선택하여 기존 ConversationService::apply에 한 번 전달한다.
- document_result_text / collection_text / extra_entry_text / extra_listing_text / extra_group_text.
- apply_result_description / service_error_description / proposal_error_description / availability_description.
- 공용 fixtures/proposal_review.rs의 Scene, HEADER, BASE, TARGET, RESPONSE. 뷰 시험은 #[path]로 읽고, 제품 견본은 공개 ScriptBackend와 ScriptStep::Collect/ScriptEdit를 직접 조립한다.

문구·근거 표는 접점 23.3절이다. 첨부 여섯 갈래와 제안 밖 항목은 hbs_agent 4·5·11.4절, 미확정은 12.3~12.5절, 부분 반영·낡음은 6절 및 hbs_project 17.5절, 비교 거절은 hbs_doc 8.3절이다. Rejection·WorkspaceError·ResyncError 설명은 T118을 그대로 재사용한다. 반영됨 문구에는 검사 통과·PASS·완료 표현을 넣지 않았다.

## 지시서와 다른 점, 남은 것

허용한 대본 작업만으로는 루트나 소유 표시를 손상하지 않으므로 수집 전체 실패 장면을 추가하지 않았다(결정 4의 보고 허용 항목). 문구는 오류 값을 직접 구성해 시험했다. 링크·기타 제안 밖 항목, 목록 오류·잘림·앞선 준비 실패, 읽기 실패도 문구 시험에서 직접 구성한다. 실제 링크나 사용자 파일을 만들지 않는다.

UI 패널·요약 막대·앱 등록·키는 지시서대로 후속 작업이다. 이번 모델 작업에서 창 실행·화면 읽기·데스크톱 입력·실제 에이전트 실행은 없었다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

변경 없음. 승인된 기존 의존만 사용했다. 외부 코드를 가져오지 않았다. 알고리즘·문구·fixture·시험은 이번 작업에서 작성했다.

## "연동 미검증"으로 둔 가정

HC-149의 슬롯 키 의미를 기존 hbs_doc 자료 그대로 사용한다. 새 hilbench 가정이나 assumed-contract 변경 제안은 없다. 대본은 대역이며 실제 AI 왕복·격리·권한 정책·미확정 약속 준수·hilbench 검사·HW 결과의 증거가 아니다.

## 매니저에게 요청

추가 경로·의존성·기존 접점 변경 요청 없음. 새 23절을 리뷰한 뒤 AI-2b가 소비할 수 있다.

## 사용자 지시

> [dev-a] T121 r1: D:\hbstudio-wt\coord\tasks\T121-proposal-review-model\brief.md를 읽고 수행
