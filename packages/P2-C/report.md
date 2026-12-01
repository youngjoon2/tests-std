# P2-C 보고
- rev: 22 | package: P2-C | status: done
- branch: pkg/P2-C | commit: e863e33629bcbd98d672cc294b153c967d75e65d | gate: PASS(범위 파일 19행을 path로 고친 사본으로)

> 주도 세션이 옮김(줄임): 에이전트의 마지막 메시지 본문이다. 커밋은 둘이다: 2fc7c2d6(본 변경), e863e336(문서 두 곳의 자리 바로잡기). base에서 106파일, +2243/−33이다.

## 변경 요약
| 지시 | 파일과 절 |
|---|---|
| 1 ADR | 0057 로컬 벤치 층, 0058 실행 묶음, 0059 계산 코드 명령. 색인에 세 행 |
| 2 설계 | 01, 02, 04(`outputs`의 `unit`·`type`·`like`·`like_unit`, `computed`, `command_vectors`, calc 팩, 정규식 예외), 05, 06(6.3, 6.4, 6.7 실행 묶음), 07(`--suite`, 로컬 층, 지문, 허가, 주소 없음, 기록 판 5), 11(`hbs_cmd_calc`, 규칙 9), 13, 14(블록 뒤에 덧붙임) |
| 3 계약과 낱말 | `hbs_bench.md` §33 로컬 층, §34 묶음, §35 넓힌 매니페스트. `hbs_files.md` §41(`bench_layers`, `LocalExpect`). `hbs_catalog.md`, `hbs_plan.md`, `hbs_engine.md`, `hbs_cli.md`, `conformance.md` 손 계산 벡터. 뷰·모델 계약의 짧은 절. `ux.md` 3절: 출처 `계산`, `벤치 로컬 층`, 새 축 `실행 묶음`, `주소 없음`. 용어집, 기능 사양서 §4.6, 코드 지도, `dependencies.md`의 regex 승인 줄 |
| 4 기록 판 5 | `hbs_record.md` 「기록 판 5」. 골격 `version5.rs`. 손 기록 `fixtures/s11/record5/`, 묶음과 calc의 손 기록 |
| 5 전송 | `bench.preflight`·`bench.connect`에 `bench_local?`, `run.start`에 `suite?`, 묶음 D의 계산 출력(`t`/`clock` 없음, `detail?`, 콜백 거부 `computed_command`). host_api는 `^1` 그대로. 정책 `wire-fields.txt`에 9, `wire-keys.txt`에 4 |
| 6 손 fixture | `fixtures/s11/bench_layers`, `suites`, `calc`(선언 12, 벡터 31), `record5` |
| 7 골격 | `hbs_schema`의 `BenchLayer`·`StopOn`·StatusWord 다섯, `hbs_bench`의 `local.rs`·`suite.rs`, `hbs_files`의 `bench_layers.rs`, `hbs_record`의 `version5.rs`, `hbs_wire`의 `command.rs`. 몸은 `NotInThisStage`. `layers.json`에 `hbs_cmd_calc`와 api 규칙 `regex-only-in-calc` |

## 수용 기준별 근거
- 판 1~4 기록, 묶음 A~D, 기존 fixture의 바이트는 그대로다. 바꾼 기존 기준은 둘이다: `hbs_bench`의 종류 표(38 → 41), StatusWord 다섯.
- 핵심 gate PASS(고친 범위 사본으로). 자체 시험은 487 통과, 1 실패(`tokens-vanishing-slot-file-is-busy`. 이 꾸러미와 무관하다고 근거 넷을 댔다).

## 설계 결정과 이유
- **판.**
  - host_api는 `^1`, 프로토콜 판은 1 그대로다. 옛 호스트는 `computed`를 `Unrecognized`로 받는다.
  - `RECORD_VERSION`은 4 그대로다. 판 5 멤버를 처음 쓰는 구현 꾸러미가 올린다.
  - Rust 멤버 `Start::suite`, `BenchFiles::bench_local`, `Finished::outputs`·`detail`은 구현 꾸러미에 남겼다.
- **이름.** `let`/`verdict`의 근원 멤버는 `computed_from`이다. `BenchLayer`·`StopOn`은 `hbs_schema`에 둔다.
- **로컬 층.**
  - 로컬 층은 `schema = 1`이다. 공용 층의 `schema = 2`에서 `address`는 선택이다.
  - 주소가 없으면 사전 점검에서 거부한다. 지문은 합친 값으로 짓는다.
  - 엔진이 로컬 층의 자리를 정한다(`bench_local_beside`). 어긋나면 `bench_local_mismatch`다.
  - 로컬 층은 실행 입력 다이제스트에 넣지 않는다.
- **묶음.**
  - 경로 마디 `suite`, 줄 `suite_stop`을 둔다.
  - `suite_stopped`는 종료 코드 2가 아니다.
  - `hbs export`는 폴더 여럿을 받는다(확인했다).
- **calc.**
  - `factor: ratio`, 정규형 철자, 유효숫자 12자리다.
  - 온도의 차와 배율은 실패다.
  - 실패 낱말은 여덟이다. 매니페스트 키 `command_vectors`를 둔다.

## gate 출력
- 공식 범위로: `scope line 19: 'docs/architecture/dependencies.md' is not in the protected set; use a 'path' entry` → FAIL [inputs]
- 19행만 path로 바꾼 사본으로: `[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)`
- 자체 시험: `[test-gate] FAIL (487 passed, 1 failed)`(`tokens-vanishing-slot-file-is-busy`)

## 계약과 다른 점, 남은 것
- 골격의 `NotInThisStage` 15곳은 LB-N과 SUITE-N1이 지운다.
- 손 바이트의 읽기·쓰기·거부 시험은 구현 꾸러미의 몫이다.
- `hbs_cmd_calc`, `packs/calc/`, regex와 vendor는 CALC-N2의 몫이다.
- 요구 행은 리드의 몫이다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. 범위 파일 19행을 `path`로 고친다.
2. ADR 색인의 0056(CSVD)과의 겹침을 정리한다.
3. 범위 밖 문서를 고친다:
   - `docs/design/README.md`
   - `AGENTS.md` 5절(`hbs_cmd_calc`, 정규식 규칙)
   - `tools/README.md`(api 규칙과 reach 규칙)
   - `docs/architecture/interfaces.md`, `runtime.md`, 이어받기 안내
4. `tokens-vanishing-slot-file-is-busy`를 따로 살펴본다.

REPORT P2-C e863e33629bcbd98d672cc294b153c967d75e65d gate=PASS