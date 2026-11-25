# FX-D26 보호와 워치독의 선언 (계약 변경, 안전)

## 문제

판단 D-26(GEN-R-12): 엔진과 벤치 호스트가 하드웨어 보호와 워치독을 그룹 이름 글자(`protection`, `watchdog`)로 알아본다. 이것은 AGENTS 2절의 1(이름에서 뜻을 추론하지 않는다)에 어긋난다.

- 다른 팩이 같은 이름의 보통 그룹을 두면 무장이 그것을 보호로 잘못 안다.
- 다른 이름의 보호 그룹은 보호로 알아보지 못한다.

FX-BENCH가 이것을 하려다 멈췄다. 범위 밖 파일이 반드시 바뀌기 때문이다(`packages/FX-BENCH/report-r1.md`의 "리드에게 요청" 1, `review.md`의 F2). 이 꾸러미는 그 범위를 연 계약 변경 꾸러미다.

이름 글자로 고르는 자리는 다음과 같다.
- 엔진: `arming.rs`(164~166행 근처), `guard.rs`(752~755행 근처), `session.rs`(634행 근처의 `has_group(…, "watchdog")`)
- 벤치 호스트: `hbs_cli/src/bench/execute.rs`(786행 근처, 보호 되읽기), `observation.rs`(562~566행 근처, 보호 근거)
- 워치독 되읽기가 필드 이름 `state`와 낱말 `armed`에 기댄다(FX-BENCH 남은 것 5)

## 판단 (주도 세션)

1. **선언.**
   - 타입 파일 `[group.<g>]`에 `protects = "hardware"` 또는 `protects = "watchdog"`을 둔다.
   - 모델 `DeviceType`의 그룹에 그 값이 실린다. 모르는 값은 타입 파일 진단이다.
2. **읽는 곳.** 엔진의 무장·가드·세션과 벤치 호스트의 보호 되읽기·근거가 그 선언만 읽는다. 그룹 이름 글자로 고르는 곳이 남지 않는다.
3. **워치독의 상태.**
   - 워치독의 무장 여부를 읽는 읽기와 그 뜻도 선언에서 온다. 예: `[group.<g>]`의 워치독 상태 읽기와 무장 낱말. 꼴은 네가 정한다.
   - 선언이 없으면 「알 수 없음」이고 안전한 쪽으로 다루지 않는다. 무장이 그 이유로 거부된다.
4. **std 팩.**
   - std `supply`가 두 그룹에 선언을 단다. 팩 판을 올린다.
   - 함께 바꾸는 것:
     - 제품 팩 표(`hbs_files/src/product.rs`의 판과 지문)
     - `hbs_files` `tests/product_check`
     - `fixtures/s7/csv/std.digests`
     - `supply` 다이제스트와 거기서 나온 다이제스트를 지닌 파일들(FX-BENCH 보고의 목록, 손 계산)
5. **지식 정적 입력.** `hbs_wire/src/knowledge/static_input/device.rs`의 `Device::restore`가 `DeviceType`을 짓는다. `protects`를 버리지 않고 싣는다. 형식 변경이면 그 판과 기준을 함께 바꾼다.
6. **안전 퇴행 금지.** 지금 std의 보호가 무장에서 하는 일(무장 근거, 되읽기, 거부)을 선언으로 그대로 한다. 바뀌기 전후의 무장 결과가 같음을 시험이 보인다. std가 `ProductUnverified`가 되어 모든 무장이 `pack_not_allowed`가 되는 퇴행이 없다는 것도 보인다.
7. **다이제스트.**
   - 팩 다이제스트는 `hbs_files.md` 20절의 손 계산(Git Bash `sha256sum`)으로 다시 계산한다.
   - 시험 대상 코드가 뱉은 값을 기준으로 삼지 않는다.
   - 기준 기록은 손으로 고친다.

## 필독

- `AGENTS.md`(2절, 3절 장비 안전, 12절 기준 파일)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 8.1절 D-26, 「FX-ENG2의 요청에 대한 판정」 2, 「FX-BENCH의 요청에 대한 판정」 1
- `packages/FX-BENCH/report-r1.md`(요청 1의 목록 전체), `packages/FX-BENCH/review.md`, `packages/FX-ENG2/report.md`(요청 2)
- 설계 3장(그룹, 효과 등급), 4장(팩, 제품 팩), 7장(가드와 한계, 무장, 안전 관문)
- `docs/architecture/quality-rules.md` 7장
- `docs/interfaces/hbs_catalog.md`(타입 파일), `hbs_engine.md`(무장, 가드), `hbs_files.md`(20절, 제품 팩 표), `hbs_wire.md`(지식 정적 입력), `hbs_cli.md`(벤치), `safety-gate.md`, `demo-pack.md`

## 범위

- 범위 파일의 경로다.
- 이 꾸러미는 N 차선(`n2`)에서 돈다. gpui 크레이트(`hbs_runs`, `hbs_view_*`, `hbstudio`, `hbs_workspace`)를 짓지 않는다.
- 그쪽 시험 파일의 다이제스트(예: `crates/hbstudio/tests/run/stop.run.jsonl`)는 손으로 고치고 보고에 적는다. 주도 세션이 병합 뒤 main에서 전체 시험으로 확인한다.
- 같은 때 G 차선이 화면(FX-CLEAN, FX-WIZ2)을 고친다. 이 꾸러미가 고치는 엔진, 전송, 파일, 카탈로그, 명령줄은 다른 꾸러미가 고치지 않는다.
- 실장비, 포트, 벤더 DLL, 바깥 네트워크를 열지 않는다. 벤치 시험은 루프백 재생 상대와 시뮬레이션만 쓴다.
- 이 꾸러미는 안전 관문의 일이라 병합 전에 검토 에이전트가 따로 본다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 같은 이름의 보통 그룹 `protection`·`watchdog`을 가진 팩 타입이 무장을 막지 않는다. 그리고 보호로 다뤄지지 않는다.
2. 다른 이름의 그룹에 `protects`를 단 타입은 보호로 다뤄진다.
3. std `supply`로 무장한 결과가 바뀌기 전과 같다(무장 근거, 되읽기, 거부). std는 제품 팩으로 확인된다.
4. 워치독 상태의 선언이 없으면 무장이 그 이유로 거부된다.
5. 바뀐 다이제스트와 기준 파일은 모두 손으로 계산했고, 그 목록이 보고에 있다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-D26\report.md`
