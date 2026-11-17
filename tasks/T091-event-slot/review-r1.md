# T091 r1 리뷰
- task: T091-event-slot | round: 1 | reviewed_commit: b665cdd53ae91ea96cb7485bc5da5ff92e35d730
- main_at_review: 41654bc2e5f95348cd4cc3597f5aff9506f19778 | merge_tree: 986b3ba3251ec017f6c746919649a3fa477028d6 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운. 보고를 보고 스스로 시작했다(06:40, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 06:40:26에 여유 commit 11.2 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 41654bc다.
   - `merge --no-ff --no-edit b665cdd`. 충돌은 없다. 시험 병합 커밋은 `72b929f`, 트리는 `986b3ba3`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 41654bc`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 11개 승인
     - 통과한 시험 1123개
     - 06:40:26~06:45:45, 최소 여유 commit 7.6 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 11개(+311/−31). `crates\hbs_hilbench\**`, `crates\hbs_project\**`, 접점 7·2 문서다. 매니페스트와 lock은 바뀌지 않았다.

## 규칙 3의 확인

- **보고서의 확인 명령을 그대로 다시 돌렸다.**
  - 보고서의 PowerShell 블록을 글자 그대로 꺼내, 시험 병합 트리의 루트(`HEAD` 72b929f, 트리 986b3ba3)에서 실행했다.
  - 먼저 블록을 끝까지 읽어, 파일을 읽고 출력만 하는 것(`wire.rs`와 `hbs_project\src`를 읽음)을 확인했다.
  - 출력은 보고서와 같다: `PRODUCTION_FILES 37`, `OVERLAPPING_LITERALS 8`(같은 위치), `NAMED_LOOKUP_CANDIDATES 6`, `FIELDS_ACCESS_CANDIDATES 8`, 같은 동적 후보 목록, `HILBENCH_NAMED_LOOKUPS 0`. exit 0이고, worktree는 깨끗했다.
- **따로 한 확인**
  - `hbs_project\src`의 시험 밖 파일에서 `"tc"`·`"sequence"`를 찾은 결과는 0건이다.
  - `debug_bridge::event`는 이제 `DebugEvent::slot()`을 쓴다.
  - 키 검색은 `hbs_hilbench\src\wire.rs`의 `debug_event_slot`(상수 `TC`·`SEQUENCE`)에만 있다.
  - 조회 표시 글자도 `Query::label()` → `wire::query_label` 한 경로다.
- **매니저가 물은 것: 남은 겹침의 판정**
  - 보고서의 위치별 판정을 원문과 대조했다. 모두 맞다.
    - `run\codec.rs`의 `input`·`path`·`phase`·`text`: Studio 실행 상태 파일의 키
    - `state`(119행)·`run`(168행)·`evidence`(489행): `object(…)`에 넘기는 오류 문맥 이름이고, hilbench 응답을 찾는 키가 아니다.
    - `windows.rs`의 `path`(84행 등): `FileError`의 operation 이름
    - `"1"`(`windows.rs:150`, `settings\document.rs:234`): Windows 예약 장치 이름의 숫자 접미사 목록
  - hilbench 연동 문자열은 남지 않았다. 매니저가 정한 읽기(겹침마다 위치와 용도를 판정하고, hilbench 연동 문자열이 없으면 됨)대로 기준 6을 충족한다.

## 지시서의 결정

- `DebugEvent::slot()`은 TC·Sequence의 `DebugNumber` 둘을 돌려준다. 안 되면 `BothAbsent` / `Missing(성분)` / `InvalidNumber{성분, 원문}`이다. 없음을 먼저 보고, TC 다음 Sequence 순으로 검증한다.
- 받은 fields와 원문은 그대로다. 파생 슬롯을 따로 저장하지 않는다.
- 모델은 `LiveEvent`의 공개 구조를 그대로 두고, 없음이면 기존대로 slot None이다.
- `TranslationError.field`는 Studio 표시 용어가 되었다(`"슬롯 TC 번호"` 등). wire 키가 아니다.

## 변이 시험(고친 규칙마다)

`cargo test -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다. M1은 `-p hbs_hilbench --test debug_decode`, M2는 `-p hbs_project --lib`다(06:46:23~06:46:58. 시작 전 같은 확인을 다시 했다: 여유 commit 11.4 GiB, 다른 빌드 0개). 매번 되돌렸고, 남은 프로세스는 0개다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| M1 | TC가 없는데 Sequence가 없다고 보고 | 잡힘: `event_slot_absence_identifies_the_missing_component_before_value_validation` |
| M2 | 모델이 타입으로 받은 슬롯을 쓰지 않음 | 잡힘: `typed_event_slot_keeps_large_tokens_and_missing_fields_unlocated` |

## 결함

없음.
