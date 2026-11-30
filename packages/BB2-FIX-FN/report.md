# BB2-FIX-FN 보고

- rev: 21 | package: BB2-FIX-FN | status: done
- branch: pkg/BB2-FIX-FN | commit: 0a46ecfa31e312bca5bac82b30bbf4c5e2d4e070 | gate: PASS

## 변경 요약

| 결함 | 판정과 근거 | 커밋 | 회귀 시험 |
|---|---|---|---|
| FN-F1 | 고침. AI 팩 문제에 자리 역할과 시스템 원인이 남는다. 사유 문자열, 에이전트가 준 절대 경로, 구조를 모르는 기록 JSON까지 성공 사실의 같은 가림을 지난다. 로컬 팩 관리자는 원래 경로를 보인다. | `cc3054d431590eee4629e6fe85db1c49e29c6236`. 조립·전체 동작 시험 `8e8157d4`, `69b6676d`. 프로젝트 안의 오류 원문 보존 `0a46ecfa` | `all_fact_encodings_mask_absolute_paths_including_embedded_and_opaque_fields`, `unreadable_pack_facts_name_the_role_and_keep_the_system_cause`, `the_facts_of_every_operation_are_the_columns_members_in_order`, `the_packs_are_the_pack_managers` |
| FN-F2 | 고침. 원본 핸들로 이름을 옮기고 같은 핸들로 삭제를 예약한다. 다른 작성자가 원래 이름에 쓴 파일의 바이트가 남는다. | `f4299dc0895b40039cdeadeb289003840aab2c64`. 내보내기 서식 `e365e50b` | `rollback_deletes_the_held_object_and_keeps_a_new_owner_of_the_name` |
| UI-F8 | 고침. 프로젝트 상대 인자의 최종 위치를 프로젝트 뿌리와 구성요소별로 견준다. 새 파일도 기존 조상을 확인한다. 대화 폴더 거부 사유와 절대 경로를 허용한 칸의 동작을 유지한다. | `ea9f708c360dad70561448c95d47199aa397e711` | `project_arguments_check_the_resolved_destination_including_new_files`, `unavailable_operations_say_the_reason_of_their_command_and_of_their_paths` |
| FN-F3 | 고침. 큰 첫 항목 하나를 실은 쪽에서 잘린 글과 배열을 표시하고 전체 개수를 보존한다. 채널 및 MCP 한도를 모두 지키면서 다음 오프셋이 2에서 3으로 전진했다. | `e54802b6` | `an_oversized_first_record_or_test_is_returned_and_advances` |
| FN-F4 | 고침. 기록 쪽의 증거만 두 언어로 만들고, 해당 쪽의 입력 사본마다 테스트 ID 표를 한 번 만든다. 테스트 목록은 줄 한도를 처음 넘기는 항목에서 멈춘다. 두 조회는 배경에서 가공과 직렬화를 마친 뒤 같은 카드에 결과를 적용한다. | `7ee893c1` | `a_record_page_formats_only_its_own_verdicts`, `streamed_test_rows_stop_after_the_first_overflow_and_match_the_full_prefix` |
| FN-F5 | 고침. 설명서에 이미지 참조가 있는 계획의 고정 해시 검사, 미사용 이미지의 통과 의미, 기록 머리의 이름과 해시를 구분했다. 같은 대체 이미지로 두 계획의 실행 결과와 머리를 대조했다. | `9b998411` | `image_override_instructions_identify_the_plan_reference_and_recorded_digest`, `image_override_hash_is_recorded_and_a_profile_pin_still_refuses_it` |
| FN-F6 | 고침. 시험 상대가 보낸 첫 stderr 바이트를 호스트가 받은 뒤에만 무응답 요청의 기한을 시작한다. 종료·회수와 넘친 출력의 종류별 집계도 검사한다. | `55c19237` | `without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit` |

## 수용 기준별 근거

