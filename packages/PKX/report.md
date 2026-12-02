# PKX 보고 (수정 회차 2)
- rev: 21 | package: PKX | status: done
- branch: pkg/PKX | commit: 94d9426b8769afb7970fce0a156af37382198300 | gate: PASS

> 주도 세션이 옮김(요약). 1회차 `report-1.md`, 수정 회차 1 `report-2.md`.

- **N4.** 합침 94d9426b(부모 ea053673, 6fb47d9a). 충돌 9파일 10덩어리, 모두 양쪽을 남김: `language.rs`(`NoDebuggerPack` 뒤에 PKX 셋), `ux.md` 두 표, ADR 색인(0056~0060), `layers.json`(`regex-only-in-calc` 다음 `inflate-in-files`), `hbs_files.rs`, `hbs_cli.md`, `hbs_files.md`, `fixtures/README.md`(PKX의 s10 소절은 s10 절 안), 용어집. `hbs_schema.md`에 PKX 낱말 항목.
- 핵심 gate PASS(공식 범위, 첫 회), 자체 시험 `[test-gate] PASS (590 passed, 0 failed)`.
- 남은 것: 앱 [적합성 시험](IMP 후보), 설계 16장 1125·1443행과 설계 README 51행의 옛 zip 문장(범위 밖).
- 보안 검토가 볼 곳: `archive.rs`, `management.rs`의 `from_archive`·`stated`·`mismatch`·`act`, `install.rs`·`trust.rs`, `disable_pack_everywhere`, `bodies/packs.rs`의 다이제스트 꼴, `manager.rs`, `inflate-in-files`.

REPORT PKX 94d9426b8769afb7970fce0a156af37382198300 gate=PASS
