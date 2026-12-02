# LOAD-4N 보고
- rev: 24 | package: LOAD-4N | status: done
- branch: pkg/LOAD-4N | commit: fd3d70bd26ba46f13bee89a6aa86011e6d14cd9a | gate: PASS

> 주도 세션이 옮김(요약).

1. **언어 시험(J148): 공유 상태.** 콘솔 언어(`OnceLock`)를 두 번 읽었다. 시험이 먼저 한국어를 고정하고 손 바이트와 견주게 고쳤다.
2. **`an_internal_failure_…_with_4`: 제품 결함.** 내부 실패 뒤 `serve`가 마지막 답의 쓰기를 기다리지 않고 끝났다. 이제 `FINAL_WRITE_LIMIT`(5 s) 안에 영수증을 기다리고, 못 쓰면 한 번 말한다. 끝 코드는 그대로다.
   - 새 시험 `an_answer_the_output_cannot_write_after_an_internal_failure_is_said`를 더했다.
- **부하(J122).**
  - 시험2: 옛 코드는 동시 실행에서 281번 중 39번, 334번 중 31번 떨어졌다. 새 코드는 341/341 통과했다.
  - 시험1: 0회.
  - 변이 확인도 했다.
- **남은 것(범위 밖).** `peer::tests::what_a_simulator_writes_…`, `bench::rehearsal` 셋.
- **요청.** 내부 실패 끝의 출력 기다림이 계약 안인지 확인해 달라. 후속 꾸러미를 정해 달라. 문서도 고쳐 달라.

REPORT LOAD-4N fd3d70bd26ba46f13bee89a6aa86011e6d14cd9a gate=PASS
