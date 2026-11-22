# S3-C3a 통신, 어댑터 런타임, 기술 파일의 계약: 32c(`hbs_transport`), 34r(`hbs_adapter`), 35(기술 파일 모델과 템플릿 언어)
- package: S3-C3a | 단계: 3 | 차선: N

## 문제

3단계의 드라이버 길(설계 4장 "가장 작은 드라이버", 11장 크레이트 표와 규칙 3·6, 12장 3단계, 16장 3.2·3.4절, req ACC-3.9, TYP-6, TYP-8~TYP-11, PCK-10)이 기대는 계약 셋이 없다. 그리고 S3-CB가 `hbs_bench`에 남긴 경미한 결함이 다음 주인을 기다린다.

- **32c 통신(`hbs_transport`, 계약 32의 단위).** S3-C0이 들인 빈 크레이트다(간선 `hbs_schema`, `hbs_bench`, `windows` 기능 다섯). 드라이버 실행 파일이 장비에 닿는 얇은 통신 trait, 서로 구별되는 오류(없는 주소, 다른 프로세스가 쥔 장치, 기한 초과, 상대가 닫음, 그 밖의 IO), 시리얼 설정과 그 장치 제어 블록 값의 표, 메모리 안의 쌍(드라이버 시험과 적합성 터널의 끝)이 없다. 주소의 꼴과 정규형은 S3-CB가 `hbs_bench`에 두었는데(`hbs_bench.md` 31.2절, `TransportAddress`) 그 주소를 받아 여는 쪽의 글이 없다. 탐침의 제어선 읽기가 1부에 드는 것(ADR 0032 D의 2, 잠정)과 DLL 적재가 3단계에 없는 것(ADR 0032 D의 6, N OD-77 (a))도 계약에 적히지 않았다.
- **34r 제품 어댑터 런타임(`hbs_adapter`, 계약 34의 단위).** 빈 크레이트와 빈 시험 전용 실행 파일 `hbs-adapter-rig`(N OD-44 (a))뿐이다. 제품 어댑터가 묶음 A·B·C를 받는 분류(HB-18의 차례), 장비 IO와 독립인 EOF 감시, 저장한 안전 계획과 그 실행(HB-16, `delay_ms`, `grace_ms`), 자기 기한 안의 끝, 시계 `adapter`의 시각, `device.cancel`·`device.kick`·`device.health`, `mode: safe_only`의 거절, credit, `initialize` 답에서 선언하는 두 기한(N OD-24)의 표면과 뜻이 없다. 넘겨받은 어댑터 몫 둘(묶음 B 한계 3의 메시지 수준 모르는 멤버, 지령되지 않은 안전 항목의 이유)의 뜻도 적히지 않았다(N 계획 9절 첫 표 2행, OD-67, OD-68).
- **35 기술 파일 모델과 템플릿 언어.** `hbs_bench`에 기술 파일의 모델, 복호기, 템플릿 언어(타입 있는 자리표시, 응답 해석, 위치 규칙, 오류 말뭉치)가 없고 `hbs_driver_std`는 `fn main() {}`이다. `hbs_files::kind_of`는 `.driver.toml`을 `Other`로 답한다(Step 0 V-j). 기술 파일을 타입에 대는 검사(`hbs_plan`, N OD-70 (a))와 벤더 동작의 선언·결합과 레지스트리 몫(N OD-76, TYP-11, G 계획 B-14·D-28)의 글이 없다. S3-CX의 입력 한도 표에 기술 파일·벡터·템플릿의 줄이 없다(N 계획 9절 첫 표 12행). 설계 14장의 `relay8.driver.toml`을 계약의 글로 읽으려면 철자 넷과 뜻 둘을 정해야 한다(Step 0 2.9절, 판정 4절의 7). 설계 11장 규칙 6의 읽기(ADR 0032 O)를 기계로 볼 `api` 규칙이 가리킬 기술 파일·템플릿 파서의 경로가 없다.
- **`hbs_bench`에 남은 것.** S3-CB 별도 검토의 경미 F1~F4와 31.9절 14의 틀린 근거 글(K2), 쓰이지 않을 수 있는 `WiringProblem::TargetInvalid`(검토 K4, 판정 9절 R5, 15절의 6)를 다음에 `hbs_bench`를 가지는 이 꾸러미가 닫는다(판정 10절).

## 목표

- N 계획 7.2절의 S3-C3a 행 b, c, d가 이 가지에 있다. 행마다 커밋 하나이고 차례는 b, c, d다(아래 "행").
- 새 계약 문서 셋(`hbs_transport.md`, `hbs_adapter.md`, `hbs_driver_std.md`)과 넓힌 문서 넷(`hbs_bench.md`, `hbs_plan.md`, `hbs_catalog.md`, `hbs_files.md`의 새 절)이 표면, 보장, 호출자가 가정하면 안 되는 것, 사례 표, 이 단계에 없는 것과 그것을 채울 물결 꾸러미, 근거를 적는다. 골격이 컴파일되고, 본문이 필요한 자리는 그 문서가 적은 곳에서만 `NotInThisStage`다.
- 크레이트를 넘는 손 기준(템플릿 말뭉치와 기대 진단, `descriptor_relay8()`, 말뭉치의 다이제스트)이 선다. 1·2단계의 모든 시험과 기준이 "계약과 접점"이 이름 댄 고침 밖에서는 바뀌지 않고 통과한다(W-1). 박아 둔 답(`kind_of`의 `.driver.toml` → `Other`, 벤더 동작 줄의 `unresolved`)은 물결 꾸러미까지 남는다(W-2 (a)).
- 병합하면 S3-N5a(`hbs_transport`)와 S3-N5d(`hbs_bench`의 기술 파일, `kind_of`)가 시작할 수 있고, S3-N5b(S3-N4w 뒤), S3-N9r, S3-N9d, S3-N5c, S3-C2b b1(32b와 34c: 런타임 낱말과 기술 파일 모델), S3-C3b가 기댈 글이 선다. 주도 세션이 규칙 6의 `api` 규칙(ADR 0032 O)을 넣을 수 있다.

## 행

| 행 | 계약 | 몫(설명 문서 말고) | 문서 | 앞에 있어야 하는 것 |
|---|---|---|---|---|
| b | 32c | `hbs_transport`의 골격과 진짜 본문(trait, 오류, 시리얼 설정의 표, 메모리 안의 쌍) | `hbs_transport.md`(새) | base: S3-C0, S3-CB |
| c | 34r | `hbs_adapter`의 골격과 진짜 본문(받는 분류표, 낱말의 철자, 공개 상수), 시험 전용 실행 파일 `hbs-adapter-rig`의 골격 | `hbs_adapter.md`(새) | base: S3-C2a 2부(그 base에 S3-C1 1부) |
| d | 35 | `hbs_bench`의 기술 파일 몫과 남은 것(F1~F4, K2, `TargetInvalid`), `hbs_files`의 파일 종류와 한도 줄, `hbs_plan`의 검사와 결합의 골격, `hbs_catalog`의 벤더 동작 몫, `hbs-driver-std.exe` 골격, 템플릿 말뭉치, `descriptor_relay8()`, 다이제스트, `fixtures/README.md`의 descriptors 소절 본문 | `hbs_driver_std.md`(새), `hbs_bench.md`의 새 절과 31절의 고침, `hbs_plan.md`·`hbs_catalog.md`·`hbs_files.md`의 새 절 | base: S3-CS, S3-CB, S3-CX, S3-C4p, S3-N9p |
| | **병합(b, c, d).** 마지막 행 뒤의 별도 검토가 `PASS`이거나, 받아들인 결함을 한 번의 수정 회차로 고친 커밋이면, 주도 세션이 핵심 gate를 다시 돌리고 한 번에 병합한다(workflow 1절, ADR 0026). 병합 뒤 주도 세션이 전체 gate와 홀로 빌드 확인(판정 12절의 (12))을 돌리고, 규칙 6의 `api` 규칙과 `wire-keys.txt`(N 계획 L-6)를 맞춘다 | | | |

- 세 행은 경로가 겹치지 않고 서로의 표면에 기대지 않는다(부록 3 3절, N 계획 7.2절 표 아래). 한 가지에서 b, c, d의 차례로 쓴다. d의 `hbs-driver-std.exe` 골격이 b나 c의 표면을 부르면 그 차례가 이유가 된다.
- 행마다 그 커밋에서 핵심 gate가 통과한다. 한 행이 다른 행의 몫을 미리 쓰지 않는다.

## 필독

