# KEY-C 보고 (1회차, blocked)
- branch: pkg/KEY-C | commit: bd032c4e9d8c520df14e5728fd0631910fe62772 | gate: FAIL [layers]

> 주도 세션이 옮김(요약).

- **한 일.** ADR 0064·0065, 설계 README·10·11·13장, `quality-rules`(ST-3·ST-8·새 ST-9), `interfaces.md` 4.4, `ux.md`(새 축 「키의 출처」「키의 충돌」), `zed-reference.md` 27절, 요구 UI-17~20·ACC-7.17~21, 새 `hbs_keymap.md`(동작 id 표 12.1, 키 정책 표 12.2: 107개 중 확인이 뒤따름 6·키 없음 3·자유 98, 기본 표 12.3, chord 12.4: `ctrl-k ctrl-s`·`ctrl-k ctrl-o`·`ctrl-k ctrl-c`), 계약 여덟의 「계약 변경 KEY-C」 절, 골격 `hbs_keymap`(골격 함수 여섯), `StatusWord` 여덟, fixture `fixtures/s12/keymap/`.
- **막힘.** `crates/hbs_keymap/clippy.toml`이 범위에 없었다(주도 세션의 실수).
- **리드에게 요청.** clippy.toml 범위, `AGENTS.md` 5절, 크레이트 수 51→52, `shell.run.rerun`을 `자유`로 둔 읽기의 확인, 안전 검토가 볼 곳(ADR 0065, 12.2 근거, 잠긴 키 불변식, 적용 함수).

REPORT KEY-C bd032c4e9d8c520df14e5728fd0631910fe62772 gate=FAIL
