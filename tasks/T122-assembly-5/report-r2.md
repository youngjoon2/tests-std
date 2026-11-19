# T122 r2 보고
- Instruction-Rev: 13
- task: T122-assembly-5 | round: 2 | status: done
- branch: task/T122-assembly-5 | commit: 660cc58dd19f3a0f1ce284f9d5751acba8d2cbb6 | gate: PASS
- base: b39fb308872f65cc5b106450ff63cba813e441ac
- 이어받은 r1: 88ca392fccec8adfc8eeb301c836ca9eba1c71f2

## 변경 요약

같은 Workspace·ConnectionService로 실행 조작 서비스를 하나 만들고 Studio, 실행 패널, 닫기 처리에 공유했다. 아래 영역의 검사 다음에 실행 패널을 등록했다. 문서 결정 뒤 로컬 관찰 멈춤과 대화 닫기를 진행하며 실행 operations와 대화 정리가 모두 끝나면 닫는다. 기다리는 동안 재닫기는 하나의 선택 대화로 처리한다.

T117 경미 F1·F2와 관찰 1도 반영했다. 작업공간/스냅샷 제거 미확인을 각각 검증하고, 정리 결과 대화의 응답 채널 소멸을 확인으로 처리하지 않는다. 대화 닫기 요청이 거절되면 원인·정리 미확인과 명시적인 종료 선택을 제공한다.

