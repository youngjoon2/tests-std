# BB2-FIX-FN 수정 회차 검토

- reviewed_commit: 9331d60fcf63805e47763c724a77d29716c72b28 | base: 0a46ecfa31e312bca5bac82b30bbf4c5e2d4e070 | verdict: 수정 필요

## 수행한 검증

`fix.md`의 J68·J69, 앞 검토와 수정 보고서를 읽고 `git show 803d0ca2`와 `git show 9331d60f`의 변경을 각각 대조했다. 최종 커밋에서 성공 사실을 만드는 진단 분기, 프로젝트 경로 검사, 문서·변환·저장·실행에서 검사 결과를 소비하는 지점과 회귀 시험의 단언을 추적했다.

## 수용 기준 대조

| 기준 | 정적으로 확인한 근거 |
|---|---|
| J68 · 프로젝트 원문 보존 | 전체 문자열을 경로 모양으로 가리던 처리를 쪽 크기 계산과 최종 인코딩에서 제거했다. `project_test_titles_survive_both_page_measurement_and_encoding`은 이중 슬래시, UNC, 드라이브 표기가 든 세 제목을 전송할 사실로 만든 뒤 각 제목의 UTF-8 바이트를 원문과 비교한다. 앞 F1·F3의 입력을 모두 다룬다. |
| J68 · 앱이 만든 위치와 원인 | 팩 자리와 프로젝트 파일 읽기 오류는 구조화된 위치를 역할로 표시한다. 팩 시험은 로컬 표시와 AI 표시를 구분하고, `a_host_diagnostic_names_the_project_file_role_and_keeps_the_system_cause`는 두 언어에서 역할·시스템 원인의 보존 및 외부 이름의 부재를 단언한다. 프로젝트 파일의 상위 폴더 **탐색** 오류는 다른 분기를 탄다(F4). |
| J69 · 문서 열기와 변환 입력 | `open_document`는 연 핸들의 최종 위치를 확인한 뒤 `Documents::open_selected`에서 같은 핸들로 읽는다. `project_reads_use_the_object_checked_after_open`은 실제 디렉터리 연결이 열기 전에 바뀌면 외부 대상을 거부하고, 연 뒤 바뀌면 원래 바이트를 읽는지 확인한다. `selected_document_reads_the_handle_after_the_link_changes`는 비동기 문서 열기에 같은 검사를 건다. 변환 입력의 `read_held`와 기존 파일의 저장 비교도 선택한 핸들을 쓴다. |
| J69 · 나머지 프로젝트 경로 인자 | 실행 요청 시험은 엔진에 보내는 첫 파일의 최종 이름과 다이제스트를 비교한다. 엔진이 실제 읽는 파일의 핸들까지 검사하지는 않는다(F2). 가져오기 제안은 수락 때까지 선택한 부모를 보유한다. `new_test`에는 선택한 부모를 전달하지 않는 분기도 있다(F6). |

## 결함

- **F1 해결** — J68에 따라 앞 지적을 철회한다. 프로젝트 제목에 들어 있는 UNC는 사용자의 원문이므로 그대로 전달하는 것이 계약에 맞다.
- **F2 미해결** — 앞 검토가 지적한 `open_document`의 재해석은 해결됐다. J69가 요구한 모든 프로젝트 경로 인자에 대해서는 실행 입력의 실제 읽기까지 같은 보장이 이어지지 않는다.
- **F3 해결** — 경로가 없는 제목 `Mode // nominal`이 원래 바이트로 전달된다. 위 제목 시험이 이전의 통째 가림을 검출한다.

**F2 [차단] · 실행 입력.** 시뮬레이션·벤치 실행은 엔진에 최종 경로 이름과 해시를 전달하고, 엔진은 그 이름으로 파일을 새로 열어 읽는다. 기존 파일과 부모를 보유하는 동안에는 이름 변경이 제한된다. 다만 공통 검사는 파일이 없을 때도 부모만 보유한 선택을 돌려줄 수 있다. 이후 파일 존재 확인과 이미 열린 문서 조회가 성공하는 경우, 엔진이 읽는 파일 자체에 대해 검증한 핸들이 없다. 다이제스트 비교 시점은 바이트를 읽은 뒤다. J69는 실제로 읽을 대상의 최종 위치를 읽기 전에 확인하도록 한다. 근거는 `crates/hbs_files/src/held_path.rs:55`, `crates/hbstudio/src/assembly_operate.rs:911`, `crates/hbs_view_run/src/launch.rs:543`, `:929`, `crates/hbs_runs/src/control.rs:74`, `crates/hbs_cli/src/loader.rs:492`, `crates/hbs_files/src/limits.rs:199`이다.

