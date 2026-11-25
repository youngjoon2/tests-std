# FX-D26 수정 회차 1

- reviewed_commit: 368223bbb8e9fe51bd5437a482d746e5d679dd43 | base: 37b8dfd9cc49a659db74bffc2e745ecfb76db6c2
- 검토: `review.md`(verdict PASS, 경미 셋, 계약의 문제 넷). 주도 세션의 판정은 `packages/FR/judgment.md` 「FX-D26의 검토와 요청에 대한 판정」이다.
- 같은 worktree(`D:\hbstudio-wt\n2`)와 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다. 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다. 첫 회차 보고는 `report-r1.md`로 옮겼다.
- 범위 파일에 세 줄을 더했다:
  - `path crates/hbs_workspace/tests/trust/mod.rs`
  - `path docs/interfaces/hbs_knowledge_mcp.md`
  - `crate hbs_workspace`
- `hbs_workspace`는 gpui 크레이트다. 이 회차에서는 gate가 그것을 짓고 시험하는 것을 허용한다. 직접 부르는 cargo도 그 크레이트의 시험에 한해 된다.

## 고칠 결함

F1 [경미] `docs/interfaces/hbs_catalog.md` 16.5.1이 16.5를 둘로 가른다.
   실패 방식: 16.5의 동작·인자·읽기 키 표(그룹 문단 뒤부터 16.6 앞까지)가 문서 구조상 16.5.1 제목 아래에 있다. 기대: 그 키 표들은 16.5 아래에 있고, 16.5.1에는 `protects`와 `armed`만 있다.

F2 [경미] `crates/hbs_engine/src/session.rs`의 `offers_watchdog`이 타입을 풀지 못한 오류를 버리고 그 역할을 센다.
   실패 방식: 한 연결의 장비가 8대를 넘고, 그 가운데 열린 역할의 타입을 엔진이 풀지 못하는 상태에서 무장을 요청하면 거부가 `kick_capacity <연결>`이다. 기대: 거부가 풀지 못한 역할과 그 원인을 말한다. 닫힌 쪽으로 실패하는 것은 그대로다.

F3 [경미] 벤치 호스트의 부르는 자리를 잡는 시험이 없다.
   실패 방식 1: `observation.rs`의 `opened`가 `protects_hardware`를 부르는 자리를 옛 이름 비교로 되돌려도 지금 시험이 모두 통과한다.
   실패 방식 2: `execute.rs`의 `bind`의 `readback`을 그룹 이름 `protection`/`watchdog`으로 거르는 필터로 되돌려도 모두 통과한다.
   실패 방식 3: 새 오류 `No device type of the opened role <역할>` / `열린 역할 <역할>의 장비 타입 없음`을 지나는 시험이 없다.
   기대: 벤치 호스트가 그룹 이름이 아니라 선언으로 고른다는 것을 부르는 자리에서 잡는 시험이 있고, 새 오류 길도 시험이 지난다.

## 계약과 요청

R1 (요청 1, 병합 조건) `crates/hbs_workspace/tests/trust/mod.rs` 70행의 레지스트리 내용 다이제스트가 옛 값 `68cab0fd…`다.
   실패 방식: 이대로 병합하면 main의 전체 gate가 그 시험에서 실패한다. 기대: 손으로 센 새 값이다. 보고와 검토가 같은 값을 냈다.

R2 (계약의 문제 1, 요청 2·4) 지식 스냅샷의 판.
   판정: 판 2의 넓힘으로 받는다. `protections`는 선택 멤버이고, 지금 손 기준 스냅샷의 바이트는 그대로다.
   할 일: `docs/interfaces/hbs_knowledge_mcp.md` 「지식 판 2의 멤버」 표의 `devices` 행에 선택 멤버 `protections`를 적는다. 같은 문서의 "형식에 없는 필드는 오류" 규칙과 이 넓힘의 관계를 적는다: 이 판부터의 독자가 이 멤버를 받는다.

R3 (계약의 문제 2) 표와 맞지 않는 std의 무장.
   판정: 받는다. 타입이 선언하지 않은 것은 보호가 아니다. 선언이 없는 supply는 보호·워치독을 쓰지 않고 소프트웨어 한계로 무장된다. 벤치 호스트가 software_only 근거를 단다. 무인 허가는 `permit_watchdog_missing`이다. 신뢰하지 않는 타입의 동작은 energize로 다뤄진다.
   할 일:
   - 이 사실을 `hbs_engine.md` 17.15.1(또는 그 곁)과 `safety-gate.md`의 「무장 결정」 행에 적는다. 엔진은 타입 팩의 제품 상태로 역할을 거부하지 않는다.
   - 보고의 "동결 입력은 실장비 무장에 쓰이지 않는다" 문장은 코드보다 강하다. 새 보고에서 바로잡는다.

## 판정만 하고 고치지 않는 것

- 계약의 문제 3(gate가 `hbs_view_source`를 골라 gpui를 지음): 판단이 요구한 변경을 하면 gate의 선택으로 피할 수 없다. 받는다.
