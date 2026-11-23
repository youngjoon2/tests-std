# S47-X 정리 보고
- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: 29eac2d3bc7d07259f0007edebd0d85efb1da45b | gate: PASS

## 변경 요약

| 항목 | 변경 및 근거 |
|---|---|
| A1, A6 | 호출이 없던 MenuEntry::is_enabled를 제거했다. FontSize 생성자의 범위를 MIN/MAX와 공유한다. 가상화 탐침 getter는 유지한다. |
| A2~A4 | 실행 패널의 결과 불명 중복 상수와 결과 화면의 시험 전용 표를 제거했다. 실행 결과·불완전·불일치 행의 글과 경고 아이콘은 그린 프레임으로 확인한다. 계획 위치·시계 이름은 모델이 제공한다. 그림과 PlanInterval 공개 표면에서 같은 값을 읽는다. |
| A7 | 일반 의존 여섯 개를 제거했다. driver_std의 futures, engine_client와 station과 transport의 schema, link의 plan, simhost의 script는 해당 소스에서 참조가 없다. link와 station의 사용하지 않는 fixture 전달도 지웠다. |
| A8, A9 | engine의 text, runs의 wire와 futures, simhost의 text는 시험에서만 참조해 dev로 옮겼다. diagram·problems 뷰의 testkit과 hbstudio의 plan은 시험에서도 참조하지 않아 지웠다. |
| A10, A11 | workspace.dependencies의 simhost·cli·driver_std·hbstudio는 이 alias를 상속하는 곳이 없었다. root의 workspace 멤버는 보존했다. 다섯 뷰의 주석을 실제 fixture 전달 경로와 맞췄다. |
| A12~A15 | 문서 IO 낱말, DerivedState의 낱말과 아이콘 선택, Value의 표시를 모델·키트 경계에 따라 합쳤다. sim이 쓰는 HBT 값 읽기는 catalog가 내는 같은 구문 해석을 사용한다. 기술 파일 파서에는 접근하지 않는다. |
| A21, 문서 | 이미 끝난 단계와 시험 도우미 원천의 설명을 고쳤다. pre-pivot의 원래 위치, fixture를 실제 읽는 시험과 계약의 표면을 문서에 반영했다. |
| C1, C2 | 저장이 접수되면 현재 원문 뷰의 조합을 확정하고 그 뒤 바이트를 모은다. 종료는 앞선 쓰기와 마지막 세션 쓰기의 완료를 관찰한다. |
| B1~B4 | plan-validation, rig-journal, safety-round, stream-barrier의 손 기준을 각각 저장 계획 검증, 별도 프로세스 관찰, 제어 입력 시각, 표본·장벽 시험이 읽는다. |

## 수용 기준별 근거

| 시험 / 바뀌면 실패하는 동작 | 단언 |
|---|---|
| save_includes_a_pending_hangul_syllable | IME가 보호한 Ctrl+S가 조합을 유실하거나 접수한 저장에서 마지막 한글을 누락·중복하면 실패한다. |
| closing_during_a_prior_layout_write_waits_for_the_final_session | 먼저 접수된 배치 쓰기 하나만 기다리고 종료하면 마지막 세션이 디스크에 없어서 실패한다. |
| plan_validation_follows_the_hand_cases_and_preserves_previous_plans | 손 사례의 거절 종류·채널·시간 합을 바꾸거나 거절로 이전 안전 계획을 훼손하면 실패한다. |
| reopening_discards_the_saved_plan_and_its_revision | 다시 열고 이전 계획이 실행되거나 다음 판이 이어지면 실패한다. |
| safety_round_hand_cases_use_the_ingress_clock_for_requests_and_eof | kick·취소·credit·연속 안전·EOF에서 기준 시각을 재설정하거나 일반 호출 뒤에도 이전 시각을 쓰면 실패한다. |
| hand_stream_barriers_order_samples_and_distinguish_loss_from_dropped_logs | 장벽이 보류 표본을 앞지르거나 무손실 넘침을 로그 손실과 같이 처리하면 실패한다. |
| overflowing_a_lossless_stream_runs_stored_safety_before_exit | 무손실 큐가 찼을 때 입력 EOF까지 안전 계획을 미루거나 저장 계획을 건너뛰면 실패한다. |
| serving의 rig-journal 사례 | 손 표에 명시한 쓰기 순서, 금지 동작, 오류 응답, 끝 처리, 표본 순서·내용·시계가 다르면 실패한다. |
| view_results의 기존 결과 프레임 시험 | 불완전·일치하지 않음 행의 실제 표시와 경고 아이콘이 바뀌면 실패한다. |

## 설계 결정과 이유

IME가 편집 중인 키를 처리하는 경우와 셸이 실제 접수한 저장 명령을 구분한다. 기존 포커스 이탈은 조합을 확정하고, 소스 주인이 아닌 이동 요청은 편집 계약대로 조합을 보호한다. 종료 때 idle 통지를 받으면 최신 쓰기가 끝났는지 다시 검사한다. 쓰기 중 새 요청이 합쳐지는 경우도 이 조건을 거친다.

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

실제 OS IME와 눈으로 보는 포커스·화면은 소유자 확인 필요다. 정리 판정대로 A5와 A6의 탐침, A18~A20의 손 값 및 시험 도우미, A22의 플랫폼 오류 경로, 이후 단계와 공개 계약 표면은 남겼다. A16~A17의 입력 및 따라가기 처리 통합은 뒤로 미뤘다.

## 의존성과 lock 변경

위 표 A7~A10의 기존 멤버 의존 목록만 변했다. 새 외부 크레이트와 가져온 코드는 없음.

## 리드에게 요청

없음.

## S3-BF 묶음 C 동결

커밋 29eac2d3bc7d07259f0007edebd0d85efb1da45b. hbs_wire.md 14.2절에 계약 33a~33d의 장비·제어 통로와 3단계 기록 바이트, 그 소비자를 적었다. COM 제어선 네 값은 손 대화록과 코덱까지이며 터널 제품은 생략을 확인했다. kick·health 선언을 넣은 손 기술 파일은 제품 드라이버 프로세스까지 갔다. 선언하지 않은 제품 템플릿에서 kick 바이트나 실제 워치독 결과를 주장할 수 없다. 4단계의 탐색·벤치 제어·안전 요청, 5단계의 디버그는 기존 바이트를 보존해 더하고 해당 단계 끝에 동결한다. 드라이버와 transport 문서는 그 한계 절을 가리킨다. S3-BF에서 코드·시험·손 대화록은 변경되지 않았다.

리드에게 요청: 병합할 때 등록부의 묶음 C 및 ACC-3.13 첫 절 상태를 갱신한다.

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

REPORT S47-X 29eac2d3bc7d07259f0007edebd0d85efb1da45b gate=PASS stage=CLN
