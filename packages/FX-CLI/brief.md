# FX-CLI 명령줄·파일·기록 저장소·PC 저장소·드라이버·링크

## 문제

전체 검토 FR(판정 95, 96)에서 IO와 명령줄 쪽의 결함이 나왔다.

- 동시 저장이 다른 작성자의 바이트를 덮을 수 있다.
- 드라이버가 보낸 사실을 잃는다.
- 벤치 닫기가 끝나지 않는다.
- 거부 이유가 화면에 닿지 않는다.
- 기록 폴더 하나의 문제로 이력 전체를 잃는다.
- 사람용 명령줄 글에 한국어 전용 글, Rust Debug 꼴, 지난 개발 단계 낱말이 남아 있다.

## 목표

아래 지적의 실패 방식이 더는 나오지 않는다. 판단 D-10, D-11, D-12, D-17, D-18대로 계약이 바뀐다.

## 필독

- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙, 꼭 먼저)
- `D:\hbstudio-wt\coord\packages\FR\judgment.md` 1·2·4·5절
- 아래 지적 전체:
  - `FR-C\review-FNB.md`, `FR-C\review-VER.md`
  - `FR-X\review.md`(FR-ALL-02, 08, 18)
  - `FR-C\review-GAP.md`(FR-GAP-6의 글)
- 설계 4장(팩, 검증 수준), 7장(명령줄, 장비 소유, 무인 실행, 기록)
- `docs/interfaces/`의 `hbs_cli.md`, `hbs_files.md`, `hbs_run_store.md`, `hbs_machine_store.md`, `hbs_link.md`, `hbs_rpc.md`, `hbs_wire.md`, `hbs_engine_client.md`, `hbs_driver_std.md`, `hbs_driver_gdb.md`, `hbs_driver_t32.md`, `hbs_transport.md`, `conformance.md`
- 설명서 `docs/manual/README.md`의 명령줄의 언어, 실행 기록 내보내기, 결과 보기와 실행 이력

## 지적