- 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md`: 1절, 4절의 7·8·13, 6절의 4, 8절의 1, 9절(R5, R6, R8, COM 상한의 출처), 10절(F1~F4, K1~K8), 11절, 12절의 (8)과 (12), 14절의 R1, 15절의 1과 6. 계획과 다르면 판정이 맞다.
- Step 0 `D:\hbstudio-wt\coord\packages\S3-C\step0.md`: 1.1절의 F-8(차이 1), 1.2절의 V-d, V-e, V-j, V-l, V-m, 2.9절, 3.2절, 3.3절, 3.4절, 4절의 "S3-C0"의 6과 "S3-C3a", 5절의 7. 계획과 Step 0이 다르면 Step 0이 맞다.
- N 계획 `D:\hbstudio-wt\coord\packages\S3-C\plan.md`: 0.2절(W-1, W-2, W-3, W-6, W-7), 0.4절의 T-1, T-2, T-3, T-4, T-7, T-8, T-9, T-11, T-12, T-13, T-14, T-15, 1.1절의 "어댑터와 드라이버", 1.2절 표의 32(32c), 34, 35 행, 1.3절, 1.4절의 `pack_test`와 `driver_tcp` 행, 2절의 2, 7, 8, 24, 25, 30, 33행, 3.2절 표의 "주소의 꼴", "어댑터가 선언하는 기한", "능력의 단위", "적합성 결과" 행, 4절의 "계약 32c", "계약 34", "계약 35", "계약 변경 S3-CB", "계약 변경 S3-CX"(CX-a의 문장), 5.1절 표의 descriptors·`descriptor_relay8()`·`fixtures\README.md` 행과 표 아래, 5.2절, 5.3절의 ACC-3.9 행과 "남는 미검증", 6절 표, 7.2절의 S3-C3a 행과 범위 요지와 표 아래 첫 글머리, 7.3절, 7.4절의 S3-N5a, S3-N5d, S3-N5b, S3-N9r, S3-N9d, S3-N5c, S3-N6c, S3-N6 행과 표 아래의 "마지막 꾸러미가 표지를 없앤다", 8절의 B-14 행, 9절 첫 표의 2, 10, 12행, 10절의 OD-5, 8, 22, 23, 24, 26, 38, 44, 46, 47, 55, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 85, 11절의 L-1, L-4, L-6, L-8, L-12.
- 부록 3 `part-adapter.md`: 0.2절(A-1~A-6), 0.3절, 1.1절(런타임의 몫: "덮는 것"의 1과 3, 요지의 런타임 부분, "설명 문서가 적을 것"의 1~6과 8, 가정 금지, 골격), 1.2절 전부, 1.3절 전부, 2절, 3절의 S3-C3 행 b, c, d, 4절의 S3-N5a, S3-N5d, S3-N9d, S3-N5b, S3-N5c와 S3-N6 몫(이 표면을 시험으로 닫을 꾸러미), 5절, 6절의 X-1~X-12, 7절의 OD-adapter-1~13, 19~22. 계획과 다르면 계획이 맞다(2절 2·7·30·33행과 4절이 고친 곳).
- 부록 1 `part-engine.md`: 1.3절(32c의 요구. 공개 듣기, DLL 적재, 주소·신원·설정 규칙의 자리는 계획 4절과 2절 2행이 고쳤다), 4절의 "S3-N5". 부록 2 `part-proto.md`: 1.1절의 33b와 소비자 표의 `device.cancel`, `device.kick`, `device.health` 행.
- G 계획 `D:\hbstudio-wt\coord\packages\S3-CG\plan.md`: 2절의 D-19와 D-28, 4.3절 "바꾼 것"의 3, 8.1절의 B-14, 10절의 OD-9와 OD-42. 부록 `..\S3-CG\part-views.md` 1.2절 동작의 6("설정 안 함, 제공 안 됨, 벤더 고유").
- 앞 계약 꾸러미의 보고: `D:\hbstudio-wt\coord\packages\S3-C0\report.md`(세 크레이트의 매니페스트, 셋째 행의 Win32 부름과 기능 표, `hbs-adapter-rig`, `testBins`), `S3-CB\report.md`와 `S3-CB\review.md`(F1~F4, K1~K8, 하류가 부를 자리), base에 있는 S3-CS, S3-CX, S3-C4p, S3-N9p의 `report.md`.
- `docs\adr\0032-stage-3-contract-decisions.md`의 A, B, C의 3과 5, D, I, N, O, P, U, "결과"의 위험. ADR 0030 결정 2~5. ADR 0026 결정 1과 3.
- 설계: 3장(릴레이와 콘솔의 안전 위치와 설정, 벤더 동작), 4장(매니페스트의 `[[driver]]`와 그 밑의 두 글머리, 열기, "가장 작은 드라이버", 시뮬레이터와 `[sim]` 상대, 검증 수준), 7장(시간과 시계 `adapter`, 안전 계획과 사다리, 종료 경로, 장비 소유), 11장(크레이트 표, 계약 32의 단위, 규칙 3과 6), 12장(3단계, 안전 관문의 머리), 14장(`desk3.bench.toml`, `acme.relay8`의 `pack.toml`과 `relay8.driver.toml`), 16장 3.2절, 3.4절 표의 32, 34, 35 행과 "묶음 C의 소비자", 3.7절.
- 계약 문서(base): `hbs_bench.md` 9절, 16.2절, 19~21절, 24절, 25~27절, 31절 전부, `hbs_files.md` 22절, 24절, 25절, 29절, 30절과 S3-CX가 더한 입력 한도 표의 절, `hbs_catalog.md`의 레지스트리와 드라이버 요약의 절, `hbs_plan.md`의 4.13.5절과 S3-C4p가 더한 계약 25 넓힘의 절(벤더 고유 칸, `settings`·`target` 검사, `TargetInvalid`를 무엇으로 했는지), `hbs_wire.md`의 묶음 A 오류 객체와 `device.open`의 `mode`, S3-C2a가 더한 장비 쪽 묶음 C의 절, `hbs_rpc.md`의 계약 20과 S3-C1 b가 더한 절(받는 칸, `Lane::Kick`, 종료 신호), `hbs_sim.md` 머리(규칙 6의 읽기), `hbs_testkit.md`의 감독기와 12절, `hbs_cli.md` 4절(설치 배치).
- 등록부 `docs\architecture\interfaces.md` 3.4절의 32, 34, 35 행과 5절.
- `docs\architecture\quality-rules.md`의 HB-2, HB-11, HB-12, HB-13, HB-16, HB-17, HB-18, HB-22, HB-25, HB-27, FB-1, FB-2, FB-6, FB-7, FB-8, FB-9, ER-1, ER-2, ER-3, TS-2, TS-6, TS-7, TS-10, TS-11, TS-14, TS-16, FX-2, FX-3, ST-2, ST-3, ST-4, RS-5, LC-5, LC-6, WU-9, AR-5. `docs\architecture\overview.md`의 DR-6. `docs\architecture\dependencies.md` 1장(`windows`, `futures`의 줄)과 4장(정규식 엔진 없음).
- `tools\README.md`의 "Forbidden APIs"(`ffi`, `device` 규칙과 "What the scan still cannot see"), "Fixture paths", 컴파일 때 읽기(`include_str!`), "Scans"(`wire-fields.txt`, `wire-keys.txt`, 이름 훑기). `tools\policy\layers.json`의 `crates`, `reach`, `testBins`.
- `docs\spec\ux.md` 3절(원천, 드라이버(능력별), `템플릿(미검증)`, `벤더 고유`, `시뮬레이션할 수 없음`, `쓸 수 없음(이유)`).

## 계약과 접점

- **성격.** 계약 꾸러미다(lead.md 4절, ADR 0026 결정 3): 컴파일되는 골격(타입과 trait. 본문이 필요한 자리는 그 크레이트 오류의 `NotInThisStage` 하나), 설명 문서, 크레이트 사이를 넘는 손 기준. 이 꾸러미의 손 기준은 행 d의 셋이다: 템플릿 말뭉치(`fixtures/s3/descriptors/corpus/**`의 `.driver.toml`과 기대 진단 `.diag`, `hbs-diag 1`. `hbs_bench`, `hbs_files`, `hbs_plan`이 읽는다), `hbs_bench::fixtures`의 `descriptor_relay8()`(설계 14장 기술 파일의 복호된 모델. `hbs_driver_std`, `hbs_plan`, 적합성 쪽이 쓴다), 다이제스트 `fixtures/s3/digests/descriptors.txt`(`hbs-digests 1`, 손 계산, TS-5). 한 크레이트 안에서 닫히는 사례(주소·설정 표, 메모리 쌍, 분류, EOF 세 경우, 취소, `safe_only`, 템플릿의 왕복)는 문서의 사례 표로 적고 물결 꾸러미가 시험으로 쓴다(W-6). 계약 행의 시험은 자리마다의 단계 표지, 진짜 본문, 데이터 파일의 판 줄과 꼴, 손 기준이 계약의 글과 맞는지를 본다.
- **base에 있어야 하는 것**(N 계획 7.2절의 S3-C3a 행, 판정 8절의 1의 차례).
  - S3-C0: 빈 `hbs_transport`(`windows` 기능 `Win32_Devices_Communication`, `Win32_Foundation`, `Win32_Security`, `Win32_Storage_FileSystem`, `Win32_System_IO`. `Win32_System_LibraryLoader`는 없다), 빈 `hbs_adapter`(`Win32_System_Performance`, `[[bin]] hbs-adapter-rig`과 빈 소스 `src/bin/hbs-adapter-rig/main.rs`, dev `hbs_testkit`과 `hbs_schema` `fixtures`), 빈 `hbs_driver_std`(`[[bin]] hbs-driver-std`, `src/main.rs`), `testBins`의 `hbs_adapter: [hbs_adapter]`, `hbs_driver_std: [hbs_testkit]`, `hbs_cli`와 `hbs_link`의 `hbs_driver_std` 줄. 세 크레이트에 `fixtures` 기능이 없다(S3-C0 보고).
  - S3-CB: `hbs_bench`의 `TransportAddress`(`read`, `normal_form`), `AddressProblem`, `ReportedIdentity`, `ImageFormat`, `min_from`과 `rating_min`, `hbs_bench.md` 31절.
  - S3-C2a 2부(a2, r1, a3): 장비 쪽 묶음 C의 철자와 칸(`device.cancel`, `device.kick`, `device.health`와 `status`의 철자, 적합성의 터널 알림 한 쌍과 터널 주소의 꼴, `initialize` 답의 선택 멤버 둘, `device.safe` 답의 채널 항목에 든 이유 멤버, 탐침의 제어선 보고 멤버), 3단계 기록의 낱말(끝 상태 줄의 지령되지 않은 이유, `event` 줄의 모르는 멤버). 그 base에 S3-C1 1부가 있다: `hbs_rpc`의 `SafeOnEof`, `reserve`, `Lane::Kick`과 받는 칸, `hbs_sim.md` 머리의 규칙 6 읽기.
  - S3-CS: 개정한 std 팩 `0.3.0`, 데이터 크레이트의 관문 규칙, 사용자 팩 자리, `ImageFormat` 두 벌을 잇는 자리, `fixtures/README.md` 3단계 절의 머리와 descriptors 소절의 자리 줄(T-11).
  - S3-CX: `hbs_files`의 입력 한도 표와 그 `hbs_files.md` 절(이 행이 줄을 더한다. 종류가 표보다 먼저여야 하므로 이 행은 S3-CX 뒤다, N 계획 4절 계약 35).
  - S3-C4p와 S3-N9p: `hbs_plan.md`의 계약 25 넓힘 절과 그 본문(폼 값의 벤더 고유 칸 골격, `settings`·`target` 검사가 스키마를 어디서 왔든 `ParamSchema`로 받는다는 글, `TargetInvalid`를 무엇으로 했는지). 이 행은 `hbs_plan`을 곁에 고치지 않는다(N 계획 7.2절).
  - S3-D0과 ADR 0032의 승인(main `d060386`).
  - 하나라도 없으면 그것에 기대는 행을 하지 않고 멈추고 보고한다.
- **행 b: 계약 32c**(부록 3 1.3절을 계획 4절 "계약 32c"가 고친 것, 부록 1 1.3절의 요구, OD-5, OD-8, OD-38, OD-77).
  - 표면의 요지(가칭, 아래 "이름"): 얇은 통신 trait 하나(열기, 기한 있는 쓰기와 읽기, 받은 것 비우기, 닫기. 스레드에서 막아 부른다. 비동기 런타임이 없다), 열기는 `hbs_bench::TransportAddress`와 전송 설정을 값으로 받는다(주소를 다시 해석하지 않는다, OD-5), 타입 있는 오류(없는 주소, 다른 프로세스가 쥔 장치, 기한 초과, 상대가 닫음, OS 코드와 글을 든 그 밖의 IO, 단계 표지. 서로 다르게 보인다, ER-3), 시리얼 설정(속도, 데이터 비트, 패리티, 정지 비트, 흐름 제어, 열 때의 DTR·RTS 수준)과 그 장치 제어 블록 값으로 옮기는 표, 메모리 안의 쌍, 탐침의 제어선 읽기(ADR 0032 D의 2, OD-8 (b) 잠정).
  - 진짜 본문: trait과 오류 타입, 설정 표(받지 않는 값은 열기 전에 거부한다), 메모리 안의 쌍. 단계 표지: 열기와 IO, 제어선 읽기. S3-N5a가 채우고 표지를 없앤다(N 계획 7.4절).
  - 공개 표면에 듣기가 없다(계획 2절 2행, OD-5). 시리얼 주소는 `serial:COM<n>`뿐이다(OD-38. USB 신원 주소와 장치 나열은 4단계). DLL 적재가 없다(ADR 0032 D의 6, OD-77 (a)).
  - `hbs_transport.md`(새)가 적을 것: 부록 3 1.3절 "덮는 것" 1, 2, 4~6, 8과 가정 금지(3의 주소 해석은 `hbs_bench` 31.2절을 가리킨다. 7의 DLL 적재는 3단계에 없다고 적는다), 부록 1 1.3절 "문서가 적을 것"의 1, 2, 4, 9(모든 읽기와 쓰기에 기한, 다시 보내지 않고 다시 잇지 않음, 드라이버 실행 파일만 링크, `open_effects`를 바꾸지 않음), 시리얼 열기와 제어선 읽기가 "실장비 미검증"이라는 것(TS-10, T-2, N 계획 5.3절 "남는 미검증"), Step 0 F-8의 문장("FFI는 `hbs_rpc`, `hbs_testkit`, `hbs_transport`에 허용된다. 장비 API와 `std::net`은 `hbs_transport`와 `hbs_testkit`(루프백)뿐이다", Step 0 4절 S3-C0의 6), 부름마다 드는 `windows` 기능의 출처(S3-C0 보고 셋째 행의 표), 단계 표지의 자리와 그것을 채울 S3-N5a, S3-N5a가 문서의 표에서 쓸 사례 표(부록 3 4절의 S3-N5a 1, 2, 4, 6을 계획 7.4절이 고친 것).
- **행 c: 계약 34r**(부록 3 1.1절의 런타임 몫을 계획 4절 "계약 34"가 고친 것, OD-23, 24, 26, 44, 46, 47, 67, 68, 73).
  - 표면의 요지(가칭): 드라이버가 구현하는 장치 trait(열기, 호출, 안전 항목 하나, 취소, kick, health, 닫기. 스레드에서 막아 부른다), 어댑터의 한도(EOF 뒤 끝내는 기한과 지연 한도. 코드 상수, RS-5, OD-24 (a)), 서버 입구(`serve`), 시각 `Stamp`와 그것을 찍는 유일한 길(`stamp`. 시계는 언제나 `adapter`, 시스템 공통 단조 카운터, OD-26 (a)), 장치 오류(묶음 A 오류 낱말의 갈래), 받는 분류표, 런타임이 내는 낱말의 철자 함수, 시험 전용 실행 파일 `hbs-adapter-rig`.
  - 진짜 본문: 받는 분류표(묶음 A·B·C의 모든 메서드, 터널 알림 한 쌍 포함)와 낱말의 철자 함수, 공개 상수의 값. 단계 표지: `serve`, EOF 감시, 저장 계획과 그 실행, `stamp`의 본문, `hbs-adapter-rig`이 하는 일. S3-N5b가 채우고 표지를 없앤다.
  - 적합성 몫(34c: 벡터 모델과 복호, 판정, 능력별 수준, 보고서)과 `conformance.md`는 이 행이 아니다: `hbs_link`의 것이고 S3-C2b b1이 쓴다(계획 2절 30행, `hbs_link`와 `hbs_cli`는 `hbs_adapter`에 닿지 못한다). `hbs_simhost`는 `hbs_adapter`로 옮겨 가지 않는다(OD-47 (a)).
  - `hbs_adapter.md`(새)가 적을 것: 부록 3 1.1절 "설명 문서가 적을 것"의 1~6과 8, 여기에 계획의 답: 받는 쪽 분류표와 HB-18의 차례를 받는 쪽에서 지키는 법(보내는 칸은 계약 33b와 `hbs_rpc.md`의 것이다), EOF의 안전 계획(마지막 판을 `delay_ms` 차례로, `grace_ms`가 0보다 큰 채널에서 진행 중인 호출은 그 유예까지 기다린 뒤, `device.safe`와 같은 계획과 차례, HB-16, OD-46 (a)), 저장하지 않은 계획에서 EOF가 오면 장비에 아무것도 보내지 않고 그 사실을 stderr와 끝 코드로 보인다(OD-23 (i). 계획을 지어내지 않는다), 자기 기한 안의 끝과 두 기한을 `initialize` 답의 선택 멤버로 선언함(OD-24 (a)), 시각과 출처(HB-25, 되읽지 못한 값은 `commanded`), 다시 보내지 않음(HB-2, FB-6), `mode: safe_only`로 연 장치의 거절, `device.cancel`·`device.kick`·`device.health`의 처리, 스트림을 내는 드라이버의 credit(OD-73 (i)), 지령되지 않은 항목의 이유를 `device.safe` 답의 채널 항목 멤버로 냄(OD-67 (a)), 메시지 수준 모르는 멤버의 기록 규칙의 뜻(OD-68 (a). 철자는 계약 53, 받기는 32b), 터널 알림의 받기(OD-69), 시험 전용 실행 파일(OD-44 (a): `testBins`로만 쓰이고 제품 설치 배치에 들지 않는다), 가정 금지(부록 3 1.1절의 목록 가운데 런타임의 것), 단계 표지의 자리와 S3-N5b, S3-N5b가 문서의 사례 표에서 쓸 사례(부록 3 4절의 S3-N5b 1~8).
- **행 d: 계약 35**(부록 3 1.2절을 계획 4절 "계약 35"가 고친 것, OD-70, 71, 73, 75, 76, 그리고 판정이 넘긴 것).
  - `hbs_bench`(계약 23 넓힘): 기술 파일의 모델(프레이밍, 채널, 전송 설정, `open_effects`, `identify`, 동작과 읽기의 템플릿, `[safe]`, `[kick]`, `[health]`, 스트림, 벤더 동작, `[sim]`), 템플릿의 모델(고정 글과 타입 있는 자리표시, 바이트 범위), 복호기 `decode_descriptor`(계약 23의 복호기와 같은 진단 꼴의 `NotInThisStage`), `hbs_bench::fixtures`의 `descriptor_relay8()`(손으로 지은 값, C-2). 모델, 복호기, 템플릿 해석은 `hbs_bench`이고 바이트 짓기와 읽기는 `hbs_driver_std`다(OD-70 (a), ADR 0032 O). 정규식 엔진을 쓰지 않는다(`dependencies.md` 4장).
  - `hbs_files`: `FileKind`에 기술 파일 갈래 하나. `kind_of`의 답은 S3-N5d까지 지금 그대로다(`.driver.toml` → `Other`. 그 답을 고정한 시험은 `crates/hbs_files/tests/file_kinds/mod.rs`의 `every_other_name_is_other`, Step 0 4절 S3-C3a). 입력 한도 표에 기술 파일·벡터·템플릿의 줄(값은 코드 상수, 이유는 `hbs_files.md`, S3-CX의 표 꼴). 적재기가 기술 파일에서 레지스트리의 드라이버 요약(OD-75 (b))과 벤더 동작 선언(OD-76 (α))을 옮기는 길의 글.
  - `hbs_plan`: 기술 파일을 그 타입에 대는 순수 검사(템플릿이 부르는 동작, 읽기, 인자가 타입에 있는가, OD-70 (a))와 벤더 동작의 결합(힌트 `vendor-action`, 시뮬레이션 대상의 사전 점검이 그 줄의 계획을 `시뮬레이션할 수 없음`으로 거부, OD-76 (i))의 표면은 단계 표지다. S3-N9d가 채운다. 벤더 동작 줄은 그때까지 지금처럼 `unresolved`이고 `a_vendor_action_line_is_unresolved_and_the_plan_does_not_run`(`crates/hbs_plan/tests/profile_column/mod.rs`)을 바꾸는 꾸러미는 S3-N9d 하나다(부록 3 4절의 S3-N9d 2). 폼 값의 벤더 고유 칸(S3-C4p의 골격)의 원천을 문서가 적는다(G 계획 B-14, OD-42).
  - `hbs_catalog`: 벤더 동작 선언이 레지스트리의 평범한 값으로 드는 자리(OD-76 (α): `hbs_catalog`는 `hbs_bench`를 보지 못하므로 적재기가 옮긴다). 본문은 S3-N9r(N 계획 7.4절).
  - `hbs_driver_std`: `hbs-driver-std.exe`의 골격은 `initialize`에 단계 표지를 단 오류로 답하고 끝난다. S3-N5c가 채운다. Rust 공개 표면이 없고 argv와 프로토콜의 동작이 계약이다(부록 3 1.2절 요지).
  - 문서가 적을 것:
    - `hbs_bench.md`의 새 절: 부록 3 1.2절 "덮는 것" 1~6과 "설명 문서가 적을 것"(진단 종류의 표: 종류, 심각도, 층, 범위, 원문. `wire-fields.txt`의 이름을 기술 파일 키로 쓰지 않는다는 것, W-7. 크기 한도는 `hbs_files`의 표를 가리킨다), 가정 금지, 관례(템플릿 글의 바이트 범위, 같은 키가 겹친 TOML은 형식 오류, FB-9). 계획의 답: 프레이밍은 SCPI, ASCII 줄, 16진 프레임과 체크섬(합, XOR, CRC-16), Modbus RTU이고 HID 보고서와 SLCAN은 4단계, 스트림은 줄 프레이밍에 한해 3단계에 있다(OD-73 (a)(i)). 기술 파일 드라이버의 `open_effects`, `identify`, `settings`, `target`은 기술 파일에 있고 매니페스트에도 있으면 `key-conflict`다(OD-75 (b), 설계 4장 18행). 벤더 동작은 기술 파일의 `[verb.<벤더>.<동작>]`이고 벤더 이름은 선언한 팩 id의 첫 조각이다(OD-76 (b), 설계 4장 19행). `[sim]`의 뜻은 적합성 상대가 따르는 유일한 글이고, 그 상대는 템플릿 해석을 `hbs_bench`와 함께 쓰며 그 공유의 한계는 `conformance.md`(S3-C2b b1)가 적는다(OD-71 (a), ADR 0032 P). 판정 4절의 7의 셋(아래 "판정이 넘긴 것").
    - `hbs_driver_std.md`(새): argv(기술 파일의 팩 안 경로, 매니페스트의 경로), 작업 폴더는 팩 폴더, 환경 변수 없음, stdout은 프로토콜 줄만(PCK-10, 부록 3 1.2절의 5), 열기는 기술 파일의 신원 질의만 보낸다(TYP-9, 설계 4장 열기), 템플릿에 맞지 않는 응답은 원문 바이트와 함께 그 호출의 타입 있는 실패(FB-7), 기한 안에 답이 없으면 `outcome_unknown`이고 다시 보내지 않는다(HB-2), 실리는 기술 파일은 `템플릿(미검증)`(T-3), 띄우는 쪽(`SafeOnEof`, 설치 배치의 자리)은 32b의 것(부록 3 X-4의 (2)), 골격의 답과 그것을 채울 S3-N5c, S3-N5c가 쓸 사례(부록 3 4절의 S3-N5c 1, 3~7을 계획 7.4절이 고친 것).
    - `hbs_plan.md`의 새 절: 타입에 대는 검사의 규칙과 사례 표, 벤더 동작의 결합(OD-76 (i)의 정적 길. 무장에서 `energize` 이상이라는 뜻은 32a의 문장이다, OD-22), 벤더 고유 칸의 원천, 단계 표지와 S3-N9d.
    - `hbs_catalog.md`의 새 절: 벤더 동작이 레지스트리에 드는 자리와 그 규칙(고른 두 팩이 같은 첫 조각으로 같은 타입에 같은 동작을 내면 충돌, FB-8, OD-adapter-12), 레지스트리의 드라이버 요약을 기술 파일에서 채우는 뜻(OD-75 (b)), 단계 표지와 S3-N9r.
    - `hbs_files.md`: 파일 종류의 새 갈래와 박아 둔 답, 한도 표의 새 줄과 값의 이유, 적재기의 몫.
  - `fixtures/README.md`: descriptors 소절의 자리 줄만 본문으로 바꾼다(T-11): 파일, 판 필드, 비교법, 읽는 크레이트.
- **판정이 이 꾸러미에 넘긴 것**(행 d).
  - 판정 4절의 7: relay8 기술 파일의 철자 넷(`kind = "ascii"`, 글 `identify = "none"`, `Descriptor.transport`가 필수가 아님, `open_effects`의 `control_lines`. Step 0 2.9절), `desk3`의 relay1 `settings`(`{ baud = 9600, dtr = false, rts = false }`, relay8은 settings 스키마를 선언하지 않는다)에 대한 설계 14장 고침 후보, `[safe]` 템플릿 하나와 relay@1의 안전 위치 둘(`open`, `closed`)의 뜻을 이 행이 계약 35의 글로 정한다. 설계 14장을 고쳐야 하면 고치지 않고 보고하고 주도 세션이 고친다(S2-C 계획 OD-2의 전례: 설계를 먼저 고친다).
  - 판정 10절의 F1~F4(S3-CB 검토의 경미): F1 `ImageFormat` 두 벌(`crates/hbs_bench/src/profile.rs`와 `crates/hbs_files/src/image.rs`)을 하나로 정리하거나 두 문서(`hbs_bench.md` 31.5절, `hbs_files.md` 22절)가 관계를 적는다(K7. S3-CS는 둘을 잇기만 했다). F2 31.6절 5의 보장을 사실대로(`format`을 쓴 입력의 답은 바뀐다). F3 COM 번호 상한 4096의 출처 Windows SDK 10.0.22621.0 `um/msports.h:101`의 `COMDB_MAX_PORTS_ARBITRATED`(주도 세션이 확인했다, 판정 9절 끝)를 31.9절 2와 `crates/hbs_bench/src/address.rs`의 주석에. F4 `address.rs`의 `octet`과 `project.rs`의 `plain_number`가 같은 읽기의 두 벌이다.
  - 판정 10절의 K2: 31.9절 14의 근거 글("가드는 교집합 뒤에 정격을 갖고 있지 않다")은 틀렸다(`hbs_engine::guard`의 `limit_of`는 `intersect`를 부를 때 정격을 쥐고 있고 버리는 것은 `Effective`다, S3-CB 검토 K2). 그 글을 고친다. 정격 하한 아래 값의 거부는 S3-N2의 것이라 이 행이 하지 않는다.
  - 판정 9절 R5와 15절의 6: base의 S3-C4p가 `WiringProblem::TargetInvalid`를 스키마 검사의 거부로 쓰지 않기로 했으면 이 행이 그 갈래와 그 글(`hbs_bench.md` 20절, 그 밖의 줄)을 지운다(쓰지 않는 갈래를 남기지 않는다, AGENTS 10절). 썼으면 그대로 둔다. 무엇을 했는지 보고서에 적는다.
  - 판정 12절의 (12): `hbs_transport`, `hbs_adapter`의 홀로 빌드 확인은 주도 세션이 병합 때 한다(아래 "보고").
- **이름(T-14).** 위 요지의 이름(통신 trait, 오류, `open`, 메모리 쌍, 장치 trait, `AdapterLimits`, `serve`, `Stamp`, `stamp`, `Descriptor`, `FramingKind`, `Template`, `decode_descriptor`, `descriptor_relay8()`)은 계획과 부록의 가칭이고 작성자가 정한다. 하류 지시서와 계획(S3-N5a, S3-N5b, S3-N5c, S3-N5d, S3-N9d, S3-N9r, S3-N6c, S3-C2b b1, S3-C3b)이 그 가칭으로 부르므로, 다른 이름을 고르면 짝을 보고서에 적는다. 실행 파일 이름 `hbs-adapter-rig`, `hbs-driver-std`는 S3-C0이 정했다. 상수의 값(두 기한, 한도 줄의 값), 철자(기술 파일의 키와 낱말, 자리표시의 탈출 꼴, 체크섬 이름, `open_effects`의 낱말), 파일 꼴(argv, 말뭉치, 다이제스트)은 작성자가 정하고 이유를 그 문서에 적는다. 화면이나 명령줄에 보이는 상태 문구는 이 읽기에 들지 않는다(`ux.md` 3절의 고정 어휘뿐). 옛 어휘(`tools/policy/names.json`)를 쓰지 않는다.
- **장비와 자리.** 시험은 COM, HID, 벤더 DLL, 바깥 네트워크를 열지 않고 장치 목록을 읽지 않는다(T-2, AGENTS 3절). 이 꾸러미는 TCP를 쓰지 않는다(N 계획 L-4의 루프백 허용 목록 밖. TCP의 시험은 S3-N5a와 S3-N5c다). 시험은 이 PC의 `%LOCALAPPDATA%\hbstudio\` 아래를 읽거나 쓰지 않는다. 스크래치 자리는 이 worktree의 `target\` 아래다. 프로세스를 띄우는 시험(`hbs-adapter-rig`, `hbs-driver-std.exe`)은 `hbs_testkit`의 한도 있는 감독기 아래에서 사건으로 촉발되고 sleep하지 않는다(TS-11, TS-14). 실장비 연결이나 무장을 켜는 스위치, 길, 골격 갈래가 생기지 않는다(T-1, HB-22): 제품 길의 어느 부름도 장치나 포트를 열지 않는다. 새 설정, 환경 변수 읽기, 자리를 고르는 선택, 대체 경로가 없다(ST-2, ST-4). 주소와 식별 값은 `192.0.2.0/24`, `127.0.0.1`, `COM` 뒤의 지은 번호, `EXAMPLE0001` 꼴만 쓰고 그 번호로 아무것도 열지 않는다(FX-2). 이 꾸러미의 어떤 글도 `자기 시뮬레이션과 일치`보다 높은 검증 수준을 말하지 않는다(T-3). GPL 드라이버 소스를 열지 않는다(LC-6). 표준 바이트 기대값과 실리는 템플릿은 이 꾸러미가 쓰지 않는다(S3-C3b e).
- **의존성.** 매니페스트, `Cargo.lock`, `clippy.toml`, `tools/` 아래는 고치지 않는다(S3-C0만 고친다, ADR 0032 A, T-13, 판정 12절의 (8)). 새 외부 크레이트는 없다. 간선, 기능, dev 의존(`fixtures` 기능을 켜는 줄 포함)이 모자라면 멈추고 보고한다. 지금 매니페스트의 사실: `hbs_driver_std`에 `hbs_plan`과 `hbs_rpc` 간선이 없다(`layers.json`은 `@pure_data`로 `hbs_plan`을 허용한다). `hbs_bench`의 dev 의존은 `proptest`뿐이다. `hbs_adapter`는 `hbs_transport`와 `hbs_bench`에 닿지 못한다(`layers.json`). 통합 시험 대상은 크레이트마다 하나 그대로다(AR-5).
- **모양 바뀜(W-3).** 넓히는 표면이 하류를 깨면 맞춤은 기계적이고 기대값을 바꾸지 않는다. 이 지시가 main `b2f3c86`에서 읽은 사실(base에서는 앞 꾸러미 때문에 다를 수 있다):
  - `FileKind`는 `#[non_exhaustive]`이고 G의 `match`는 와일드카드다(`crates/hbs_workspace/src/text_layer.rs`, `src/project.rs`, Step 0 V-j). 새 갈래는 하류를 깨지 않는다.
  - `BenchKind`는 `#[non_exhaustive]`가 아니고 `hbs_bench` 밖에 그것을 `match`하는 곳이 없다. `WiringProblem`은 `#[non_exhaustive]`이고 `TargetInvalid`를 부르는 곳은 `hbs_bench` 안(`src/wiring.rs`, `tests/wiring_table/mod.rs`의 주석)뿐이다.
  - `hbs_files::ImageFormat`은 `crates/hbs_cli/src/load_text.rs`가 빠짐없는 `match`로 쓴다(범위 밖). `hbs_bench::ImageFormat`은 `#[non_exhaustive]`가 아니다.
  - 그 밖에 하류(G 크레이트 포함)가 깨지면 고치지 않고 보고한다.
- **문서의 주인.** 이 꾸러미는 `hbs_transport.md`(행 b), `hbs_adapter.md`(행 c), `hbs_driver_std.md`, `hbs_bench.md`, `hbs_plan.md`, `hbs_catalog.md`, `hbs_files.md`, `fixtures/README.md`의 descriptors 소절(행 d)만 쓴다(N 계획 7.2절 표 아래의 차례: `hbs_bench.md`는 S3-CB → 이 행, `hbs_catalog.md`·`hbs_files.md`는 S3-CS → S3-CX → 이 행, `hbs_plan.md`는 S3-C4p → 이 행). `conformance.md`, `hbs_link.md`, `hbs_engine.md`, `hbs_wire.md`, `hbs_rpc.md`, `hbs_sim.md`, `hbs_testkit.md`, `hbs_cli.md`, `demo-pack.md`, `ux.md`는 쓰지 않는다.
- **곁에 도는 꾸러미.** 같은 걸음 3에 S3-C1b(e: `crates/hbs_engine/**`, `hbs_cli`의 몇 파일, `hbs_engine.md`. h: `safety-gate.md`, `fixtures/s3/gate/**`)와 S3-C2f(`fixtures/s3/control/**`, `transcripts/**`, `runs/**`, `crates/hbs_record/src/fixtures/**`)가 다른 worktree에서 돌고, 물결 꾸러미(S3-N1, S3-N2, S3-N3, S3-N7, S3-F1 같은 것)와 G 차선이 돈다. 이 꾸러미는 그 경로를 고치지 않는다. 겹치는 두 자리:
  - `fixtures/README.md`: S3-C1b h(gate 소절)와 S3-C2f(control, transcripts, runs 소절)도 같은 파일의 자기 소절을 쓴다(T-11). 이 꾸러미는 descriptors 소절의 자리 줄만 바꾸고 이웃 줄을 고치지 않는다.
  - `crates/hbs_plan/src/identity.rs`(`needs_identity`): S3-N2가 정확한 경로로 가진다(판정 14절의 R1). 이 꾸러미는 그 파일을 고치지 않는다.
  - 그 꾸러미가 정하는 뜻(32a: 벤더 동작의 무장 등급, `grace_ms`를 채우는 법, 사다리 T1·T2, `identity` 객체를 `ReportedIdentity`로 짓는 꼴, `mode: safe_only`의 뜻)을 이 가지에서 짓지 않는다.

## 범위 밖

- 본문: `hbs_transport`(S3-N5a), `hbs_bench`의 기술 파일 복호와 템플릿 해석과 `kind_of`의 새 답(S3-N5d), `hbs_adapter`(S3-N5b, S3-N4w 뒤), 레지스트리에 벤더 동작이 드는 몫(S3-N9r), `hbs_plan`의 타입에 대는 검사와 벤더 동작의 결합과 벤더 고유 칸 채우기(S3-N9d), `hbs_driver_std`(S3-N5c).
- 적합성(34c): 벡터 모델과 복호, 판정, 능력별 수준, 보고서, 적합성 세션, 터널 호출 타입, `[sim]` 상대, `conformance.md`(S3-C2b b1, S3-N6c). 벡터 데이터, 표준 바이트, 실리는 템플릿(`conformance/**`, `templates/**`, `fixtures/s3/conformance/**`, `fixtures/s3/digests/templates.txt`: S3-C3b e). 바깥 팩 2부(`fixtures/s3/demo/**`, `fixtures/s3/user/**`, 데모의 Rust fixture: S3-C3b f). `hbs pack test`(S3-N6).
- 호스팅: `hbs-driver-std.exe`를 `SafeOnEof`로, 설치 배치에서, 팩 폴더에서 띄우는 일(32b, S3-C2b b1, S3-N4l). `Install`의 접근자(S3-C2b b2, S3-N6).
- 엔진의 뜻(32a, S3-C1b e, S3-N2): 벤더 동작의 무장 등급과 무효화 사건, `grace_ms`를 채우는 법, 사다리와 최악 시간, 시계 `adapter`를 엔진 시계에 잇는 대응, 신원 상태의 무장 효과, 정격 하한 아래 값의 거부(K2).
- 묶음 C의 철자와 칸(S3-C2a a2), 그 바이트(S3-N4w), 기록의 철자(S3-C2a r1), 대화록과 변형 줄(S3-C2f). 루프백 상대와 결함 상대(S3-C1 c의 글, S3-F1의 본문).
- `settings`·`target`을 드라이버 스키마에 대는 검사 자체(S3-C4p, S3-N9p. 이 행은 기술 파일 쪽 스키마의 자리만 정한다). 주소의 꼴과 정규화(S3-CB). 잠금의 키(계약 51).
- 설계(4장, 11장, 14장), ADR, `AGENTS.md`, 등록부, `quality-rules.md`, `dependencies.md`, `layers.json`의 `api` 규칙(규칙 6, ADR 0032 O), `wire-keys.txt`, `names.json`(주도 세션). `fixtures/s1/**`, `fixtures/s2/**`의 바이트(설계 14장의 `relay8.driver.toml`과 `desk3.bench.toml` 포함, 부록 3 A-6). G 크레이트.
- 고칠 것이 보이면 고치지 않고 보고서의 "리드에게 요청"에 적는다.

## 수용 기준

공통:

1. 행마다 그 커밋에서 핵심 gate가 통과한다(범위 파일의 `crate` 크레이트 포함). 1·2단계와 이 가지의 앞 행까지의 모든 시험이, "계약과 접점"이 이름 댄 고침(F1~F4, `TargetInvalid`, W-3의 기계적 맞춤) 밖에서는 기대를 바꾸지 않은 채 통과한다. 고친 기존 시험마다 그 까닭이 보고서에 있다.
2. 이 꾸러미가 더한 `NotInThisStage`는 문서가 단계 표지로 적은 자리에만 있고, 그 자리마다 그 갈래를 돌려주는 것을 보는 시험이 있다. 문서는 자리마다 그것을 채울 물결 꾸러미(S3-N5a, S3-N5b, S3-N5c, S3-N5d, S3-N9d, S3-N9r)를 적는다. 진짜 본문마다 시험이 있다. 데이터 파일마다 판 줄과 꼴의 자기 시험이 있다.
3. 범위 파일 밖은 바뀌지 않는다(매니페스트, `Cargo.lock`, `tools/`, `fixtures/s1/**`, `fixtures/s2/**`, 다른 계약 문서와 설계 포함). 시험은 COM, HID, 벤더 DLL, 네트워크를 열지 않고 TCP를 쓰지 않으며 이 PC의 `%LOCALAPPDATA%\hbstudio\` 아래를 읽거나 쓰지 않는다.
4. 켜는 길이 없다: 이 꾸러미의 공개 표면을 어떤 인자로 불러도 장치, 포트, 네트워크, DLL이 열리지 않는다(표지를 돌려준 부름은 아무것도 열지 않는다). 공개 표면에 듣기와 DLL 적재가 없다. 새 설정, 환경 변수 읽기, 대체 자리가 없다.

행 b:

5. `hbs_transport`의 공개 표면에 통신 trait(열기, 기한 있는 쓰기와 읽기, 비우기, 닫기), `hbs_bench::TransportAddress`와 전송 설정을 받는 열기, 오류(없는 주소, 다른 프로세스가 쥔 장치, 기한 초과, 상대가 닫음, OS 코드와 글을 든 그 밖의 IO, 단계 표지), 시리얼 설정과 그 표, 메모리 안의 쌍, 제어선 읽기가 있다. 열기, IO, 제어선 읽기는 `NotInThisStage`다(TCP 주소 `tcp:192.0.2.x:<포트>`와 시리얼 주소 `serial:COM<지은 번호>`로 부른 시험).
6. 메모리 안의 쌍은 진짜다: 한쪽에 쓴 바이트가 다른 쪽에서 차례대로 같은 바이트로 읽히고, 한쪽을 닫으면 다른 쪽이 닫힘을 받으며, 기한이 지난 읽기는 기한 초과이고 닫힘과 구별된다(시험. 걸린 시간으로 단언하지 않는다, TS-14).
7. 시리얼 설정의 표는 진짜다: 문서의 표에 있는 값마다 문서가 적은 장치 제어 블록 값으로 옮겨지고, 표가 받지 않는 값은 열기 전에 이름 있는 오류로 거부된다(순수 함수의 시험. 어느 시험도 COM을 열지 않는다).
8. `hbs_transport.md`가 "계약과 접점"의 행 b가 든 것(부록 3 1.3절과 부록 1 1.3절의 문장을 계획 4절로 고친 것, 듣기 없음, `COMn`만, DLL 적재 없음, 제어선 읽기와 ADR 0032 D의 잠정, "실장비 미검증", F-8의 문장, 기능의 출처, 단계 표지와 S3-N5a, S3-N5a의 사례 표)을 적는다.

행 c:

9. `hbs_adapter`의 공개 표면에 장치 trait, 어댑터의 한도, 서버 입구, `Stamp`와 그것을 찍는 길, 장치 오류, 받는 분류표, 낱말의 철자 함수가 있다. 서버 입구, EOF 감시, 저장 계획과 그 실행, 시각 찍기는 `NotInThisStage`다(시험).
10. 받는 분류표는 진짜다: 묶음 A·B·C의 모든 메서드(base `hbs_wire`의 메서드 표 전부, 터널 알림 한 쌍 포함)가 정확히 한 칸을 받고, 그 칸이 `hbs_adapter.md`의 표와 같다(메서드 표를 도는 시험. 표에 빠진 메서드가 생기면 실패한다). 낱말의 철자 함수와 공개 상수(두 기한)의 값을 시험이 고정한다.
11. `hbs-adapter-rig`은 시험 전용 실행 파일이고 S3-N5b까지 단계 표지로 끝난다: 감독기 아래에서 띄운 시험이 종료 코드와 stderr로 그 표지를 본다. 그 실행 파일은 장치, 포트, 네트워크를 열지 않는다.
12. `hbs_adapter.md`가 "계약과 접점"의 행 c가 든 것(부록 3 1.1절 "설명 문서가 적을 것"의 1~6과 8, OD-23 (i), OD-24 (a), OD-26 (a), OD-44 (a), OD-46 (a), OD-67 (a), OD-68 (a), OD-69, OD-73 (i), 적합성이 `hbs_link`에 있다는 것, 가정 금지, 단계 표지와 S3-N5b, S3-N5b의 사례 표)을 적고, 묶음 C의 철자는 base의 `hbs_wire.md`에서 가져와 짓지 않는다.

행 d:

13. `hbs_bench`의 공개 표면에 기술 파일의 모델과 템플릿의 모델과 `decode_descriptor`가 있고, `decode_descriptor`는 계약 23의 복호기와 같은 진단 꼴의 `NotInThisStage`다(시험). 보고서가 기술 파일 모델, 복호기, 템플릿 해석의 공개 경로(모듈, 타입, 함수의 이름)를 나열하고, 그 이름이 `hbs_sim`과 `hbs_simhost`의 소스와 시험에 없다(주도 세션이 그 목록으로 ADR 0032 O의 `api` 규칙을 넣는다).
14. `descriptor_relay8()`가 값을 돌려주고 그 값이 설계 14장의 `relay8.driver.toml`(`fixtures/s2/example/.hbstudio/packs/acme.relay8/`의 바이트)을 계약의 글대로 손으로 읽은 값이다. 그 파일의 키마다 계약 35의 키 표에 자리가 있고 계약의 글로 진단이 없다는 대조 시험이 복호기 없이 돈다. 그렇지 않은 키가 있으면 다른 점을 하나씩 보고서에 적는다(설계 14장을 먼저 고친다).
15. 템플릿 말뭉치의 `.driver.toml`마다 짝 `.diag`가 있고, `.diag`의 첫 줄은 `hbs-diag 1`이며 기대 진단(위치, 심각도, 층, 종류, 범위)을 손으로 적는다. 다이제스트 파일의 첫 줄은 `hbs-digests 1`이고 적힌 값이 파일 바이트의 다이제스트와 같다. 말뭉치는 문서의 진단 종류 표에서 기술 파일과 템플릿의 종류마다 사례를 하나 이상 가진다(부록 3 4절의 S3-N5d 3과 S3-N9d 1이 이름 댄 모르는 키, 겹친 키, 문법에 맞지 않는 템플릿, 타입에 맞지 않음을 포함한다). 이를 보는 자기 시험이 핵심 gate에서 돈다.
16. `hbs_files`의 `FileKind`에 기술 파일 갈래가 있고, `kind_of`는 지금 답을 지킨다(`every_other_name_is_other`가 바뀌지 않고 통과한다). 입력 한도 표에 기술 파일·벡터·템플릿의 줄이 코드 상수로 있고, 시험이 그 값을 `hbs_files.md`의 표에서 손으로 옮긴 값과 견준다.
17. `hbs_plan`의 타입에 대는 검사와 벤더 동작의 결합은 `NotInThisStage`다(시험). 벤더 동작 줄은 지금처럼 `unresolved`이고 `a_vendor_action_line_is_unresolved_and_the_plan_does_not_run`이 바뀌지 않고 통과한다. `hbs_catalog`의 벤더 동작 몫이 표면에 있고 기존 레지스트리의 답은 그대로다.
18. `hbs-driver-std.exe`는 손으로 쓴 `initialize` 요청 줄에 단계 표지를 단 오류로 답하고 끝난다(감독기 아래의 시험이 답의 줄과 끝을 본다). 그 실행 파일은 장치, 포트, 네트워크를 열지 않는다.
19. 문서: `hbs_bench.md`의 새 절, `hbs_driver_std.md`, `hbs_plan.md`·`hbs_catalog.md`·`hbs_files.md`의 새 절, `fixtures/README.md`의 descriptors 소절이 "계약과 접점"의 행 d가 든 것을 적는다. 판정 4절의 7의 셋(철자 넷, `desk3` relay1 settings, `[safe]`와 안전 위치 둘)의 답이나 열린 물음이 `hbs_bench.md`에 근거와 함께 있다.
20. `hbs_bench`의 남은 것이 닫혀 있다. F1: 이미지 형식의 닫힌 목록이 한 곳에 있거나, `hbs_bench.md`와 `hbs_files.md`가 두 타입의 관계를 적는다. F2: 31.6절 5가 `format`을 쓴 입력의 답이 바뀐 것을 사실대로 적는다. F3: 31.9절 2와 `address.rs`의 주석이 출처(SDK 판, 헤더, 줄)를 적는다. F4: 앞의 0 없는 십진수의 읽기가 `hbs_bench` 안에 한 벌이다(보고서가 그 자리를 적는다). K2: 31.9절 14의 근거 글이 사실과 맞다. `TargetInvalid`는 S3-C4p의 고름대로다(쓰지 않으면 갈래와 그 글이 없다). `hbs_bench`의 1·2단계와 S3-CB의 시험(`addresses`, `identities`, `ratings`, `profile_keys`, `wiring_table`)이 기대를 바꾸지 않고 통과한다.

## 추측 금지

설계, 계획, 판정이 정하지 않은 것을 만나면 지어내지 않고 보고한다. 문서에 열린 것으로 적고 보고서의 "리드에게 요청"에 만난 것, 선택지, 영향을 적는다. 이 꾸러미에서 만날 것:

1. **이름이 계획과 다를 때.** 고를 수 있지만 계획의 가칭과의 짝을 보고서에 적는다. 하류 지시서는 주도 세션이 맞춘다.
2. **다른 꾸러미의 철자.** 묶음 C(S3-C2a a2: 터널 알림과 터널 주소, `initialize`의 두 멤버, `device.safe` 답의 이유 멤버, `status`), 기록의 낱말(S3-C2a r1), EOF 줄의 까닭 낱말(S3-C1 d), `hbs_rpc`의 받는 칸(S3-C1 b), 한도 표의 꼴(S3-CX)이 base에 없거나 이 꾸러미에 모자라면 뜻으로만 가리키고 철자를 짓지 않는다. 그 꾸러미의 모양 바뀜을 이 가지에서 맞추지 않는다.
3. **ADR 0032 D(잠정).** 이 지시는 D의 (b)를 따른다: 제어선 읽기는 1부의 표면에 들고 DLL 적재는 없다. base의 ADR 0032가 D를 다르게 적었으면(소유자의 답이 (a)) 행 b를 하지 않고 멈추고 보고한다(DLL 적재에는 S3-C0이 켜지 않은 기능이 든다). N 계획 OD-77 (a)의 "장치 나열과 제어선은 4단계"는 계획 4절 "계약 32c"와 7.4절 S3-N5a 행이 제어선 읽기를 1부에 둔 것으로 고쳐 읽는다. 둘이 맞지 않는 다른 곳을 만나면 보고한다.
4. **TCP 주소의 받는 꼴 가운데 연결 대상이 아닌 것.** S3-CB는 `0.0.0.0`, 브로드캐스트, 멀티캐스트 주소도 받는 꼴로 읽는다. 열기가 그것에 무엇을 하는지는 계획이 정하지 않았다(S3-CB 검토의 "확인하지 못한 것"). 시험으로 그 주소에 잇지 않는다. 정하면 근거를 문서에 적고 선택지와 영향을 보고한다.
5. **시리얼 설정의 값과 그 출처.** 받는 값의 목록(속도, 데이터 비트, 패리티, 정지 비트, 흐름 제어)과 장치 제어 블록 값은 작성자가 정하고 근거(공개 Win32 문서, 설계 3장의 콘솔 타입 설정)를 적는다. 열 때의 DTR·RTS 수준이 설계 3장의 뜻 밖의 뜻을 가져야 하면 짓지 않는다.
6. **터널의 드라이버 쪽 끝.** 받은 터널 알림의 바이트를 열린 채널로, 채널에 쓴 바이트를 터널 알림으로 옮기는 몫을 어느 크레이트가 지니는지 계획이 정하지 않았다(부록 3 1.3절의 8은 메모리 쌍을 "터널 끝이 쓴다"고만 적는다. `hbs_adapter`는 `hbs_transport`에 닿지 못하고 `hbs_transport`는 `hbs_wire`에 닿지 못한다). 터널 주소는 `TransportAddress`가 아니다(`hbs_bench.md` 31.8절). 계층에 맞는 자리를 고르면 근거를 적고, 고를 수 없으면 보고한다.
7. **받는 분류의 칸.** 분류표가 base `hbs_rpc`의 받는 칸에 없는 칸을 바라면(예: 받는 쪽의 kick) 짓지 않고 보고한다. 보내는 칸과 받는 칸이 서로 다른 뜻으로 읽히면 보고한다.
8. **두 기한의 값과 엔진 상수.** EOF 뒤 끝내는 기한과 지연 한도의 값은 작성자가 정하고 이유를 적는다(T-14). 엔진의 T1, T2, 최악 시간(32a, S3-C1b e)과의 관계를 이 행이 정해야 하면 정하지 않고 보고한다.
9. **저장하지 않은 계획에서의 EOF의 꼴.** OD-23 (i)대로 장비에 아무것도 보내지 않는다. stderr 줄의 꼴과 끝 코드는 작성자가 정하고 적는다. 그 사실을 끝 상태나 기록에 실을 멤버가 묶음 C·기록 계약에 없으면 짓지 않고 보고한다.
10. **`hbs-adapter-rig`의 argv와 시험 장치의 일지.** 작성자가 정하고 적는다. 장치를 지니는 시험 장치가 제품 코드와 같은 런타임을 쓰는 길이 gate의 모듈 소스 규칙(`#[path]`, `include!`)이나 매니페스트 변경 없이 서지 않으면 보고한다.
11. **`hbs-driver-std.exe` 골격의 답.** `initialize`에 단계 표지를 싣는 오류가 묶음 A 오류 객체의 닫힌 종류(`hbs_wire.md`) 가운데 무엇인지 계획이 정하지 않았다(부록 3 1.2절은 1단계 `hbs-sim.exe` 골격의 방식이라는 추론만 적는다). 새 종류를 짓지 않는다(묶음 A는 동결됐다). 고른 것과 이유를 적고, 맞는 것이 없으면 보고한다. 끝 코드도 적는다.
12. **`hbs-driver-std.exe`가 타입에 대는 검사를 부르는 길.** 부록 3 OD-adapter-2 (a)는 드라이버 실행 파일도 `hbs_plan`의 검사를 부른다고 적었다. `hbs_driver_std`의 매니페스트에 `hbs_plan` 간선이 없다. 매니페스트를 고치지 않는다. 계약 글이 그 부름을 요구하면 그 자리를 적고 보고한다(판정 12절의 (8)과 같은 꼴). 그 검사가 받을 타입을 드라이버가 어디서 얻는지도 계획이 정하지 않았다.
13. **relay8의 철자 넷과 뜻 둘**(판정 4절의 7). 철자는 작성자가 정하되 설계 14장의 바이트가 진단 없이 읽히게 하고, 그러지 못하면 다른 점을 적고 보고한다. `[safe]` 템플릿 하나와 안전 위치 둘의 뜻, 기술 파일이 `settings` 스키마를 선언하는 꼴과 `desk3` relay1의 `settings`가 그것에 맞는지는 설계 3·4·7장의 뜻에서만 고른다. 설계가 정하지 않는 뜻이 필요하면 짓지 않고 보고한다. 설계 14장이나 `fixtures/s2/**`의 바이트를 고쳐야 하는 답이면 고치지 않고 보고한다(설계 14장 고침 후보의 글을 보고서에 적는다).
14. **`identify`의 꼴과 `ReportedIdentity`.** 기술 파일의 `identify` 철자(글 `"none"`, 질의)는 이 행이 정한다. 열기 답의 `identity`를 `ReportedIdentity`로 짓는 꼴과 `"none"`을 `NoQuery`로 옮기는지는 32a의 것이다(판정 9절 R8, 곁의 S3-C1b e). 그 꼴을 이 가지에서 정하지 않는다.
15. **체크섬과 프레이밍의 변형.** CRC-16처럼 이름 하나가 여러 변형을 가리키면 공개 규격의 이름과 절로 변형을 정한다. GPL 소스를 열지 않는다(LC-6). 공개 규격으로 정할 수 없으면 보고한다.
16. **기술 파일 키와 전송 필드.** 키가 `tools/policy/wire-fields.txt`의 이름과 겹치거나, 시험의 손 문자열이 gate의 `wire-fields`·`wire-keys`·이름 훑기에 걸리면 정책을 고치지 않고 보고한다. 묶음 키와 겹치는 흔한 낱말인 키는 보고서에 목록으로 적는다(주도 세션이 병합 뒤 `wire-keys.txt`에, L-6).
17. **드라이버 요약과 벤더 동작을 옮기는 적재기 몫의 주인.** 벤더 동작이 레지스트리에 드는 몫은 S3-N9r다(N 계획 7.4절). 레지스트리의 드라이버 요약을 기술 파일에서 채우는 몫(OD-75 (b))은 계획이 어느 물결 꾸러미에 두었는지 적지 않았다. 문서에 열린 것으로 적고 보고한다. 그 몫에 골격이 필요한지도 같다.
18. **한도 표의 "템플릿" 줄.** 부록 3 1.2절과 X-12는 "템플릿 수", "자리표시 수"를 말하고 계획 4절은 "기술 파일, 벡터, 템플릿의 입력 한도 줄"을 말한다. 줄이 파일의 바이트인지 파일 안의 개수인지 두 읽기로 갈리면 정하지 않고 보고한다. 값은 작성자가 정하고 이유를 적는다(T-14).
19. **`ImageFormat`(F1).** 하나로 정리하는 길이 범위 밖 파일(`crates/hbs_cli/src/load_text.rs` 같은 것)을 고쳐야 하거나 하류의 `match`를 깨면 그 길을 쓰지 않는다. 관계를 적는 쪽으로도 닫을 수 없으면 보고한다.
20. **`TargetInvalid`의 고름.** base의 S3-C4p 보고와 `hbs_plan.md`에서 그 갈래를 쓰는지 읽는다. 둘이 다르게 말하거나 정하지 않았으면 지우지 않고 보고한다.
21. **규칙 6의 경계.** `hbs_sim`이나 `hbs_simhost`가 기술 파일 모듈의 항목(공유 타입 같은 것)을 꼭 써야 하는 모양이 나오면 우회하지 않고 멈추고 보고한다(ADR 0032 O).
22. **새 상태 문구.** 화면이나 명령줄에 보일 새 문구가 필요하면 짓지 않고 보고한다. `ux.md`는 범위 밖이다.
23. **범위 밖의 깨짐.** 이름 댄 맞춤 밖의 하류(다른 N 크레이트, G 크레이트)가 깨지거나 범위 밖 파일을 고쳐야 하면 고치지 않고 멈추고 보고한다.
24. **매니페스트.** 간선, 기능, `windows` 기능, dev 의존, `[[bin]]`이 모자라면 매니페스트를 고치지 않고 멈추고 보고한다(T-13).

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S3-C3a\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다. 보고서는 하나이고 행마다 소절을 둔다. 마지막 줄은 `REPORT S3-C3a <행 d의 커밋> gate=PASS|FAIL`이다.
- 보고서에 더 적을 것: 행마다의 커밋과 그 커밋의 gate 요약, 고친 파일을 크레이트마다, 단계 표지의 자리 목록과 자리마다 그것을 채울 물결 꾸러미, 고른 이름·철자·상수와 그 이유(계획의 가칭과 다르면 그 짝), 받는 분류표, 규칙 6의 `api` 규칙이 막을 경로 목록(수용 13), 묶음 키와 겹치는 기술 파일 키의 목록, 판정 4절의 7의 답과 설계 14장 고침 후보의 문장, F1~F4·K2·`TargetInvalid`마다 한 일, 고친 기존 시험과 까닭, 수용마다 그것을 닫는 시험의 이름, 새 시험마다 그것이 잡을 변이, "추측 금지"에서 정하거나 남긴 것.
- 핵심 gate 밖의 검사: 주도 세션이 병합 때 `.\tools\cargo.ps1 check -p hbs_transport --locked`와 `.\tools\cargo.ps1 check -p hbs_adapter --locked`를 따로 돌린다(판정 12절의 (12). gate는 기능 통일 때문에 크레이트 홀로의 빌드에서 빠진 기능을 보지 못한다, 판정 11절의 K3). 에이전트도 행 b와 c의 커밋에서 같은 명령을 한 번씩 자기 worktree에서 돌리고 출력의 끝 줄을 보고서에 붙인다. 전체 gate는 주도 세션이 병합 때 돌린다(`hbs_bench`, `hbs_catalog`, `hbs_files`, `hbs_plan`을 읽는 G 크레이트는 그 전체 gate가 본다).
- 이 꾸러미에는 별도 검토가 하나 있다(ADR 0026 결정 1: `hbs_transport`, `hbs_adapter`, `hbs_driver_std`. 행 d의 `hbs_bench` 몫도 든다: 안전 지령과 열기 때 보낼 바이트를 정하는 글의 해석, N 계획 4절 계약 35). 검토는 마지막 행 뒤에 꾸러미 전체를 본다. 받아들인 결함은 한 번의 수정 회차로 고친다(재검토 없음). 검토가 볼 초점: 켜는 스위치나 길이 없음(제품 길이 장치를 열지 않음, 공개 듣기 없음, DLL 적재 없음, 시험이 TCP와 장치를 쓰지 않음), 단계 표지가 문서의 자리에만 있음, 받는 분류표가 모든 메서드를 덮음, EOF와 저장하지 않은 계획의 글이 계획을 지어내지 않음(OD-23 (i)), 다시 보내지 않음, `safe_only`의 거절, `[safe]`·`[kick]`·`[health]`·`[identify]`·`open_effects`의 글이 설계의 뜻 밖을 짓지 않음, `[sim]`의 뜻과 공유 해석의 한계, 정규식 엔진 없음, 기술 파일 키와 전송 필드의 겹침 없음, 규칙 6의 경로 목록과 `hbs_sim`·`hbs_simhost`가 그 경로를 부르지 않음, relay8의 대조와 손 기준이 시험 대상 코드에서 나오지 않음(TS-16, FX-3), 박아 둔 답(`kind_of`, 벤더 동작 줄)이 그대로임, F1~F4·K2·`TargetInvalid`가 답을 바꾸지 않음, 검증 수준이 `자기 시뮬레이션과 일치`를 넘지 않음, "실장비 미검증"의 이름.
