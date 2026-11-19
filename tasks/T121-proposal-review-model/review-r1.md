# T121 r1 리뷰
- task: T121-proposal-review-model | round: 1 | reviewed_commit: cef7f16e2b206332dcd74b026fd16140d613bc74
- main_at_review: 11166defd39655e2abd5baa16b76ad65aa90c97e | merge_tree: 65616b7659cd9b72d17aa3510c831601e6960008
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief.md`). 지시서 초안은 reviewer-hbstudio-1이 썼다.

지시서의 기준은 b39fb30이다. 그 뒤 main에 T120·T119가 병합되었고, 시험 병합은 매니저의 요청대로 11166de 위에서 했다. 충돌은 없었다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 45.4 GiB, 다른 cargo 빌드 없음 |
| 1~2 | main = 11166defd39655e2abd5baa16b76ad65aa90c97e. 보고된 커밋의 부모는 지시서의 기준 b39fb30이다. 브랜치 `task/T121-proposal-review-model`이 cef7f16을 가리킨다 |
| 3 | `git merge --no-ff --no-edit cef7f16` 충돌 없음 |
| 4 | merge_tree 65616b7659cd9b72d17aa3510c831601e6960008 |
| 5 | main의 gate 사본. `hbstudio env OK`, 통과(336초). 시험 결과 묶음 149개, 통과 1,613, 실패 0. `hbs_project` 단위 275(문구 시험 6 포함), `proposal_review` 7, 기존 `conversation` 12·`conversation_display` 12가 통과했다. PowerShell 도구에서 직접 돌렸다 |
| 6 | `git diff 11166de...cef7f16`를 처음부터 끝까지 읽었다. 바뀐 경로 8개: `src/lib.rs`(`pub mod proposal_review;` 한 줄), `src/proposal_review.rs`(새), `src/proposal_review/text.rs`(새), `src/proposal_review/text/tests.rs`(새), `src/conversation/script.rs`(더하기), `fixtures/proposal_review.rs`(새), `tests/proposal_review.rs`(새), `docs/interfaces/hbs_project.md`(파일 끝 23절만). 모두 수정 가능 경로 안이다. 매니페스트·lock 변경 없음. T118의 경로(`conversation\types.rs`·`mod.rs`·`text.rs`, `tests\conversation_display.rs`)는 diff에 없다 |
| 7 | 변이 열여섯(아래) |

- grep(수용 기준 1): 새 모듈(`proposal_review.rs`, `proposal_review/`)과 `script.rs`에 `{:?}`·`:?}`가 없다. 프로세스 호출(`Command::new`, `std::process`)이 없다. 원래 `ApplyError`·`ServiceError`·`Rejection`의 Display는 diff에 없다.
- 파일 IO: 새 대본 단계는 대본 backend의 가짜 자리(`local_app_data` 아래 FAKE 자리) 안에서만 만들고 쓰고 지운다. 그래서 그 패키지의 대화 시험을 백업 권한 맥락에서 따로 돌리지는 않았다. 판정은 PowerShell 도구에서 직접 돌린 gate다.

### 구현을 읽기 전에 정한 기대값(지시서, `hbs_doc` 8.2절, `hbs_agent` 11.4·12.3~12.5절, 접점 2 17.5·17.8절, ux.md 8.1절, HC-149에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 한 구간의 슬롯 | 기준 쪽·대상 쪽 `lines`의 SlotKey 합집합. 번호 바꾸기는 둘 다, 어느 쪽인지 남김 | 결정 2 |
| 단위 | 슬롯을 함께 가진 구간들의 이어진 묶음. 두 슬롯에 걸친 구간 → 한 단위, 떨어진 같은 SlotKey → 한 단위(HC-149), 슬롯 없는 줄만의 구간 → 구간마다 따로 "슬롯 없음" | 결정 2, `hbs_doc` 8.2절 |
| 나눔 | 모든 구간이 정확히 한 단위, 단위는 첫 구간의 파일 차례 | 결정 2 |
| 단위마다 | 슬롯 목록(쪽), 오름차순 구간 번호, 추가·삭제·변경 행 수, 미확정 표시(대상 물리 행, 이유 원문 그대로 또는 깨짐), 표시가 있으면 "반영 불가: 미확정값…" | 결정 2 |
| 요약 | 슬롯 수, 행 수(정의는 접점 문서), 단위 수, 표시 수. "변경 제안: 슬롯 N개, 행 M개" | 결정 2, ux.md 8.1절 |
| 같은 행으로 잇지 않음 | 양쪽 RowId를 같은 논리 행으로, 떨어진 같은 SlotKey의 행을 같은 행으로 보지 않음 | 결정 2, `hbs_doc` 8.2절 |
| 비용 | 구간·행·표시 수에 선형, 원문을 단위마다 복사하지 않음, 파일 IO 없음 | 결정 2 |
| 문구 | 첨부 결과 여섯(UTF-8 아님은 크기와 원시 바이트, 없어짐은 "문서 전체 삭제 제안이 아님", 한도는 크기·한도, 읽지 못함은 T118 설명), 수집하지 않음·수집 전체 실패, 제안 밖 항목(경로·종류 넷·크기 또는 없음·잘림·오류·앞선 준비 실패와 두 고정 안내), 반영 결과 전부(반영됨은 되돌리기 한 번 안내이고 검사·PASS가 아님), 지금 쓸 수 있는지 셋. Debug 글자 없음, 원래 Display 그대로 | 결정 3 |
| 대본 | 제품 코드. 실제 작업공간 준비 → 대본의 바꾸기 → 실제 `collect`. 제안을 지어내지 않음. 기존 단계는 그대로(collection None) | 결정 4 |
| 한 단위 반영 | 그 단위의 구간만 반영되고 나머지 바이트 그대로, 되돌리기 한 번으로 원래 바이트 | 기준 2 |

구현과 시험은 위와 맞는다. 다른 점은 "결함"에 적는다.

### 읽은 것

- **검토 단위**(`ProposalReview::new`).
  - 구간마다 기준·대상 쪽 `lines`의 슬롯을 모아 슬롯 노드(쪽 표시 둘)와 구간→슬롯 간선을 만든다. 구간을 0부터 차례로 돌며, 아직 단위가 없으면 새 단위를 열고 슬롯을 거쳐 이어진 구간을 모두 그 단위에 넣는다(연결 성분).
  - 그래서 단위의 차례는 첫 구간의 차례이고, 슬롯 없는 구간은 혼자 단위가 된다. 구간 목록은 한 번의 차례 순회로 오름차순이 된다. 정렬이 없다.
  - 행 수: 추가는 대상 물리 행, 삭제는 기준 물리 행, 변경은 구간마다 max(기준, 대상)이다. BOM 구간은 0행이다. 기준·대상 행 수도 따로 센다.
  - 슬롯은 처음 본 차례로 그 단위에 들어가고 `in_base`·`in_target`과 "기준·대상 · TC n / Sequence m" 같은 설명을 가진다.
  - 미확정 표시는 `change_index`의 단위로 간다. `marker(i)`는 대상 줄 번호와 이유를 제안이 보관한 원문에서 빌려 준다(`&str`, 복사 없음). 깨진 표시는 이유 None과 "깨진 미확정 표시"다.
  - `blocked_reason()`은 표시가 있을 때만 `UNCONFIRMED`이고, 주석에 "표시 없음은 값 확정의 증거가 아니다"를 적었다. 제안은 같은 Arc로 보관한다.
- **문구**(`text.rs`).
  - `document_result_text`: 여섯 갈래. UTF-8 아님은 크기와 `raw_excerpt: Some(Vec<u8>)`(글자로 바꾸지 않음), 읽지 못함은 T118의 `workspace_error_description`.
  - `collection_text`: 수집 없음이면 프롬프트를 보냈는지에 따라 "수집하지 않음" 또는 "수집하지 않음: 준비 실패로 프롬프트를 보내지 않음"과 준비·resync 오류 설명. 기존 대본처럼 프롬프트가 있고 수집이 없는 경우를 준비 실패로 돌리지 않는다. 수집 전체 실패, 첨부별 결과, 제안 밖 목록·묶음.
  - 제안 밖 항목: 경로, 종류 넷, 크기 또는 "크기 없음", 그리고 늘 `EXTRA_NOTICE`·`EXTRA_ORIGIN`. 잘림·목록 오류·그 자리의 앞선 준비 실패(T118의 `resync_error_description`).
  - `apply_result_description`: 요청 거절은 `Rejection`의 Display 그대로, 반영됨은 "반영됨: 이번 반영은 되돌리기 한 번으로 돌아갑니다", 바뀐 것 없는 반영, 서비스 오류 일곱 갈래(낡음은 기준·지금 revision과 문서·편집기·원천 revision의 차이), 편집 엔진 거절 열셋과 미확정 이유 스물넷, 비교 반영 거절 넷, 미확정 거절은 거절된 구간과 그 단위 번호.
  - `availability_description`: 셋.
  - 원래 Display를 바꾸지 않았고 `match`에 와일드카드가 하나 있다(편집 결과가 아닌 `OperationResult`. 관찰 2).
- **대본**(`script.rs`).
  - `ScriptStep::Collect { response, edits }`와 `ScriptEdit` 다섯(첨부 쓰기·지우기·크기 바꾸기, 제안 밖 파일·폴더)을 더했다. 기존 Event·Finish·Disconnect의 처리는 그대로다.
  - Collect는 지금 진행 중인 턴에만 적용된다. 처음이면 대본 자리를 배타적으로 만들고(`create_dir`) `hbs_agent::Workspace::prepare`, 뒤 턴은 `resync`한 뒤, 준비가 모두 성공했을 때만 바꾸기를 하고 실제 `collect`로 `TurnReport`를 끝낸다.
  - 제안 밖 이름은 한 경로 성분만 받고, 소유 표시 이름·첨부 이름·Windows 장치 이름·금지 글자를 거절한다. 파일은 `create_new`다.
  - 닫을 때 자리를 만들었으면 `Workspace::cleanup`의 실제 결과를 `close.workspace`에 넣는다(전에는 늘 NotNeeded).
- **fixture**: `fixtures/proposal_review.rs`는 `conversation.rs`를 `#[path]`로 넣고 `Scene`(대본 대화를 열고 문서를 붙여 턴을 보냄), `BASE`·`TARGET`(BOM, 두 구간의 (1,1), 두 슬롯에 걸친 구간, 1/4 → 1/5 번호 바꾸기, 공백·인용이 든 미확정 표시와 깨진 표시, 주석·빈 행 구간)을 준다. 공개 표면만 쓴다.
- **문서**: 23.1~23.4절이 단위 규칙과 표면, 요약 수의 정의와 비용, 문구 표와 근거 절, 대본의 제안 단계와 fixture, 가정하면 안 되는 것을 담는다.

