# BB3-FIX-FN 보고 (수정 회차 1)
- rev: 21 | package: BB3-FIX-FN | status: done
- branch: pkg/BB3-FIX-FN | commit: df284be9aada45a123d2205c4c6a0f6d4d258ebe | gate: PASS

> 주도 세션이 옮김: 에이전트의 마지막 메시지 본문이다. 첫 회차 보고는 `report-1.md`다.

## 변경 요약
- **N1 (고침).** `crates/hbs_assist/src/display.rs`의 시험 `the_transport_s_facts_are_said_in_the_words_of_the_engine_and_the_conformance`가 이제 새 꼴을 기대한다. 앞에는 ` · ` 없이 `EXAMPLE.exe ff 01`이었다.
  - 영어: `Transport message · stdin · EXAMPLE system text · EXAMPLE.exe · ff 01`
  - 한국어: `통신 원문 · … · EXAMPLE.exe · ff 01`
  - 시험의 문서 주석에 ` · ` 뒤의 16진을 적었다. 핵심 gate는 이제 `hbs_assist`를 고른다.
- **같은 꼴이 남았는지.** 모든 크레이트의 `.rs`에서 UTF-8이 아닌 발췌의 기대 글을 찾았다.
  - `said`의 16진 꼴을 기대하는 곳은 셋뿐이다: 이 시험, `hbs_rpc`의 `said.rs`, `hbs_cli`의 `tests/bb3_fn`(이미 새 꼴). 범위 밖에 남은 것은 없다.
  - 찾은 나머지는 `said`의 글이 아니다: `hbs_assist/src/peer.rs`의 `Invalid UTF-8 · 3 B · FF 00`(따로 짓는 글), 입력 바이트, 드라이버 프레임, 표준 출력의 원 바이트.
- **첫 회차(25b22d63)의 내용.** 그대로다. 다시 쓰지 않았다.

## 수용 기준별 근거
| 기준 | 근거 |
|---|---|
| fix.md N1 | 위. 핵심 gate가 `hbs_assist`를 골라 통과했다 |
| 엔진 종료 코드 표 | 바뀐 코드 없음 |
| 핵심 gate PASS | 아래 |

## 설계 결정과 이유
- 기대 글만 제품의 새 꼴로 바꿨다. 시험이 잡는 변이는 그대로이고, 16진 앞 구분자의 누락이 더해졌다.

## gate 출력
- **첫 gate는 `tests`에서 실패했다.** 지난 PASS 뒤 바꾸지 않은 `hbs_cli`의 부하에 기대는 시험 둘이다. J78·J82의 알려진 한계 쪽이다.
  - `control::an_unread_control_pipe_cannot_block_the_run_safety_worker`(받는 큐가 넘쳐 `protocol_fault`)
  - `fx_conf::modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`(적합성 요청의 기한 초과)
- **다시 돌린 gate.** 그때 다른 worktree들이 함께 빌드하고 있었다. 코드를 바꾸지 않고 다시 돌린 gate는 통과했다.

```
[gate] Selection: owners of changed files [hbs_assist, hbs_cli, hbs_control_mcp, hbs_link, hbs_plan, hbs_rpc, hbs_testkit]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1985 file(s) from 43 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 626 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- `hbs_engine_client/tests/real/mod.rs`의 `Lease` 사본은 열려 있다(J100).
- 쓰기 실패 발췌가 프레임 끝의 LF를 지녀, 출력 실패의 stderr 줄이 `)` 앞에서 바뀐다(열림).
- 위 두 부하 시험은 부하가 크면 다시 실패할 수 있다. 이 꾸러미가 바꾼 동작은 아니다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- 첫 회차의 목록 그대로다(`report-1.md`).
- 이어받기 안내에 열린 것으로 적었던 `hbs_assist` 시험 줄은 이 회차로 닫혔다.

## 리드에게 요청
- J95의 별도 검토에 이 커밋도 더해 달라.

REPORT BB3-FIX-FN df284be9aada45a123d2205c4c6a0f6d4d258ebe gate=PASS
