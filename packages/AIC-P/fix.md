# AIC-P 회차 2 (막힘을 푼 이어 하기)

- reviewed_commit: 0bfa3cdae2f1c8e3b905022d69e63e0cf342e7b5(base, 커밋 없음) | 검토: 없음(별도 검토는 구현 뒤) | 판정: 이 파일과 `packages/FR/judgment.md`의 「AIC-P」 절
- 앞 보고는 `report-r1.md`(status: blocked)다. 이 회차의 보고를 `report.md`에 새로 쓴다. "변경 요약"의 맨 앞에 아래 번호마다 한 일을 적고, 그다음 지시(`brief.md`) 전체의 구현을 적는다.
- 같은 worktree, 같은 가지다. 범위가 넓어졌다(`scope.txt`: `crates/hbs_assist/src/operate.rs`).

## 주도 세션의 판정

P1. **사실 짓기의 다시 내보내기(B1).** (a)를 고른다. 계약 변경을 주도 세션이 이 파일로 허락한다. `hbs_assist::operate`가 `hbs_wire::operate`의 사실 짓기(`performed`, `Facts`, 사실의 입력 타입)를 `pub use`로 다시 내보낸다. 이름이 겹치는 `hbs_wire::operate::OperateError`는 다른 이름(예: `FactsError`)으로 내보낸다. 새 타입이나 본문은 짓지 않는다. `hbs_assist.md`의 「다시 내보내는 것」과 계약 59의 10절에 적는다. 정책(`layers.json`)은 바꾸지 않는다.

P2. **시작한 쪽의 타입(B2).** (a)를 고른다. `hbs_assist::operate`가 `StartedBy`, `AgentName`, `AgentApproval`을 다시 내보낸다(`hbs_wire::control`이 이미 다시 내보내는 그것). `Cargo.toml`과 `Cargo.lock`은 바꾸지 않는다.

P3. **연결점의 시험(Q1).** (a)를 고른다. 디렉터리 심볼릭 링크(`std::os::windows::fs::symlink_dir`)로 대화 폴더로 가는 링크를 만든다. 계약 59의 4.4절은 링크와 연결점을 같은 최종 경로 견줌으로 다룬다. 보고의 「남은 것」에 연결점 자체는 시험하지 않았다고 적는다. 링크를 만들지 못하는 환경(권한)이면 시험이 그 사실을 원인과 함께 실패로 드러낸다(조용히 건너뛰지 않는다).

P4. **사실이 줄 한도를 넘을 때(Q2).** 카드를 `수행하지 못함`으로 끝내고 `could_not_perform`으로 답한다. 이유는 `결과가 줄 한도를 넘음 ({n}바이트)` / `The result exceeds the line bound ({n} bytes)`다. 줄일 목록이 있는 결과는 AIC-W의 쪽 줄임이 맞추므로, 이 갈래는 줄일 목록이 없는 조회(`get_plan` 같은 것)에서만 난다. 바꿈·실행·벤치의 사실은 크기가 정해져 있어 이 갈래에 닿지 않음을 시험이나 근거로 보고에 적는다. 계약 59의 7절 「크기」에 적는다. `ux.md`의 자리는 문서 꾸러미가 옮긴다(보고에 적는다).

P5. **나눔.** 꾸러미를 나누지 않는다. 지시 전체를 이 회차에 구현한다. 막히면 하던 것을 커밋하고 그 자리를 보고한다.

## 수용 기준

`brief.md`의 수용 기준 전부와, P1~P4가 계약과 코드에 같은 말로 있는 것.
