# BB2-FIX-FN 수정 회차 보고

- rev: 21 | package: BB2-FIX-FN | status: done
- branch: pkg/BB2-FIX-FN | commit: 9331d60fcf63805e47763c724a77d29716c72b28 | gate: PASS
- 교차 검토 기준 커밋 `0a46ecfa31e312bca5bac82b30bbf4c5e2d4e070`

## 변경 요약

- **J68 · FN-F1 · `803d0ca24d41cd9a78ce8d1830eb96ceb7ea4563`**. F3을 고쳤다. 전송기와 쪽 크기 계산기가 프로젝트 제목·원문·값을 그대로 직렬화한다. 판정에 따라 F1의 프로젝트 제목 속 UNC는 원문으로 유지한다. 앱은 팩 자리, 진단, 내보내기 대상 등 자신이 만드는 위치를 구조화된 경로에서 상대 이름이나 역할로 표시한다.
- **J69 · UI-F8 · `9331d60fcf63805e47763c724a77d29716c72b28`**. F2를 고쳤다. 프로젝트 경로와 상대 경로를 허용하는 칸의 대상을 열고 그 핸들의 최종 위치를 검사한다. 문서와 변환 입력은 그 핸들로 읽고, 저장은 선택한 대상의 바이트를 비교한다. 새 파일에는 확인한 부모와 덮어쓰기 없는 게시를 쓴다.

## 수용 기준별 근거

| 관찰한 동작 | 시험 |
|---|---|
| `Mode // nominal`, 한글 레이블 직후의 UNC, 드라이브 경로가 든 제목의 UTF-8 바이트가 목록 쪽을 만들어 전송한 뒤에도 일치한다. | `project_test_titles_survive_both_page_measurement_and_encoding` |
| AI 팩 사실은 팩 자리의 역할과 시스템 원인을 보이고 로컬 팩 관리는 원래 위치를 보인다. 프로젝트 파일 진단은 두 언어에서 외부 파일 이름을 숨기고 시스템 원인을 보존한다. | `unreadable_pack_facts_name_the_role_and_keep_the_system_cause`, `the_packs_are_the_pack_managers`, `a_host_diagnostic_names_the_project_file_role_and_keeps_the_system_cause` |
| 프로젝트 전용 칸과 상대·절대 겸용 칸 모두 예비 검사 뒤 외부로 바뀐 연결을 ‘프로젝트 밖의 경로’로 거부한다. 핸들을 획득한 뒤 연결이 바뀌면 원래 파일을 반복해서 읽는다. | `project_reads_use_the_object_checked_after_open` |
| 문서 서비스의 비동기 열기가 대기하는 동안 파일 연결을 바꿔도 열린 문서의 바이트는 처음 선택한 파일의 것이다. | `selected_document_reads_the_handle_after_the_link_changes` |
| 엔진에 보낸 첫 테스트의 경로가 선택된 최종 위치이고 다이제스트는 보존된다. 다른 테스트 파일의 전송 값도 비교한다. | `a_run_of_two_files_an_image_and_real_speed_is_the_hand_transcripts_start` |
| FN-F2 롤백은 교차 검토에서 해결 판정을 받았다. 같은 이름을 새로 얻은 파일의 보존도 이번 gate에서 다시 확인했다. | `rollback_deletes_the_held_object_and_keeps_a_new_owner_of_the_name` |

## 설계 결정과 이유

- 프로젝트 내용은 출처를 아는 생산자가 그대로 전달한다. 호스트가 만든 진단에서는 문장을 조립하기 전에 위치 필드의 표시 이름을 고른다.
- 문서 탭과 목록에는 작업공간의 경로 표기를 유지한다. 실제 파일 작업은 열린 대상과 그 최종 경로의 부모 핸들을 사용한다. 가져오기 제안의 부모는 검토가 끝날 때까지 유지한다.
- 엔진은 별도 프로세스다. 실행 패널에서 검증한 파일을 열고 시뮬레이션·벤치 실행 요청에는 핸들의 최종 이름과 다이제스트를 싣는다. 패널은 엔진이 시작을 알리거나 시작 시도가 끝날 때까지 대상을 보유한다. 사람이 누르는 재실행에는 앞선 AI 요청의 경로 선택을 물려주지 않는다.

## gate 출력

시험 환경을 변경하지 않고 기본 설정으로 핵심 gate를 실행했다. 첫 실행은 수정 중 읽기 API가 바뀌어 시험 컴파일에서 멈췄다. 둘째 실행은 기록 내보내기의 새 시스템 오류 표기에서 `surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language`가 실패했다. 기록 폴더의 최종 위치를 구할 때 기존 이중 언어 경로 오류 처리를 거치도록 고쳤다. 셋째 실행에서 2,571개 시험이 통과했다.

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

미해결 검토 결함 없음. 별도 조립 시험 실행 중 기존 시험 두 개가 각각 한 번 15초 대기 기한을 넘겼다.

- `aic_p::look::an_invalid_setting_11_is_in_the_status_bar_and_is_off` 1회
- `aic_p::cards::the_persons_answers_and_revoke_reach_the_model` 1회

두 시험은 같은 기본 설정의 조립 시험 재실행과 최종 핵심 gate에서 통과했다. GUI와 실장비 시험은 수행 범위 밖이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음.

REPORT BB2-FIX-FN 9331d60fcf63805e47763c724a77d29716c72b28 gate=PASS
