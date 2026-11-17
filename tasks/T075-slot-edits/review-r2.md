# T075 r2 리뷰
- task: T075-slot-edits | round: 2 | reviewed_commit: c29d767b08426d8cec12c2b63cf1e76a1a39228f
- main_at_review: dc082770e7e89074570cd29e8fac019c967c9309 | merge_tree: 5cc304e8359d191dd9ea1a670efd32c7aa9adc3c | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요(주요 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. r1은 막힘 보고(B1·B2)였고 리뷰하지 않았다. 이것이 이 작업의 첫 리뷰다. 최종 보고(`FINAL_COMMIT_PENDING`이 없어진 것)를 보고 스스로 시작했다(22:04, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(매니저 규칙 20:5x와 결정 기록 37)
   - 22:05:21에 여유 commit 11.7 GiB였다.
   - `review`·`review-3`의 빌드는 0개였다. 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 dc08277이다. fix-r2의 기준 93c8341 뒤에 T078이 병합된 main이다.
   - `switch --detach dc08277`, `merge --no-ff --no-edit c29d767`. 충돌은 없다. 시험 병합 커밋은 `4632135`, 트리는 `5cc304e8`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase dc08277`).
   - 리뷰어 실행 조건(매니저 21:12 승인)에 따라 같은 프로세스 안의 `cargo` 함수가 clippy·test의 `-j` 값만 2로 바꿨다. 실제 인자는 기록에 남겼다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 8개 승인
     - 통과한 시험 927개
     - 22:05:22~22:12:16, 최소 여유 commit 5.5 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 8개(+2060/−1)
   - `hbs_project`: `src\{lib,service,slots}.rs`, `src\service\slots.rs`, `src\service\tests.rs`, `src\service\tests\slot_commands.rs`, `fixtures\slot_edits.rs`
   - `docs\interfaces\hbs_project.md`
   - 매니페스트와 lock은 바뀌지 않았다. r1의 재현 시험 파일은 지웠다(보고서에 적혀 있다).

## 지시서와 fix-r2의 결정

- **결정 2: 화면은 원천을 모른다.** `SlotCommand`가 결정 1의 표를 덮는다. CSV로 옮기는 것은 `slots.rs::translate` 한 곳이다. 화면 쪽 공개 표면(`request_slot_preview`, `slot_preview`, `slot_preview_freshness`, `apply_slot_preview`)은 `hbs_doc::Edit`을 받지 않는다. `SlotPreview`의 edits는 crate 안에서만 보인다.
- **fix-r2 결정 1(B1)**: 슬롯 끝(`at_slot`의 End), 행 복제, 슬롯·TC 복제가 `RowPosition::After`다. 그룹 복제는 원래 마지막 행의 After 한 곳에 역순으로 `InsertRow`를 넣어 파일 순서를 지킨다. 미리보기가 만든 새 ID를 실제 편집의 좌표로 쓰지 않는다. TC의 떨어진 행은 `test_cases()`의 슬롯을 합쳐 줄 순서로 정렬한다.
- **결정 5: 번호와 줄바꿈**
  - 번호는 준 글자 그대로다. 행 넣기의 번호는 그 슬롯 첫 행의 글자다.
  - 줄바꿈은 자리의 앞 물리 줄 → 뒤 물리 줄 → 명령의 선택 순서다. 셋 다 없으면 `NewlineRequired`다. 단독 CR은 다른 후보로 바꾸지 않고 `InvalidSeparator`로 거절한다.
- **fix-r2 결정 2(B2)**: 영향은 `EditSession`의 전후 스냅샷에 대한 `compare_edits`를 그대로 쓴다. 다른 해석이나 승격이 없다. 시험이 Expect의 슬롯 이동을 `EvidenceRangeNotModeled`만 든 `Undetermined`로 단정한다.
- **결정 3·4: 미리보기와 반영**
  - 요청은 문서 Arc, 명령, 기준 stamp, 지식 세대를 묶는다. 계산은 백그라운드다.
  - 계산은 한 번에 하나이고, 기다리는 요청 하나는 대신할 수 있다. 앞 요청의 결과는 버린다(해제도 백그라운드).
  - 반영은 지금 미리보기의 ID·Ready·stamp와 세대를 보고, 기존 Worker 큐에 준비된 묶음의 Arc를 넣는다. Worker는 앞의 편집이 끝난 뒤 stamp를 다시 보고, `Editor::apply` 한 번(한 이력 단계)으로 반영한다. `Submitted`로 바꿔 두 번 반영하지 않는다.
  - `set_catalog`가 알림을 더 내서, 지식이 바뀌면 낡음이 관찰된다.
- **결정 6과 기준 8: 포그라운드**
  - `request_slot_preview`·`apply_slot_preview`·`slot_preview_freshness`·완료 게시에서 포그라운드가 하는 일은 Arc·ID 복사, 상태 교체, 큐 전송, 알림이다.
  - 번역, 문서 복사, 계획 두 번, 바뀐 셀 목록(모든 행 순회)은 `prepare` 안이고, `background_executor().spawn`에서 돈다.
  - 1만 행 미리보기는 766.462ms다(보고서, debug).
- **기준 10**: 접점 2 문서 14절에 명령·원천별 옮기기 표, 요청·대신하기, 내용과 영향, 반영·거절, 비용이 있다. 가정 금지에 지시서의 다섯과 둘을 더 적었다(Ready·Submitted가 반영 성공이 아니다, 미리보기 새 ID가 본 문서 ID가 아니다).
- **기준 11**: T061·T064의 공개 서명은 그대로다. `submit`은 내부 `enqueue`를 부른다. 전체 gate가 기존 시험을 포함한다.

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(22:14:47~22:16:51. 시작 전 같은 확인을 다시 했다: 여유 commit 11.3 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| S1 | 슬롯 끝을 마지막 행의 `Before`로(B1) | 잡힘: `every_slot_command_preserves_local_bytes_ids_and_one_history_step` |
| S3 | 줄바꿈을 뒤 줄 먼저 봄(결정 5) | 잡힘: 같은 시험 |
| S4 | 반영에서 freshness(stamp·세대) 검사를 뺌 | 잡힘: 시험 셋 |
| S5 | 반영에서 지금 미리보기 ID 검사를 뺌 | 잡힘: `latest_request_wins_and_catalog_generation_invalidates_without_retargeting` |
| S6 | Worker의 stamp 재검사를 뺌 | 잡힘: `queued_edit_rejects_preview_at_worker_stamp_check_without_touching_history` |
| **S7** | **계산 완료 때 결과의 ID가 지금 요청의 ID인지 보지 않음**(`service\slots.rs`의 `&& state.id == id`) | **살아남음(F1)** |
| S8 | 영향을 `compare_edits(&after, &after)`로 | 잡힘: 시험 셋 |
| S10 | 반영 뒤 `Submitted`로 바꾸지 않음 | 잡힘: `inserted_preview_ids_are_not_used_as_live_edit_coordinates_and_accept_is_once` |

## 결함

**F1 [주요] 대신된 요청의 늦은 결과가 지금 미리보기로 게시되지 않는다는 것을 시험이 보지 않는다.** 수용 기준 7("계산 중에 새 미리보기를 요청하면 앞의 결과가 지금 미리보기로 게시되지 않는다", "시험 실행기의 순서 제어로 재현한다")과 결정 3("마지막 요청이 이긴다").

- 실패 방식
  - `crates/hbs_project/src/service/slots.rs`의 완료 처리에서 `&& state.id == id`를 빼도(변이 S7) 모든 시험이 통과한다.
  - 그 상태에서는 다음이 일어난다. 같은 기준으로 A, 그다음 B를 요청하고, B가 계산 중일 때 A가 끝난다.
    - 지금 미리보기(ID는 B)의 상태가 A의 결과로 `Ready`가 된다. 화면은 B의 미리보기로 A의 바뀌는 셀과 영향을 보인다.
    - 그때 B의 ID로 반영하면 A의 편집이 제출된다. ID 검사, freshness(같은 stamp·세대), Worker의 stamp 재검사를 모두 통과한다.
  - B의 결과가 나중에 덮어쓰기 전까지 이 상태가 이어진다.
- 지금 시험이 잡지 못하는 이유
  - `latest_request_wins_and_catalog_generation_invalidates_without_retargeting`은 첫 계산 하나만 멈춘다(`pause_next`).
  - 풀어 준 뒤 `run_until_parked` 한 번에 앞 계산의 완료와 기다리던 요청의 계산이 모두 끝나므로, 최종 상태(마지막 요청의 결과)만 본다.
  - 앞 계산이 끝나고 마지막 요청이 아직 계산 중인 사이의 상태를 단정하는 시험이 없다.
- 지금 코드는 맞다.

## 관찰

1. **슬롯·TC 복제의 새 행**은 여섯 칸의 해석된 값으로 `InsertRow`를 만든다. 그래서 인용 철자가 원본과 다를 수 있다(14.1절에 "보장은 없다"고 적혀 있다). 원본 행은 그대로다.
   - 칸이 여섯이 아닌 행이나 legacy Timeout 헤더의 행은 의미 칸이 없어 `UnavailableColumn`으로 거절된다. 조용히 칸을 잃지 않는다.
   - legacy 헤더 파일에서는 슬롯 창 쓰기와 슬롯·TC 복제가 쓸 수 없는 명령이다. 화면이 이 거절 원인을 보여야 한다.
2. 두 번째 실행 맥락(권한 사용)은 메모리 규칙 때문에 돌리지 않았다. 새 시험은 T061의 기존 `Tree` helper로 파일을 만들고 연다. 새 파일 IO 코드는 없다.
3. 가짜 지식 시험의 명령 이름 `Wait`는 문서 03 §3의 예시 글자다. 분류는 가짜 지식 스냅샷이 주고, 이름으로 정하지 않는다.
