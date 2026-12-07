# UXR-DOC2 보고 (주도 세션이 마지막 메시지를 줄여 옮김)
- rev: 25 | package: UXR-DOC2 | status: done
- branch: pkg/UXR-DOC2 | commit: 5a4c1b7fb61486ba03ddd497e118e6ed3b1c7f21 | gate: PASS

문서 25개만 고침. 판정의 `UXR-DOC2` 줄과 보고의 「문서에 고칠 것」을 했고, 하지 않은 것은 아래다.

## 하지 않은 것
- UXR-C1의 범위 밖 계약 문서는 하나하나 확인하지 않음. 코드 지도에 더하지 않은 것: `app_window::flash_taskbar`, 드라이버의 `fault.rs`, `hbs_cmd_calc`의 `text.rs`, `surface.rs`의 새 부품, `Test-AppManual`.
- 코드 지도의 파일 수와 줄 수는 다시 세지 않음. 설명서를 실제 창에서 따라 해 보지 않음. 설명서의 사진은 main `6217106`의 것.

## 문서에 고칠 것(범위 밖)
- `hbs_engine.md`, `hbs_debug.md`, `hbs_bench.md`, `hbs_record.md`: UXR-C4의 상태가 "계약만"이다.
- `hbs_workspace.md` 27.8, `conformance.md` 2절.
- `hbs_cli.md`, `hbs_schema.md`, `hbs_transport.md`: 없어진 시험 이름 `product_code_makes_findings_only_in_both_languages`, `the_markers_written_out_are_the_declared_words`.
- `docs/architecture/overview.md`(42, 103줄), `docs/README.ko.md`(92줄): 크레이트 53개 → 54개. `docs/README.ko.md`에는 설명서 폴더의 규칙도.
- 설계 11장(`hbs_transport` → `hbs_schema`), 설계 10장.
- `crates/hbs_cli/tests/language_sources/grammar.rs`의 열기 창 목록 주석.

## 리드에게 요청
1. `1 stop bits`(UXR-T3이 이미 고침). 2. UXR-T2를 병합할 때 설명서의 두 자리와 이어받기 3.4절. 3. 설명서의 사진을 다시 찍을지.

REPORT UXR-DOC2 5a4c1b7fb61486ba03ddd497e118e6ed3b1c7f21 gate=PASS
