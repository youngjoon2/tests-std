# AIC-F 수정 회차 2 (범위의 빠짐을 메움)

- reviewed_commit: b9b9b768c4c21e3e9d7013e47d9d955a2ff9db86 | 검토: 없음 | 판정: 이 파일과 `packages/FR/judgment.md`의 「AIC-F」 절
- 앞 보고는 `report-r1.md`, `report-r2.md`다. 앞 회차의 판정은 `fix-r1.md`다. 이 회차의 보고를 `report.md`에 새로 쓴다.
- 같은 worktree, 같은 가지에 커밋을 더한다. 범위가 넓어졌다(`scope.txt`: `crates/hbs_view_results/**`, `crates/hbs_view_packs/**`와 그 계약 문서). 앞 회차 범위에 그 둘이 빠진 것은 주도 세션의 잘못이다.

## 주도 세션의 판정

H1. **G1 `get_record`를 마저 한다.** 결과 보기의 증거 행 글을 짓는 그 함수를 공개하거나 같은 글을 짓는 공개 함수로 나눠, 조립이 같은 글(두 언어의 짝)을 싣는다. 테스트 id는 `hbs_record`의 테스트 id 읽기를 공개해 쓴다(`hbs_runs`를 거쳐). 그리기는 바뀌지 않는다.

H2. **G4 `list_packs`를 마저 한다.** 팩 관리자의 상태 낱말(`state()`)과 문제의 글(`problems::label`)을 같은 함수로 공개해 조립이 같은 글을 싣는다. 그리기는 바뀌지 않는다.

H3. **`stops_at`의 두 꼴(요청 2).** 받는다. 걸 수 없는 줄은 `{"unavailable": 목록의 낱말}`, 엔진의 확인 대기는 `{"unknown": "중단점 확인 대기[ · 이유]"}`(계약 59의 7절의 꼴). 계약 3.3절에 적는다.

H4. **`bench_preflight`의 `kind`(요청 3).** 받는다. 패널 행의 갈래 `connection`, `device`, `channel`이다. 계약 3.4절을 그 낱말로 고친다.

## 수용 기준

1. 트리에 `이 판에서 지을 수 없는 사실`이 없다(`not_given`이 없어진다).
2. `get_record`와 `list_packs`의 사실을 짓는 창 없는 앱 시험이 있고, 그 값이 같은 상태의 결과 보기와 팩 관리자가 보이는 값과 같다.
3. 뷰의 그리기 시험이 그대로 통과한다(그리기가 바뀌지 않음).
4. 핵심 gate PASS. 새 시험마다 잡을 변이를 보고에 적는다.
5. 이 회차로 남는 것이 없으면 `status: done`, `gate=PASS`로 끝낸다.
