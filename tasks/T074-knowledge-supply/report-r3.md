# T074 r3 보고
- Instruction-Rev: 12
- task: T074-knowledge-supply | round: 3 | status: done
- branch: task/T074-knowledge-supply | commit: ce3d26e9ef469f256421fa318c7df4f7689eb77c | gate: PASS

## 변경 요약

- F1을 해결했다. `crates/hbs_project/src/knowledge/tests.rs` 한 파일의 기존 시험을 보강했다.
- 실패·경로 변경·프로젝트 교체/닫힘 때 열린 문서의 파생 모델에서 실제 계획 입력의 지식 유무, 계획·Studio 검사 전체 결과, 지식 세대와 현재성을 확인한다.
- 같은 경로의 재조회 중에는 기존 지식과 세대가 유지되고, 실패하면 지식 없음으로 다시 계산되는지 확인한다. 조회 셋 각각에 적용한다.
- 경로 변경과 프로젝트 교체 직후에는 앞 조회의 응답을 보류한 채 지식 없음을 확인한다. 늦은 완료가 지식을 되살리지 않는지도 확인한다.
- 무효화 뒤 새로 연 문서도 지식 없음으로 계산되는지 검사하여 프로젝트가 보관한 지식까지 검증한다.

## 수용 기준별 근거

| 기준 / 결함 | 근거 |
|---|---|
| F1, 수용 기준 3, 결정 4 | `every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts`. capabilities/catalog/KB status 각각의 재조회 실패를 재현한다. 성공한 기존 지식이 실제 파생 모델에 반영된 것을 먼저 확인하고, 재조회 및 부분 응답 동안 같은 지식 세대를 유지하는지 검사한다. 실패 후 기존 문서의 지식 세대 변경, None 입력의 전체 분석 결과, 새로 연 문서의 None 입력을 확인한다. 기존 오류·조회 종류·발췌·호출 수 검증도 유지한다. |
| F1, 수용 기준 4·5, 결정 3·5 | `path_change_clears_immediately_serializes_and_discards_even_aba_results`. A의 조회 응답을 보류한 채 B로 바꾼 직후 기존 문서와 새 문서의 지식 없음을 확인한다. A로 돌아간 뒤 앞 A 결과를 완료해도 두 문서에 지식이 들어가지 않는다. 최신 조회 성공 뒤에는 두 문서 모두 공급된 지식으로 계산되고, 이어지는 경로 변경에서도 먼저 비워진다. 기존 직렬 조회·시작 시각·예약 경로 검증을 유지한다. |
| F1의 프로젝트 변경 갈래, 수용 기준 5, 결정 3·5 | `project_replacement_and_close_reject_old_completion_without_cancellation`. 지식을 불러온 첫 프로젝트를 재조회 중 교체하고, 이전 프로젝트의 열린 문서와 교체 뒤 추가로 연 문서가 모두 None으로 계산되는지 확인한다. 늦은 결과가 어느 프로젝트에도 들어가지 않는다. 두 번째 프로젝트도 지식을 불러온 뒤 재조회 중 닫아 같은 무효화와 늦은 결과 폐기를 확인한다. |
| TS-1, fix-r3의 변이 요구 | 아래 두 변이에서 컴파일·clippy는 통과하고 보강한 시험이 실패했다. 제품 코드를 복원한 최종 gate에서는 모두 통과했다. |
| 수용 기준 14 | 최종 gate PASS. 전체 856개, hbs_project 117개(지식 공급 시험 8개 포함). r3 변경은 허용 경로의 시험 파일 하나다. |

## 설계 결정과 이유

- 기존 공개 `OpenDocument::derived()`와 `DerivedModel`을 소비하는 공통 단정 도우미를 시험 안에 두었다. 계획의 `inputs.catalog` 유무를 직접 확인하고, 전체 분석을 `calculate_analysis(document, expected_catalog)`와 비교한다. 계산 완료, 문서 stamp, 지식 세대, `Freshness::Current`도 함께 확인한다.
- 이미 열린 문서는 지식 변경의 전파를 검증하고, 무효화 뒤 새로 여는 문서는 프로젝트가 이후 열기에 사용하는 지식이 None인지 검증한다.
- 무효화 전 Some 상태와 이후 새 세대를 확인하므로 처음부터 지식이 없었던 문서만 검사해 통과할 수 없다. 늦은 완료 뒤에는 비워진 세대가 그대로인지 검사한다.
- 조회 응답의 완료 순서는 기존 `fixture::Queries`로 제어한다. 응답을 주지 않은 상태에서도 파생 계산을 완료해 검증하며 sleep·타이머·실제 조회 프로세스를 추가하지 않았다.
- 기존 문서 열기 준비를 시험용 `open` 도우미로 묶었다. 실제 프로젝트 서비스를 통해 열고 결과를 관찰한다. 시험 수는 늘리지 않았다.

### 변이 검증

두 경우 모두 지정된 gate 명령을 사용했다. 변이는 한 번에 하나씩 적용하고 실행 종료 때 원문 바이트를 복원했다. 최종 gate 전과 커밋 전에 `knowledge.rs`가 r2와 동일한 것을 확인했다.