**F4 [차단] · J68, 앱이 만든 탐색 진단.** 열린 폴더 위로 프로젝트 파일을 찾다가 상위 후보의 메타데이터 조회에서 OS 오류가 나면, `ProjectFileFault::Search(FindProjectError::Read)`는 역할 표시 함수를 거치지 않고 후보의 절대 경로를 직접 출력한다. 이 문구가 `get_diagnostics.not_run`의 성공 사실에 들어가므로 프로젝트 밖의 상위 폴더 이름이 전달된다. 기대값은 프로젝트 파일이라는 역할과 시스템 원인이다. 새 진단 시험은 파일을 찾은 *뒤* 발생하는 읽기 오류만 검사한다. 근거는 `crates/hbs_files/src/project.rs:58`, `crates/hbs_workspace/src/registry.rs:626`, `crates/hbs_workspace/src/analysis.rs:1585`, `crates/hbstudio/src/assembly_operate_check.rs:124`, `:474`다.

**F5 [주요] · J69, 열린 문서의 연결 이름.** 사람이 프로젝트 안의 연결 이름으로 문서를 열면 탭은 그 이름을 보존한다. 같은 이름으로 AI가 저장이나 문서 진단을 요청하면, 검사 후 만들어진 물리 경로 이름과 탭의 이름이 달라 ‘문서가 열려 있지 않음’으로 거부된다. 연결 대상이 바뀌지 않아도 발생하는 차이다. 같은 조건에서 `export_test`는 열린 문서의 편집 내용 대신 디스크 버전을 선택한다. 기대 동작은 이미 열린 같은 문서를 찾아 그 상태를 사용하는 것이다. 근거는 `crates/hbstudio/src/assembly_operate_paths.rs:272`, `crates/hbs_workspace/src/documents.rs:825`, `crates/hbstudio/src/assembly_operate.rs:799`, `:903`, `crates/hbstudio/src/assembly_operate_act.rs:442`, `:456`이다.

**F6 [주요] · J69, 새 문서의 부모 확인.** `new_test`에서 새 이름이 테스트 형식으로 분류되지 않으면 공통 검사가 넘긴 선택을 버리고 일반 `Documents::create`로 들어간다. 프로젝트 뿌리 자체가 연결 이름이면 문서 모델이 부모 이름을 다시 해석할 때 처음 확인한 부모와 다른 위치에 새 문서를 연결할 수 있다. 이 단계가 만드는 것은 메모리의 새 문서다. 기대 동작은 수락한 새 문서가 확인된 부모에 연결되는 것이다. 근거는 `crates/hbstudio/src/assembly_operate.rs:828`, `crates/hbstudio/src/assembly_commands.rs:798`, `:809`, `crates/hbs_workspace/src/documents.rs:592`, `:610`, `crates/hbs_workspace/src/disk.rs:132`다.

## 계약의 문제

J69는 실제 읽기에 검사한 핸들을 사용하도록 명시한다. 이번 커밋의 계약 59 §4.4에는 별도 엔진에 최종 이름과 다이제스트를 보내는 방식이 추가됐다. 위 F2는 주도 세션의 `fix.md`에 적힌 J69를 기준으로 판정했다.

## 확인하지 못한 것

이번 교차 검토에서는 Cargo와 GUI를 실행하지 않았다. 회귀 시험의 내용과 구현 보고의 기본 설정 gate PASS를 읽었으며, 운영체제에서 결함을 별도로 재현하지 않았다. 앞 회차에서 해결된 FN-F2 롤백은 이번 두 판정의 범위 밖이다.

REVIEW BB2-FIX-FN 9331d60fcf63805e47763c724a77d29716c72b28 verdict=수정 필요
