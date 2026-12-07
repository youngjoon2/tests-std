# UXR-DOC3 보고 (주도 세션이 마지막 메시지를 줄여 옮김)
- rev: 25 | package: UXR-DOC3 | status: done
- branch: pkg/UXR-DOC3 | commit: 3422b561c040e0c4da603c49001447a99faa1cbd | gate: PASS

문서 25개만 고침. 지시의 다섯을 모두 함(UXR-T2·T3의 문서, UXR-DOC2의 남은 줄, GATE-SPLIT의 옛 시험 이름, 이어받기의 열린 일).

## 남은 것
- `docs/design/07-engine.md` 67줄: 목록이 "살아 있는 허가"라고 적지만 만료된 허가도 보인다.
- `crates/hbs_cli/tests/language_sources/grammar.rs`의 열기 창 목록 주석.
- `hbs_runs` `control.rs`의 대문자 이유와 `hbs_station`의 다시 내보내기: 맡은 꾸러미 없음.

```
[gate] Paths: 25 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

REPORT UXR-DOC3 3422b561c040e0c4da603c49001447a99faa1cbd gate=PASS
