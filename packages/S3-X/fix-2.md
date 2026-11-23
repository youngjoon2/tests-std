# S3-X 둘째 수정 회차 (판정 70절)
- reviewed_commit: 9d9c86da5a0e2bbea1a9c134f7a6ff9209291b32 | 확인: `verify-1.md`(19/20 해결, B F1 부분, 새 경미 N1~N8)

주도 세션의 판정이다(`D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 70절). 받아들인 것만 고친다. 고치는 방법은 네가 정한다. 실패 방식은 `verify-1.md`의 같은 번호에 있다. 같은 worktree와 가지에 커밋을 더한다. 범위는 `scope.txt` 그대로다.

## 고칠 것
1. **`hbs safe`의 close 틈(안전).** `crates/hbs_cli/src/bench/recovery.rs:314` 근처: 확인(settle)이 실패하거나 끝 상태가 정해지지 않은 장비에는 `device.close`를 보내지 않고 EOF로 저장된 안전 계획을 실행하게 한다(K6과 같은 규칙). 시험: 확인 실패 뒤 EOF로 계획이 한 번 실행되고 close가 없음(루프백 상대의 일지로).
2. **B F1의 남은 틈.** `hbs_engine/tests/stage_three/positions.rs`: (1) 준비 위치의 기대를 모양마다 하나로(시뮬레이션은 오류와 그 코드, 연습은 판정 38·K1의 코드). (2) 본문의 EOF 아닌 결함은 끝 상태(확인 읽기가 돌았고 그 결과)도 단언한다. (3) 정리 위치는 종료 코드를 단언한다. (4) `cleanup_continues_after_a_failed_or_interrupted_first_action`을 연습 모양에서도 돌린다. `verify-1.md`가 적은 못 잡는 변이 둘(본문 거부 뒤 확인 읽기를 건너뜀, 정리의 첫 off 거부 뒤 둘째 off를 건너뜀)이 잡혀야 한다.
3. **N1.** KickRejected가 시간 차례 때문에 `UnexpectedInput`이 되지 않게 한다(그 접속점만 사다리를 탄다). 시험을 둔다.
4. **N2.** 되읽기 없이 승인된 워치독 장비(`approve_unreadable_protection`)도 무장 뒤 자동 kick을 받는다(K11은 되읽기로 확인된 장비에 무장 완료 전에도 kick을 시작하는 것이고, 승인된 장비의 kick을 없애는 것이 아니다). 시험을 둔다.
5. **N3.** 무장 완료부터 첫 테스트 시작까지의 유휴 만료와 KeepArmed를 시험한다.
6. **N4.** `safe_order_incomplete`는 사전 점검의 거부다(`UnexpectedInput`이 아니고 "내부 결함" 글이 아님). 벤치 길도 장비를 열기 전에 그 검사를 한다. 글은 계약의 글 표로.
7. **N5~N8.** G1 표의 칸이 가리키는 시험이 그 칸을 실제로 단언하게 하거나, 그 칸을 단언하는 시험을 더한다: 첫 저장 직후 기록 실패(N5), 늦은 응답 열의 잡기 시작·첫 저장·재열기·재저장(N6, 엔진이 늦은 답을 다른 교환의 답으로 읽지 않음을 보는 시험), 사다리 위치의 다른 접속점(N7: 접속점 둘, 재저장 성공 뒤 Confirmed), 자원 위치의 접기·판정·종료 코드(N8).
8. **A1 F9의 남은 것.** `RecoverySession::new()`가 호출자에게 번호를 다시 1부터 주지 않게 한다(엔진이 소유한 복구 세션만 번호를 낸다).

## 보고
`report.md`의 머리를 마지막 커밋과 gate로 고치고, "변경 요약"의 맨 앞에 `### 둘째 수정 회차(판정 70절)`을 넣는다(항목마다 한 일, 새 시험과 잡는 변이). 진행 표에 한 줄. 커밋 앞마다 핵심 gate. 마지막 줄 `REPORT S3-X <커밋> gate=PASS|FAIL`.