### 변이 (시험 병합 트리에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_project --lib --test proposal_review --no-fail-fast`를 돌린 뒤 되돌렸다)

변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37).

| # | 변이 | 결과 |
|---|---|---|
| V1 | 대상 쪽 슬롯을 보지 않는다 (번호 바꾸기의 뒤 슬롯이 빠짐, 결정 2) | 잡힘: `public_fixture_builds_slot_components_sides_markers_and_summary` |
| V2 | 떨어진 같은 SlotKey를 구간마다 다른 슬롯으로 (HC-149) | 잡힘: 셋(`public_fixture_…`, `transitive_slot_bridges_…`, `selected_unit_applies_once_…`) |
| V3 | 미확정 표시가 있어도 단위를 막지 않는다 (결정 2) | 잡힘: `public_fixture_…` |
| V4 | 미확정 이유 원문을 trim (결정 2) | 잡힘: `public_fixture_…` |
| V5 | 변경 행 수를 기준+대상으로 (결정 2, 기준 3) | 잡힘: 셋 |
| V6 | UTF-8 아님의 원시 바이트를 버린다 (결정 3) | 잡힘: 둘(문구 단위 시험, 대본 시험) |
| V7 | 없어짐에서 "문서 전체 삭제 제안이 아님"을 뺀다 (결정 3) | 잡힘: `collection_script_produces_unchanged_missing_invalid_large_and_extras` |
| V8 | 반영됨을 "반영 완료"로 (결정 3, 기준 4) | 잡힘: 둘 |
| V9 | 요청 거절을 `Rejection`의 Display가 아닌 고정 글로 (기준 4) | 잡힘: `request_rejections_reuse_t118_and_all_availability_values_have_text` |
| V10 | 제안 밖 항목에서 "에이전트가 만들었다고 단정하지 않음"을 뺀다 (결정 3, 11.4절) | 잡힘: 둘 |
| V11 | 프롬프트를 보낸 수집 없음도 준비 실패로 (결정 3) | 잡힘: `collection_absence_failure_and_unreadable_keep_original_causes` |
| V12 | 미확정 거절에서 구간의 단위를 잃는다 (결정 3) | 잡힘: `selected_unit_applies_once_…` |
| V13 | 대본이 닫을 때 작업공간 정리 결과를 넣지 않는다(늘 NotNeeded) (결정 4, 17.2절) | 잡힘: 일곱(fixture의 닫기 단정) |
| V14 | 대본의 제안 밖 묶음에 앞선 준비 실패를 넣지 않는다 | 살아남음. 관찰 1 |
| V15 | 제안 밖 이름 검사에서 소유 표시 이름을 뺀다 | 살아남음. 관찰 2 |
| V16 | 지금 쓸 수 있는지의 낡음을 "현재" 문구로 (결정 3) | 잡힘: `request_rejections_reuse_t118_…` |

