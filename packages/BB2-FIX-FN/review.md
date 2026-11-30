# BB2-FIX-FN 검토

- reviewed_commit: 0a46ecfa31e312bca5bac82b30bbf4c5e2d4e070 | base: 66de98ec3643a2cb5a395f34b236bf008c437ae1 | verdict: 수정 필요

## 수행한 검증

- `pkg/BB2-FIX-FN`에서 지정한 여섯 커밋을 각각 `git show`로 읽었다. FN-F1은 `cc3054d4`, `8e8157d4`, `69b6676d`, `0a46ecfa`, FN-F2는 `f4299dc0`, UI-F8은 `ea9f708c`다.
- BB2 판정 1절의 세 차단 항목 및 계약 59 §3.1·§4.4·§7과 대조했다. 최종 커밋에서 성공 사실이 전송되는 지점, 생성 실패 후 파일을 지우는 지점, 프로젝트 경로를 검사한 뒤 문서를 실제로 읽는 지점까지 추적했다. 회귀 시험의 입력과 단언도 읽었다.

## 수용 기준 대조

| 판정 항목 | 결과 | 확인한 동작과 시험 |
|---|---|---|
| FN-F1 · 성공 사실의 외부 경로 가림 | 미해결 | AI 팩 문제에는 자리 역할과 시스템 원인을 남기고 로컬 팩 관리자에는 원래 경로를 보인다. `unreadable_pack_facts_name_the_role_and_keep_the_system_cause`와 `the_packs_are_the_pack_managers`는 두 표시 경로가 뒤바뀌는 경우를 검사한다. `the_facts_of_every_operation_are_the_columns_members_in_order`는 글을 실을 수 있는 각 성공형에서 가림이 빠지는 경우를, `all_fact_encodings_mask_absolute_paths_including_embedded_and_opaque_fields`는 본문과 중첩 JSON 키에 담긴 경로가 남는 경우를 검사한다. 마지막 커밋의 프로필·기록 시험은 프로젝트 안의 상대 파일명과 원인이 보존되는지 확인한다. 아래 F1·F3의 문자열 경계는 이 단언들에 없다. |
| FN-F2 · 원래 핸들로 롤백 | 해결 | 예제와 새 프로젝트는 모두 `Made::remove`를 쓴다. 만들 때 확보한 파일 핸들로 교체 없는 이름 변경과 삭제 예약을 모두 수행한다. 실패하면 남은 위치와 시스템 원인이 유지된다. `rollback_deletes_the_held_object_and_keeps_a_new_owner_of_the_name`은 복제 핸들이 남은 상태에서 삭제 예약이 성공하고, 마지막 핸들이 닫힌 뒤 옆 이름이 사라지며, 원래 이름에 새로 쓴 바이트가 보존되는지 검사한다. 경로 이름으로 다시 열어 지우던 구현을 구분한다. 근거는 `crates/hbs_workspace/src/made.rs:63`, `:105`, `:111`, `:150` 및 `crates/hbs_files/src/save.rs:425`다. |
| UI-F8 · 프로젝트 경로 인자의 최종 위치 | 미해결 | 문서 열기를 포함하여 §4.4의 프로젝트 상대 인자와 안팎 경로를 모두 허용하는 칸의 상대 입력이 공통 검사를 지난다. 대상이 그대로면 외부로 향하는 연결을 거부하며, 새 파일은 가장 가까운 기존 조상을 검사한다. `project_arguments_check_the_resolved_destination_including_new_files`는 고정된 해석 결과에서 프로젝트 비교를 빼거나, 이름 앞부분만 같은 이웃 폴더를 허용하는 변이를 잡는다. 기존 조립 시험도 대화 폴더를 가리키는 고정 연결을 검사한다. 검사와 사용 사이에 연결 대상이 달라지는 경우는 F2에 남는다. |

## 결함

**FN-F1 미해결 · FN-F2 해결 · UI-F8 미해결.**

- **F1 [차단] FN-F1.** `crates/hbs_wire/src/operate/fact_privacy.rs:19`, `crates/hbstudio/src/assembly_operate_look.rs:201`, `crates/hbs_wire/src/operate/facts.rs:1372`. 자유 텍스트에서 한글 레이블의 콜론에 곧바로 이어지는 UNC 절대 경로를 가림 판정이 놓친다. 예를 들어 그런 원문 제목을 가진 테스트가 있으면 `list_tests`의 성공 사실에 외부 공유 경로가 그대로 실린다. §7과 FN-F1은 이 표기의 외부 경로도 가리도록 한다. 기존 UNC 시험의 경로는 문자열 첫머리에 있다.
- **F2 [차단] UI-F8.** `crates/hbstudio/src/assembly_operate_paths.rs:206`, `:219`, `:231`, `crates/hbstudio/src/assembly_operate_act.rs:78`, `crates/hbs_workspace/src/documents.rs:296`, `:321`. 공통 검사는 해석된 대상이 프로젝트 안인지 확인한 뒤 원래 경로 이름을 반환한다. 문서 서비스는 그 이름을 다시 해석해 파일을 읽는다. 아직 열지 않은 문서의 연결 대상이 그 사이에 달라지면, 검사 때 프로젝트 안이던 요청이 프로젝트 밖의 문서를 열 수 있다. §4.4와 UI-F8에서 요구하는 경계는 실제로 여는 대상에도 적용된다.
- **F3 [주요] FN-F1.** `crates/hbs_wire/src/operate/fact_privacy.rs:19`, `:26`, `crates/hbs_wire/src/operate/facts.rs:1372`. 경로가 없는 테스트 제목 `Mode // nominal`도 두 슬래시 때문에 절대 경로로 판정된다. `list_tests`의 제목 전체가 `[path withheld]`로 바뀐다. §3.1에 따라 이 칸에는 원래 제목이 보여야 하며, 이 입력에는 §7의 가림 대상이 없다.

## 계약의 문제

없음. 세 판정과 적용할 계약 조항으로 위 결과를 구분할 수 있었다.

## 확인하지 못한 것

이번 검토는 정적 검토다. Cargo 및 GUI를 실행하지 않았고, 파일 연결이나 동시 작성 상태를 만들어 재현하지 않았다. 구현 보고의 gate 결과는 별도 실행 기록이다. FN-F3~F6은 이번 교차 검토 범위 밖이다.

REVIEW BB2-FIX-FN 0a46ecfa31e312bca5bac82b30bbf4c5e2d4e070 verdict=수정 필요
