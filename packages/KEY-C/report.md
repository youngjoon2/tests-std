# KEY-C 보고 (수정 회차 1)
- rev: 24 | package: KEY-C | status: done
- branch: pkg/KEY-C | commit: a0b0208d4afc517fcccfd94db6648736bb0fa7e5 | gate: PASS

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

## 변경 요약
- **N1.** `crates/hbs_keymap/clippy.toml`을 만들었다(`clippy-pure.toml`과 같은 바이트).
- **N2.** `AGENTS.md`를 rev 24로 올렸다. 5절 순수 칸에 `keymap`을 더하고, 규칙 1의 순서를 `… bench, keymap → plan …`으로 고쳤다.
- **N3.** 크레이트 수를 52개로 고쳤다: `README.ko.md`, `docs/README.ko.md`, `overview.md`. `overview.md`는 표와 DR-1도 맞췄다.
- **꾸러미 전체.**
  - 문서: ADR 0064·0065, 설계 README·10·11·13장, ST-3·ST-8·ST-9, `interfaces.md` 4.4, `ux.md`(새 축 둘), `zed-reference.md` 27절, 요구, 기능 사양서 4.7, 용어집 6절
  - 계약: `hbs_keymap.md`(동작 id 12.1, 키 정책 12.2: 107개, 기본 표 12.3, chord 12.4), 계약 여덟의 「계약 변경 KEY-C」 절
  - 코드: 골격 `hbs_keymap`, `StatusWord` 여덟
  - fixture: `fixtures/s12/keymap/`

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
읽는 크레이트 열둘의 시험이 2403개 통과했다. 뿌리 `Cargo.toml`·`Cargo.lock`이 바뀌었으니 나머지는 전체 gate가 본다.

## 남은 것
- 이어받기 안내의 「51개」는 주도 세션이 고친다.
- 뒤 꾸러미가 정할 이름: G1, G2, G3의 몫이다.
- `hbs_keymap.md` 16절의 5번(실제 키보드의 시스템 키)은 소유자 확인이 필요하다.

## 안전 검토가 볼 곳
- ADR 0065의 결정 1~9
- `hbs_keymap.md` 12.2(확인이 뒤따름 6, 키 없음 3, 「실행과 디버그」의 `shell.run.rerun`, 「벤치」)
- 잠긴 키: 5.3, 6, 8.1, 9.1, 9.6, `catalog.rs`의 `LOCKED_*`
- 적용 함수: `hbstudio.md`와 `hbs_ui.md`의 「계약 변경 KEY-C」

REPORT KEY-C a0b0208d4afc517fcccfd94db6648736bb0fa7e5 gate=PASS