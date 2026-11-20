# S1-F2 단계 끝 시험 후속: sim_lost의 끝 이유 경합, hbs_wire 시험 매크로의 경로
- package: S1-F2 | 단계: 1 | 물결: 단계 끝(후속) | 차선: N

## 문제

1. `hbs_cli`의 시나리오 `scenarios::peer::sim_lost`는 기준 기록대로 포트를 잃은 이유 `stdout_closed`를 기대한다. 그런데 상대가 끝나는 바로 그때 호스트가 요청을 쓰면 연결의 첫 끝 이유가 `pipe_write_failed`일 수 있다(S1-15 수정 회차 보고의 "남은 것" 5, `D:\hbstudio-wt\coord\packages\S1-15\report.md`; 결정 `S1-C\decisions.md` 19절). 지금까지는 통과했지만 드물게 흔들릴 수 있다. 시험은 경합에 기대면 안 된다(AGENTS 12절: 프로세스 시험은 사건으로 촉발).
2. `hbs_wire`의 시험 매크로 `transcript!`(`crates\hbs_wire\tests\support\mod.rs` 30행 근처)는 `include_str!(concat!(...))`로 파일을 읽는다. gate의 컴파일 때 읽기 훑기(S1-T3)가 그 경로를 풀 수 없어서, `.rs`가 아닌 파일이 바뀐 모든 핵심 gate가 `hbs_wire`를 고른다(`D:\hbstudio-wt\coord\packages\S1-T3\report.md`).

## 목표

- `sim_lost`가 끝 이유의 경합 없이 결정적으로 같은 기록을 낸다. 기준 기록(`fixtures\s1\runs\sim_lost.run.jsonl`)과 대화록은 바꾸지 않는다.
- `hbs_wire`의 시험이 읽는 파일을 글자 경로의 `include_str!`로 읽어, gate가 그 읽기를 푼다(`[gate] Compile-time reads: … 0 unresolved`).

## 필독

- `docs\interfaces\hbs_cli.md`(11절, 18절), `hbs_record.md` 5.4절(포트를 잃은 이유의 낱말), `hbs_testkit.md`(재생 상대), `hbs_rpc.md`(끝 이유).
- `crates\hbs_cli\tests\scenarios\`, `crates\hbs_cli\tests\support\`, `crates\hbs_wire\tests\support\`.
- `tools\README.md`의 "Selection (core)"와 컴파일 때 읽기.
- `AGENTS.md` 12절.

## 계약과 접점

- 제품 코드, 기준 파일, 대화록, 계약 문서는 바꾸지 않는다. 시험과 시험 지원만 바꾼다.
- 경합을 없애는 길이 시험 지원만으로 닿지 않고 제품이나 `hbs_testkit`을 바꿔야 한다면 멈추고 보고한다.

## 범위 밖

- 다른 시나리오, 다른 크레이트.

## 수용 기준

1. `sim_lost` 시험이 상대가 끝나는 때와 호스트가 쓰는 때의 차례를 사건으로 정해, 첫 끝 이유가 언제나 `stdout_closed`인 상황만 만든다. 그 근거(어떤 사건 뒤에 상대가 끝나는가)를 시험 주석과 보고서에 적는다.
2. `hbs_wire`의 시험이 읽는 파일마다 글자 경로의 `include_str!`가 있고, 이 worktree의 핵심 gate 출력의 컴파일 때 읽기 줄이 풀 수 없는 읽기 0을 보인다.
3. 기존 시험이 모두 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 끝 이유의 낱말은 `hbs_record.md` 5.4절의 목록뿐이다. 기준 기록이 정한 낱말을 바꾸지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-F2\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
