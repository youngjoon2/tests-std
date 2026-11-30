# BB2-FIX-FN 마지막 회차 검토

- reviewed_commit: f9b1ff17271dd97497283a1f00b5c8afaebaf96b | base: 9331d60fcf63805e47763c724a77d29716c72b28 | verdict: PASS

## 수행한 검증

`fix-2.md`의 J70~J72를 기준으로 `git show e1dc573d`, `git show 857e8ce8`, `git show f9b1ff17`을 읽었다. 최종 커밋에서 네 지적의 실제 호출 경로와 회귀 시험 단언을 대조했다. 구현 세션의 [최종 핵심 gate 로그](../../../g2/target/bb2-fix-fn-round2/gate-retry.log)에서 아래 네 회귀 시험과 다이제스트 불일치 시험의 통과, 전체 2,575개 시험 통과 및 마지막 줄의 `[gate] PASS`를 확인했다.

## 수용 기준 대조

| 지적 | 구현과 시험 근거 |
|---|---|
| F2 · J70 | 시뮬레이션과 벤치 실행 모두 검사 때 얻은 핸들의 메타데이터로 일반 파일임을 확인한다. `a_run_requires_the_file_handle_even_if_the_name_now_exists`는 부모만 확인한 뒤 같은 이름에 파일이 생겨도 기존 선택은 이유와 함께 거부하고, 파일을 새로 선택하면 허용하며, 디렉터리는 거부하는지 검사한다. 엔진은 전달받은 최종 이름으로 읽은 바이트의 다이제스트를 대조한다. 기존 `a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder`는 불일치 사유와 실행 폴더가 생기지 않았음을 확인한다. 근거는 `crates/hbs_files/src/held_path.rs:124`, `crates/hbstudio/src/assembly_operate_paths.rs:204`, `crates/hbstudio/src/assembly_operate.rs:901`이다. |
| F4 · J71 | 프로젝트 파일을 찾다가 상위 후보에서 OS 오류가 난 경우도 역할 이름으로 진단을 만든다. `a_project_search_failure_reaches_diagnostics_with_its_role_and_cause`는 이 탐색 오류가 포함된 보고서를 실제 `get_diagnostics` 사실 생성기에 넣는다. 영어·한국어 `not_run`에 상대 파일명, 프로젝트 파일 역할, OS 원인이 남고 외부 조상 이름이 빠지는지 검사한다. 로컬 진단은 후보 경로와 원인을 보존한다. 근거는 `crates/hbs_workspace/src/analysis.rs:1586`, `crates/hbstudio/src/assembly_operate_check.rs:466`이다. |
| F5 · J72 | 진단·저장·내보내기는 확인한 최종 위치로 열린 문서 ID를 찾아 그 편집 상태를 사용한다. `linked_document_operations_use_the_same_editor`는 연결 이름으로 연 탭의 미저장 오류가 진단에 나오고, 물리 경로로 요청한 CSV에는 편집값 37 ms가 반영되는지 검사한다. 저장 전 원본은 12 ms이고, 연결 이름으로 저장한 뒤 원본이 37 ms로 바뀌며 같은 탭의 미저장 표시가 해제된다. 근거는 `crates/hbstudio/src/assembly_operate.rs:890`, `crates/hbs_workspace/src/documents.rs:740`, `crates/hbstudio/tests/aic_f/same.rs:229`이다. |
| F6 · J72 | 새 문서는 형식에 관계없이 선택한 부모를 전달받고, 그 물리 위치에서 마지막 파일명이 비어 있는지 확인한다. `a_new_empty_document_binds_to_the_selected_parent`는 부모를 선택한 뒤 연결이 바뀌어도 빈 `notes.txt`가 원래 부모의 문서로 조회되고, 미저장 상태이며 어느 폴더에도 파일을 쓰지 않았음을 검사한다. 근거는 `crates/hbstudio/src/assembly_commands.rs:802`, `crates/hbs_workspace/src/documents.rs:615`, `crates/hbstudio/src/assembly_commands.rs:912`다. |

## 결함

- **F2 해결.** 부모만 확인한 선택으로 실행을 시작할 수 없다.
- **F4 해결.** 상위 폴더 탐색 실패가 AI에게 전달될 때 외부 후보 경로가 노출되지 않는다.
- **F5 해결.** 프로젝트 내부 연결 이름과 물리 이름으로 같은 열린 편집 문서를 찾는다.
- **F6 해결.** 빈 새 문서도 처음 확인한 부모에 연결된다.

이번 검토 범위에서 새 차단 결함은 발견하지 않았다.

## 후속

- 문서 한 줄이 이전 구현을 설명한다. `docs/interfaces/hbstudio.md:9`는 `run_file_state`가 `Path::is_file`로 경로를 다시 조회한다고 적고 있다. 최종 코드는 `HeldPath::is_file`로 선택한 핸들의 일반 파일 여부를 확인한다.

## 계약의 문제

없음.

## 확인하지 못한 것

이번 검토에서는 Cargo와 GUI를 실행하지 않았다. 동작 판정의 근거는 최종 소스, 시험의 단언 및 구현 세션이 남긴 실행 로그다.

REVIEW BB2-FIX-FN f9b1ff17271dd97497283a1f00b5c8afaebaf96b verdict=PASS
