# T092 r1 리뷰
- task: T092-result-read | round: 1 | reviewed_commit: 5989bd76fd42117966c12dbb3103bacabf5729b8
- main_at_review: 90952884b0b3af4f9058135c329f023d6d3bdcb5 | merge_tree: ba3520172e95851558a1caa2e5d92aec7769a1d2 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(07:04, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 07:05:17에 여유 commit 11.1 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 9095288이다. 지시서의 기준이다(T091과 HC-235 문서 포함).
   - `merge --no-ff --no-edit 5989bd7`. 충돌은 없다. 시험 병합 커밋은 `441717d`, 트리는 `ba352017`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 9095288`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 22개 승인
     - 통과한 시험 1137개
     - 07:05:21~07:12:22, 최소 여유 commit 7.3 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
   - 두 패키지 모두 순수 해석이고, 시험은 `include_bytes!`와 시험 코드의 바이트만 써서 파일 IO가 없다. 두 번째 실행 맥락은 해당이 없다.
4. **바뀐 경로**: 22개(+1393/−110)
   - `hbs_doc`: `src\{csv,lib}.rs`, 새 `tests\csv_text.rs`
   - `hbs_hilbench`: `src\{result,wire,lib}.rs`, 새 `tests\result_read.rs`, `fixtures\result-*.csv`와 README, `Cargo.toml`
   - 접점 1·7 문서, lock
   - 매니페스트 변경은 `hbs_hilbench`의 `hbs_doc.workspace = true` 한 줄과 그 lock 연결뿐이다(승인된 의존).

## 지시서의 결정

- **결정 2: CSV는 하나**
  - 접점 1 추가를 골랐다. `hbs_doc`의 물리 줄 읽기를 `csv::physical_lines`로 옮기고, `Document::parse`와 새 `CsvText::parse`가 둘 다 그것을 쓴다.
  - `Cell`의 공개는 그대로다(`pub use csv::{Cell, CsvCell, …}`). `hbs_doc`의 기존 시험 파일은 바뀌지 않았다(새 `csv_text.rs`만 더함).
  - 변이 R5(공유 주석 판정을 바꿈)가 `Document`의 기존 시험 셋과 새 시험에 잡혔다. 옮긴 코드를 기존 시험이 지킨다.
  - `hbs_hilbench`의 RESULT 코드에는 따옴표·쉼표·줄바꿈을 직접 훑는 곳이 없다. 줄마다 `CsvText`의 셀과 사유를 쓴다.
- **결정 3: 헤더**
  - 첫 셀 후보 줄을 헤더로 보고, 아홉 이름(`RESULT_COLUMNS`, wire에만)과 자리마다 정확히 견준다. 다르면 형태 오류에 자리별 차이(기대, 실제 글자, 범위)와 헤더 원문 범위가 든다.
  - 헤더가 틀리면 뒤 행은 `Unbound`로, 셀을 컬럼에 잇지 않는다.
  - UTF-8이 아니면 전체를 `Undecoded`로 두고 형태 오류다. 바이트는 바꾸지 않는다.
- **결정 4: 행**
  - `ResultValues`는 아홉 칸 모두 `&str`이다. `Result`·`ReasonCode`·`Details`·`Parameters`·`WindowTime`을 나누거나 숫자·시간·판정으로 바꾸는 곳이 없다.
  - 셀 수가 틀린 행, 인용 오류, 열린 인용과 그 뒤는 `Broken`이고 원문과 사유가 있다. 주석·빈 줄·공백 줄처럼 보이는 줄은 `NonRow`로 남는다.
- **결정 5**: 이유 목록에 늘 `InputCorrespondenceUnknown`·`ReportingCompletenessUnknown`이 있고, 경우에 따라 다른 것이 더해진다.
- **결정 6**: 근거는 미검증 계약 목록이다(시험 `every_result_and_shape_error_exposes_only_unverified_contracts`).
- **결정 7**: fixture는 가짜 값과 문서 05 §6의 예시(`ExpectCanRx`, `network=B;id=0x123`, `NO_FRAME_TIMEOUT`)이고, README에 하나씩 적혀 있다.
- **그 밖의 제약(원문 단일 원천)**: 속성 시험 `small_generated_bytes_utf8_and_fixture_neighborhoods_partition_losslessly`가 내보낸 부분들을 이으면 입력 바이트가 됨을 본다.

## 규칙 3(결정 8)

- 보고서의 PowerShell 블록은 T091 보고서의 것과 글자가 같다(비교했다). 시험 병합 트리의 루트(`HEAD` 441717d)에서 그대로 실행했다.
- 결과는 T091 때와 같다: `PRODUCTION_FILES 37`, `OVERLAPPING_LITERALS 8`(같은 위치), `NAMED_LOOKUP_CANDIDATES 6`, `FIELDS_ACCESS_CANDIDATES 8`, `HILBENCH_NAMED_LOOKUPS 0`. exit 0이고, worktree는 깨끗했다.
- 새 RESULT 글자로 생긴 겹침은 없다. `hbs_project`는 이 작업에서 바뀌지 않았다.

## 변이 시험

`cargo test -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다. R1~R4는 `-p hbs_hilbench --test result_read`, R5는 `-p hbs_doc`다(07:13:02~07:14:00. 시작 전 같은 확인을 다시 했다: 여유 commit 11.2 GiB, 다른 빌드 0개). 매번 되돌렸고, 남은 프로세스는 0개다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| R1 | 헤더 이름 비교를 늘 맞음으로 | 잡힘: `invalid_headers_report_exact_differing_positions_and_never_bind_rows` |
| R2 | 셀 수 검사를 뺌 | 잡힘: 시험 셋(무손실 속성 시험 포함) |
| R3 | 늘 드는 이유 하나(보고 완료 여부 미상)를 뺌 | 잡힘: 시험 셋 |
| R4 | 주석처럼 보이는 줄을 행으로 | 잡힘: 시험 셋 |
| R5 | 공유 읽기의 주석 판정에서 앞 공백 허용을 뺌 | 잡힘: `hbs_doc`의 기존 시험 셋(`comments_and_empty_document_are_preserved_without_data` 등) |

## 결함

없음.

## 관찰

1. 접점 1에 `CsvText`·`CsvLine`·`CsvLineKind`·`CsvCell`·`CsvIssue`가 공개로 더해졌다(접점 1 문서 11절). `Document`의 동작은 같고 기존 시험이 그대로 지킨다.
