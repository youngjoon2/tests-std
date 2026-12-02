# LB-N 검토 (별도 안전 검토, Fable 5.2)
- reviewed_commit: ba3ffade39f36746e05c38c41344334a258a30e7 | base: 6fb47d9a6fdcfc4454df962cdbc1702c5eefe1b0 | verdict: 수정 필요

> 주도 세션이 옮김(요약).

## 수행한 검증
- **읽은 코드.** 보고의 열 곳, 세션 다시 읽기(`interactive.rs` 440~560행, `attach`), `Binding::from_opened`, `bench_check.rs`, `loader.rs`. 벤치를 읽는 곳 전부와 `Device::address`를 쓰는 곳 전부를 grep으로 대조했다.
- **실행.** 이미 지어진 `hbs.exe`로 `hbs check --bench`를 두 번 돌렸다(F1). cargo는 돌리지 않았다.
- **렌즈별.**
  - 주소 없는 장비가 포트를 여는 길: 없다.
  - 잠금 키: 합친 장비의 정규형 주소다.
  - `Selection::read`의 바꿔치기 길: 없다.
  - 대신 세우는 길: F1 하나를 찾았다.

## 결함
- **F1 [주요] `read_bench_layers`.** 로컬 층이 대상이 없는 링크면 「없음」으로 읽고, 공용 층만으로 진행한다(실행으로 확인).
  - 관찰: `hbs check --bench`가 `bench local layer: none`을 쓰고 계속한다. probe, safe, run, 엔진의 연결도 같은 읽기를 쓴다. 그래서 이 PC의 주소 대신 팀 파일의 주소로 장비를 여는 길이 된다.
  - 기대: `쓸 수 없음`과 종료 2.
  - 원인: `NotFound` 한 갈래가 「이름이 없음」과 「이름은 있는데 닿지 못함」을 함께 받는다.
  - 공용 층을 읽은 뒤 네트워크 공유가 끊기는 경우도 같을 수 있다(추정).
- **F2 [주요] 세션 실행 머리.** 장비의 `layer`는 연결 때의 선택에서 오고, `inputs`의 두 층은 시작 때 다시 읽은 바이트에서 온다.
  - 그 사이에 로컬 층이 생기거나 지워져도, 열기 요청과 `expect`가 같으면 실행이 시작되어 둘이 어긋난다(코드 읽기로 찾음).
  - `hbs_cli.md` 2640행의 「연결이 고정한 두 층을 다이제스트로 대어」와 코드가 다르다.
- **F3 [주요] 엔진 쪽 갈래에 시험이 없다.** 다음 변이를 넣어도 실패하는 시험이 없다.
  - `preflight`에서 `no_address`나 출처를 바꾸는 변이
  - `prepare`의 `unaddressed` 거부를 지우는 변이
  - `Selection::validate`의 역할 거르기를 지우는 변이
  - `Selection::read`가 `client_saw`를 부르지 않는 변이
  - `Destination::Session`이 기대값 없이 읽는 변이
  - `bus_open`·`RecoveryPlan`·`open_request`·`DriverHost::start`의 `None` 갈래
- **F4 [경미] `bench_check.rs`의 `bench_name(..).unwrap_or_default()`.** 기본값 채우기다.

## 계약의 문제
- 「없음」의 정의: `hbs_files.md` 41.1(링크는 실패)과 41.5(`NotFound`)가 부딪힌다.
- 세션 실행이 대는 다이제스트: F2.
- 모든 장비에 주소가 없어도 `hbs probe`는 종료 0이다.
- 수동 세션 기록: 머리에 `layer`는 있는데 `inputs`에 두 층이 없다.
- LB-G 전의 앱은 로컬 층이 있는 벤치를 거부한다. 대신 세우지는 않는다.

## 확인하지 못한 것
- 시험과 gate의 실행
- F2의 재현
- 무장이 풀리는 처리의 끝
- `hbs_bench`·`hbs_wire`·`hbs_record`의 새 시험 본문
- 같은 장비를 다른 글로 가리키는 두 주소의 잠금 키(로컬 층 전부터의 성질)

REVIEW LB-N ba3ffade39f36746e05c38c41344334a258a30e7 verdict=수정 필요