모두 컴파일되었고 잡힌 것은 시험의 단정에서 실패했다. 살아남은 변이의 실행이 변이 밖의 시험 282개(단위 275, `proposal_review` 7) 통과를 함께 보였다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 바뀐 경로 8개, 매니페스트·lock·T118 경로 그대로, grep(Debug·프로세스 없음). gate paths 통과 |
| 2 검토 단위 | 확인됨 | `public_fixture_builds_slot_components_sides_markers_and_summary`(한 슬롯의 두 구간, 두 슬롯에 걸친 구간, 1/4 → 1/5 번호 바꾸기의 두 슬롯과 쪽, 떨어진 같은 SlotKey, BOM 구간과 주석·빈 행 구간의 "슬롯 없음", 미확정 표시의 대상 줄 11과 공백·인용 그대로의 이유·원문 포인터 동일, 깨진 표시, 모든 구간의 유일 소속과 파일 차례), `transitive_slot_bridges_merge_nonadjacent_changes_in_file_order`, `no_slot_changes_and_asymmetric_physical_line_counts`(BOM, 머리, 주석·빈 행, 번호 미확정, 추가·삭제), `selected_unit_applies_once_preserves_other_bytes_and_undo_restores_original`(표시가 든 선택의 전체 거절, 단위 하나의 두 구간만 반영, 나머지 바이트 그대로, 낡음, 되돌리기 한 번으로 원래 바이트). V1~V4 |
| 3 요약 수 | 확인됨 | 슬롯 7·행 9·단위 7·표시 2와 요약 글을 손으로 정한 값으로 단정. 정의는 23.2절. V5 |
| 4 사람 문구 | 확인됨 | `text/tests.rs` 6개(첨부 여섯과 원시 바이트, 수집하지 않음·준비 실패·수집 전체 실패·읽기 실패, 제안 밖 네 종류·크기 없음·잘림·목록 오류·앞선 준비 실패, 반영 결과와 서비스 오류·비교 반영 거절·편집 엔진 거절 열셋, PASS·완료·검사 통과·유효가 없음, `Rejection` 재사용, 지금 쓸 수 있는지 셋). 숫자·revision 원래 값. V6~V12·V16 |
| 5 대본 | 확인됨 | `collection_script_produces_unchanged_missing_invalid_large_and_extras`(바뀌지 않음, 없어짐, UTF-8 아님, 크기 한도 초과, 제안 밖 파일·폴더. 모두 실제 수집), 제안 장면 뒤 `proposal_availability` Current, `collection_resync_uses_each_turns_captured_revision_and_cleans_up`(둘째 턴의 미저장 r1이 기준, 옛 첨부 정리), 닫을 때 작업공간 실제 정리와 자리 삭제(fixture). 기존 대화 시험(`conversation` 12, `conversation_display` 12, `hbs_view_conversation`)이 그대로 통과. 소비자 시험은 공개 표면과 `#[path]` fixture만 쓴다. 수집 전체 실패 장면은 대본으로 만들지 못한다고 보고했다(결정 4가 허용). V13 |
| 6 비용 | 확인됨 | `ten_thousand_physical_lines_prepare_without_copying_source_per_unit`(1만 행·1만 슬롯 준비, 같은 Arc). 연결 성분 순회는 구간·행·표시를 상수 번 방문하고 정렬·원문 복사가 없다(읽기) |
| 7 기존 | 확인됨 | 지시서의 기존 시험 파일이 diff에 없고 gate에서 통과. `apply`·`proposal_availability`는 diff에 없다 |
| 8 문서와 보고 | 확인됨 | 23절이 결정 2~4를 담는다. 보고서에 표면, 요약 수 정의, 문구 표와 근거, 대본의 제안 단계와 만들지 못한 장면, AI-2b가 쓸 곳, 시험 수·시간, gate 시간이 있다 |

