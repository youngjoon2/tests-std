# T098 r2 리뷰
- task: T098-rowlink | round: 2 | reviewed_commit: b269ef0cbe60de1ccbb2c9dc0b4ea80957a6d5b8
- main_at_review: 937e097f74908dd841863adedfb2b9b08e73bb13 | merge_tree: 78dc785965c7ccfe5f02ccc7129689e3651ca1f9 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(11:47, START 보냄). r1은 `blocked`(빈 커밋)라 리뷰하지 않았다(BLOCKED 보냄). 지시서는 `brief-v2.md`다. 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 11:48:02에 여유 commit 11.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 937e097이다.
   - `merge --no-ff --no-edit b269ef0`(r1의 빈 커밋 `71fa5c8` 포함). 충돌은 없다. 시험 병합 커밋은 `f2f091b`, 트리는 `78dc7859`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Brief brief-v2.md`, `-Tree` review-2, `-ChangeBase 937e097`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 13개 승인
     - 통과한 시험 1196개
     - 11:48:05~11:57:08, 최소 여유 commit 7.8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
   - 새 시험은 모두 메모리 안의 바이트만 쓴다. 파일 IO와 프로세스가 없다. 두 번째 실행 맥락은 해당이 없다.
4. **바뀐 경로**: 13개(+1990/−22)
   - `hbs_doc`: `src\lookup.rs`, 새 `src\lookup\indexed.rs`, 새 `tests\indexed_lookup.rs`
   - `hbs_project`: `Cargo.toml`, `src\lib.rs`, 새 `src\rowlink.rs`·`src\rowlink\{inspection,results,tests}.rs`, 새 `fixtures\rowlink.rs`
   - 접점 1·2 문서(둘 다 더하기만: +50/−0, +120/−0. 접점 1은 새 12절 하나)
   - lock
5. **의존**
   - 매니페스트 변경은 `hbs_project`의 `sha2 = "=0.10.9"` 한 줄이다.
   - lock 변경은 `hbs_project`의 의존 목록에 `"sha2"` 한 줄이다. sha2 0.10.9는 이미 lock에 있던 패키지라, 새 패키지가 생기지 않았다.
   - `hbs_doc`은 외부 패키지를 더하지 않았다(gate R1 PASS). 색인은 std `HashMap`이다.

## `hbs_doc`(접점 1 더하기)

- **기존 행 찾기는 그대로다**
  - `Document::lookup`의 변경은 참조 읽기를 `read_reference`로 꺼낸 것뿐이다. 명령 읽기에 실패하면 먼저 거절되므로, `command.and_then(Result::ok)`는 예전의 `Some(Ok(command))`와 같은 뜻이다.
  - 기존 시험 파일은 바뀌지 않았다(새 파일 하나만 더함).
- **새 색인 `Document::lookup_index()` → `RowLookupIndex::lookup`**
  - 한 번 훑어 행을 둘로 나눈다. 하나는 (TC#, Sequence)가 둘 다 값인 슬롯이고, 슬롯 안의 명령은 ASCII 소문자 키로 둔다(예전의 `eq_ignore_ascii_case`와 같음). 다른 하나는 TC#만, Sequence만, 둘 다 아닌 부분 행의 목록이다.
  - 조회마다 슬롯을 찾고, 해당하는 미확정 목록 넷을 `Arc`로 나눠 준다. 결과 크기만큼 복사하지 않는다.
  - 기존과 같은 결과 꼴로 바꾸는 것은 `materialize()`(결과 크기 비용)다.
  - 준비와 조회가 입력 바이트에 선형이다. 지시서 결정 9를 충족한다.
- **같은 결과의 단정**: 속성 시험 `indexed_matches_original_for_small_structured_and_broken_inputs`(256개, 깨진 줄·열린 인용·틀린 헤더 포함)와 `indexed_matches_original_for_arbitrary_utf8`가 참조마다 `index.lookup(…).materialize()`와 `document.lookup(…)`이 같은지 본다.

## `hbs_project` 행 잇기(지시서의 결정)

- **결정 2: 그곳마다 길 하나**
  - `LinkRoute::choose`가 `Results`·`Inspect`의 판정 하나로 길을 정한다.
  - 행 찾기 색인은 행 찾기 길일 때만 만든다. 행마다 `Some(index)`이면 행 찾기, 아니면 P4다. 그래서 행마다 길이 바뀌지 않는다.
  - RESULT의 기대 헤더는 `ResultHeader::from_availability`이고, 같은 `at(Results)`에서 나온다.
- **결정 3: P4 길**
  - 해시는 보관한 바이트 전체의 SHA-256을 소문자 16진으로 쓴 것이다(`format!("{:x}", Sha256::digest(bytes))`). 받은 글자와 그대로 견준다.
  - 다음은 모두 각자의 이유가 있는 "잇지 못함"이고, 행 찾기로 내려가지 않는다: 해시 없음·다름·평가 안 함, 줄 번호 없음, 범위 밖, 데이터 행 아님, 원천 해석 실패.
  - 맞은 행에서는 결과의 TC#·Sequence·명령 원문을 원천 행의 원문과 글자로 견준다. 다른 칸과 원천에 없는 칸을 따로 둔다.
- **결정 4: 행 찾기 길**
  - 검사 위치는 `row_reference()`의 셋을 그대로 넘긴다. TC#나 Sequence가 없으면 `LocationMissing`이고, 검사 위치의 `line`은 쓰지 않는다.
  - 문자열 오류는 `TextDiagnostic`으로 잇지 않는다.
- **결정 6**: 지금 문서의 행은 그 바이트가 실행·검사 당시 바이트와 같을 때만 준다(`CurrentDocument::SameBytes`).
- **결정 8**: 근거에 P4 contracts, RESULT 근거, `ROW_LOOKUP_ASSUMPTIONS`, HC-123, HC-122·HC-177이 있다. Confirmed로 올리는 곳이 없다.

## 변이 시험

`cargo test -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다. D1·D2는 `-p hbs_doc -p hbs_project`, R1~R5는 `-p hbs_project --lib`다(`cpus=14,15`, 11:57:26~12:02:15. 시작 전 같은 확인을 다시 했다: 여유 commit 11.8 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스와 시험 폴더는 0개다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| D1 | 색인의 명령 키를 소문자로 바꾸지 않음 | 잡힘: `partial_identities_and_unreadable_names_merge_in_file_order`, `repeated_ambiguous_queries_share_candidates_without_materializing`, `capability_selects_one_route_and_header_per_place` |
| D2 | 색인이 Sequence만 값인 행을 미확정에 넣지 않음 | 잡힘: 위 첫 시험, 속성 시험 `indexed_matches_original_for_small_structured_and_broken_inputs` |
| R1 | RESULT의 P4 길에서도 색인을 만들어 행 찾기로 감 | 잡힘: `missing_and_failed_summary_causes_are_distinct_and_retained` 등 |
| R2 | 검사의 P4 길에서도 행 찾기로 감 | 잡힘: `inspection_p4_uses_source_line_and_reports_hash_and_line_absence` 등 |
| R3 | 해시가 달라도 같음으로 봄 | 잡힘: `mismatching_hash_blocks_every_row_without_lookup` 등 |
| R4 | 바이트가 달라도 지금 문서의 행을 줌 | 잡힘: `current_rows_use_snapshot_ids_only_when_every_byte_matches` |
| R5 | TC#·Sequence·명령의 어긋남을 두지 않음 | 잡힘: `p4_chooses_one_repeated_row_and_retains_identity_disagreement` 등 |

## 결함

없음.