| 변이 | 결과 | 시간 |
|---|---|---|
| 실패 갈래에서 `project.update(cx, |p, cx| p.set_catalog(None, cx))`를 수행하는 if 블록 제거 | 실패 시험 1개 실패. 파생 계획 입력에 지식이 남아 `is_none()`이 false였다. hbs_project 나머지 116개 통과. | 264.0215345초 |
| `reconcile`에서 `previous.update(cx, |p, cx| p.set_catalog(None, cx))`를 수행하는 if 블록 제거 | 경로 변경 시험과 프로젝트 교체 시험 2개 실패. 둘 다 새 응답을 완료하기 전에 파생 계획 입력에 지식이 남아 있었다. hbs_project 나머지 115개 통과. | 201.3266184초 |

첫 변이 실패 부분 원문:

```text
---- knowledge::tests::every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts stdout ----

thread 'knowledge::tests::every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts' (19580) panicked at crates\hbs_project\src\knowledge\tests.rs:128:13:
assertion `left == right` failed
  left: false
 right: true


failures:
    knowledge::tests::every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts

test result: FAILED. 116 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.79s

error: test failed, to rerun pass `-p hbs_project --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

두 번째 변이 실패 부분 원문:

```text
---- knowledge::tests::path_change_clears_immediately_serializes_and_discards_even_aba_results stdout ----

thread 'knowledge::tests::path_change_clears_immediately_serializes_and_discards_even_aba_results' (12872) panicked at crates\hbs_project\src\knowledge\tests.rs:128:13:
assertion `left == right` failed
  left: false
 right: true

---- knowledge::tests::project_replacement_and_close_reject_old_completion_without_cancellation stdout ----

thread 'knowledge::tests::project_replacement_and_close_reject_old_completion_without_cancellation' (2912) panicked at crates\hbs_project\src\knowledge\tests.rs:128:13:
assertion `left == right` failed
  left: false
 right: true


failures:
    knowledge::tests::path_change_clears_immediately_serializes_and_discards_even_aba_results
    knowledge::tests::project_replacement_and_close_reject_old_completion_without_cancellation

test result: FAILED. 115 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.01s

error: test failed, to rerun pass `-p hbs_project --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## gate 출력

명령:

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\brief.md -ChangeBase 80549f9078fc041ad1989613822e9aa4a821c735
```

매 실행 전 `ops\env.ps1`로 Rust 1.98.1 MSVC를 확인했다. 이 세션의 cargo는 순차 실행했고 gate의 -j 4를 사용했다.

- 최종 gate 벽시계: **269.855422초(4분 29.855422초)**.
- 전체 통과 합계: **856개**, 실패 0개.
- hbs_project: **117개 / 5.30초**. 지식 공급 시험 8개를 포함한 패키지 전체 시간이며 개별 시험 시간은 별도로 측정하지 않았다.
- hbs_view_knowledge: **2개 / 0.21초**.
- hbstudio: **3개 / 0.03초**.

최종 gate 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 18 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-4d15e92f70dd4d1b86fd6558a9f0c56b.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

최초 변이 실행 시 로그 수집용 PowerShell의 `ErrorActionPreference=Stop`이 cargo의 정상 stderr 출력(`Checking hbs_catalog ...`)을 `NativeCommandError`로 처리하여 clippy 단계에서 수집 실행이 중단됐다. 원문 복원 후 수집 래퍼의 오류 처리만 고쳐 다시 실행했으며, 중단된 시도는 검증 결과로 세지 않았다. gate와 저장소 스크립트는 수정하지 않았다. 위 두 변이와 최종 gate는 끝까지 실행된 결과다.

## 접점

제품 공개 표면, 접점 문서, 소비자 fixture는 변경하지 않았다. 기존 공개 파생 모델 표면으로 F1을 검증한다.

## 지시서와 다른 점, 남은 것

- fix-r3의 F1만 수정했다. 후속 후보 1~3은 보류 지시대로 변경하지 않았다.
- rebase는 하지 않았다. r2 커밋 뒤에 r3 커밋 하나를 추가했다.
- 시험 준비에 파일 IO가 있다. 기존 `PLAIN_TC` 파일 쓰기·열기 준비를 도우미로 묶고, 두 번째 가짜 프로젝트 root 생성을 위해 `create_dir_all`을 사용한다. 모두 기존 Sandbox가 소유한 `target/t074-tests` 아래다. 제품 파일 IO 코드는 변경하지 않았다. 성공한 시험 폴더는 기존 Sandbox 정리 규칙대로 지우며, 의도적으로 실패한 변이 시험 폴더는 TS-12에 따라 진단용으로 남는다. 로그도 자기 worktree의 target 아래에만 둔다.
- 실제 hilbench·장비·에이전트를 실행하지 않았고, 화면이나 다른 창을 읽거나 데스크톱 입력을 합성하지 않았다. 이번 지식 공급 시험은 창 없는 모델 시험이다. 전체 gate의 기존 프로세스 시험은 그대로 수행됐다.
- 실행 파일 조립과 실제 외관·키보드 사용자 확인은 원 지시서의 조립 2차 범위다. r1/r2의 사용자 점검 항목과 타임아웃·분류 미제공 한계는 그대로다.
- 커밋 후 작업 트리는 깨끗하다. r3 변경 파일은 시험 파일 하나이고, 기준 커밋부터의 전체 T074 변경 경로 13개는 gate가 모두 승인 범위로 확인했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

r3의 의존성·매니페스트·lock 변경과 외부 코드 도입은 없다. 저장소의 기존 시험 준비, fixture와 공개 분석 API를 사용했다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 조회 계약의 연동 미검증 상태와 판·분류 미제공을 유지한다. 이번 결과는 지식 무효화의 모델 시험이며 실제 hilbench 연동 확인을 뜻하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T074 r3: D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\fix-r3.md를 읽고 수행
