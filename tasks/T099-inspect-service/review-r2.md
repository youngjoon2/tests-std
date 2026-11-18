# T099 r2 리뷰
- task: T099-inspect-service | round: 2 | reviewed_commit: f323b245b41d4c26076f28691383c857db4a5cfa
- main_at_review: 6a9c9be2432f1bff9e13064300518f49e86ac57e | merge_tree: dbcb09520503db5a02451b436e6ab33ee226eb6a | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(13:01, START 보냄). r1은 `blocked`(빈 커밋)라 리뷰하지 않았다(BLOCKED 보냄). 지시서는 `brief-v2.md`다. 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 13:02:09에 여유 commit 9.9 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드는 1개였다(규칙의 한도 안).
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 6a9c9be다. 지시서의 기준 778cabd 뒤에 T079(`hbs_view_explorer`)와 `reviewer.md` 문서가 병합된 main이고, 이 작업과 경로가 겹치지 않는다.
   - `merge --no-ff --no-edit f323b24`(r1의 빈 커밋 `941eb29` 포함). 충돌은 없다. 시험 병합 커밋은 `5b71fbf`, 트리는 `dbcb0952`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Brief brief-v2.md`, `-Tree` review-2, `-ChangeBase 6a9c9be`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 17개 승인
     - 통과한 시험 1210개
     - 13:02:10~13:15:02, 최소 여유 commit 4.7 GiB(다른 빌드 하나와 겹친 동안)
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 시험이 대본 MCP peer를 띄우고 작업 폴더의 파일을 쓴다.

   | 맥락 | 권한 | `hbs_hilbench` + `hbs_project` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 395개 ok, 실패 0(13:22:12~13:24:06) |

5. **바뀐 경로**: 17개(+2048/−59)
   - `hbs_hilbench`: `src\session.rs`, `src\lib.rs`, 새 `src\inspect_availability_tests.rs`
   - `hbs_project`: 새 `src\inspection.rs`·`src\inspection\service.rs`, `src\run\{mod,authoring,backend}.rs`, 새 `src\run\inspection.rs`, `src\run\tests.rs`, 새 `src\run\tests\inspection_tests.rs`, `src\run_service.rs`, `src\lib.rs`, 새 `fixtures\inspection.rs`, 새 `tests\inspection_consumer.rs`
   - 접점 7 문서(+25/−0, 더하기만)와 접점 2 문서(+158/−0)
   - 매니페스트와 lock은 바뀌지 않았다.

## `hbs_hilbench`: 보내지 않는 사전 판정(접점 7 더하기)

- **규칙은 한 곳**: `Session::inspect`와 새 `Session::inspect_availability(&self, &Path)`는 둘 다 `inspection_request(&self, PathBuf)`를 부른다. 이 함수에 준비, 도구, 경로(`inspect_path::contained`·`spelling`), 인자(`wire::inspect_arguments`) 검사가 다 있다.
- **보내는 것은 `inspect`뿐**: `wire::feature_call`은 `inspect`에서만 부른다. 사전 판정은 `&self`라 세션 상태를 바꿀 수 없다.
- **기존 표면은 그대로**: `inspect`의 서명과 뜻이 같고, 기존 시험 파일은 바뀌지 않았다(새 시험 파일 하나만 더함).
- **시험**: `preflight_is_inert_before_and_after_prepare_and_shares_all_rejections`
  - 준비 전과 뒤에 사전 판정을 되풀이한다. 거절 갈래(빈 경로, 상대 경로, 폴더, 밖, 장치명, 끝 점)마다 `inspect`의 거절과 이유·작업 폴더·요청 경로·도구 목록·근거가 같은지 본다.
  - 그 뒤 PID, 종료 원인, 준비 상태가 그대로인지 본다. 마지막에 명시적 `inspect` 한 번만 `tools/call`로 나갔는지 센다.
- **규칙 3**: 새 줄에 hilbench wire 글자가 없다. 인자는 기존 `wire::inspect_arguments`가 만든다. `hbs_project`의 새 제품 줄에도 ASCII 글자열이 없다(한국어 표시 문구뿐).

## `hbs_project`: 검사 서비스(지시서의 결정)

- **결정 1: 세션**
  - `RunModel::request_inspection`은 실행 모델이 가진 그 세션(`self.backend.inspect`)으로 보낸다. 따로 connect하지 않는다. 연결이 없거나 끊겼으면 연결 상태 그대로 `Connection`이다.
  - 응답 future는 실행 모델의 빌림 밖에서, 검사 서비스의 백그라운드 작업이 기다린다. job 조작이 막히지 않고, 반대로 job 응답 대기가 검사 응답 게시를 막지 않는다(시험 `inspection_uses_one_session_and_job_finishes_while_inspect_waits`, `inspection_response_publishes_while_run_service_is_blocked_in_job_response`).
  - 다시 연결하면 이전 세션의 대기는 그 결과로 끝나고, 다시 보내지 않는다(`inspection_reconnect_finishes_old_pending_without_resending`).
- **결정 2·3: 대상과 저장**
  - 실행의 판정을 두 함수로 꺼내 실행과 검사가 함께 쓴다: `saved_document_bytes`(저장본 일치 → `UnsavedChanges`, 바깥 변경 → `ExternalChange`)와 `authoring_inputs`(UnsavedSource·NoPlan·Artifact·SourceChanged). 두 번째 판정이 없다.
  - 검사한 바이트는 요청할 때 새로 관찰한 디스크 바이트이고, 편집기 내용으로 만들지 않는다.
  - 검사는 저장하지 않는다. "저장 후 검사"는 호출자가 Save를 보내고 그 결과를 받은 뒤 `request`를 부르는 두 동작이다.
- **결정 5: 보관**
  - 문서마다 진행 중 하나와 마지막 결과 하나다. 진행 중이면 새 요청은 `InProgress`로 거절하고 줄을 세우지 않는다.
  - 응답 없음과 전송 종료는 `unknown()`("결과 불명")이고, 다시 보내지 않는다.
  - 결과는 `RevisionBound`이고, 낡음은 그 문서의 지금 stamp로 본다.
- **결정 7: P4**
  - `InspectionLocatorSupport::assess`는 지식의 실행 파일과 연결한 실행 파일이 다르면 `ExecutableMismatch`다. 그때와 지식이 없을 때는 판정 없음이고, T098의 행 찾기 길이다.

## 변이 시험

`cargo test -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다. I1은 `-p hbs_hilbench --lib`, 나머지는 `-p hbs_project`다(`cpus=14,15`, 13:15:27~13:20:53. 시작 전 같은 확인을 다시 했다: 여유 commit 11.3 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 남은 시험 폴더(`inspect-availability`의 2개)는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| I1 | 사전 판정이 늘 통과 | 잡힘: `preflight_is_inert_before_and_after_prepare_and_shares_all_rejections`, `missing_tool_preflight_preserves_list_and_never_sends_or_closes` |
| I2 | 같은 문서의 검사가 진행 중이어도 새 요청을 받음 | 잡힘: `consumer_preserves_original_order_links_and_studio_analysis_then_marks_stale` |
| I3 | 실행 파일이 달라도 P4를 씀 | 잡힘: `inspection_p4_is_bound_to_the_connected_executable_at_send_time` |
| I4 | 공유 저장본 판정이 저장하지 않은 편집을 통과시킴 | 잡힘: 실행 시험 둘(`unsaved_external_and_script_mismatch_send_no_start` 등)과 검사 시험 |
| I5 | 결과 불명을 보고하지 않음 | 잡힘: `consumer_keeps_all_outcome_kinds_truncation_unknown_and_no_retry`, `inspection_reconnect_finishes_old_pending_without_resending` |

## 결함

없음.
