# T122 r1 보고
- Instruction-Rev: 13
- task: T122-assembly-5 | round: 1 | status: blocked
- branch: task/T122-assembly-5 | commit: 88ca392fccec8adfc8eeb301c836ca9eba1c71f2 | gate: FAIL

## 변경 요약

지정 기준 b39fb308872f65cc5b106450ff63cba813e441ac에서 작업 브랜치를 만들고 필독 접점·기존 조립·닫기 및 이전 리뷰를 확인했다. 시작 응답 대기 중 닫기라는 수용 기준을 현재 실행 조작 접점으로 보장할 수 없는 경합을 발견했다. 지시서 결정 1·범위 밖의 “모자라면 멈추고 보고한다”와 AGENTS.md 7절에 따라 제품 변경을 중단했다.

변경은 crates/hbstudio/tests/run_close_contract.rs 한 파일이다. 기존 공유 fixture를 읽어 사용하는 창 없는 시험이며 모델·뷰·셸·매니페스트·lock·기존 시험은 바꾸지 않았다. 수용 조건의 실패를 검출하는 중간 커밋이며 병합 가능한 완료 구현이 아니다.

## 수용 기준별 근거

| 기준 | 결과·근거 |
|---|---|
| 1 경계 | 변경 한 파일이 crates/hbstudio/** 안에 있다. 매니페스트·lock 변경 없음. |
| 2 등록과 공유 | 미구현. 실행 서비스 조립과 패널 등록 전에 접점 부족으로 중단. |
| 3 시작 / 4 키 / 5 안내 | 제품 변경 없음. 새로운 조립의 수용 검증은 미완료. |
| 6 창 닫기 | close_during_start_must_stop_observation_before_the_first_query가 실패한다. 아래 재현 참조. 나머지 새 닫기 경로 미구현. |
| 7 기존 시험 | 기존 단정·선택자·파일 변경 없음. gate의 기존 hbstudio 단위·region_focus 결과는 아래 원문에 기록. |
| 8 사용자 점검표 | 미작성. 실행 파일을 띄우지 않았다. |
| 9 보고 | 차단 원인·접점 요청·시험/gate 결과를 기록. gate PASS 및 완료 요건 미충족. |
| 추가 T117 F1·F2·관찰 1 | 아직 수정하지 않음. 정리 경로 각각의 독립 시험, 결과 대화 응답 소멸 시험, 대화 닫기 거절 후 탈출 경로 모두 후속 회차에 남음. |

## 설계 결정과 이유

### 재현과 실패 방식

시험은 공개 fixtures/run_control.rs의 Harness/Peer를 그대로 쓴다. 실제 창·프로세스·에이전트·장비·sleep은 없다.

1. 저장 CSV와 메모리 연결을 준비한다.
2. 시작 응답을 hold한다. Start / Waiting과 원격 요청 횟수 [연결 1, 시작 1, 조회 0, 취소 0, 요약 0]을 확인한다.
3. 문서 닫기 결정이 끝난 시점에 해당하는 stop_observing을 호출한다. 현재 모델은 NotWatching(관찰 중인 job 없음)으로 거절한다.
4. 단순 한 번 호출로 끝내지 않고, 이후 RunControlService의 **모든 게시 알림**에서도 stop_observing을 다시 호출한다. 조립부가 뒤늦게 관찰 가능 상태를 보고 멈추는 방법도 검증하기 위해서다.
5. 시작 응답만 푼다. 새 원격 조회를 보내지 않아야 하지만 실제 횟수는 [1, 1, **1**, 0, 0]이다.
6. 새 조회도 hold되어 있으므로 이 응답을 기다리면 시작 응답을 받은 뒤에도 창을 닫을 수 없게 된다. 시험은 자기 gate를 풀고 저장소 임차를 해제한 뒤 요청 수 단정에서 실패한다.

구현 근거:

- crates/hbs_project/src/run_control.rs:456의 stop_observing은 이미 Watching인 기록이 있어야 동작한다. 시작 응답 대기 중에는 기록이 Stopped이고 job ID가 없다.
- 같은 파일 actions(854행 이후)는 Start/Resume 등 조작 중에는 stop도 InProgress로 거절한다.
- crates/hbs_project/src/run/mod.rs:705~708에서 시작 응답을 적용하면 Watching과 즉시 조회 가능 시각이 생긴다.
- RunControlService::finish → refresh는 schedule(674행)을 먼저 부르고, publish(734행)는 백그라운드 준비 뒤 엔터티 알림을 보낸다. 따라서 알림을 받아 멈추는 조립부보다 조회 제출이 먼저 실행될 수 있다. 시험의 실제 요청 기록으로 이 경합을 확인했다.

공개 조작은 정상 실행 패널의 동작에는 유효하지만, “닫기로 결정한 뒤 새 조회가 나가지 않음”이라는 별도 수명 계약은 제공하지 않는다. 타이머·폴링·서비스 재생성·끊기·원격 취소로 우회하지 않았다. 조립부에서 별도 RunService 큐 조작으로 실행 정책을 복제하는 방식도 채택하지 않았다. 해당 우회는 공유 operations로 닫기를 판정하는 계약 밖의 동기화가 필요하다. 또한 10.6·21.5절의 직렬 큐 계약상 기존 RESULT·연결 동작 뒤에 정지 조작이 대기할 수 있어 결정 5·6의 비대기 조건도 고려해야 한다. 이 추가 경우는 별도로 재현하지 않았으며, 차단 판단의 실측 근거는 위 시작 응답 시험이다.

### 요청하는 닫기 관계

아래는 구현 결과가 아니라 다음 작업에 필요한 관계다.

```text
문서 결정
 ├ 취소 / 저장 실패 → 관찰 유지
 └ 닫기로 결정
    ├ 실행: 새 조회 예약 차단 → 이미 보낸 응답 적용·보관 → operations 비움
    │        ↑ 현재 접점으로 Start 대기 중 보장 불가
    └ 대화: close 한 번 → Ended / 거절 이유·정리 미확인 표시
       둘 다 끝나면 닫기; 기다리는 중 재요청은 통합 선택 대화 하나
```

등록 예정은 run / Region::Bottom / 실행 / hbs_view_run::create이며 검사 다음이다. 시작 예정은 설정 Reload → 지식 공급 → 연결 → 같은 Workspace·연결의 RunControlService → 대화·실행 줄 → 창 조립이다. Studio·실행 패널·닫기 처리에서 같은 실행 조작 엔터티를 쓰는 요구는 변경하지 않았다. 실제 등록이나 소유 코드에는 아직 반영하지 않았다.

선택 대화 문구도 미구현이다. 다음 회차에서 지시서 원문대로 “기다리기”(기본) / “기다리지 않고 닫기”, 남은 조작 description 및 “보낸 조작의 응답을 받지 않은 채 닫습니다. 그 조작은 다시 보내지 않으며 다음 실행에서 결과 불명이나 이전 시도로 남을 수 있습니다.”를 기존 대화 문구와 함께 사용해야 한다.

## gate 출력

검증 명령: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T122-assembly-5\brief.md`.

- 최종 gate: FAIL [tests], exit 1, 150.5200621초. inputs/toolchain/format/clippy를 지나 시험에서 중단했다. dependencies/paths 단계는 실행되지 않았다.
- 로그에서 시험 요약 124개를 집계하면 1,574 passed / 1 failed / 0 ignored다. gate가 멈췄으므로 뒤의 doctest까지 마친 전체 PASS 수가 아니다.
- 기존 hbstudio 단위 62개: 13.67초, 통과. region_focus 3개: 0.02초, 통과.
- 새 수용 시험 1개: 0.03초, 실패. 메모리 backend의 조회 수 0 대 1 불일치다.
- 첫 gate도 같은 실패였고 447.8816688초였다. 그 뒤 즉시 거절 자체를 요구하던 단정을 제거해 미래의 유효한 관찰 멈춤 구현도 통과할 수 있게 하고 최종 gate를 다시 실행했다. 최종 시험은 반환값을 진단에 남기며 새 조회가 없는지만 요구한다.
- git diff --cached --check 통과 후 위 커밋을 만들었다. 커밋 변경은 crates/hbstudio/tests/run_close_contract.rs 한 파일뿐이며 git status --short 출력이 비었다. 범위 밖 변경 없음은 git으로 별도 확인했다.

최종 gate의 시험·실패 부분과 마지막 요약부 원문:

```text
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.67s

     Running tests\region_focus.rs (target\debug\deps\region_focus-d5ae41dcaefee108.exe)

running 3 tests
test shift_tab_wraps_inside_the_current_region ... ok
test tab_wraps_inside_the_current_region ... ok
test dynamic_and_empty_regions_do_not_need_a_copied_handle_list ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests\run_close_contract.rs (target\debug\deps\run_close_contract-d89dddaacbd2e3b3.exe)

running 1 test
test close_during_start_must_stop_observation_before_the_first_query ... FAILED

failures:

---- close_during_start_must_stop_observation_before_the_first_query stdout ----

thread 'close_during_start_must_stop_observation_before_the_first_query' (23184) panicked at crates\hbstudio\tests\run_close_contract.rs:47:5:
assertion `left == right` failed: closing must retain the start reply without submitting a new query; initial stop: Err(Rejection { kind: NotWatching, description: "관찰 중인 job 없음", original: None })
  left: [1, 1, 1, 0, 0]
 right: [1, 1, 0, 0, 0]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    close_during_start_must_stop_observation_before_the_first_query

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

error: test failed, to rerun pass `-p hbstudio --test run_close_contract`
[gate] FAIL [tests]: cargo failed (exit 101)
gate_exit=1 seconds=150.5200621
```

## 접점

변경하거나 새로 제안한 공개 타입·시그니처는 없다. RunControlService::stop_observing, snapshot().operations, observe 알림을 소비하는 시험만 추가했다. 공유 fixture는 crates/hbs_project/fixtures/run_control.rs이며 그 안의 connection.rs도 그대로 사용했다.

## 지시서와 다른 점, 남은 것

완료 대신 blocked다. 지시서가 전제한 현재 표면만으로 새 조회 없는 닫기를 보장할 수 없어 중단했다. 실행 패널 등록·서비스 소유·통합 닫기·대화 거절 출구·T117 F1/F2·README 점검표는 아직 반영하지 않았다. 실패 시험을 ignore하거나 기존 동작에 맞춰 기대값을 1로 낮추지 않았다.

후속 후보: 지시서 문제 2의 실행 기록 대역 출처. RunRecord와 보관 파일에 어느 실행 파일·대역 세션에서 온 기록인지 없어, 끊고 다른 실행 파일에 연결하거나 재시작하면 이전 대역 출처가 화면에 남지 않는 문제는 별도 모델·보관 형식 작업이 필요하다.

실제 실행 파일·에이전트·장비를 띄우거나 데스크톱 입력·화면·창 상태 읽기를 하지 않았다. 실제 배치·높은 DPI·개발 대역과의 수동 확인은 사용자 확인 필요다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트와 lock은 그대로다. 기존 dev 의존 및 저장소의 공유 메모리 fixture를 path로 사용했다. 외부 소스 복사·외부 크레이트 추가 없음.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 재현은 Studio 내부 조회 예약 순서와 공개 메모리 backend에 대한 것이다. 실제 hilbench 동작의 증거로 쓰지 않는다. 문서 04 §5·§6, 문서 05 §4 및 HC-097·168·222의 경계는 바꾸지 않았다.

## 매니저에게 요청

hbs_project 담당의 별도 접점 작업이 필요하다. 필요한 기능 계약은 다음과 같다.

- Start/Resume 등 조작이 대기 중이거나 아직 Watching 기록이 없어도, 닫기를 결정한 순간 새 조회 예약을 차단할 수 있어야 한다.
- 이미 보낸 응답을 정상적으로 적용·보관하고, 그 적용이 자동 조회를 다시 켜지 않아야 한다. 시작·취소·조회·끊기 등을 새로 보내거나 강제로 끝내서는 안 된다.
- 조립부가 같은 실행 조작 엔터티의 완료 알림과 operations를 통해 닫기 대기 완료를 판정할 수 있어야 한다.

타입과 구현 방식은 담당자가 정한다. 해당 표면이 확정·병합된 기준과 수정 전달을 받으면 남은 T122 구현을 이어갈 수 있다. 현재는 scope 밖의 모델이나 접점을 고치지 않았다.

## 사용자 지시

> [dev-b] T122 r1: D:\hbstudio-wt\coord\tasks\T122-assembly-5\brief.md를 읽고 수행

