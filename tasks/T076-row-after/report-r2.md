# T076 r2 보고
- Instruction-Rev: 12
- task: T076-row-after | round: 2 | status: done
- branch: task/T076-row-after | commit: ccda8a90612cf462cc5ed9e63b35a68655354daa | gate: PASS

## 변경 요약

수정 전달의 결정대로 기존 `tools/gate.ps1`을 변경하거나 감싸지 않고 실행했다. gate 내부의 `-j 4`를 그대로 사용했으며 전체 gate가 PASS했다. r1에서 남긴 수용 기준 6을 완료했고, 병렬 수 지시 충돌 B1은 해소됐다.

제품 코드·시험·fixture·접점 문서는 r1 커밋 `0741b960eca476e2f29caab3cd96a50103de5102` 그대로다. 추가 수정은 없다. r1에 이어 검증 완료를 기록하는 빈 커밋 `ccda8a90612cf462cc5ed9e63b35a68655354daa`를 만들었다. gate가 실행된 r1과 보고하는 r2의 트리 ID는 모두 `899b75bfdfbe36271c0c7e6531356540d2de4aa9`로 같다. rebase나 기존 커밋 재작성은 하지 않았다.

## 수용 기준별 근거

| 기준 | 상태와 근거 |
|---|---|
| 1 | 통과. 공개 `RowPosition::After(RowId)`를 InsertRow·DuplicateRow·MoveRow가 받는다. `t075_fixture_inserts_immediately_after_slot_before_comments`가 공개 표면만으로 삽입한다. |
| 2 | 통과. 같은 시험이 T075 B1의 BOM·혼합 줄바꿈·끝 줄바꿈 없는 입력에서 새 행이 대상 행 바로 뒤, 주석·빈 줄 앞에 놓인 전체 결과 바이트를 단정한다. |
| 3 | 통과. `after_preserves_bom_comments_and_every_original_ending_with_explicit_separator`의 80개 조합이 주석·빈 줄·후속 행, EOF 줄바꿈 유무, BOM, LF·CRLF·CR 원문과 명시한 LF·CRLF separator를 확인한다. |
| 4 | 통과. `after_insertion_preserves_arbitrary_tail_bytes_and_undo`와 After를 추가한 `generated_row_operations_preserve_all_other_bytes_ids_and_reparse`가 각 512회 고정 seed로 삽입 밖 바이트·ID 및 undo/redo 복원을 확인한다. |
| 5 | 완료. `docs/interfaces/hbs_doc.md` 6.2·6.5·7절에 위치·EOF 경계 삽입·기존 separator 규칙·거절·주석/빈 줄 소속 비보장과 공용 fixture를 명시했다. |
| 6 | 이번 회차 완료. 전체 gate의 inputs·toolchain·format·clippy·tests·dependencies·paths 모두 PASS. |

새 계약 시험 5개, 기존 거절 시험에 추가한 After 경로와 속성 시험이 모두 이번 전체 gate에 포함됐다. 복제·이동의 기존 줄바꿈/행 ID 유지, 자기 After 이동의 무변경, MissingRow/InvalidSeparator, 미확정 경계와 복합 명령의 원자적 거절도 통과했다.

## 설계 결정과 이유

r2에서 새 설계 결정이나 코드 변경은 없다. r1의 After는 기존 `row_span` 경계 검사를 공유하고 그 물리 행 끝을 사용한다. 끝 줄바꿈 없는 EOF에서는 기존 삽입 문자열 앞에 명시한 separator를 더하며 원래 행 바이트를 바꾸지 않는다. Before/End와 기존 공개 편집 서명·줄바꿈 정책은 유지한다.

매니저 결정에 따라 `-j 2`는 gate 밖 직접 cargo 호출에만 적용한다. 이번 회차에서는 gate 밖 부분 시험·clippy·빌드를 추가 실행하지 않았다. gate 도구·설정·환경 변수·별도 실행 래퍼를 추가하거나 수정하지 않았다.

## gate 출력

실행 명령:

~~~powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T076-row-after\brief.md
~~~

종료 코드 0. 전체 단위·통합·문서 시험은 **894 passed**, 실패·무시 0이다. 100개 시험 요약의 실행 시간 합은 **198.59초**이며 빌드와 기타 gate 단계의 시간은 포함하지 않는다. 원본 stdout/stderr 로그는 자기 worktree의 `target/T076-r2-gate.log`에 보관했다.

마지막 요약부 그대로(실패 부분 없음):

~~~text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 18 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-8778840adde04a57ac5830220afa1931.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
~~~

## 접점

r1의 접점 1 추가 제안 `RowPosition::After(RowId)`를 유지한다. 구현은 `crates/hbs_doc/src/edit.rs`, 설명은 `docs/interfaces/hbs_doc.md`다. 상대 트랙은 공개 `hbs_doc::fixtures::ROW_AFTER`와 `tests/row_after_contract.rs`를 사용할 수 있다. fixture 원본은 `crates/hbs_doc/fixtures/row-after.csv`이며 파일 IO 없이 읽는다. 리뷰·병합 전 제안 상태다.

## 지시서와 다른 점, 남은 것

없음. r1에서 미완료였던 전체 gate를 이번 회차에 완료했다. 변경 경로는 r1과 같은 허용된 7개이며, r2의 추가 파일 변경은 없다. 작업 트리는 깨끗하다. T075 서비스 적용은 원래 정한 다음 작업 범위다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트·Cargo.lock·gate 도구 변경 없음. 외부 코드 복사 없음. 전체 gate의 의존 방향·라이선스·출처 검사도 PASS했다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 CSV 표기·혼합 줄바꿈 등의 연동 미검증 상태를 유지한다. gate PASS는 Studio의 편집 계약 검증이며 실제 hilbench 검사·실행·HW 결과를 주장하지 않는다.

## 매니저에게 요청

없음. r1의 B1은 수정 전달의 결정과 이번 전체 gate PASS로 해소됐다.

## 사용자 지시

> [dev-a] T076 r2: D:\hbstudio-wt\coord\tasks\T076-row-after\fix-r2.md를 읽고 수행
