# S2-N1 수정 회차 (주도 세션의 결정에 따른 것)
- reviewed_commit: 7e8f058bdaf61f457c4176b473aa75555c55689e | base: f216108b91d2c7d0e2390ccb575d15e46602feb7 | 검토: 없음(주도 세션이 보고서를 읽고 결정했다, `S2-C\decisions.md` 14절)

결함이 아니라 보고서의 요청 1과 4에 대한 결정이다. 고치는 방법은 네가 정한다. 같은 worktree와 가지에 커밋을 더하고, 보고한 커밋은 다시 쓰지 않는다. 핵심 gate를 다시 통과시키고 `report.md`를 그 자리에 새로 쓴다(AGENTS 8절의 수정 회차). 범위 파일에 `crates/hbs_schema/src/fixtures/mod.rs`(주석 한 곳)를 더했다.

D1. **0보다 작은 중심에 비율을 건 허용 오차.**
지금: `-12 V +- 5 %`가 `ToleranceBelowZero`로 거절된다. 기대: 허용 오차는 비율 × 중심의 크기다. `-12 V +- 5 %`는 (`-12.60 V`, `-11.40 V`)다. 허용 오차 자체가 0보다 작으면 거절하고 두 끝을 바꾸지 않는 규칙은 그대로다. `hbs_schema.md` 4.7절과 12절의 열린 문장을 이 답으로 바꾸고 시험이 본다.

D2. **온도에 건 비율 허용 오차.**
지금: `20 degC +- 5 %`가 (`19.00 degC`, `21.00 degC`)다. 기대: 중심이 온도인 비율 허용 오차는 `QuantityError`의 타입 있는 오류로 거절된다(온도 눈금의 영점은 약속이라 비율이 눈금에 따라 달라진다). 온도에 건 절대 허용 오차는 그대로 된다. 문서 4.7절이 적고 시험이 본다.

D3. **낡은 글.** `src/fixtures/mod.rs`의 `celsius` 주석과 `hbs_schema.md` 13.1절의 같은 이유 문장이 지금의 표와 맞게 된다. `hbs_schema.md` 14절이 S2-N1이 더한 시험(`tests/unit/`, `tests/pack_units/`, `tests/tolerance/`)을 적는다. `hbs_plan`과 `hbs_simhost`의 주석은 고치지 않는다(S2-C3의 몫).