- FN-F1, FN-F2, UI-F8의 수정 전 시험은 각각 내보내기 결과의 외부 경로, 복제 핸들이 남은 롤백의 실패, 프로젝트 바깥으로 해석된 인자의 허용을 잡았다. 수정 후 같은 세 시험이 통과했다.
- FN-F3에서 9,000개 증거 행을 가진 테스트와 긴 한글 진단을 가진 기록을 각각 반환했다. 시험은 첫 항목, 두 줄 한도, 원래 개수, 다음 오프셋을 확인한다.
- FN-F4의 수정 전 증거 포매터는 8행인 쪽에서 11번 호출됐다. 수정 후 호출 수가 반환 행 수와 같았고 마지막을 지난 쪽에서는 0이었다. 긴 제목을 가진 테스트 400개의 경우 기존 전체 인코딩과 결과가 같았고 방문한 행 수는 반환 수보다 하나 많았다.
- FN-F5의 계획은 같은 고정 해시와 대체 파일로 이미지를 쓰면 `image-digest-mismatch`, 쓰지 않으면 종료 코드 0을 냈다. 두 기록 머리에서 대체 파일의 해시를 확인했다. FN-F6의 시험은 기한 시작 시점에 stderr가 비어 있던 옛 순서를 검출했다.
- 위의 수정 전·후 결과는 개별 Cargo 시험의 실행 출력에서 확인했다. 핵심 gate 원문은 `target/bb2-fix-fn/core-two.log`에 있다. 합의한 범위에서 결과 보기의 공개 입구 하나와 해당 모듈 및 시험을 고쳤다.

## 설계 결정과 이유

- AI에 보내는 팩 문제는 역할과 원인을 개별 값에서 조립한다. 프로필·벤치·실행 이력의 오류 문구는 알려진 프로젝트 경로를 상대 표기로 바꿔 원인을 보존한다. 자유 형식 텍스트와 불투명 JSON에서 절대 경로의 끝을 추측하면 이름 일부가 남을 수 있어 해당 문자열을 통째로 가린다. 프로젝트 파일은 상대 경로로 표기한다.
- Windows 삭제 예약은 기존 파일 핸들의 접근 권한을 쓴다. 옆 이름이 이미 차 있거나 삭제 예약이 거부되면 실제로 남은 위치와 시스템 원인을 알린다.
- 한 항목을 줄인 쪽은 `truncated: true`를 쓰고, 생략한 배열의 원래 크기를 `<필드>_count`에 남긴다. 빈 쪽을 다시 요청하는 순환을 허용하지 않는다.
- 결과 보기와 AI는 판정 사건을 같은 순서로 해석한다. 같은 step이 여러 테스트에 나타날 수 있어 앞 테스트들이 소비한 사건을 고려한다.

## gate 출력

최종 실행에서 Cargo가 보고한 통과 시험은 2,509개다. gate를 통과한 작업 트리와 최종 커밋의 base 대비 변경 바이트가 같음을 확인했다.

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

판정과 다른 구현은 없다. 첫 전체 시험에서 기존 `hbs_assist`의 파이프 동시 요청 시험이 대기해 해당 시험 프로세스를 종료했다. 단독 재시도와 전체 재실행에서 통과했다. 기본 병렬 재실행에서 기존 Modbus TCP 적합성 시험과 제어 파이프 안전 작업자 시험이 각각 한 차례 응답 기한을 넘겼다. 최종 gate는 해당 PowerShell 프로세스에만 `RUST_TEST_THREADS=2`를 주었다. 시험을 빠짐없이 실행했고 Cargo 작업 수와 각 시험의 기한은 바꾸지 않았다. GUI 지연 시간은 실측하지 않았다. FN-F4의 검증 근거는 배경 실행 경로와 실제 가공 행 수다.

## 의존성과 lock 변경

없음. 기존 Windows API와 기존 JSON 인코더를 사용했다.

## 리드에게 요청

차단 세 건의 별도 검토용 커밋을 `status.md`에 기록했다.

REPORT BB2-FIX-FN 0a46ecfa31e312bca5bac82b30bbf4c5e2d4e070 gate=PASS