| 지적 | 심각도 | 한 줄 |
|---|---|---|
| FR-ALL-02 | 차단 | 다른 편집기의 저장을 알림 없이 덮어쓸 수 있다(판단 D-18) |
| FR-FNB-1 | 주요 | driver_std: 동작 바이트를 보낸 뒤 `*OPC?` 단계의 실패가 `not_sent`가 된다 |
| FR-FNB-2 | 주요 | 확인할 수 없는 채널이 있으면 [연결 닫기]가 끝나지 않는다(판단 D-10) |
| FR-FNB-3 | 주요 | 팩 관리와 벤치 요청의 거부 이유가 응답에 실리지 않는다. 응답에 싣는 데까지가 이 꾸러미의 몫이다. 화면 표시는 FX-UI2가 한다 |
| FR-FNB-4 | 주요 | 시뮬레이션 실행의 기록 머리가 PC 신뢰 기록을 읽지 않는다(`not_enabled`, 개발 중 표시 없음) |
| FR-VER-1, FR-FNB-25 | 주요 | 기록 폴더에 이름 꼴이 틀린 폴더 하나가 있으면 이력 전체를 쓸 수 없다(판단 D-12) |
| FR-VER-2, FR-ALL-08 | 주요 | 정적 검사의 거부를 명령줄이 "사전 점검이 거부했다"고 말한다 |
| FR-ALL-18, FR-VER-5, FR-FNB-15 | 주요 | 영어 명령줄에 한국어 전용 글이 섞인다(판단 D-17). 여기에 든 것: `hbs_files::InputLimitExceeded`, `hbs_wire::WireError`의 한국어 `Display`, `hbs_link`의 고정 한국어, 팩 명령의 글, FR-FNB-6과 FR-GAP-6의 거부 글(지난 단계 낱말 「3단계」·「4단계」를 사실로 바꾼다) |
| FR-FNB-7, FR-VER-12 | 경미 | 마지막 줄이 찢긴 기록을 열지도 내보내지도 못한다(판단 D-11) |
| FR-FNB-9 | 경미 | 이 판의 엔진이 내는 철자가 앱의 표에 없어 「이 버전이 모르는 값」으로 보인다(`hbs_engine_client`의 표) |
| FR-FNB-10 | 경미 | 어댑터 종료를 확인하지 못하면 장비 잠금이 남아 다시 연결이 자기 옛 세션 때문에 거부된다 |
| FR-FNB-11 | 경미 | 없는 허가 id가 조용히 허가 없음으로 바뀌고 기록에는 그 id가 남는다 |
| FR-FNB-12 | 경미 | 콘솔 알림 설치·해제 실패가 글 없이 종료 코드만 바꾼다 |
| FR-FNB-13 | 경미 | 잘못된 제어 줄 하나를 원인 `eof`인 제어 상실로 기록한다 |
| FR-FNB-14 | 경미 | 벤치 실행 시작 거부의 세부가 늘 `no_open_bench`다 |
| FR-FNB-16, FR-VER-6 | 경미 | 사람용 출력에 Rust Debug 꼴이 나온다 |
| FR-FNB-17, 18 | 경미 | driver_gdb: 거부와 취소의 분류, `E`로 시작하는 값 답을 오류로 읽음 |
| FR-FNB-20 | 경미 | 적합성 연결이 `device.cancel`을 제품과 다른 칸으로 보낸다 |
| FR-FNB-21 | 경미 | `hbs pack enable`의 id 불일치와 EOF가 글 없이 끝난다 |
| FR-FNB-22, FR-VER-11 | 경미 | `run`의 사용법 줄과 `--arm` 오류가 실제 명령줄과 맞지 않는다. `hbs --help`와 `hbs help`가 명령 목록을 보인다 |
| FR-FNB-23, FR-VER-7 | 경미 | `hbs export` 오류 글에 `hbs:`가 두 번 나오고 `\\?\` 접두가 붙는다 |
| FR-FNB-28 | 경미 | 무인 실행 허가가 쌓이기만 한다(만료된 허가 정리) |
| FR-VER-3 | 경미 | 실행 폴더 경로가 260자를 넘으면 원인을 말하지 않고 시뮬레이터가 뜨지 못한다 |
| FR-VER-4의 기록 몫 | 경미 | 시뮬레이터가 말한 원인이 실행 기록과 화면에 실리지 않는다. 정적 검사 몫은 FX-PLAN이 한다 |
| FR-VER-9 | 경미 | 영어 출력의 단수·복수와 대소문자 |
| FR-VER-14 | 경미 | 테스트가 없는 파일의 `hbs check`가 아무 말 없이 성공한다. 검사한 테스트가 없다는 한 줄을 보인다 |

## 계약과 접점

- 판단 D-10, D-11, D-12, D-17, D-18.
- `crates/hbs_cli/src/output.rs`는 FX-ENG1의 몫이라 고치지 않는다.
- `hbs_wire`와 `hbs_engine_client`의 공개 표면은 더하기만 한다. 화면 쪽 크레이트(`hbs_station`, `hbs_runs`, 뷰)는 다른 꾸러미가 고치는 중이다.
- 벤치 제어 응답에 거부 이유를 싣는 것은 묶음 C의 계약 변경이다(공통 규칙 2절의 5).

## 범위 밖

- 보류한 것(판정 5절): USB 다시 잡힘, RS-485 멀티드롭의 기능, 실장비 검증 수준, SCPI NR3. 거부 글만 고친다.
- 소유자에게 묻는 명령줄 편의(판정 6절): CSV 변환 명령, `fmt`의 폴더, `export -o`, 여러 파일 실행 줄의 파일 표시.

## 수용 기준

공통 규칙 4절. 더해서: 영어와 한국어의 사람용 글을 실제 `hbs.exe` 프로세스로 대조하는 시험이 이 꾸러미가 고친 글마다 하나 이상 있다(`--lang`이 없을 때, `en`일 때, `ko`일 때).

## 보고

`D:\hbstudio-wt\coord\packages\FX-CLI\report.md`
