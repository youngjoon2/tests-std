# ENG-LATE 보고 (수정 회차 1)
- rev: 24 | package: ENG-LATE | status: done
- branch: pkg/ENG-LATE | commit: a71bab144ec6fdf8ad5dc9f340fb75e28cf3d4eb | gate: PASS

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

- **F1.** `finish`는 살아 있는 모든 어댑터에 EOF를 먼저 주고, 재시작은 그 뒤에 기다린다. 끝점 둘로 시험했고, 변이 확인도 했다.
- **F2.** 근거와 벤치 detail에 늦은 결과 목록이 남는다(`restarted_late+ended_late`). 앱은 끝에 「상태 알 수 없음」을 붙인다. 낱말 다섯을 바꿔 「확인」을 뺐다.
- **F3.** 시험 셋을 더했다.
- **17.9.1.** 보장의 범위를 엔진의 효과로 좁혔다. 드라이버 쪽 전제와 호스트 결함 때의 일을 적었다.
- **다음 실행.** 결함이 있었다. 늦게 닫힌 끝점이 다음 안전화에서 오지 않을 `Lost`를 기다리다 세션이 끝났다.
  - 엔진의 「끝난 접속점」(`adapter_gone`)으로 고쳤다. 무장은 `safe_plan_unstored`로 거부하고, 수동 요청도 거부하며, 뒤 회차는 요청 없이 `unknown`으로 닫는다.
  - 링크도 방어했다.
  - 프로세스 시험에 다음 실행을 더했다.
- **남은 것.** 제때 재시작한 safe_only 접속점의 다음 무장(앞부터 있던 꼴)이 남았다.

REPORT ENG-LATE a71bab144ec6fdf8ad5dc9f340fb75e28cf3d4eb gate=PASS
