# FX-BENCH 보호와 워치독의 선언, 벤치 호스트의 시각

## 문제

범용성 검토와 FX-ENG2가 남긴 벤치 쪽 결함이다. 판정은 `packages/FR/judgment.md`의 「FX-ENG2의 요청에 대한 판정」 2·4·5와 8.1절 D-26이다.

- **D-26 (GEN-R-12).** 엔진과 벤치 호스트가 하드웨어 보호와 워치독을 그룹 이름 글자(`protection`, `watchdog`)로 알아본다. 자리는 다음과 같다:
  - `hbs_engine`의 `arming.rs`, `guard.rs`, `session.rs`(`has_group(…, "watchdog")`)
  - `hbs_cli/src/bench/execute.rs`의 보호 되읽기
  - `hbs_cli/src/bench/observation.rs`의 보호 근거

  이것은 AGENTS 2절의 1(이름에서 뜻을 추론하지 않는다)에 어긋난다. 그 결과 두 갈래로 틀린다.
  - 다른 팩이 같은 이름의 보통 그룹을 두면 무장이 그것을 보호로 잘못 안다.
  - 다른 이름의 보호 그룹은 보호로 알아보지 못한다.
- **D-2 (c).** 벤치에서 사건이 줄을 모두 정해도 창이 대기 끝까지 간다. 엔진은 이른 `TimeReached`를 받으면 다음으로 간다(`hbs_engine.md` 16.3, V5). 그런데 벤치 호스트(`hbs_cli/src/bench/drive.rs`)가 스트림 메시지 뒤에 대기를 일찍 끝내지 않는다.
- **벤치 폴링 간격.** 엔진은 첫 표본을 `d`에 묻고, 뒤의 표본은 대기의 답 뒤에 묻는다. 그래서 호스트가 대기에 L만큼 늦게 답하면 첫 간격부터 p + L이 된다. 결과는 판정 불가(관측 공백)다. 늦음이 없는 호스트에서만 벤치의 `always`·`never`·`for D` 통과가 선다(`packages/FX-ENG2/report.md`의 "남은 것" 1).

- **계약(FX-DOC1).** `hbs_catalog.md` 16.7의 모호한 단위 글이 「서로 다른 뜻으로」라고 한다. 그런데 `SymbolTaken`은 뜻이 같은 겹친 선언과 한 팩 안의 중복에도 생긴다. 글과 그 계약을 사실대로 고친다.

## 목표

1. 보호와 워치독의 뜻이 타입 파일의 선언에서 온다.
   - 선언이 없는 같은 이름의 팩 그룹은 보통 그룹이다. 무장 전체를 막지 않는다. 막을 일이 있으면 그 역할에 이유가 선다.
   - std `supply`의 보호와 워치독은 선언으로 지금과 같은 안전 동작을 한다.
2. 벤치에서 사건이 줄을 모두 정하면 창이 그 순간 끝난다.
3. 앞당김의 여유 안에서 호스트가 늦게 답해도 관측 공백이 되지 않는다. 여유를 넘는 늦음은 지금처럼 공백이다.

## 필독

- `AGENTS.md`, 특히 2절과 3절(장비 안전)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 8.1절 D-26, 「FX-ENG2의 요청에 대한 판정」
- `packages/FX-ENG2/report.md`(요청 2·4·5와 "남은 것" 1·3)
- 지적 원문: `GEN-C\review-GEN-R.md`(GEN-R-12)
- 설계 3장(그룹, 효과 등급), 6.5절, 7장(가드와 한계, 무장, 안전 관문), 14장
- `docs/architecture/quality-rules.md` 7장(장비 안전)
- `docs/interfaces/hbs_engine.md`(무장, 가드, 16.3), `hbs_catalog.md`(타입 파일), `hbs_files.md`(제품 팩 표), `hbs_cli.md`(벤치), `safety-gate.md`

## 판단 (주도 세션)

1. **선언(D-26).**
   - 타입 파일 `[group.<g>]`에 `protects = "hardware"` 또는 `protects = "watchdog"`을 둔다.
   - 모델 `DeviceType`의 그룹에 그 값이 실린다. 모르는 값은 타입 파일 진단이다.
   - 엔진의 무장·가드·세션과 벤치 호스트의 보호 되읽기·근거가 그 선언만 읽는다. 그룹 이름 글자로 고르는 곳이 남지 않는다.
2. **std 팩.**
   - std `supply`가 두 그룹에 선언을 단다. 팩 판을 올린다.
   - 제품 팩 표(`hbs_files`의 `product.rs`, 판과 지문)와 `fixtures/s7/csv/std.digests`, `hbs_files`의 `tests/product_check`를 함께 바꾼다.
   - 이것 없이 std가 `ProductUnverified`가 되면 모든 무장이 `pack_not_allowed`가 된다. 그런 퇴행이 없다는 것을 시험이 보인다.
3. **안전 퇴행 금지.** 지금 std의 보호가 무장에서 하는 일은 선언으로 그대로 한다. 무장 근거, 되읽기, 거부가 그것이다. 시험은 바뀌기 전후의 무장 결과가 같음을 보인다.
4. **이른 `TimeReached`.** 벤치 호스트가 대기 중 스트림 메시지를 엔진에 넘긴 뒤 곧 `TimeReached { now }`를 준다. 엔진은 아직 기다릴 것이 있으면 새 `WaitUntil`을 낸다.
5. **폴링 앞당김.**
   - 엔진은 다음 표본의 대기를 앞 표본의 순간 + p보다 코드 상수 비율만큼 일찍 끝나게 잡는다.
   - 간격 규칙(앞 표본에서 p보다 늦지 않게)은 엄격한 그대로다. 허용 폭은 두지 않는다.
   - 타입이나 드라이버가 최소 읽기 간격을 선언했으면 앞당김이 그 아래로 가지 않는다. 그런 선언이 없으면 비율만 쓴다.
   - 시뮬레이션의 점 시각 기준 기록이 바뀌면, 그 기대를 손으로 다시 쓰고 보고에 적는다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-ENG3이 `hbs_engine`의 적합 검사·코드 명령·파생 읽기를, FX-ENG4가 `hbs_engine`의 끝 경로·`let`·사건 판정과 `hbs_record`를 고친다.
  - 이 꾸러미는 엔진의 무장·가드·세션·폴링 대기만 고친다.
  - 계약 문서는 다루는 절 곁에 쓴다.
- 실장비, 포트, 벤더 DLL은 열지 않는다. 벤치 호스트의 시험은 재생 상대와 루프백만 쓴다(AGENTS 3절).
- 새 시험은 `crates/hbs_cli/tests/fx_bench/`에 두고, `mod fx_bench;` 줄을 `tests/hbs_cli.rs`의 `mod fx_cli;` 줄 바로 뒤에 둔다.
- 이 꾸러미는 안전 관문의 일이라 병합 전에 검토 에이전트가 따로 본다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 같은 이름의 보통 그룹 `protection`·`watchdog`을 가진 팩 타입이 무장을 막지 않는다. 다른 이름의 그룹에 `protects`를 단 타입은 보호로 다뤄진다.
2. std `supply`로 무장한 결과가 바뀌기 전과 같다. 무장 근거, 되읽기, 거부를 본다.
3. 재생하는 벤치 호스트에서 다음을 확인한다:
   - 사건이 줄을 정한 순간 창이 끝난다.
   - 여유 안의 늦음은 `always` 통과를 막지 않는다.
   - 여유를 넘는 늦음은 관측 공백이다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-BENCH\report.md`