## 결함

없음(차단·주요·경미 0건).

## 이전 결함의 상태

첫 회차라 없음.

## 지시서의 문제

없음.

관찰(결함 아님)
1. 변이 V14(대본의 제안 밖 묶음에 앞선 준비 실패를 넣지 않음)가 살아남는다. 대본의 `ExtraGroup.preparation_failure` 채우기는 지시서가 요구한 장면(결정 4)에 들지 않는 덤이고 시험이 없다. 그 문구 자체("이 자리의 앞선 준비 실패")는 크레이트 안 시험이 값을 직접 만들어 확인한다. AI-2b가 이 대본으로 그 장면을 만들려 하면 지금은 시험되지 않은 길이다.
2. 변이 V15(제안 밖 이름 검사에서 소유 표시 이름 빼기)가 살아남는다. 소유 표시는 준비 때 이미 있으므로, 그 이름의 제안 밖 파일(`create_new`)이나 폴더(`create_dir`)는 어차피 "이미 있음"으로 실패한다. 오류의 갈래만 `InvalidName`에서 IO 오류로 바뀐다. 두 번째 방어선이다.
3. 미확정 거절 문구의 구간·단위 번호는 0부터다("구간 5 (검토 단위 4)"). 23.3절과 함수 주석에 적었다. AI-2b가 단위를 1부터 보이면 이 문구의 번호와 화면의 번호가 어긋난다. AI-2b 지시서가 화면의 번호 매김을 정할 때 함께 볼 일이다.
4. `apply_result_description`에 와일드카드가 하나 있다: 편집 결과가 아닌 `OperationResult`는 "반영 결과 확인 불가: 문서 편집 결과가 아닌 응답"이다. 반영 길은 편집 결과만 돌려주므로 닿지 않는 갈래이고, 성공처럼 보이지 않는 글이다.
5. 대본의 Collect는 그 대본이 받은 진행 중 턴에만 적용되고, 맞는 턴이 없으면 아무 일도 하지 않는다. 대본을 잘못 쓴 시험은 아무 결과 없이 기다리게 된다. fixture의 `Scene::collect`는 턴이 끝났음을 단정해 이를 드러낸다.
6. 요약의 슬롯 수는 바뀐 양쪽의 서로 다른 SlotKey 합집합이라, 번호를 바꾼 슬롯은 둘로 센다(기준 1/4와 대상 1/5). 행 수는 물리 행이고 변경은 구간마다 max(기준, 대상)다. 둘 다 23.2절에 정의로 적었다(결정 2가 정의를 개발자에게 맡겼다).

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 에이전트(Claude·Codex·Copilot)가 만든 제안과 미확정 표시 | 대본 backend와 실제 작업공간 수집만 썼다. 실제 연동은 미검증이다(17.6절) |
| 수집 전체 실패 장면 | 대본으로 만들 수 없다고 보고했다. 문구는 크레이트 안 시험이 오류 값을 직접 만들어 확인한다 |
| 화면에서의 표시 | 이 작업에 화면이 없다(AI-2b) |
| 성능 목표 | 재지 않았다. 1만 행 제안의 준비가 시험에서 도는 것만 봤다 |

## gate 출력

시험 병합 트리(main 11166de 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t121-r1-gate.log`다. 머리, 이 작업의 시험과 기존 대화 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor b39fb308872f65cc5b106450ff63cba813e441ac HEAD
> git merge-base --is-ancestor 11166defd39655e2abd5baa16b76ad65aa90c97e HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T121-proposal-review-model\brief.md; change-base=11166defd39655e2abd5baa16b76ad65aa90c97e
...
Running unittests src\lib.rs (target\debug\deps\hbs_project-9495915fbec56280.exe)
test result: ok. 275 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.52s
Running tests\proposal_review.rs (target\debug\deps\proposal_review-27236964dffac727.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
Running tests\conversation.rs (target\debug\deps\conversation-04bf89163631f336.exe)
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.29s
Running tests\conversation_display.rs (target\debug\deps\conversation_display-9dbd9fc596e0ab9a.exe)
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
...
[gate] START dependencies
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-39d4ec49bbaa4bcc827e8ea642006554.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`, `gate exit 0 seconds 336.1`.