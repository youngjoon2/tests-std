# KEY-C 수정 회차 1 (주도 세션)
- reviewed_commit: bd032c4e9d8c520df14e5728fd0631910fe62772

gate가 layers 단계에서 멈춘 것은 주도 세션의 범위 실수다. 새 순수 크레이트의 `clippy.toml`을 범위에 넣지 않았다.

## 할 것
- **N1.** `crates/hbs_keymap/clippy.toml`을 `tools/policy/clippy-pure.toml`의 바이트 그대로 만든다. 범위 파일의 `protected` 줄에 더했다.
- **N2.** `AGENTS.md` 5절을 고친다. `protected AGENTS.md`를 범위에 더했다.
  - 순수 칸에 `keymap`을 넣는다.
  - 규칙 1의 순서를 `text → schema → script, catalog, bench, keymap → plan → …`으로 바꾼다.
  - 머리의 `Instruction-Rev`를 24로 올린다.
- **N3.** 크레이트 수 「51개」를 52로 고친다: `README.ko.md`, `docs/README.ko.md`, `docs/architecture/overview.md`. 셋 모두 범위에 더했다.
  - `docs/process/handover.md`는 주도 세션이 고친다.
  - ADR 0048은 그때의 사실이므로 그대로 둔다.
- 핵심 gate를 끝까지 통과시킨다. 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1~N3). 마지막 줄은 `REPORT KEY-C <커밋> gate=PASS|FAIL`.