# BB2-FIX-FN 두 번째 수정 회차 보고

- rev: 21 | package: BB2-FIX-FN | status: done
- branch: pkg/BB2-FIX-FN | commit: f9b1ff17271dd97497283a1f00b5c8afaebaf96b | gate: PASS
- 교차 재검토 기준 커밋 `9331d60fcf63805e47763c724a77d29716c72b28`

## 변경 요약

- **J70 · F2 고침** · `e1dc573d0110b31a073dafbc649e5e8d60bbadc0`. 시뮬레이션과 벤치 실행은 경로 검사에서 일반 파일 핸들을 얻은 경우에만 시작할 수 있다. `a_run_requires_the_file_handle_even_if_the_name_now_exists`로 확인했다.
- **J71 · F4 고침** · `857e8ce84f1d8ac6a267f30e5bde0c0f80144378`. 상위 폴더에서 프로젝트 파일을 찾다 실패하면 에이전트 진단에 프로젝트 파일 역할과 OS 원인을 싣는다. `a_project_search_failure_reaches_diagnostics_with_its_role_and_cause`로 확인했다.
- **J72 · F5와 F6 고침** · `f9b1ff17271dd97497283a1f00b5c8afaebaf96b`. 열린 탭은 확인한 최종 파일 위치로 찾는다. 새 문서는 확장자와 관계없이 확인한 부모에 연결한다. `linked_document_operations_use_the_same_editor`와 `a_new_empty_document_binds_to_the_selected_parent`로 확인했다.

## 수용 기준별 근거

| 지적 | 수정 전 실패와 수정 후 관찰 |
|---|---|
| F2 | 대상이 없을 때 부모만 선택하고 뒤에 같은 이름의 파일을 만들면 기존 검사는 실행 가능으로 판정했다. 이제 원래 선택에는 두 언어의 ‘프로젝트에 없는 파일’과 인자 이름이 나온다. 파일을 새로 선택하면 통과하고 디렉터리를 선택하면 거부된다. |
| F4 | 상위 후보의 메타데이터 조회 오류를 담은 프로젝트 검사 보고서를 실제 `get_diagnostics` 사실 생성기에 넣었다. 수정 전에는 `not_run`에 후보의 절대 경로가 나왔다. 수정 뒤 영어·한국어 모두 해당 프로젝트 상대 파일, ‘프로젝트 파일’ 역할과 같은 OS 원인을 담는다. 로컬 진단에는 여전히 후보 경로와 원인이 나온다. |
| F5 | 사람이 디렉터리 연결을 거쳐 연 문서가 기존 조작에서 ‘문서가 열려 있지 않음’으로 거부됐다. 이제 문서 진단에는 저장 전 편집에서 생긴 오류가 나온다. 다른 경로 표기로 내보낸 CSV에는 편집기의 37 ms가 반영되며 원본은 12 ms 그대로다. 저장 조작 뒤 원본에도 37 ms가 기록되고 같은 탭의 미저장 표시가 해제된다. |
| F6 | 없는 `notes.txt`의 부모를 선택하고 프로젝트 연결이 가리키는 폴더를 바꾸면 기존 빈 문서는 두 번째 부모에 묶였다. 이제 새 문서는 첫 부모로 조회되고, 생성 직후에는 바이트가 없는 미저장 문서다. 생성만으로는 어느 폴더에도 파일을 쓰지 않는다. |

## 설계 결정과 이유

- 실행 패널에도 일반 파일 조건을 적용했다. 별도 엔진은 기존 계약대로 최종 이름으로 읽고 입력 다이제스트가 일치할 때 실행한다. 기존 엔진 시험 `a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder`가 불일치 시 거부와 실행 기록 폴더의 부재를 검사한다.
- 상위 후보 위치는 진단 문자열을 만들 때 로컬 표시와 에이전트 표시가 쓰는 경로 표시 함수에 맡겼다. 시스템 원인은 두 표시 모두 원문으로 받는다.
- 문서 모델이 이미 보유한 최종 위치와 문서 ID를 사용한다. 사용자에게 보이는 탭 이름은 유지한다. 새 문서에는 확인한 물리 부모 아래에서 대상 이름이 비어 있는지 한 번 더 검사한다. 최초 확인에 사용한 연결 이름을 다시 따라가지 않는다.

## gate 출력

시험 환경을 바꾸지 않고 기본 설정으로 핵심 gate를 실행했다. 첫 실행에서는 기존 CLI 시험 `control::an_unread_control_pipe_cannot_block_the_run_safety_worker`가 예상한 출력 실패 사건을 기록에서 찾지 못해 실패했다. 같은 시험의 단독 실행이 통과했고, 코드와 시험 설정을 그대로 둔 두 번째 핵심 gate에서 이 시험을 포함해 2,575개가 통과했다.

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

이번 회차의 네 지적은 모두 해결했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음.

REPORT BB2-FIX-FN f9b1ff17271dd97497283a1f00b5c8afaebaf96b gate=PASS