r1의 재현 시험은 실제 앱 조립을 거치는 정식 시험으로 합쳤다. r2 결정대로 시작 응답 적용 직후 자동 조회가 최대 한 번임과 이후 조회가 늘지 않음을 단정한다. 기존 r1 커밋에 이어 커밋했고 rebase하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | 변경은 crates/hbstudio/**와 Cargo.lock의 hbstudio 의존 목록 한 줄이다. Cargo.toml에도 hbs_view_run 경로 의존 한 줄만 추가했다. 조립 src 전체에서 금지된 IO 패키지 직접 참조 검색 결과 없음. |
| 2 등록·공유 | run_registration_shares_connection_and_control_and_retains_hidden_records: 첫 활성 problems, 실제 실행 탭 선택, 연결 전 비활성/요청 0, 상태 표시줄 연결 뒤 패널 시작 1회, 숨김·재표시 뒤 같은 패널 엔터티와 기록 ID 유지. |
| 3 시작 | 같은 시험에서 생성 직후 연결/시작/조회/취소/요약/끊기 0, 지식 조회 0, 가짜 LocalAppData 폴더 없음. 기존 시작 시험 통과. |
| 4 키 | assembly.rs의 키맵 등록 호출 목록과 순서를 기준 b39fb30과 대조해 일치함을 확인했다. 메뉴·상태 항목·앱 바인딩 추가 없음. 기존 키/IME/영역 이동 시험 통과. |
| 5 함께 보이는 안내 | run_registration_shares_connection_and_control_and_retains_hidden_records: 다른 안내 패널을 숨기고 새 글꼴 크기로 실제 glyph 기록을 새로 받아 같은 프레임에 연동 미검증, MCP mock 결과(실장비 결과 아님), 대역 fake-query-complete를 단정한다. |
| 6 기록·관찰 | stopped_record_closes_without_a_new_request_or_confirmation 및 위 등록 시험: 멈춘 기록/Watching 기록 모두 추가 확인 없이 닫힘. 가짜 시각 60초 뒤 원격 요청 수 불변. |
| 6 조회 대기 | held_query_closes_after_reply_without_another_query_cancel_or_disconnect: 첫 닫기는 대기, 응답 적용 후 자동 닫기, 조회·시작·취소·요약·연결/끊기 요청 수 불변. |
| 6 시작 대기(r2) | held_start_keeps_job_id_allows_at_most_one_query_then_never_queries_again: 첫 닫기 뒤 새 요청 0, 시작 응답의 공백 포함 job ID 보존, 조회 증가 0 또는 1, 나간 조회를 hold하면 계속 대기, 해제 뒤 자동 닫기, 이후 가짜 시각에도 수 불변. |
| 6 재닫기 | repeated_run_close_keeps_one_prompt_and_wait_or_leave_never_resends: X/종료 중복에서도 한 대화, 기다리기/떠나기 양쪽, description·경고, 재전송 없음. run_wait_prompt_defaults_to_wait_and_lost_response_keeps_the_window: 기본/취소 단추, 대화 한 번 생성, 응답 채널 소멸 때 대기 유지. |
| 6 대화와 함께 | conversation_and_run_wait_together_and_one_leave_choice_abandons_both: 두 완료 순서 모두 마지막 응답 전에는 유지, 한 선택창에서 두 대기를 포기할 수 있음, 대화 close 1회, 실행 재전송 0. |
| 6 문서 결정 우선 | document_cancel_and_save_failure_leave_run_observation_untouched: 문서 취소와 외부 변경에 따른 저장 실패 각각에서 Watching과 다음 조회 예약 유지, 닫기로 새 실행 요청 없음, 이후 정상 조회가 진행됨. |
| 결정 5·6의 비대기 | pending_result_file_request_is_not_a_close_operation: 관찰 멈춘 기록에서 RESULT 파일 작업 Waiting, 실행 operations 비어 있으면 즉시 닫기. connection_prepare_and_disconnect_are_not_added_to_close_waits: 연결 준비·명시적 끊기의 응답 hold를 기다리지 않고 닫기, 새 연결/끊기 요청 없음. |
| 7 기존 시험 | 기존 62개 hbstudio 단위 시험과 region_focus 3개의 단정·선택자 유지. 도우미에는 연결 backend 주입과 가짜 프로젝트 경로/시험 종료 정리만 보강했다. 다른 패키지의 소스·시험 변경 없음. |
| 8 사용자 점검표 | README의 실행 패널 사용자 확인 필요 — 10분: release 워크스페이스 빌드, normal/job-start-silent 사본, 연결·안내·진행/terminal/요약/취소, RESULT, 숨김, active job 재시작, 무응답 시작의 결과 불명/해소, DPI·좁은 하단을 적었다. r2의 추가 조회 한 번을 명시했다. |
| T117 F1 | each_unconfirmed_cleanup_path_requires_its_own_report: workspace만 NotNeeded, snapshot만 NotNeeded인 경우를 별도로 만든다. 다른 정리 경로는 성공이며 각 미확인 경로와 원래 close_summary를 확인해야 닫힌다. |
| T117 F2 | dropped_cleanup_report_is_not_acknowledgement_and_next_close_repeats_it: 결과 대화의 sender를 소멸시켜도 닫히지 않고, 다음 닫기에서 같은 결과를 다시 표시하며 명시적 확인 뒤 닫힌다. |
| T117 관찰 1 | rejected_conversation_close_exposes_cause_and_allows_explicit_exit_without_retry: backend가 Ended 없이 사라져 close가 거절됨. 원인·정리 미확인·경로 제공 안 됨을 표시, 기다리기 후에도 재전송하지 않으며 명시적 떠나기로 닫힘. |

새 실행 시험은 src/run_tests.rs의 10개, 추가 대화 회귀 시험은 src/conversation_tests.rs의 3개다. 공유 fixtures/run_control.rs를 한 번만 포함하고 그 안의 connection fixture를 재사용했다. 원격 횟수 비교에서 연결 직후 close=1은 기존 모델의 connect 준비 단계이며, 닫기 전후 그 수가 늘지 않는 것을 검사했다.

## 설계 결정과 이유

### 시작과 소유 순서

설정 Reload → KnowledgeSupply → ConnectionService → 같은 Workspace·연결의 RunControlService → ConversationService → LaunchService → 창·패널 조립 순서다. Studio는 연결과 실행 조작 엔터티를 표시 여부와 무관하게 보관한다. 실행 패널과 CloseGuard에 같은 실행 조작 엔터티를 넘긴다. 기존 생성 인자가 너무 늘지 않도록 연결·실행 조작을 내부 RunAssembly로 묶었다. 새 공개 접점이나 실행 조작 전용 시험 factory는 없다. 시험 backend는 기존 ConnectionService::with_backend로 넣는다.

| id | 영역 | 제목 | 생성 함수 | 처음 활성 |
|---|---|---|---|---|
| problems | Bottom | 검사 | hbs_view_problems::create | 예 |
| run | Bottom, 검사 다음 | 실행 | hbs_view_run::create | 아니오 |

상태 표시줄의 기존 connection 항목과 실행 패널 머리의 두 안내를 그대로 사용한다. 패널에 대역 표시를 복제하지 않는다.

### 닫기 상태 관계

```text
문서 확인 / 저장 / 저장 결과
 ├ 취소·저장 실패 → Idle, 실행 관찰과 대화 그대로
 └ 닫기 결정 → ServicesWaiting
    ├ 실행: stop_observing(로컬) → operations 완료 대기
    │        시작 대기 중 거절은 알림에서 재확인
    └ 대화: close 1회 또는 기존 Closing 대기 → Ended
       ├ 실행 완료 + 대화 정리 성공 → Closed
       ├ 실행 완료 + 대화 정리 실패·미확인·보고 없음
       │   → ServicesReporting → 명시적 확인 → Closed
       │                       └ 응답 소멸 → 유지, 다음 닫기 때 같은 보고
       ├ 대화 close 거절 → 원인·정리 미확인과 통합 선택
       └ 대기 중 다시 X/종료 → 통합 선택 하나
           ├ 기다리기 / 응답 소멸 → 대기 계속
           └ 기다리지 않고 닫기 → 두 대기를 포기 → Closed
```

실행 완료와 대화 완료를 독립적으로 추적한다. 선택창이 떠 있을 때도 실행 게시를 받으면 관찰 멈춤을 시도하지만 선택창을 겹치거나 자동으로 다른 확인창으로 바꾸지 않는다. 닫기에는 타이머·폴링·시간 한도가 없다. 실행/대화 엔터티 알림으로만 진행한다.

stop_observing은 로컬 조작을 큐에 넣은 뒤 새 스냅샷을 비동기로 게시한다. 제출 직전 Arc 스냅샷을 잠시 보관하여 그 오래된 빈 operations만 보고 닫지 않게 했다. 새 게시 뒤에는 operations로 완료를 판정한다. 연결 전환은 실행 서비스가 조회 예약을 해제하므로 별도 stop을 그 전환 뒤에 넣지 않는다. RESULT 전용 작업 목록이나 연결/끊기 자체는 닫기 대기 목록에 합치지 않는다. 조립 제품 코드에서 RunService 큐를 직접 쓰지 않는다. RESULT 비대기 시험에서만 공개 큐를 가짜 gate로 잡아 파일 작업의 Waiting을 재현한다.

**시작 응답을 기다리는 중에 닫으면 상태 조회가 한 번 더 나갈 수 있다.** r2에 승인된 유일한 예외다. 시작 응답을 적용한 첫 유효 게시에서 관찰을 멈추며 이미 나간 조회가 있다면 응답 적용을 기다린다. 이후 조회가 늘지 않음을 가짜 시각으로 검증했다. 모델 수명 계약으로 이 한 번을 없애는 후속 작업이 병합되면 이 예외를 조립 차수에서 제거해야 한다.

닫기 확정 때 CloseGuard는 문서·프로젝트·뷰 참조를 놓는다. 시험 플랫폼의 닫기 콜백이 창보다 오래 살아도 오래된 프로젝트 저장소를 붙들지 않도록 했다. 시험 종료에서는 전역 뷰도 해제한 뒤 실행기를 비워 가짜 상태 저장소 잠금을 풀고 Sandbox를 삭제한다.

### 선택 대화 문구

| 상황 | 본문 / 단추 |
|---|---|
| 실행 대기 | 남은 operation.description + “보낸 조작의 응답을 받지 않은 채 닫습니다. 그 조작은 다시 보내지 않으며 다음 실행에서 결과 불명이나 이전 시도로 남을 수 있습니다.” |
| 대화 대기 | “대화를 닫는 중입니다. 정리 결과를 아직 모릅니다. 기다리지 않고 닫으면 정리 결과를 확인하지 않고 창을 닫습니다.” |
| 둘 다 대기 | 위 두 본문을 한 대화에 표시 |
| 대기 선택 | “기다리기”(기본·취소) / “기다리지 않고 닫기” |
| 대화 요청 거절 | “대화 닫기 요청 실패: <원인>” + 정리 완료가 아님 + 알려진 작업공간/스냅샷 경로의 제거 미확인(없으면 경로 제공 안 됨), 같은 두 선택 |
| 대화 정리 결과 | 제목 “닫기 전 대화 정리 결과”, 원래 close_summary, “확인” 한 단추 |
| 결과 보고 없음 | “닫기 결과 제공 안 됨(정리 완료 아님)”, “확인” 한 단추 |

## gate 출력

검증 명령: .\ops\env.ps1 후 아래 명령을 그대로 실행했다.

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T122-assembly-5\brief.md
```

- 최종 gate PASS, exit 0, 242.5066363초.
- 로그의 시험 요약 148개 합계: 1,595 passed / 0 failed / 0 ignored. 각 시험 실행기가 보고한 시간 합계는 141.46초이며, gate 벽시계 시간과는 다르다.
- hbstudio 단위 시험: 기존 62 + 새 13 = 75개, 17.58초. region_focus 3개, 0.02초.
- format, clippy, 전체 워크스페이스 시험, 의존·라이선스·출처, 수정 경로 단계 전부 통과.
- 구현 중 메모리 backend의 connect 준비 close를 제외하지 않은 횟수 기대와 TestPlatform 전역 뷰의 저장소 잠금 잔류 때문에 개별 시험이 실패했다. 기존 모델 횟수의 기준을 바로잡고 시험 종료 소유자를 정리했다. 최종 gate에서 해당 시험들을 모두 다시 검증했다.
- r2 gate는 한 번 실행했고 PASS다. r1의 실패 재현은 별도 시험 파일을 남기지 않고 정식 앱 조립 시험으로 통합했다.
- git diff --cached --check 통과 후 위 커밋을 만들었다. 커밋 뒤 git status --porcelain은 비어 있다. 보호 경로 추가 변경이나 다른 작업자 파일 변경 없음.

최종 시험 요약과 gate 마지막 요약부 원문:

```text
test result: ok. 75 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.58s

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
licenses ok, sources ok
[gate] START paths
[gate] Paths: 12 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

공개 타입·시그니처 변경이나 새 접점 제안 없음. hbs_project 접점 2의 9·10.6·21·22절, 셸 접점 4, hbs_view_run::create를 소비한다. RunAssembly와 ClosingServices는 실행 파일 내부 구조다. 공유 fixture는 crates/hbs_project/fixtures/run_control.rs와 그 안의 connection.rs이며 수정하지 않았다.

## 지시서와 다른 점, 남은 것

r2의 승인된 변경대로 시작 응답 이후 자동 조회 최대 한 번을 허용했다. README·정식 시험·보고서에 모두 명시했다. 그 외 범위 변경 없음.

후속 후보:

1. 실행 기록의 대역 출처 보관. 현재 연결 상태 표시줄은 현재 세션의 대역 여부이며, 보관 기록에는 당시 실행 파일·대역 출처가 없어 재연결·재시작 후 과거 기록의 대역 출처가 유지되지 않는다. 모델·보관 형식 작업으로 남긴다.
2. r2에서 이미 후속 후보로 올린 모델의 닫기 수명 계약. 시작 응답을 적용·보관하되 새 자동 조회 예약을 하지 않는 계약이 병합되면 현재 한 번의 예외를 제거한다.

실제 앱·개발 대역·실제 에이전트를 띄우거나 실제 데스크톱 입력·스크린샷·다른 창 상태 읽기를 하지 않았다. 새 조립 시험은 GPUI TestPlatform과 메모리 backend만 사용했다. 실제 화면의 높은 DPI·좁은 배치와 release 실행 파일/개발 대역 수동 점검은 README대로 사용자 확인 필요다.

개별 실패 시험이 남긴 가짜 자료는 target/t074-tests 아래에 있다. 최종 PASS 시험은 Sandbox를 정상 삭제했다. 이후 잔여 가짜 폴더 일괄 삭제 명령이 자동 승인 검토에서 거절되었다. 반환 사유는 “blocked by policy”뿐이며 상세 사유는 없었다. 삭제 명령은 실행되지 않았고 마지막 확인에서 이 폴더 아래 디렉터리 65개가 남았다. 이 잔여물과 검증 로그는 target 아래 비커밋 생성물이며, 소스 작업 트리는 깨끗하다. 삭제 거절을 우회하거나 사용자의 프로세스를 종료하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 hbs_view_run 경로 의존 한 줄을 crates/hbstudio/Cargo.toml 일반 의존에 추가하고 Cargo.lock의 hbstudio 의존 목록에 같은 항목 한 줄을 추가했다. 새 외부 크레이트, dev 의존, 설정 변수, 환경 변수, fallback 없음. 외부 코드 복사 없음. 기존 GPUI(Apache-2.0)의 시험/종료 API와 저장소 공용 메모리 fixture를 사용했다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 실행 패널의 연동 미검증·MCP mock 안내와 현재 연결의 대역 표시를 유지했다. 창 닫기·관찰 멈춤을 job 취소나 종료로 표시하지 않고, 취소 수락을 terminal로 바꾸지 않는다. 응답 없이 떠난 조작은 성공·미전송으로 판정하지 않는다(문서 04 §5·§6, 문서 05 §4; HC-097·168·222). 보관 job의 다시 관찰과 mock 응답은 여전히 연동 미검증이며 실제 HW 결과의 증거가 아니다.

## 매니저에게 요청

현재 구현의 접점 변경·새 의존 승인 요청이나 차단 질문은 없다. 위 두 후속 후보를 유지해 달라. 실행 기록의 출처 보관과 모델 닫기 수명 계약은 범위 밖이라 수정하지 않았다.

## 사용자 지시

> [dev-b] T122 r1: D:\hbstudio-wt\coord\tasks\T122-assembly-5\brief.md를 읽고 수행

> [dev-b] T122 r2: D:\hbstudio-wt\coord\tasks\T122-assembly-5\fix-r2.md를 읽고 수행

