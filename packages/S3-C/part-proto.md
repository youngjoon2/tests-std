# S3 계약 계획, 부분 "proto": 계약 33(묶음 C), 3단계 명령줄, `hbs_link`, 3단계 기록 몫과 arch-3, `hbs_text` 줄 비교

- 쓴 이: 주도 세션이 띄운 계획 에이전트. 아무것도 빌드하거나 돌리지 않았다. 코드에 대한 문장은 main `220a49f`의 계약 문서와 소스를 읽은 것이다.
- 덮는 것: 계약 33(제어 메시지와 장비 쪽 묶음 C: `hbs_wire`, `hbs_engine_client`, 손으로 쓴 기준 제어 대화록, `wire-fields.txt`), 3단계 명령줄 계약(`hbs_cli`), `hbs_link`의 계약, 3단계 기록 몫(묶음 B 동결 한계 4, 5, 8, 9, 10, 무장·플래그·일시 정지 줄, 벤치 실행 머리, 판 줄), arch-3(기록 길이 상한과 fold), `hbs_text` 줄 비교(계약 13 넓힘), 묶음 C의 소비자 표와 동결 전제.
- 덮지 않는 것(다른 부분): 계약 31(`SafeOnEof`), 32(장비·시계·통신 trait, 가드, 무장, 사다리), PC 단위 저장(`hbs_machine_store`), 34·35(적합성, 템플릿 언어, 바깥 팩 2부), 36(`hbs_station`·`hbs_runs`), 3단계 뷰, 결함 장치(계약 47·24·44 넓힘), `hbs_debug`. 이 부분이 그것에서 받아야 하는 것은 6절에 있다.
- 설계와 ADR이 정하지 않은 것은 **[OD-proto-n]**이다. 7절이 선택지, 영향, 권고, 막는 것을 적는다. 본문은 권고를 가정한다. 설계 16장 3.9절의 열린 결정은 "16장 #n"으로 가리킨다.
- "(추론)"은 문서에 없는 이 계획의 읽기다.

## 0. 근거와 읽은 것

### 0.1 읽은 것

- 설계: 16장 3절 전체, 12장(일하는 방식, 1~3단계), 4장(프로토콜 v1 스케치, 수명주기, 신뢰, 장비 없이 시험하기), 7장 전체, 8장, 10장(실행·디버그 패널), 11장(크레이트 표, 의존 규칙), 부록 A(옛 실행 도구 클라이언트의 "세 갈래 시작 결과").
- ADR 0026, 0030. 등록부 `docs\architecture\interfaces.md` 1~3절, 5절. `quality-rules.md` 전체, `dependencies.md` 전체. `lead.md` 3~5절, 11절. `tools\README.md` "Adding a crate". `tools\policy\layers.json`, `wire-fields.txt`, `wire-keys.txt`, `names.json`.
- 계약 문서: `hbs_wire.md`(2, 3, 12, 14, 14.1절), `hbs_rpc.md`(계약 20, 29a 절), `hbs_cli.md`(1~5, 9, 12~15, 20, 21.3절), `hbs_record.md`(2, 4, 5.4, 6, 10, 18, 19절), `hbs_run_store.md`(2~6, 11절), `hbs_text.md`(6, 7절), `hbs_engine.md`(2, 10절의 표), `hbs_testkit.md`(6, 9절), `fixtures\README.md`, `ux.md` 3절.
- 조율: `S2-END\inventory.md` 4~6절, `S2-C\plan.md`(0, 1, 4~8절), `S2-C\part-proto.md`, `part-lang.md`(꼴), `S2-C\decisions.md` 1~5, 40, 49, 51, 57절, `S2-CG\plan.md`(머리와 G-8~G-10).
- 코드에서 확인한 사실: `hbs_rpc::MAX_LINE_BYTES` = 256 KiB(설계 7장의 "한 줄 256 KiB 상한"과 같다), `EVENT_CAPACITY` = 16. `crates\hbs_cli\src\load_text.rs`의 단위 시험이 `PreflightKind::NotSupportedYet`(5단계 코드 명령)를 이름으로 부른다(5절 12행, [OD-proto-30]). std 팩 `supply@1`에는 이미 `group.watchdog`(동작 `arm`, `kick`)이 있다. 정적 검사의 거부(`stage: preflight`, 비지 않은 `diagnostics`)를 고정한 기준 파일은 `fixtures\s1\runs\limit_static.run.jsonl`, `fixtures\s2\runs\a_limit_static.run.jsonl`, `fixtures\s2\demo\runs\demo_fan_limit.run.jsonl`과 두 `variants.lines`다. `reply_lost`가 든 기준은 `sim_lost`와 `a_sim_lost`뿐이다(Step 0이 다시 확인한다).

### 0.2 관례

**그대로 둔다.** S1-C의 C-1~C-7(골격 본문과 `NotInThisStage`, fixture 규칙, 데이터 박기, 평범한 데이터 먼저, 이름 한계, `NotSupportedYet` 표지). S2-C의 W-1(넓힘은 main을 녹색으로 둔다), W-2(박아 둔 답은 구현 꾸러미까지 남고, 새 입력과 새 함수는 `NotInThisStage`), W-3(모양 바뀜은 이름으로 적고 그 행이 하류를 맞춘다), W-5(물러난 기준은 고치지 않고 옆에 새 기준을 쓴다), W-6(손 기준은 크레이트를 넘는 것만), W-7(TOML 키와 전송 필드 훑기).

**3단계에 더한다.**

- **P-1 관문 전 거부.** 실장비 연결이나 무장을 뜻하는 명령과 선택(`--bench`, `--arm`, `hbs safe --bench`, `hbs probe`의 장비 길)은 관문을 통과한 커밋(S3-ON) 전에는 이름으로 알아보고 따로 정한 거부 하나로 멈춘다. 글은 고정 어휘 `쓸 수 없음(이유)`의 꼴 `hbs: <선택>: 쓸 수 없음(안전 관문 전)`이고 종료 2이며 실행 폴더가 없다. 이 거부는 `NotSupportedYet`도 `NotInThisStage`도 아니다. 그 뒤에 벤치 길의 코드는 없다(`RunTarget::Bench`가 없다, HB-22). S3-ON만 이 거부를 없앤다. 단계 끝에 S3-ON이 병합되지 않았으면 이 거부는 단계 끝 검사에 걸리지 않는 정당한 제품 거부로 남는다 [OD-proto-13].
- **P-2 동결한 묶음은 자라기만 한다.** 묶음 A와 B의 메시지와 기록 줄의 바이트는 바뀌지 않는다. 묶음 C는 메서드와 선택 멤버를 더한다. 기록 몫은 줄, 선택 멤버, 철자를 더한다. 예외는 동결 한계 4와 8을 닫는 경우뿐이고 그 판 줄은 [OD-proto-19]가 정한다(S2-C 결정 57절의 7 (2)).
- **P-3 대화록은 결정적이다.** 손으로 쓴 제어 대화록은 가상 시간 아래에서 언제나 같은 줄을 낸다. 심장박동은 답이 없는 알림이라 엔진의 출력을 바꾸지 않고, 대화록은 심장박동 줄을 이름으로 뺀다. Stop과 안전 상태로가 닿는 자리는 대답을 붙잡은 시뮬레이터(재생 상대를 `hbs-sim.exe` 자리에, `! hold`)로 정한다. 시각, 실행 id, 경로, 판은 이름 붙은 가림 목록으로 가린다 [OD-proto-29].
- **P-4 제어 통로에는 경로와 다이제스트만.** 테스트 바이트는 제어 통로로 가지 않는다(설계 7장). 한 줄 상한은 `hbs_rpc::MAX_LINE_BYTES`이고 다른 상한을 따로 두지 않는다.
- **P-5 소비자 없는 멤버는 쓰지 않는다.** 3단계에 실제 소비자가 없는 묶음 C 멤버는 골격으로도 들이지 않는다(AGENTS 10절 "쓰지 않는 코드를 남기지 않는다", 등록부 5절 "소비자가 써 본 뒤 동결") [OD-proto-1].
- **P-6 실행 길은 하나.** 엔진 모드의 실행과 `hbs run`은 같은 적재, 계획, 실행, 기록 코드를 쓴다. 엔진 모드가 더하는 것은 제어 통로, 심장박동 감시, 진행 알림뿐이다(AGENTS 10절 중복 구현 금지). 그래서 엔진 모드로 돈 시나리오의 기록은 `hbs run`의 기준 기록과 가린 뒤 같아야 한다.
- **P-7 자리.** 3단계 데이터는 `fixtures\s3\` 아래다: `control\`(제어 대화록), `transcripts\`(장비 쪽 묶음 C 변형 줄), `runs\`(기록 몫의 기준). `fixtures\README.md`의 3단계 절은 첫 행이 한 번 쓰고 마지막 행이 고친다.

## 1. 계약마다

### 1.1 계약 33: 제어 메시지와 장비 쪽 묶음 C

- **번호와 문서.** 계약 33(등록부 3.4). 문서는 `hbs_wire.md`(새 절: 장비 쪽 묶음 C, 제어 프로토콜)와 새 `hbs_engine_client.md`. `hbs_rpc.md`의 kick 칸 절은 [OD-proto-10]에 따라 계약 31 부분이 쓴다.
- **이름.** [OD-proto-1] (a)를 받으면 디버그 메시지와 `driver.discover`는 3단계에 없다. 등록부의 이름 "제어와 디버그 메시지"는 "제어 메시지와 장비 쪽 묶음 C"로 바뀐다(ADR, 7절).

| 단위 | 크레이트 | 내용 | 물결 꾸러미 |
|---|---|---|---|
| 33a | `hbs_rpc` | kick 칸: 보내는 차례 "safe, kick, cancel과 credit, invoke"(설계 4장)의 둘째 자리. `Urgent`와 `Flow` 사이의 칸 하나와 그 송신 칸 수(공개 상수). 칸이 차면 보내기 전 거절. kick은 긴급 송신 칸과 긴급 대기 칸을 쓰지 않는다 | S3-N1 [OD-proto-10] |
| 33b | `hbs_wire::device` | 장비 쪽 묶음 C: `device.cancel {call}`(알림, cancel과 credit의 칸), `device.kick {device}`(알림, kick 칸), `device.health {device} -> {status, detail?}`(요청). `Method`와 `MessageClass`(`#[non_exhaustive]`)가 자란다. `driver.discover`는 [OD-proto-1]과 [OD-proto-12]가 소비자를 주면 든다 | S3-N4w |
| 33c | `hbs_wire::control`(새 모듈) | 제어 프로토콜: 엔진 클라이언트와 `hbs.exe engine` 사이의 메시지, 판, 오류 꼴, 가림 목록 | S3-N4w |
| 33d | `hbs_engine_client`(새 크레이트) | 모델 계층이 엔진에 닿는 유일한 길(설계 11장 규칙 4) | S3-N4c |
| 33e | 기준 | `fixtures\s3\control\`, `fixtures\s3\transcripts\variants.lines` | S3-N4w, S3-N4c, S3-N4e가 견준다 |

**공개 표면의 요지(이름은 가칭, 계약 행이 정한다).**

- 33b. `device::Method::ALL`이 셋 늘고(넷, `driver.discover`가 들면) `direction`, `kind`, `class`가 새 메서드마다 정해진다. `Cancel { call }`, `Kick { device }`, `Health { device }`, `HealthDone { status: Known<HealthStatus>, detail: Option<String> }`의 `Body` 구현. 모르는 `status` 철자는 `Known::Unrecognized`로 지닌다(FB-2). `status`의 철자는 [OD-proto-11].
- 33c. 제어 프로토콜의 판 상수(장비 프로토콜의 `PROTOCOL`과 따로) [OD-proto-29]. 메서드(가칭 이름, 뜻은 설계에서):

  | 메시지 | 방향, 종류 | 담는 것 | 근거 |
  |---|---|---|---|
  | 악수 | 클라이언트 → 엔진, 요청 | 제어 판, 양쪽 이름과 판. 답에 엔진이 받는 대상의 목록(3단계에는 시뮬레이션뿐, S3-ON 뒤 벤치는 4단계의 제어 메시지가 더한다) | 부록 A "능력 확인", [OD-proto-3] |
  | 실행 시작 | 요청 | 테스트 파일마다 경로와 기대 다이제스트, 프로필 사슬의 파일마다 경로와 기대 다이제스트, GUI가 계산한 실행 입력 다이제스트, 대상(`simulated`), 선택(`--test`, `--tag`와 같은 값), 이미지 대체, 기록을 쓸 부모 폴더 | 설계 7장(경로와 다이제스트, 입력 다이제스트 견줌), `hbs_cli.md` 20.13절(사슬 다이제스트는 엔진 모드 계약이 더한다), [OD-proto-6], [OD-proto-8] |
  | 시작의 답 | 응답 | 세 갈래: 시작됨(실행 id, 실행 폴더), 시작 안 됨(종류와 그 자료, 엔진이 쓴 글), 그리고 답이 없으면 클라이언트 쪽의 결과 불명 | 부록 A, ACC-3.8, [OD-proto-7], [OD-proto-26] |
  | 정지, 안전 상태로 | 요청, 답은 "요청됨" | 실행 id | 설계 7장 종료 경로, `ux.md` 7.1절 "요청됨과 끝남", [OD-proto-9] |
  | 심장박동 | 클라이언트 → 엔진, 알림, 답 없음 | 없음 | 설계 7장, ENG-12, [OD-proto-4] |
  | 진행 | 엔진 → 클라이언트, 알림 | 실행 id, 지금 위치(테스트 → 그룹 → step, 기록의 `step` 꼴) | UC-3.2 3번, `ux.md` 7.1절, [OD-proto-5] |
  | 진행 credit | 클라이언트 → 엔진, 알림 | 받은 진행 하나에 하나 | [OD-proto-5] |
  | 끝남 | 엔진 → 클라이언트, 알림 | 실행 id, 종료 코드, 기록이 온전한지, 실행 폴더 | 설계 7장 종료 코드, EXE-3(결과는 기록에서 읽는다) |
  | 끝내기 | 요청 | 한가할 때 엔진을 끝낸다. stdin EOF는 언제나 중단과 안전 순서다 | 설계 7장 "제어 쪽 EOF" |

  제어 쪽의 가림 목록과 가림 함수 하나(`hbs_wire.md` 9.3절과 같은 방식). 오류 객체는 묶음 A의 꼴을 쓰고 제어의 종류 철자를 더한다.
- 33d. 띄우기: 호출자가 준 `hbs.exe`의 경로(찾지 않는다, WU-9 [OD-proto-28])로 `engine` 명령을 `Cooperative`로 띄운다(HB-1). 악수. 실행 시작(세 갈래의 값을 돌려준다). 정지, 안전 상태로. 심장박동 보내기(호출자가 부른다, 클라이언트는 스스로 스레드나 타이머를 두지 않는다 [OD-proto-4]). 사건: 진행, 끝남, 엔진이 끝남(이유와 함께. 다시 띄우거나 다시 보내지 않는다, FB-4, FB-6). 모든 기다림은 `hbs_rpc`의 future이고 런타임이 없다(gpui 실행기가 부른다). 오류는 종류를 가르는 값이고 `Display`가 없다(ER-1). 사용자 글은 엔진이 쓴 글을 그대로 싣고 뷰가 보인다 [OD-proto-26].

**설명 문서가 적을 것.**

1. 제어 통로는 부모의 stdio뿐이다. 엔진은 제어 쪽으로 쓰다가 막히지 않는다. 출력 칸이 차면 제어 쪽을 잃은 것으로 친다(설계 7장). 진행 credit이 그 칸을 묶는다 [OD-proto-5].
2. 시작 요청은 저장된 파일의 경로와 다이제스트만 싣는다. 엔진은 바이트를 스스로 읽어 파일마다, 그리고 실행 입력 다이제스트로 견준다. 다르면 시작 안 됨이고 다른 파일과 두 값을 든다(HB-20, ER-2).
3. 세 갈래는 겹치지 않는다. 시작됨은 실행 폴더가 생겼다는 뜻이고 판정이 아니다. 결과 불명은 실행이 시작했을 수 있다는 뜻이다(엔진은 제어를 잃으면 그 실행을 멈추고 안전 순서로 간다). 클라이언트는 결과 불명 뒤에 시작을 다시 보내지 않는다(HB-2, FB-6).
4. 심장박동이 상수 시간 끊기면 엔진은 EOF와 같게 처리하고, 기록의 자세한 것은 그 이유를 낱말로 가른다.
5. 정지의 "요청됨"은 끝남이 아니다. 끝남은 끝남 알림 하나다(ER-8).
6. 엔진의 결과는 기록의 투영이다. 제어 통로의 진행은 위치이고 판정을 싣지 않는다. 판정은 끝난 뒤 기록에서 읽는다(EXE-3, `hbs_runs`가 `hbs_run_store`로 읽는다).
7. 시뮬레이션 라벨은 시작의 답, 진행, 끝남 어디서도 빠지지 않는다(SIM-6). 3단계의 대상 낱말은 `simulated` 하나다.
8. `device.cancel`, `device.kick`은 알림이라 답이 없다. cancel은 걸린 호출의 `call` 글을 가리킨다. 그 호출의 결과는 그 호출의 답이 말하고, cancel이 결과를 바꿨다고 가정하지 않는다. kick의 뜻(계측기 워치독)과 health의 판단은 계약 32와 34가 정하고, 이 계약은 모양과 칸과 철자만 정한다.

**골격의 "이 단계에 없음" 자리.** `hbs_wire`의 새 본문(33b, 33c)의 `encode`와 `decode`는 `WireError`에 다시 들인 단계 표지를 돌려준다(29b의 전례, S2-N12가 지웠다). `hbs_engine_client`의 띄우기, 시작, 정지, 심장박동은 그 크레이트 오류의 단계 표지다. 박아 둔 답은 없다(W-2 (a)에 닿는 1·2단계 시험이 없다). 가림 함수와 판 상수, 철자 표는 진짜다.

**손으로 쓴 기준과 fixture.** 모두 이 계약의 손 기준이다(TS-16, FX-3). 줄은 문서의 표에서 쓰고 시험 대상 코덱이 낸 것을 옮기지 않는다.

| 파일 | 판 줄 | 담는 것 | 견주는 법 | 읽는 크레이트 |
|---|---|---|---|---|
| `fixtures\s3\control\c_handshake.transcript` | `hbs-transcript 1 control` | 악수, 끝내기 | `> `는 클라이언트의 줄, `< `는 엔진의 줄. 가림 뒤 바이트가 같다. 심장박동 줄은 없다 | `hbs_wire`, `hbs_engine_client`(재생 상대의 대본), `hbs_cli`(엔진 모드의 입력과 기대) |
| `c_s1_boot.transcript` | 같다 | `s1_boot`을 시뮬레이션으로 시작, 진행과 credit, 끝남(종료 0) | 같다. 그 실행의 기록은 `fixtures\s2\runs\s1_boot.run.jsonl`과 가린 뒤 같다(P-6) | 같다 |
| `c_digest.transcript` | 같다 | 실행 입력 다이제스트가 다른 시작 → 시작 안 됨(두 값과 그 파일) | 같다 | 같다 |
| `c_refused.transcript` | 같다 | 사전 점검이 거부하는 시작 → 시작됨 뒤 곧 끝남(종료 2) [OD-proto-7] | 같다. 기록은 `limit_static`과 같은 꼴(한계 8의 답에 따라 [OD-proto-20]) | 같다 |
| `c_stop.transcript`, `c_safe.transcript` | 같다 | 대답을 붙잡은 시뮬레이터 아래에서 정지, 안전 상태로 → 요청됨 → 끝남 | 같다. 붙잡는 시뮬레이터의 대본은 `fixtures\s3\control\held_sim.script`(재생 상대의 꼴, `hbs_testkit.md` 6.2절) | 같다 |
| `fixtures\s3\control\variants.lines` | `hbs-lines 1 control` | 메시지마다 한 줄 이상, 모르는 멤버가 든 줄, 오류 종류마다 한 줄 | 줄마다 복호하고 같은 바이트로 다시 쓴다(모르는 멤버의 줄은 이름을 알린다) | `hbs_wire` |
| `fixtures\s3\transcripts\variants.lines` | `hbs-lines 1 bundle C` | `device.cancel`, `device.kick`, `device.health`의 요청·알림과 답, `status`의 철자마다, 모르는 철자 | 같다 | `hbs_wire`, `hbs_adapter`(계약 34 부분이 쓰면) |

- 제어 쪽 EOF와 심장박동 끊김은 대화록이 아니라 기록으로 본다: 그 실행의 기록은 중단, 끝 안전화, 꼬리를 지닌다. 그 기준 기록은 계약 32와 결함 장치 부분이 ACC-3.3에 쓰는 기준과 하나로 둔다(6절).
- 대화록에 주소나 신원 값은 없다. 경로 자리는 가린 `*`다(FX-1, `fixtures\README.md` 규칙 6, 7).

**묶음 C의 소비자와 동결 전제.** 설계 16장 3.4절 끝의 표를 이 계획의 꾸러미로 다시 읽은 것이다.

| 멤버 | 3단계의 실제 소비자 | 프로세스를 지나는가 | `demo` 2부 | 3단계에 정의하나 |
|---|---|---|---|---|
| 악수, 끝내기 | `hbs_engine_client`(S3-N4c), `hbs_cli` 엔진 모드(S3-N4e), `hbs_station`(S3-G3) | 예(실제 `hbs.exe engine`) | 해당 없음 | 예 |
| 실행 시작과 세 갈래 | S3-N4c, S3-N4e, `hbs_runs`(S3-G3), ACC-3.10의 시나리오(S3-G5) | 예 | 해당 없음 | 예 |
| 정지 | S3-N4e, S3-N4c, `hbs_runs`와 `hbs_view_run`(S3-G3, S3-G4) | 예 | 해당 없음 | 예 |
| 안전 상태로 | (조립 계획 OD-13 둘째 물음으로 고침) 제품 소비자 없음: 3단계 G는 보내지 않는다(G 계획 D-21), 화면 키는 4단계. 프로토콜의 양 끝(S3-N4c, S3-N4e)과 그 프로세스 시험만 지난다 | 예(시험) | 해당 없음 | 권고: 정의하고 동결 기록에 "제품 소비자 없음(4단계 화면 키)"을 이름 붙은 한계로 |
| 심장박동 | S3-N4c(보내기), S3-N4e(감시), `hbs_station`(부르기, [OD-proto-4]), 관문 G3(ACC-3.3) | 예 | 해당 없음 | 예 |
| 진행, 진행 credit, 끝남 | S3-N4e, S3-N4c, `hbs_runs`, `hbs_view_run` | 예 | 해당 없음 | 예 |
| `device.cancel` | `hbs_engine` 사다리(S3-N2, 프로세스 없음), `hbs_link` 보내기(S3-N4l), `hbs_adapter`(S3-N5, 적합성의 "취소"), `hbs_simhost`(결함 모드에서 사다리가 보내면, 추론) | 예(적합성, 결함 모드) | 적합성의 "취소"를 지나면 지난다 | 예 |
| `device.kick` | S3-N2(무장 중, 프로세스 없음), S3-N4l, S3-N5 | 적합성 벡터에 kick이 있을 때만(계약 34) | `demo` 타입이 워치독 그룹을 선언할 때만(계약 30 넓힘) | 예. 프로세스를 지나지 못하면 동결 한계로 이름 붙인다 |
| `device.health` | S3-N2(무장 전), S3-N4l, S3-N5 | 적합성 벡터에 있을 때만 | 같다 | 예. 같은 조건 |
| `driver.discover` | 없음. 쓰는 벤치 설정 흐름은 4단계(S4-G4). `hbs probe`가 쓰면 S3-N6 | [OD-proto-12]에 따라 | 문서에 없음 | [OD-proto-1] (a): 아니오 |
| 디버그 메시지 | 없음(S3-N7 `hbs_debug`는 순수 모델, 디버그 연결은 5단계) | 아니오 | 문서에 없음 | [OD-proto-1] (a): 아니오 |
| 벤치 세션 제어(연결, 무장, 허가 발급, 수동 조작, 모니터) | 없음(4·5단계 화면) | 아니오 | 해당 없음 | [OD-proto-1] (a): 아니오 |

동결 전제(관문 뒤, ACC-3.13의 첫 절):

1. 정의한 멤버마다 병합된 실제 소비자가 프로세스를 지나는 시험으로 썼다(위 표의 "예"). 지나지 못한 멤버는 동결 기록에 이름 붙은 한계로 적는다(묶음 B의 14.1절 전례).
2. 안전 관문(ACC-3.1~3.7)이 "자동 시험으로 확인"이다(설계 12장: C는 관문 뒤).
3. 손 대화록과 변형 줄이 코덱과 두 방향으로 바이트가 같다(S3-N4w). 실제 `hbs.exe engine`이 대화록의 `< ` 줄을 낸다(S3-N4e). 실제 클라이언트가 대화록의 `> ` 줄을 낸다(S3-N4c).
4. 엔진 모드의 `s1_boot` 기록이 `hbs run`의 기준 기록과 가린 뒤 같다(P-6).
5. `demo` 2부의 드라이버가 적합성 녹색이고 그 벡터가 3단계 장비 쪽 멤버를 지난다(계약 34 부분의 확인).
6. `wire-fields.txt`(계약 행)와 `wire-keys.txt`(주도 세션, 병합 뒤)가 새 이름을 담는다.
7. 판 줄(제어 `hbs-transcript 1 control`, 장비 `hbs-lines 1 bundle C`)과 제어 판 상수를 정했다.
8. 동결 기록은 `hbs_wire.md`의 새 절과 등록부 5절, 3.4절이 쓴다. 3단계에 정의하지 않은 멤버가 어느 단계의 일인지 적는다([OD-proto-1]).

### 1.2 3단계 명령줄 계약(번호 미정 [OD-proto-31])

- **크레이트와 문서.** `hbs_cli`. `hbs_cli.md`의 새 절(계약 50의 20절 뒤). 1·2단계 절은 그대로다.
- **덮는 것.** 설계 7장 "명령줄"과 ENG-1의 3단계 명령과 선택 모두. 엔진 모드. 콘솔 제어 처리기의 대응. 새 오류의 한국어 글. `NotSupportedYet`이 없어지는 자리.

| 명령이나 선택 | 꼴(설계 7장, 4장) | 관문 전(S3-ON 전) | 근거 | 구현 꾸러미 |
|---|---|---|---|---|
| `hbs engine` | 인자 없음 [OD-proto-3] | 동작한다. 대상은 시뮬레이션뿐 | 설계 7장 프로세스 모델, 1.1절 | S3-N4e |
| `hbs pack test <폴더>` | 설계 4장 | 동작한다. 메모리 안의 바이트 상대뿐이고 장비를 열지 않는다 | PCK-8, ACC-3.9 | S3-N6 |
| `hbs pack enable <폴더>` | 내용을 보이고 팩 id를 입력받는다(설계 4장) | 동작한다(신뢰 기록에 쓴다) | PCK-5, UC-3.8 | S3-N6 |
| `hbs pack list` | 인자 [OD-proto-14] | 동작한다 | ENG-1 | S3-N6 |
| `hbs probe` | 입력 [OD-proto-12] | 인자 해석과 장비 잠금은 동작한다. 장비를 여는 길은 P-1의 거부 | ACC-3.15, 16장 #37 | S3-N6, S3-ON |
| `hbs safe --bench <파일>` | 설계 7장 | P-1의 거부 | 설계 7장 종료 경로 | S3-N6(거부), S3-ON(길) |
| `run … --bench <파일> --arm <허가 id>` | 설계 7장. `--simulated`와 함께 쓸 수 없다 | P-1의 거부 | ENG-10, HB-22 | S3-N6(거부), S3-ON(길) [OD-proto-13] |
| `run … --image <이름>=<경로>` | 설계 7장 | 시뮬레이션 실행에서 동작한다(추론: 설계 7장은 대상을 가리지 않는다) | 설계 7장 "이미지 경로" | S3-N6 |
| `run … --require verified` | 값은 `verified`뿐 | 동작한다: 만족할 수 없는 실행은 사전 점검에서 거부 [OD-proto-16] | EXE-1 | S3-N6 |
| `check`, `plan`의 `--bench`, `--arm`, `--image`, `--require` | 설계 7장은 `run`에만 적는다 | `Unknown`(이 명령의 선택이 아니다) [OD-proto-17] | `hbs_cli.md` 20.3절 | S3-N6 |

**공개 표면의 요지.** `Command`(`#[non_exhaustive]`)에 엔진, 팩 시험, 팩 허용, 팩 목록, 탐침, 안전의 갈래와 그 요청 구조체. `RunRequest`에 이미지 대체와 요구(W-3: 리터럴을 쓰는 하류는 행이 맞춘다). `UsageError`에 관문 전 거부의 갈래(P-1). 명령마다의 종료 코드 열거 [OD-proto-14]. `CliError`의 새 적재 오류 갈래. 엔진 모드의 입구 함수 하나(설치 배치와 stdio를 받는다). 사슬 파일마다 기대 다이제스트를 받는 입력(엔진 모드가 쓴다, `hbs_cli.md` 20.13절). 콘솔 제어 처리기는 실행 파일(`src/main.rs`) 쪽의 설치와, OS 사건을 정지와 안전 순서로 옮기는 함수 하나(시험이 사건을 주입한다 [OD-proto-27]).

**설명 문서가 적을 것.**

1. 명령과 선택의 해석 표(3.3절과 20.3절의 꼴): 왼쪽부터 읽고 첫 오류에서 멈춘다. `--simulated`와 `--bench`는 함께 쓰면 사용법 오류. `--arm`은 `--bench` 없이 사용법 오류. `--require`의 값이 `verified`가 아니면 사용법 오류. `--image`의 값 꼴(`<이름>=<경로>`, 이름은 `hbs_schema::Name`)과 같은 이름 두 번.
2. 엔진 모드: 제어 통로의 서버 루프(`hbs_rpc::serve_stdio`), 제어 메시지에서 실행으로(P-6), 제어 쪽 EOF·심장박동 끊김·출력 칸 넘침을 같은 중단 길로(설계 7장 종료 경로), 엔진이 한 번에 한 실행만 돈다(바쁘면 시작 안 됨, 종류 `busy` 같은 것), 한가할 때 끝내기.
3. 콘솔 제어 처리기의 대응 표(설계 7장 종료 경로의 넷째부터 여섯째 줄): `Ctrl+C`, `Ctrl+Break` → 정지. 콘솔 닫기, 로그오프, 시스템 종료 → Windows가 주는 시간 안에 안전 순서만. 절전 알림 → 무장 중이면 안전 순서(3단계 관문 전에는 무장이 없으므로 S3-ON부터 닿는다). 처리기는 `hbs.exe`의 모든 실행 명령(`run`, `engine`, `safe`)에 선다.
4. `pack test`: 계약 34의 벡터를 계약 34가 정한 방법으로 돌린다. 출력은 능력별 검증 수준이고 많아야 `자기 시뮬레이션과 일치`다(ADR 0030 결정 4). 결과를 이 PC에 남기는지는 [OD-proto-33].
5. `pack enable`: 실행 줄, 인터프리터 경로, 선언한 통신 수단, 라이선스, 해시, 해시가 덮지 못하는 것을 보이고 팩 id를 stdin에서 읽는다(설계 4장). 다른 id면 쓰지 않는다. 기록은 PC 단위 저장 계약의 표면으로 쓴다 [OD-proto-15].
6. `pack list`: 세 자리(제품, 사용자, 프로젝트)의 팩과 상태. 사용자 자리는 3단계에 읽는다(설계 4장 "위치"). 상태 낱말은 `ux.md` 3절의 고정 어휘다.
7. 3단계 끝에 이 크레이트 자신의 명령과 선택에 `NotSupportedYet` 답이 없다. 남는 것은 5단계 코드 명령의 `PreflightKind` 글뿐이다 [OD-proto-30].
8. 사용자 팩 자리와 링크한 팩 폴더(S2-C 결정 55절의 2): 적재가 사용자 자리를 읽으면 2단계의 "읽지 않음" 줄(`hbs_cli.md` 20.12절의 5)은 실제 자리의 팩 항목으로 바뀐다. 시험이 그 자리를 `target\` 아래에 두는 방법은 PC 단위 저장 부분의 몫이다(16장 #24).

**골격.** `parse_args`는 박아 둔 답을 그대로 둔다(W-2 (a)): `pack`, `probe`, `safe`, `engine`과 `--bench`, `--arm`, `--image`, `--require`는 계약 행에서 `NotSupportedYet`이고 `tests\args`가 그것을 고정한다. 새 함수(엔진 모드의 입구, 팩 시험, 팩 허용, 팩 목록, 탐침, 안전)는 `CliError`에 다시 들인 단계 표지를 돌려준다(W-2 (b)). 구현 꾸러미가 그 명령의 박아 둔 답과 고정한 시험을 함께 바꾼다(2단계 S2-N16a, S2-N16b 전례). P-1의 거부는 진짜이고 S3-N6이 `--bench`, `--arm`, `safe`의 박아 둔 답을 그것으로 바꾼다.

**손 기준.** 크레이트를 넘는 것은 1.1절의 제어 대화록(엔진 모드가 엔진 쪽이다)과 1.4절의 기록뿐이다. 명령마다의 사례(종료 코드, 글, 거부)는 구현 꾸러미가 이 문서의 표에서 시험으로 쓴다(W-6).

### 1.3 `hbs_link`의 계약(계약 32 안, 문서 `hbs_link.md`)

- **번호.** 등록부 3.4는 `hbs_link`를 계약 32의 크레이트로 적는다. 장비 포트 trait(엔진 쪽)은 계약 32의 것이고 `hbs_link`는 그것을 프로세스 위에서 구현한다. 들이는 행이 어느 꾸러미인지는 [OD-proto-32].
- **공개 표면의 요지.**
  - 접속점(어댑터 프로세스 하나)을 띄우는 것: 팩 매니페스트의 `run`이나 `hbs-driver-std.exe`를 argv로만, 작업 폴더는 팩 폴더, 환경 변수는 호스트가 명시한 것만(PCK-10, WU-1, WU-2, WU-9, ST-7), 종료 정책은 계약 31의 `SafeOnEof`. 시뮬레이터(`hbs-sim.exe`)도 같은 호스팅으로 연다(추론: 2단계 `hbs_cli`의 연결 모듈이 하던 일이고, 호스트 고리가 하나여야 한다).
  - 접속점 수 상한 `ENDPOINTS_MAX` = 16(설계 4장, RS-5). 넘으면 이름 붙은 오류이고 띄우지 않는다.
  - 접속점마다 호스트 스레드와 호출 큐. 장비 호출의 입구는 `CheckedCall`을 값으로 받는 하나뿐이다(HB-11, DR-4). 한 번만 보낸다(HB-2).
  - 묶음 A, B, C의 장비 쪽 메시지를 맞는 칸으로 보낸다(`device.safe` 긴급, kick, cancel과 credit, invoke).
  - 받기: 2단계 `hbs_cli` 21.3절의 받는 분류, 구독 표, `device.event` 읽기, credit 차례를 동작을 바꾸지 않고 옮긴다(OD-71 (a), L-13 (4)).
  - 연결의 끝 이유를 `hbs_record.md` 5.4절 "포트를 잃은 이유"의 낱말로 준다.
- **설명 문서가 적을 것.** 2단계의 연결 모듈 규칙(`hbs_cli.md` 9절, 5절의 한도, 11절의 응답 대응표, 21절)이 이 크레이트로 옮겨 온 그대로라는 것과 옮긴 자리. 엔진 쪽 trait의 어느 효과가 어느 메시지인지. 어댑터를 끝내는 것은 엔진의 안전 사다리뿐이다(HB-1). 사다리가 부르는 "어댑터 종료"와 "safe-only 재시작"의 프로세스 몫이 계약 31의 표면을 어떻게 쓰는지.
- **골격.** 새 크레이트의 본문은 단계 표지다. `hbs_cli`는 S3-N4l까지 자기 연결 모듈을 그대로 쓴다(W-1). 그래서 계약 행은 `hbs_cli`를 건드리지 않는다.
- **손 기준.** 없다. 2단계 기준(`fixtures\s2\transcripts\`, `fixtures\s2\runs\`)이 그대로 기준이고, 옮긴 뒤 같은 바이트를 내는 것이 수용이다.
- **도구.** invoke 길을 이 크레이트에 가두는 훑기는 주도 세션의 도구 일이다(`hbs_cli.md` 9절, 16장 3.5절의 도구 일 3). S3-N4l 병합 때 넣는다.

### 1.4 3단계 기록 계약(번호 미정 [OD-proto-31]; 계약 19와 29c를 자라는 규칙으로 넓힌다)

- **크레이트와 문서.** `hbs_record`(타입, fold, `exit_code`), `hbs_wire::record`(바이트), `hbs_run_store`(저장). `hbs_record.md`, `hbs_wire.md`의 기록 절, `hbs_run_store.md`의 새 절. `hbs_record.md` 10절의 "무장, 플래그, 일시 정지의 줄: 계약 33"은 이 계약으로 고친다 [OD-proto-24].

| # | 항목 | 바뀜 | 바이트에 닿는가 | 출처 | 열린 결정 |
|---|---|---|---|---|---|
| R1 | 무장 기록 | 머리에 무장 기록(허가 id, job 확인 결과), 실행 중 무장과 무장 풀림의 줄(풀린 이유) | 더함(선택 멤버, 새 줄) | 설계 7장 "기록", "무장" | [OD-proto-24] |
| R2 | 플래그 | 머리 `flags`의 철자(디버그, 수동 개입, 개발 중인 팩). 1·2단계는 `[]` | 더함(철자) | 설계 7장, DEB-7 | [OD-proto-24] |
| R3 | 일시 정지 | 일시 정지와 다시 감의 줄, 창 안 정지의 판정 불가 이유(`hbs_engine.md`의 `PausedInWindow`) | 더함 | 설계 8장, DEB-3 | [OD-proto-24] |
| R4 | 벤치 실행의 머리 | `target` `bench`, 역할별 드라이버 id(지금 `driver`는 시뮬레이션에서 `null`), 능력별 검증 수준, 장비 신원 상태와 값, 벤치 시계의 이름 | 더함 | 설계 7장 "기록", TYP-10, `hbs_record.md` 10절 | [OD-proto-25] |
| R5 | 벤치 끝 상태의 종료 코드 | 벤치 대상에서 `confirmed`가 아닌 끝 상태가 있으면 종료 4(다른 코드보다 먼저) | `exit_code` 규칙, 바이트 없음 | 설계 7장 종료 코드 | [OD-proto-21] |
| R6 | 한계 4 | 받은 메시지가 포트를 잃게 해 버린 쓴 요청의 새 자세한 것 낱말 | 그 사례의 바이트가 바뀐다 | 결정 51절의 C9 (a) | [OD-proto-20] (a) |
| R7 | 한계 5 | 빈 `subscription` 글의 `subscription_unknown`을 기록할 수 있게 | 더함(새 낱말) | 결정 51절 | [OD-proto-20] (b) |
| R8 | 한계 8 | 정적 검사의 거부를 사전 점검의 거절과 다른 낱말로(기록의 `stage`, stderr의 단계 라벨) | 그 사례의 바이트가 바뀐다 | 결정 51절의 8, 정직성 규칙 3 | [OD-proto-20] (c) |
| R9 | 한계 9 | 판정 줄 없는 노드(`wait $d`, `repeat $n`)의 오류 원인 줄 | 더함(새 줄) | 결정 49절의 2 | [OD-proto-22] |
| R10 | 한계 10(arch-3) | 흐르는 fold, 기록 줄 수 상한 | Rust 표면(`fold`, `read_run`), 바이트 없음 | 결정 34절의 11, S1-R arch-3 | [OD-proto-18] |
| R11 | 같은 `out`의 동시 쓰기 | 입력 저장의 경쟁에서 거짓 `Exists`가 없게 | 바이트 없음 | `hbs_run_store.md` 11절, 결정 57절의 4 | [OD-proto-23] |
| R12 | 한계 3의 기록 자리 | `device.event`의 메시지 수준 모르는 멤버를 담을 선택 멤버 | 더함 | 결정 40절의 6 | 계약 34 부분이 정한다(6절) |

- **판 줄.** `RECORD_VERSION`은 1 그대로다. R6과 R8은 동결 때 정한 예외다(S2-C 결정 57절의 7 (2)) [OD-proto-19].
- **공개 표면의 요지.** `EventBody`(`#[non_exhaustive]`)에 새 줄 갈래. `Header`의 새 필드(W-3: 머리를 짓는 `hbs_cli`와 fixture의 리터럴을 행이 맞춘다). `RefusalStage`에 정적 검사의 갈래. 포트를 잃은 이유의 닫힌 표에 낱말 둘. fold의 줄 하나씩 받는 입구와 그것을 쓰는 `read_run`의 짝(가칭). 기록 줄 수 상한 상수와 그 오류. `FoldError`는 `#[non_exhaustive]`가 아니므로 갈래를 더하면 `hbs_cli`의 글 표가 깨지고 그 행이 맞춘다(W-3).
- **설명 문서가 적을 것.** 새 줄과 멤버의 자리와 차례(4.2절 표의 꼴), 철자(4.3절), fold 규칙(6절), `exit_code`의 새 행(7절), 옛 철자의 기록을 읽는 규칙(R8 전의 `preflight`와 비지 않은 진단은 그대로 읽히고 정적 검사의 거부로 접힌다), 기록 줄 상한에 닿으면 "기록을 쓸 수 없음"의 길로 간다는 것(HB-24, 엔진의 반응은 계약 32).
- **골격.** 새 `EventBody` 갈래의 `encode_line`과 `decode_line`은 `WireError`의 단계 표지(W-2 (b)). 흐르는 fold의 입구는 `hbs_record`의 단계 표지(순수 크레이트 오류 갈래). 통째 fold(`fold(&[Event])`)와 그 1·2단계 결과는 그대로다(W-1). 철자 표는 진짜.
- **손 기준.**

  | 파일 | 판 줄 | 담는 것 | 읽는 크레이트 |
  |---|---|---|---|
  | `fixtures\s3\runs\variants.lines` | `hbs-lines 1 record` | R1~R4, R6~R9의 새 줄과 멤버마다 한 줄 이상, `hbs_record::fixtures`의 같은 자리 사건 | `hbs_wire`, `hbs_record` |
  | `fixtures\s3\runs\s3_limit_static.run.jsonl`, `s3_demo_fan_limit.run.jsonl` | 머리 `record` 1 | R8의 새 낱말로 다시 낸 두 정적 거부 시나리오 | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
  | (Step 0이 찾으면) R6의 사례를 지닌 기록 | 같다 | 받은 메시지로 포트를 잃은 쓴 요청 | 같다 |

  벤치 머리(R4)와 무장 줄(R1)이 든 온전한 실행 기록은 벤치 실행이 생기는 S3-ON의 기준이다(변형 줄로 꼴만 고정하고 시나리오 기록은 쓰지 않는다. 장비 없이 그 기록을 낼 프로세스가 S3-ON 전에 없다).

### 1.5 계약 13 넓힘: 줄 비교(`hbs_text`)

- **문서.** `hbs_text.md` 새 절. 7절의 "계약 27과 함께 온다"를 이 행으로 고친다(16장 #29).
- **공개 표면의 요지.** 옛 글과 새 스냅샷의 물리 줄을 견주는 순수 함수 하나. 옛 글의 줄마다 `같음(새 줄의 LineId)`, `옮겨짐(새 줄의 LineId)`, `사라짐` 가운데 하나. 비교 한도 상수와 그것을 넘을 때의 값(`쓸 수 없음(비교 한도)`에 해당하는 결과, 어떤 줄도 `사라짐`으로 적지 않는다) [OD-proto-34].
- **설명 문서가 적을 것.** 세 낱말의 뜻 [OD-proto-34], 견주는 단위(줄의 내용 바이트, 줄바꿈과 BOM을 넣는지), 한 옛 줄이 두 새 줄에 잇지 않는다, 같음끼리의 차례는 두 글에서 같다, 함수는 글을 바꾸지 않고 이력에 걸음을 더하지 않는다, 비용의 묶음(RS-9).
- **소비자.** `hbs_runs`와 `hbs_view_results`(기록에서 줄로, EXE-9, S3-G4), `hbs_debug`(파일을 다시 읽은 뒤 중단점을 다시 붙이고 못 붙인 것은 `위치 잃음`, DEB-1, S3-N7). 건질 원천: `legacy\crates\hbs_doc`의 줄 비교와 그 속성 시험(부록 A).
- **골격과 기준.** 함수는 새 오류 열거의 단계 표지다. 손 기준 파일은 없다(사례는 한 크레이트 안에서 닫힌다, W-6). 사례 표는 문서에 있고 물결 꾸러미가 시험으로 쓴다.

## 2. 새 크레이트와 정책·매니페스트 변경

| 파일 | 바뀜 | 하는 행 |
|---|---|---|
| 뿌리 `Cargo.toml` | 멤버와 작업공간 의존 `hbs_engine_client`. [OD-proto-32] (b)면 `hbs_link`도 | a3(그리고 b1) |
| `Cargo.lock` | 새 크레이트와 새 간선으로 다시 짓는다. 새 외부 패키지는 없다(`windows` =0.62.2는 이미 lock에 있다) | a3, b1, b2 |
| `crates\hbs_engine_client\Cargo.toml`(새) | `hbs_schema`, `hbs_rpc`, `hbs_wire`(필요한 `@pure_data`만), `futures`(기본 기능 없이 `std`. `executor`는 시험의 dev 의존만: 모델이 gpui 실행기로 기다린다), dev `hbs_testkit`. `clippy.toml` 없음(순수도 `@spawn`도 아니다) | a3 |
| `crates\hbs_link\Cargo.toml`(새) | 순수 크레이트 가운데 필요한 것, `hbs_rpc`, `hbs_wire`, `futures`(`std`; 호스트는 `hbs_rpc::wait_until`로 기다리므로 `executor`는 필요할 때만, 대장의 `block_on` 예외), dev `hbs_testkit` | b1 [OD-proto-32] |
| `crates\hbs_cli\Cargo.toml` | + `hbs_link`, `hbs_machine_store`(PC 단위 저장 부분이 들인 뒤). + `windows` =0.62.2의 기능: 콘솔 제어 처리기(`Win32_System_Console`), 절전 막기와 알림(`Win32_System_Power`)(대장의 `windows` 기능 규칙이 `hbs_cli`에 예상한 용도다) | b2 |
| `tools\policy\layers.json` | `testBins.map`에 `hbs_engine_client: [hbs_cli, hbs_simhost, hbs_testkit]`(실제 `hbs.exe engine`과 재생 상대), `hbs_link: [hbs_simhost, hbs_testkit]`. `hbs_cli`에 `hbs_driver_std`(팩 시험의 수용, 계약 34 부분이 그 크레이트를 들인 뒤). 계층과 `deps`는 그대로다(두 크레이트의 줄이 이미 있다: `hbs_link` = `@pure`, `hbs_rpc`, `hbs_wire`. `hbs_engine_client` = `@pure_data`, `hbs_rpc`, `hbs_wire`. reach 규칙 "link는 cli만", "모델은 engine_client로만"도 이미 있다) | a3, b1, b2 |
| `tools\policy\wire-fields.txt` | 묶음 C와 제어 프로토콜의 두드러진 이름. 기록 몫의 두드러진 새 키 | a2(보호), b3(보호) |
| `tools\policy\wire-keys.txt` | 흔한 낱말인 새 키(`status`, `run`, `target` 같은 것) | 주도 세션, 병합 뒤(2단계 전례) |
| `tools\policy\names.json` | `stageEndCrates`: [OD-proto-30] | 주도 세션 |
| `fixtures\README.md` | 3단계 절(P-7의 자리와 주인) | a1이 쓰고 b4가 고친다 |
| `docs\architecture\dependencies.md` | `futures`의 쓰는 곳에 두 새 크레이트, `windows`의 `hbs_cli` 기능 | 주도 세션 |
| `deny.toml`, `rust-toolchain.toml`, `clippy.toml`(뿌리) | 없음 | |

- 통합 시험 대상은 크레이트마다 하나다(`tests\<crate>.rs`와 모듈, AR-5).
- 새 설정, 환경 변수 읽기, 자리를 고르는 선택, 대체 경로는 없다. `hbs.exe`의 자리는 호출자가 준다 [OD-proto-28].
- 대장 밖의 외부 크레이트를 요청하지 않는다. 줄 비교, 흐르는 fold, 제어 코덱은 직접 쓴다(정규식 엔진 없음).

## 3. 계약 꾸러미의 행 나눔

이 부분의 계약은 꾸러미 둘이다. 설계 16장 3.4절의 S3-C2를 둘로 나누고, 거기에 없던 기록 몫과 줄 비교를 싣는다 [OD-proto-31]. 둘로 나누는 까닭: 뿌리 매니페스트와 lock을 고치는 꾸러미는 두 차선을 통틀어 한 번에 하나다(lead.md 4절, 꾸러미 단위). 하나로 두면 계약 31·32와 34에 기대는 뒤 행이 앞 행의 lock 항목을 붙잡는다(2단계 S2-C1~C3의 까닭과 같다). 행 하나에 커밋 하나. 행마다 골격이 컴파일되고, 그 행이 바꾼 크레이트를 읽는 N 크레이트를 `crate`로 적은 핵심 gate가 통과한다(W-1). 부분마다 병합 뒤 주도 세션이 전체 gate를 돌린다(gpui 크레이트 `hbs_workspace`는 `hbs_text`를 읽는다).

### 3.1 Step 0(주도 세션)

1. 바탕: S3-C2a는 main(설계 16장의 3단계 계약 계획이 받아들여진 뒤). S3-C2b는 S3-C1(계약 31·32, PC 단위 저장)과 S3-C3(계약 34·35)이 병합된 main.
2. 그 바탕에서 다시 확인해 지시서에 적는다: `tests\args`가 박아 둔 `NotSupportedYet` 행, `fixtures\`에서 `stage: preflight`와 비지 않은 `diagnostics`가 든 파일(0.1절의 다섯), R6의 사례를 지닌 파일(`reply_lost`의 쓰임), `Header`와 `RefusalStage`의 리터럴을 쓰는 곳, `FoldError`를 `match`하는 곳.
3. 7절의 열린 결정 가운데 "막는 것"이 행인 것을 답한다. 소유자에게 묻는 것은 없다([OD-proto-12]의 (b)를 고를 때만 소유자다).
4. 계약 번호를 준다(16장 #10, [OD-proto-31]).

### 3.2 S3-C2a: 계약 33(제어와 장비 쪽), `hbs_engine_client` 들이기, 제어 기준, 계약 13 넓힘

| 행 | 범위 | 앞에 있어야 하는 것 | 수용 |
|---|---|---|---|
| a1 | 계약 13 넓힘: `hbs_text` 줄 비교의 문서, 골격, 사례 표. `fixtures\README.md`의 3단계 절 | 바탕 | 골격이 컴파일되고 단계 표지 하나. `hbs_text`, `hbs_script`, `hbs_plan`의 핵심 gate |
| a2 | 33b, 33c: `hbs_wire`의 장비 쪽 묶음 C 본문과 `control` 모듈의 타입, 판, 철자 표, 가림 목록과 함수(진짜), `hbs_wire.md`의 새 절. `wire-fields.txt`(보호) | 바탕 | 철자와 가림의 고정 시험, 본문의 단계 표지. 1·2단계 기준이 그대로 바이트가 같다(`hbs_wire` 시험 전부). `hbs_run_store`, `hbs_simhost`, `hbs_cli`의 핵심 gate |
| a3 | 33d: `hbs_engine_client` 들이기(뿌리 `Cargo.toml`, `Cargo.lock`, `layers.json`의 `testBins`, 크레이트 매니페스트, 모두 보호), 표면 골격, `hbs_engine_client.md` | a2 | 표면 시험(시그니처, 상수). 단계 표지. 계층 gate가 새 크레이트를 받는다 |
| a4 | 33e: `fixtures\s3\control\*.transcript`, `held_sim.script`, `control\variants.lines`, `transcripts\variants.lines`. 손으로, 문서에서. 대화록의 `c_s1_boot`은 `fixtures\s2\runs\s1_boot.run.jsonl`의 실행을 엔진 모드로 옮긴 줄이다 | a2(문서), a3(클라이언트 쪽 표가 문서에 있다) | 파일마다 판 줄과 꼴의 자기 시험(줄 머리, LF, 가린 자리). 코덱으로 견주는 것은 물결 꾸러미다(2단계 S2-N12 전례) |
| | **S3-C2a 병합. S3-N8t가 시작할 수 있다. S3-N4w는 S3-C2b 뒤(기록 몫의 바이트도 그 꾸러미의 일이다), S3-N4c는 S3-N4w 뒤(코덱이 필요하다)** | | |

- 별도 검토: 예(`hbs_wire`, ADR 0026 결정 1). 행 a1과 a3은 목록 밖이지만 같은 꾸러미로 함께 본다.
- 범위 파일(`crate`마다 `src/**`, `tests/**` 두 줄):

```
# S3-C2a
crates: hbs_text hbs_wire hbs_engine_client hbs_script hbs_plan hbs_run_store hbs_simhost hbs_cli
path crates/hbs_text/src/**
path crates/hbs_text/tests/**
path crates/hbs_wire/src/**
path crates/hbs_wire/tests/**
path crates/hbs_engine_client/src/**
path crates/hbs_engine_client/tests/**
path fixtures/s3/control/**
path fixtures/s3/transcripts/**
path fixtures/README.md
path docs/interfaces/hbs_text.md
path docs/interfaces/hbs_wire.md
path docs/interfaces/hbs_engine_client.md
protected Cargo.toml
protected Cargo.lock
protected tools/policy/layers.json
protected tools/policy/wire-fields.txt
protected crates/hbs_engine_client/Cargo.toml
```

  `hbs_script`, `hbs_plan`, `hbs_run_store`, `hbs_simhost`, `hbs_cli`는 시험만 돌리는 `crate` 줄이고 고치지 않는다(계약 행이 그 소스를 고칠 일이 생기면 멈추고 보고한다).

### 3.3 S3-C2b: `hbs_link`, 3단계 명령줄, 3단계 기록 몫

| 행 | 범위 | 앞에 있어야 하는 것 | 수용 |
|---|---|---|---|
| b1 | `hbs_link`의 문서와 골격. [OD-proto-32] (b)면 들이기(뿌리 매니페스트, lock, `layers.json`의 `testBins`, 크레이트 매니페스트) | S3-C1(계약 31의 `SafeOnEof` 표면, 계약 32의 장비 포트 trait), S3-C2a | 표면 시험, 단계 표지. `hbs_cli`는 건드리지 않는다 |
| b2 | 3단계 명령줄: `hbs_cli.md`의 새 절, `parse_args`는 박아 둔 답 그대로, 새 함수의 단계 표지, P-1 거부의 글, 명령마다의 종료 코드 열거, `Command`와 요청 구조체, `hbs_cli` 매니페스트(보호) | b1, S3-C1(PC 단위 저장 표면), S3-C3(계약 34의 적합성 실행 방법, `hbs_driver_std`가 들어와 `testBins`에 넣을 수 있다) | 1·2단계 `hbs_cli` 시험의 기대가 그대로다(W-1). 새 글의 표 시험. 표면 시험 |
| b3 | 3단계 기록 계약: R1~R12의 타입, 철자, 문서(`hbs_record.md`, `hbs_wire.md` 기록 절, `hbs_run_store.md`), 새 바이트의 단계 표지, 흐르는 fold의 단계 표지, 기록 줄 상한 상수. W-3의 하류 맞춤(`hbs_cli`, `hbs_engine`의 리터럴과 `match`). 새 두드러진 키는 `wire-fields.txt`(보호) | S3-C1(무장 상태, 허가, 풀림 이유, 일시 정지의 낱말이 계약 32에서 온다), S3-C3(검증 수준과 신원 상태를 드라이버가 어떻게 알리는지, 계약 34) | 1·2단계 기준이 모두 그대로 복호되고 같은 결과로 접힌다. 철자 표의 고정 시험 |
| b4 | 기록 기준: `fixtures\s3\runs\variants.lines`, R8(그리고 R6)로 다시 낸 기준 기록, `hbs_record::fixtures`의 같은 사건, `fixtures\README.md`의 3단계 절 고침(물러난 기준 목록, W-5) | b3 | 파일 자기 시험. 두 손 모양의 이른 견줌은 물결 꾸러미(S3-N4w)다 |
| | **S3-C2b 병합. S3-N4w와 S3-N4r가 시작할 수 있다. S3-N4l은 그 둘과 S3-N1 뒤(4절)** | | |

- 별도 검토: 예(`hbs_cli`, `hbs_link`, `hbs_wire`).
- b1과 b3은 범위가 겹치지 않아 한 가지 위에서 차례로, 또는 b3을 따로 worktree에서 곁에 쓸 수 있다. b2는 b1 뒤다(매니페스트의 `hbs_link`). b3이 `hbs_cli`의 리터럴을 맞추므로 b2와 b3은 같은 가지에서 차례로 쓴다(b2 다음 b3).
- b2가 S3-C3을 기다리지 않게 하려면 `pack test`의 절만 b2'로 떼어 S3-C3 뒤에 둔다. 권고는 한 행이다(꾸러미 차례가 이미 S3-C3 뒤다).

```
# S3-C2b
crates: hbs_link hbs_cli hbs_record hbs_wire hbs_run_store hbs_engine
path crates/hbs_link/src/**
path crates/hbs_link/tests/**
path crates/hbs_cli/src/**
path crates/hbs_cli/tests/**
path crates/hbs_record/src/**
path crates/hbs_record/tests/**
path crates/hbs_wire/src/**
path crates/hbs_wire/tests/**
path crates/hbs_run_store/src/**
path crates/hbs_run_store/tests/**
path crates/hbs_engine/src/**
path crates/hbs_engine/tests/**
path fixtures/s3/runs/**
path fixtures/README.md
path docs/interfaces/hbs_link.md
path docs/interfaces/hbs_cli.md
path docs/interfaces/hbs_record.md
path docs/interfaces/hbs_wire.md
path docs/interfaces/hbs_run_store.md
protected Cargo.lock
protected crates/hbs_cli/Cargo.toml
protected tools/policy/layers.json
protected tools/policy/wire-fields.txt
```

  [OD-proto-32] (b)면 `protected Cargo.toml`, `protected crates/hbs_link/Cargo.toml`을 더한다. `hbs_engine` 줄은 W-3의 맞춤(R1~R3의 사건을 엔진이 짓는 자리의 리터럴)만이다. 계약 32 부분의 범위와 겹치면 주도 세션이 그 맞춤을 그 꾸러미에 준다.

### 3.4 차례

- 매니페스트를 고치는 계약 꾸러미의 차례(권고, 두 차선을 통틀어): S3-C1 → S3-C2a → S3-C3 → S3-C2b. G 차선의 계약 꾸러미(S3-CGa~c)는 그 사이에 주도 세션이 끼운다. S3-C2a는 계약 31·32에 기대지 않으므로 S3-C1과 자리를 바꿀 수 있다.
- S3-C2a의 a1은 매니페스트를 고치지 않으므로, 주도 세션이 원하면 따로 떼어 어느 꾸러미와도 곁에 돌릴 수 있다(물결 1의 S3-N8t를 일찍 연다).

## 4. 물결 꾸러미가 받는 것

범위는 2단계 7.2절의 규칙 그대로다: 자기 크레이트의 `src/*.rs`, 지시서가 허락한 구현 폴더, `tests/**`. `src/fixtures/`, `fixtures\`, `docs\`, 매니페스트, 정책은 없다. 크레이트마다 마지막 꾸러미가 그 크레이트의 `NotInThisStage`를 없앤다.

| 꾸러미 | 물결 | 크레이트 | 바탕에 있어야 하는 것 | 더 돌릴 `crate` | 별도 검토 |
|---|---|---|---|---|---|
| S3-N1(계약 31 부분의 꾸러미, 33a를 싣는다 [OD-proto-10]) | 1 | `hbs_rpc` | S3-C1 | `hbs_simhost`, `hbs_cli` | 예 |
| S3-N8t | 1 | `hbs_text` | S3-C2a(a1) | `hbs_script`, `hbs_plan` | 아니오 |
| S3-N4w | 2 | `hbs_wire` | S3-C2a, S3-C2b(기록 몫의 바이트) | `hbs_run_store`, `hbs_simhost`, `hbs_cli` | 예 |
| S3-N4r | 2 | `hbs_record`, `hbs_run_store` | S3-C2b | `hbs_engine`, `hbs_wire`, `hbs_cli` | 아니오(목록 밖) |
| S3-N4l | 3a | `hbs_link`, 그리고 `hbs_cli`가 `hbs_link`를 쓰게 옮김 | S3-N1, S3-N4w, S3-N4r | `hbs_simhost` | 예 |
| S3-N4c | 3a | `hbs_engine_client` | S3-N4w | 없음 | 아니오(목록 밖. 주도 세션이 더할 수 있다) |
| S3-N4e | 3b | `hbs_cli` 엔진 모드, 콘솔 제어 처리기 | S3-N4l, S3-N4c, S3-N2(엔진의 정지·안전 입력, 계약 32) | `hbs_engine_client`(실제 `hbs.exe engine`과의 대화록) | 예 |
| S3-N6 | 4b | `hbs_cli` 팩 명령, 탐침, 안전, 3단계 선택 | S3-N4e, S3-N5(어댑터와 드라이버), S3-N3(PC 단위 저장) | `hbs_link` | 예 |

- S3-N4l과 S3-N4e, S3-N6은 모두 `hbs_cli`를 고치므로 차례다(3a, 3b, 4b). S3-N4c는 S3-N4l과 곁에 돈다(다른 크레이트).
- 설계 16장의 S3-N4(물결 3, 한 꾸러미)를 셋으로 나눈 것은 이 계획의 제안이다. 크레이트 셋과 `hbs_cli`의 두 일(호스트 고리 옮김, 엔진 모드)이 한 검토 회차에 너무 크다(2단계 S2-N16a·b 전례) [OD-proto-31].

### 4.1 수용 기준의 초안

모두 자동 시험으로 닫히고 핵심 gate에서 돈다. 사람, 장비, 스크린샷, 합성 입력, sleep이 없다. 프로세스 시험은 `hbs_testkit::supervise` 아래이고 사건으로 촉발한다(TS-11, TS-14).

**S3-N1의 33a 몫.**
1. `Normal` 요청 16개가 대기열에 있고 `Flow` 프레임이 칸을 채운 동안 쓴 kick 알림은, 상대의 수신 기록에서 앞의 `Urgent` 프레임 바로 다음 프레임이다.
2. kick 칸이 차면 보내기 전에 거절하고 아무것도 넣지 않는다. kick이 칸에 있어도 긴급 요청은 받는다(긴급 송신 칸과 대기 칸을 쓰지 않는다).

**S3-N8t(`hbs_text` 줄 비교).**
1. 글을 자기와 견주면 모든 줄이 `같음`이고, 이은 줄은 새 글의 같은 자리 줄이다.
2. 고정 씨앗으로 지은 임의의 UTF-8 글과 편집(넣기, 지우기, `move_lines`)에서: `같음`이나 `옮겨짐`으로 이은 두 줄의 내용 바이트가 같다. 옛 줄 둘이 새 줄 하나에 잇지 않는다. `같음`끼리의 차례는 두 글에서 같다.
3. 지운 줄은 `사라짐`이고, 넣은 줄은 어느 옛 줄에도 이어지지 않는다. 세 낱말의 경계 사례는 문서의 표대로다([OD-proto-34]).
4. 한도를 넘는 비교는 어떤 줄도 `사라짐`으로 적지 않고 한도를 넘었다는 값이다.
5. 비교 뒤에 두 글의 바이트와 이력이 그대로다.

**S3-N4w(`hbs_wire` 묶음 C, 제어, 3단계 기록 바이트).**
1. `fixtures\s3\control\*.transcript`와 두 `variants.lines`의 줄마다 자기 구조체로 복호되고 같은 바이트로 다시 쓰인다. 모르는 멤버가 든 줄은 그 이름을 알린다.
2. 1·2단계의 모든 기준 대화록과 기준 기록, 변형 줄이 바이트로 같다(동결한 A, B).
3. `fixtures\s3\runs\variants.lines`의 줄마다 `hbs_record::fixtures`의 같은 자리 사건으로 복호되고 그 사건의 `encode_line`이 같은 바이트다. 다시 낸 기준 기록도 같다.
4. 옛 철자의 정적 거부 줄(1·2단계 기준)은 그대로 읽힌다(R8의 읽기 규칙).
5. 제어 쪽 가림 함수가 실제 값이 든 줄에서 기준 줄을 준다.
6. 새 전송 필드 이름이 `hbs_wire` 밖에 없다(gate의 훑기).

**S3-N4r(`hbs_record`, `hbs_run_store`).**
1. 1·2단계의 모든 기준 기록, `hbs_record::fixtures`의 3단계 사건, 고정 씨앗으로 지은 기록에서, 줄을 하나씩 준 fold의 결과가 통째 fold의 결과와 같다(조립 계획 2절 33행으로 좁힘: 3단계 기준 기록의 새 줄을 복호하는 것은 같은 물결의 S3-N4w다).
2. 흐르는 fold는 앞에 받은 사건 줄을 지니지 않는다: 시험의 줄 원천은 다음 줄을 주기 전에 앞 줄이 놓였는지 본다(추론: 메모리를 관찰하는 방법은 이 꾸러미가 정한다. RS-9).
3. 기록 줄 상한째 줄은 쓰이고, 그다음 덧붙이기는 이름 붙은 오류이며 아무것도 쓰지 않는다(찢긴 줄이 없다).
4. R1~R3, R6, R7, R9의 새 줄과 낱말이 문서의 규칙대로 접혀 결과에 보인다. 벤치 대상 기록에서 `confirmed`가 아닌 끝 상태가 하나라도 있으면 종료 4다.
5. 두 프로세스가 같은 `out`에 같은 입력을 함께 저장해도 둘 다 성공하고 그 파일은 하나이며 바이트가 맞다. 다른 바이트가 같은 이름에 있으면 지금처럼 `Exists`다.
6. 동결한 1·2단계 기준 기록의 fold 결과와 종료 코드가 그대로다.

**S3-N4l(`hbs_link`와 호스트 고리 옮김).**
1. 2단계 `hbs_cli`의 프로세스 시험(`s1_boot`, `s3_cycle`, `s2_flash`, `suite`, `stream_faults`, `pair`, `demo_fan`, 아홉 `a_<id>`)이 기대를 바꾸지 않고 통과한다(OD-71, L-13 (4), 16장 #4의 답).
2. 장비 호출의 입구가 `hbs_link`의 `CheckedCall`을 받는 하나뿐이다: `hbs_cli`의 `tests\link`가 보던 이름들이 `hbs_link` 밖 어디에도 없다(그리고 주도 세션의 훑기). (조립 계획 OD-69로 고침) `device.invoke`를 짓는 타입은 `CheckedCall`과 적합성 세션의 터널 호출 타입 둘뿐이고, 터널 호출 타입은 주소를 받는 생성자가 없다.
3. 어댑터는 argv로만 뜨고 작업 폴더는 팩 폴더이며 넘긴 환경 변수는 호스트가 명시한 것뿐이다(시험 상대가 받은 것을 적는다).
4. 열일곱째 접속점은 이름 붙은 오류이고 프로세스를 띄우지 않는다.
5. `device.cancel`, `device.kick`, `device.health`가 맞는 칸으로 한 번만 쓰인다(재생 상대의 수신 기록).
6. `SafeOnEof`로 띄운 어댑터는 호스트가 연결을 놓아도 살아 있고 EOF를 받는다(계약 31의 표면을 쓴다).

**S3-N4c(`hbs_engine_client`).**
1. 재생 상대를 `hbs.exe` 자리에 두고 각 제어 대화록을 대본으로 주면, 클라이언트가 쓴 줄(일지)이 대본의 `> ` 줄과 가린 뒤 같다.
2. 시작의 세 갈래: 시작의 답이면 시작됨(실행 id, 폴더), 거부 답이면 시작 안 됨(종류, 자료, 엔진의 글 그대로), 시작 줄을 읽고 끝나는 상대(`! exit`)면 결과 불명이고 시작을 다시 쓰지 않는다.
3. 엔진이 끝나면 이유와 함께 "엔진 없음"의 사건 하나이고, 다시 띄우거나 다시 보내지 않는다.
4. 호출자가 심장박동을 부르지 않으면 심장박동 줄이 없고, 부르면 한 번에 한 줄이다.
5. 악수의 판이 다른 엔진에는 다른 요청을 쓰지 않는다(`쓸 수 없음(이유)`의 값).
6. 준 경로를 그대로 `Cooperative`로 띄우고 PATH를 찾지 않는다. 없는 경로는 띄우기 오류다.

**S3-N4e(`hbs_cli` 엔진 모드, ACC-3.8).**
1. 실제 `hbs.exe engine`(실제 `hbs-sim.exe`)에 각 대화록의 `> ` 줄을 쓰면 엔진이 쓴 줄이 `< ` 줄과 가린 뒤 같다. 시험 쪽이 보내는 심장박동은 엔진의 출력을 바꾸지 않는다(ACC-3.8의 기준 제어 대화록).
2. 엔진 모드로 돈 `s1_boot`의 기록이 `fixtures\s2\runs\s1_boot.run.jsonl`과 가린 뒤 같다(P-6).
3. 세 갈래: 시작됨, 다이제스트가 다른 요청의 시작 안 됨(아무것도 쓰지 않는다), 시작 요청 뒤 제어 EOF(엔진은 실행을 멈추고 끝 안전화와 꼬리를 쓴다).
4. 실행 중 제어 쪽 EOF: 엔진이 진행 중 실행을 멈추고, `device.safe`가 시뮬레이터에 가고, 기록에 끝 상태표와 꼬리가 있고, 엔진이 끝난다(사건 촉발. ACC-3.3의 엔진 쪽 몫).
5. 심장박동이 끊기면 4와 같은 끝이고 자세한 것의 낱말만 다르다(넉넉한 기한의 멈춤 시험 하나, TS-14).
6. 제어 쪽이 읽지 않아 출력 칸이 차면 엔진은 막히지 않고 제어를 잃은 것으로 처리한다.
7. 주입한 `Ctrl+C` 사건이 정지 요청과 같은 기록을, 주입한 콘솔 닫기 사건이 안전 순서만의 기록을 낸다([OD-proto-27]).
8. `parse_args`에 `engine`의 `NotSupportedYet`이 없다.
9. 실제 `hbs_engine_client`가 실제 `hbs.exe engine`으로 `c_s1_boot`을 돌려 시작됨, 진행, 끝남(종료 0)을 받는다. `hbs_cli`는 `hbs_engine_client`에 의존할 수 없으므로(`layers.json`) 이 시험은 `hbs_engine_client`의 시험 대상에 있고, 이 꾸러미의 범위가 `crates/hbs_engine_client/tests/**`를 함께 적는다(`testBins`가 `hbs.exe`를 짓는다).

**S3-N6(`hbs_cli` 팩 명령, 탐침, 안전, 3단계 선택).**
1. `hbs pack test`의 호스트 함수(뿌리를 값으로, 스크래치 자리)를 `demo` 2부의 팩에 돌리면 메모리 안의 바이트 상대로 적합성 녹색이고, 출력의 능력마다 `자기 시뮬레이션과 일치`이며 종료 0의 값이다. 벡터 하나를 어기는 시험 팩은 그 벡터를 이름 짓고 0이 아닌 코드다. 어떤 출력도 실장비 검증을 말하지 않는다(ACC-3.9의 명령줄 몫). 실제 `hbs.exe pack test`의 프로세스 시험은 저장에 쓰지 않는 길만(사용법 오류, 코드 어댑터 팩의 거부)이다(조립 계획 T-5, OD-55).
2. `hbs pack enable`의 호스트 함수에 맞는 id를 주면 시험 자리(스크래치 뿌리)의 신뢰 기록에 나열한 파일의 해시로 들고 `hbs pack list`가 허용 상태를 보인다(라이브러리 수준. 실제 `hbs.exe`의 프로세스 시험은 다른 id로 아무것도 쓰지 않는 길만). 다른 id면 아무것도 쓰지 않는다. 나열한 파일 하나를 바꾸면 `hbs pack list`가 `허용 뒤 바뀜`을 보인다.
3. `hbs pack list`가 세 자리의 팩과 고정 어휘의 상태를 보이고 사용자 자리를 읽는다.
4. `hbs probe`는 장비 잠금을 받는다: 같은 장비를 쥔 다른 엔진이 있으면 "세션 X가 사용 중"이다. 장비를 여는 길은 P-1의 거부다.
5. `--image <이름>=<경로>`를 준 시뮬레이션 실행의 머리 `images`가 그 파일의 해시다. 프로필의 `sha256` 고정과 다르면 사전 점검 거부(종료 2, 기록에 거절 줄).
6. `--require verified`를 준 시뮬레이션 실행은 사전 점검에서 거부되고 이유를 말한다(종료 2).
7. `--bench`, `--arm`, `hbs safe --bench`는 P-1의 글로 멈추고 종료 2이며 실행 폴더가 없다.
8. `hbs_cli`의 명령과 선택에 `NotSupportedYet` 답이 남지 않는다. 새 오류마다 문서 표의 한국어 글이다.

**S3-ON(다른 부분의 꾸러미, 이 부분이 주는 것).** P-1의 거부를 벤치 길로 바꾼다. 수용의 명령줄 몫(조립 계획 T-5, OD-39로 고침): 저장에 쓰는 몫(허가 읽기, 잠금, 통전 기록부)은 뿌리를 값으로 준 호스트 함수의 라이브러리 수준 시험이다. 그 함수가 루프백 TCP의 가짜 장비를 가리키는 벤치 설명을 스크래치 뿌리의 허가로 무장하고 돌리며, 끝 상태가 확인되지 않으면 종료 4의 값이다. `hbs safe --bench`의 호스트 함수가 같은 벤치에 안전 순서를 보낸다. 실제 `hbs.exe`의 프로세스 시험은 저장에 쓰지 않는 길만 단언한다. 실제 COM, HID, 벤더 DLL, 바깥 네트워크는 열지 않는다.

## 5. 넘겨받은 일의 자리

inv 5절과 설계 16장 3.5절, 3.9절에서 이 부분에 닿는 항목이다. 이 부분의 것이 아닌 항목은 6절에 받는 부분을 적었다.

| # | 항목(출처) | 닫히는 곳 |
|---|---|---|
| 1 | 스트림 받기가 바뀌지 않고 `hbs_link`로 옮겨졌는지(L-13 (4), OD-71, I7, 16장 #4) | 1.3절, S3-N4l 수용 1. 무엇으로 보이나의 답: 2단계 프로세스 시험이 기대를 바꾸지 않고 통과 |
| 2 | 묶음 B 한계 4: `reply_lost`의 넓은 쓰임(결정 51절의 C9 (a)) | 1.4절 R6, [OD-proto-20] (a), S3-N4r, S3-N4w. 엔진이 그 낱말을 쓰는 자리는 `hbs_link`(S3-N4l) |
| 3 | 묶음 B 한계 5: 빈 구독 글 | 1.4절 R7, [OD-proto-20] (b), S3-N4l(받기), S3-N4w |
| 4 | 묶음 B 한계 8: `stage = preflight`의 두 뜻(C6) | 1.4절 R8, [OD-proto-20] (c), S3-N4w(바이트), S3-N4r(fold), S3-N6(stderr의 단계 라벨), 판 줄 [OD-proto-19] |
| 5 | 묶음 B 한계 9: 판정 줄 없는 노드의 오류 원인 | 1.4절 R9, [OD-proto-22]. 줄을 쓰는 엔진은 S3-N2(계약 32 부분) |
| 6 | 묶음 B 한계 10과 arch-3(16장 #8, 결정 34절의 11, `hbs_cli.md` 20.16절의 5) | 1.4절 R10, [OD-proto-18], S3-N4r. `hbs_cli`가 흐르는 fold로 바꾸는 것은 S3-N4e |
| 7 | 묶음 B 한계 3: `device.event`의 메시지 수준 모르는 멤버 | 계약 34 부분(어댑터 계약). 기록 자리는 1.4절 R12(멤버 이름은 이 계약이 받는다) |
| 8 | 묶음 B 한계 1, 2, 6, 7 | 이 부분이 아니다: 1·2는 계약 32, 6은 관문(B8), 7은 엔진 |
| 9 | `hbs_record.md` 10절: 무장·플래그·일시 정지 줄, 벤치 머리, 끝 상태 반쪽, 신원과 검증 수준(16장 #32) | 1.4절 R1~R5, [OD-proto-24], [OD-proto-25], [OD-proto-21] |
| 10 | `hbs_run_store.md` 11절: 프로젝트 안의 `.hbstudio\runs\`, 같은 `out`의 동시 쓰기(RS-6, RS-7, 결정 57절의 4, 16장 #38) | 자리: 시작 요청의 `out`, 기본 자리는 계약 36([OD-proto-8]). 동시 쓰기: 1.4절 R11, [OD-proto-23], S3-N4r. `.gitignore` 줄은 프로젝트를 만드는 4단계 |
| 11 | `hbs_text` 줄 비교(계약 13 넓힘, EXE-9, 16장 #29) | 1.5절, 행 a1, S3-N8t |
| 12 | `NotSupportedYet` 단계 끝 허용 목록에서 `hbs_cli`를 뺀다(도구 일 2, L-7, 결정 53절, 16장 3.1절 #3) | [OD-proto-30]. 이 크레이트 자신의 명령과 선택의 답은 S3-N4e, S3-N6이 없앤다. 남는 것은 `load_text.rs`의 5단계 코드 명령 사례 하나다 |
| 13 | invoke 길을 `hbs_link`에 가두는 훑기(도구 일 3, `hbs_cli.md` 9절) | 주도 세션, S3-N4l 병합 때 |
| 14 | 사슬 파일마다 다이제스트를 주는 표면(`hbs_cli.md` 20.13절) | 1.1절 실행 시작, [OD-proto-6], 1.2절 |
| 15 | 콘솔 제어 처리기, 절전 알림(`hbs_cli.md` 2.1절의 5, 12절, 15절, 16장 #33) | 1.2절, [OD-proto-27], S3-N4e. 절전 알림 뒤의 무장 풀림은 S3-ON부터 닿는다 |
| 16 | `hbs_wire.md` 12절의 `driver.discover`, `device.cancel`, `device.kick`, `device.health` | 1.1절 33b, [OD-proto-1] |
| 17 | `hbs_rpc.md`의 "칸 더하기(kick): 묶음 C"(16장 #28의 일부) | 1.1절 33a, [OD-proto-10] |
| 18 | 묶음 C의 소비자 없는 멤버(16장 #36) | [OD-proto-1] |
| 19 | `hbs probe`가 실장비를 여는 길(16장 #37) | [OD-proto-12], P-1 |
| 20 | `hbs safe --bench`, `pack list`, `--bench`, `--arm`, `--image`, `--require`의 물결(16장 #11) | 1.2절 표: S3-N6(물결 4b), 벤치 길은 S3-ON |
| 21 | `--arm`의 허가를 3단계에 어떻게 발급하나(16장 #12) | [OD-proto-35] |
| 22 | 엔진 모드인지 `run`인지(UC-3.1의 5) | [OD-proto-2] |
| 23 | 3단계 기록 몫의 번호와 꾸러미(16장 #32), 묶음 C 코덱의 자리(16장 #28) | [OD-proto-31], 4절 S3-N4w, S3-N4r |
| 24 | "기록을 쓸 수 없음"의 종료 경로(16장 #34) | 저장의 오류와 줄 상한은 S3-N4r, 호스트가 그것을 엔진 입력으로 옮기는 것은 S3-N4e, 엔진의 멈춤과 안전 순서는 S3-N2(계약 32) |
| 25 | 목록 프로필의 절차 파일을 읽지 않는 한계(결정 40절의 2, `hbs_cli.md` 20.13절) | [OD-proto-36]: 권고는 한계 그대로 |
| 26 | 링크한 팩 폴더의 레지스트리 문제(결정 55절의 2) | `hbs_catalog`·`hbs_files` 계약 변경(PC 단위 저장 부분). 명령줄은 그 문제 줄을 2단계 꼴로 보인다(1.2절의 8) |
| 27 | 단계 시나리오(16장 #30) | 주도 세션. N 쪽 후보는 엔진 모드의 `c_s1_boot`(실제 `hbs.exe engine`과 `hbs-sim.exe`). ACC-3.10의 시나리오가 앱 쪽이다 |
| 28 | B8, I2, I13: 원격 측정이 안전 연결을 넘치게 하지 못함, credit 거절의 구분 | 이 부분이 아니다(계약 31·32, 관문). `hbs_link`(S3-N4l)가 그 수단을 쓰는 자리다(6절) |
| 29 | 시뮬레이터가 끝나지 않을 때 실제 시간 한도 뒤에 끝내는 것(`hbs_cli.md` 15절, 16장 #7) | 계약 31 부분 |
| 30 | `Engine::new`가 인자를 단 `start`를 거부(한계 7) | 계약 32 부분 |
| 31 | 3단계의 명령과 선택에서 `NotSupportedYet`이 없어짐(L-7, 16장 3.5절 끝에서 넷째 줄) | 1.2절의 7, S3-N4e, S3-N6. P-1의 거부는 표지가 아니다 |

## 6. 다른 부분과의 접점

| 부분 | 이 부분이 받는 것 | 이 부분이 주는 것 |
|---|---|---|
| 계약 31·32(엔진, `hbs_rpc`, 가드, 무장, 사다리) | `SafeOnEof`의 표면(b1이 쓴다). 장비 포트 trait(1.3절이 구현한다). 엔진 입력: 정지, 안전 상태로, 제어를 잃음, 콘솔 사건, 절전 알림, 기록을 쓸 수 없음(S3-N4e가 보낸다). 무장 상태, 허가, 풀림 이유, 일시 정지의 낱말(R1~R3). `RunTarget::Bench`와 S3-ON. kick 칸을 S3-C1의 `hbs_rpc` 행에 싣는지([OD-proto-10]). `device.health`의 판단과 `status` 철자의 뜻([OD-proto-11]). 판정 줄 없는 노드의 오류 줄을 쓰는 자리(R9) | 제어 메시지와 그 뜻(1.1절), 기록 줄의 꼴(1.4절), `hbs_link`의 호스팅(1.3절). 엔진 모드의 제어 EOF 처리(ACC-3.3의 엔진 쪽, S3-N4e) |
| PC 단위 저장(`hbs_machine_store`) | 신뢰 기록의 쓰기와 읽기(`pack enable`, `pack list`), 장비 잠금(`probe`, 벤치, 둘째 엔진), 허가의 읽기(`--arm`)와 시험용 쓰기([OD-proto-35]), 팩 시험 결과를 남기는 자리([OD-proto-33]), 시험이 그 자리를 `target\` 아래에 두는 방법(16장 #24) | 명령줄이 그 표면을 쓰는 차례와 글(1.2절) |
| 계약 34·35(어댑터, 드라이버, 적합성, `demo` 2부) | 적합성을 돌리는 방법(`pack test`가 드라이버를 어떻게 띄우고 무엇을 받는지), 능력별 검증 수준을 알리는 꼴(R4), 장비 쪽 묶음 C 멤버를 적합성 벡터가 지나는지(동결 전제 5), 한계 3의 멤버(R12), `hbs_driver_std`를 들인 뒤 `testBins`에 넣기 | 장비 쪽 묶음 C의 모양과 칸(33b), `fixtures\s3\transcripts\variants.lines`, 검증 수준의 기록 철자(R4) |
| 결함 장치(계약 47·24·44 넓힘) | 대답을 붙잡는 시뮬레이터(재생 상대 `! hold`, 지금 있다)로 정지·안전 대화록을 정한다. 제어 쪽 EOF와 심장박동 끊김의 기록 기준(ACC-3.3)을 하나로 둔다. `hbs_simhost`가 `device.cancel`을 받는지(사다리가 시뮬레이터에 보내면) | 제어 대화록과 엔진 모드(시험이 엔진을 모는 길) |
| G 차선(계약 36, 3단계 뷰, 조립) | `hbs_station`·`hbs_runs`가 심장박동을 포그라운드에서 부르는 것([OD-proto-4]), 실행 폴더의 기본 자리([OD-proto-8]), `hbs.exe`의 경로를 조립이 짓는 것([OD-proto-28]), 엔진을 띄우는 때와 다시 띄우지 않는 것([OD-proto-3]), 결과에서 줄로 가는 쪽의 줄 비교 사용(EXE-9), G 크레이트의 `testBins`(`hbs_cli`, `hbs_simhost`)는 G 계약 꾸러미가 넣는다 | `hbs_engine_client`의 표면(33d), 세 갈래의 값, 엔진이 쓴 글(뷰가 그대로 보인다), 줄 비교 함수(1.5절), 끝남 뒤 기록에서 결과를 읽는 규칙 |
| 디버그(`hbs_debug`, S3-C4) | 없음 | 줄 비교 함수(중단점을 다시 붙인다, DEB-1). 디버그 메시지는 3단계에 없다([OD-proto-1]) |
| 문서·도구(주도 세션) | `wire-keys.txt` 갱신, `stageEndCrates`, invoke 훑기, `dependencies.md` 줄, 등록부 3.4와 5절의 고침, ADR(아래 7절의 "ADR" 표시) | 고칠 문장의 자리 |

## 7. 열린 결정

"막는 것"은 답 없이는 쓸 수 없는 행이나 꾸러미다. "ADR"은 설계 문장을 좁히거나 바꾸므로 결정 기록이 필요하다는 뜻이다.

| # | 물음 | 선택지와 영향 | 권고 | 막는 것 |
|---|---|---|---|---|
| OD-proto-1 | 묶음 C 가운데 3단계에 소비자가 없는 멤버(디버그 메시지, `driver.discover`, 벤치 세션의 제어)를 어떻게 하나(16장 #36) | (a) 3단계는 소비자가 있는 멤버만 정의하고 관문 뒤에 동결한다. 나머지는 소비하는 단계가 자라는 규칙으로 더하고 그 단계 끝에 동결한다(벤치 세션 제어와 `driver.discover`는 4단계, 디버그는 5단계). 설계 12장 19행, 등록부 5절 표, lead.md 11절 표의 C 행이 바뀐다. (b) 모두 지금 정의하고 관문 뒤에 함께 동결한다: 써 보지 않은 메시지를 얼려 4·5단계에 계약 변경과 판 올림을 부른다(16장 3.10절의 위험). (c) 모두 정의하되 소비된 것만 동결한다: 쓰지 않는 골격 코드가 단계 끝까지 남는다(AGENTS 10절) | (a), ADR. 등록부 5절의 "한 타입만 보고 얼리지 않는다"와 "소비자가 써 본 뒤"를 그대로 지키는 길이다 | a2, 등록부 문구 |
| OD-proto-2 | 앱의 시뮬레이션 실행은 엔진 모드인가, `hbs run` 자식인가(UC-3.1의 5) | (a) 엔진 모드: 앱이 `hbs.exe engine`을 띄워 시뮬레이션 세션으로 돈다. 제어 메시지가 3단계에 실제 소비자를 얻고(1.1절 표), 정지, 심장박동, 세 갈래가 앱에서 선다. 설계 7장의 "벤치를 연결하면 뜬다"를 넓혀 읽는다. (b) `hbs run` 자식과 기록 읽기: 제어 메시지의 소비자가 시험뿐이 되고, 정지는 프로세스를 죽이는 길이 된다(HB-1, `Cooperative` 금지와 충돌) | (a), ADR(설계 7장 프로세스 모델에 한 문장) | a2, 33d, 계약 36 |
| OD-proto-3 | `hbs engine`의 인자와 수명 | (a) 인자 없음. 설치는 자기 옆(`hbs_cli.md` 4절), 나머지는 제어 메시지로. 한 번에 한 실행. stdin EOF는 언제나 진행 중 실행의 중단과 안전 순서 뒤 종료. 한가할 때 끝내기 요청. 악수의 답에 받는 대상 목록. 앱이 엔진을 언제 띄우고 죽었을 때 다시 띄우는지는 계약 36(다시 띄우는 것은 사람의 다음 실행이고 자동 재시도가 아니다, FB-4). (b) 프로젝트 폴더를 인자로: 엔진이 한 프로젝트에 묶인다 | (a) | b2, 33c |
| OD-proto-4 | 심장박동: 누가 보내고, 주기와 한도는 얼마이고, 대화록에서 어떻게 보이나 | (a) `hbs_engine_client`는 보내는 호출만 주고 스레드나 타이머를 두지 않는다. 모델(`hbs_station`)이 포그라운드 실행기에서 부른다. 그래서 앱의 UI 스레드가 멈추면 심장박동도 멈춘다(설계 7장 "GUI 멈춤"이 보려는 것). 한도는 엔진 상수(ST-3), 주기는 클라이언트 쪽 상수이고 한도보다 작다. 두 값과 근거는 계약 행이 한 곳에 적는다. 심장박동은 답이 없고 엔진의 출력을 바꾸지 않으며 대화록에 없다. (b) 클라이언트가 자기 스레드로 보낸다: UI가 멈춰도 심장박동이 계속되어 설계 7장의 계기를 못 본다 | (a). 값은 계약 행이 정하고 주도 세션이 받는다(측정이 아니라 근거로) | a2, a3, 계약 36 |
| OD-proto-5 | 엔진이 제어 쪽으로 보내는 진행의 흐름 | 엔진은 막히지 않고 출력 칸이 차면 제어를 잃는다(설계 7장). 빠른 가상 시간의 `repeat`는 진행을 많이 낸다. (a) 진행 credit 1: 엔진은 credit이 있을 때만 진행 하나를 보내고 그사이 위치는 마지막 것으로 합친다. 끝남은 credit 밖이고 실행마다 하나다. 대화록이 lockstep이라 지금의 재생 상대로 돈다. (b) 손실 칸의 진행(버리고 센다): `hbs_rpc` 받는 쪽 `Server`의 송신 칸은 하나(`Normal`)라 손실 칸이 없다. (c) 진행 없음, 기록 파일을 읽음: 쓰는 중인 기록을 다른 프로세스가 읽는 규칙이 없다 | (a) | a2, a4 |
| OD-proto-6 | 시작 요청이 무엇을 싣나 | (a) 테스트 파일과 사슬 파일마다 경로와 기대 다이제스트, 그리고 앱이 계산한 실행 입력 다이제스트. 엔진은 파일마다와 전체를 견주고 다르면 그 파일과 두 값을 든다(ER-2). `hbs_cli.md` 20.13절의 요청에 답한다. (b) 실행 입력 다이제스트 하나: 다르다는 것만 안다 | (a) | a2, b2 |
| OD-proto-7 | 세 갈래의 경계 | (a) 시작됨 = 실행 폴더가 생겼다(사전 점검 거부도 시작됨이고 곧 종료 2의 끝남). 시작 안 됨 = 아무것도 쓰지 않았다(사용법, 적재, 다이제스트, 바쁨). 결과 불명 = 요청을 쓴 뒤 답 전에 제어를 잃었다. `hbs run`의 규칙("사용법 오류와 적재 오류 뒤에는 실행 폴더가 없다")과 같다. (b) 사전 점검 거부도 시작 안 됨: 기록이 있는데 시작 안 됨이라 말한다 | (a) | a2, a4 |
| OD-proto-8 | 엔진 모드 실행의 기록 자리(16장 #38) | (a) 시작 요청이 부모 폴더를 싣는다. 엔진은 프로젝트에서 자리를 짐작하지 않는다. 기본 자리 `<프로젝트>\.hbstudio\runs\`를 고르는 것은 계약 36. git에서 빼는 줄은 프로젝트를 만드는 4단계. (b) 엔진이 프로젝트를 찾아 정한다: 경로 규칙이 엔진과 모델 두 곳에 생긴다 | (a) | a2 |
| OD-proto-9 | 정지와 안전 상태로의 말 | (a) 두 요청이고 답은 "요청됨", 끝은 끝남 알림. "둘째 Stop은 안전 상태로"는 모델(UI)의 일이다. 엔진은 같은 요청이 두 번 와도 한 번만 한다. (b) 정지 요청 하나를 엔진이 센다: UI의 뜻이 엔진에 들어간다 | (a) | a2 |
| OD-proto-10 | `hbs_rpc` kick 칸을 누가 쓰나(16장 #28의 일부) | (a) S3-C1의 `hbs_rpc` 행(계약 31)이 33a 단위를 함께 쓰고 S3-N1이 구현한다: 한 크레이트에 계약 꾸러미 하나와 물결 꾸러미 하나. (b) 이 부분의 행과 S3-N4w(설계 16장의 제안): S3-N4w가 두 크레이트를 고치고 `hbs_rpc.md`를 두 꾸러미가 쓴다 | (a) | S3-C1, a2 |
| OD-proto-11 | `device.health`의 `status` 철자, `device.cancel`의 대상, `driver.discover`의 단서 멤버(설계 4장 스케치 밖의 뜻) | (a) `status`는 닫힌 철자(이 계약이 정한다)이고 모르는 철자는 원문으로 지닌다. 그 뜻(무장을 막는지)은 계약 32. cancel의 `call`은 `device.invoke`의 `call` 글. 단서는 [OD-proto-1]에 따라 4단계. (b) `status`를 자유 글로: 엔진이 글로 가른다(ER-1 위반) | (a) | a2 |
| OD-proto-12 | `hbs probe`: 입력, 관문, 쓰는 메시지, TRACE32 몫(16장 #37) | (a) 입력은 벤치 파일(`hbs probe --bench <파일>`, 추론). 인자 해석과 장비 잠금은 S3-N6, 장비를 여는 길(COM, 신원 질의, DLL 적재)은 P-1의 거부이고 S3-ON이 연다. `hbs.exe`는 장비 통신을 링크하지 않으므로(규칙 3) 탐침은 어댑터를 띄워 묻고, `driver.discover`가 필요하면 그때 4단계 멤버를 당겨 온다. TRACE32 몫은 3단계에 그 드라이버가 없어 `쓸 수 없음(이 단계에 TRACE32 드라이버 없음)`이다. (b) 실장비를 여는 길을 S3-ON 전에 병합: AGENTS 3절과 HB-22를 넘으므로 소유자의 면제가 필요하다 | (a), ADR(안전 결정, 16장 #37) | b2, S3-N6 |
| OD-proto-13 | 관문 전 거부의 꼴과 벤치 길의 코드를 쓰는 꾸러미 | (a) P-1의 거부는 따로 정한 갈래와 글이고 S3-N6이 박아 둔 답을 그것으로 바꾼다. 벤치 길(벤치 파일 적재, 벤치 사전 점검, 접속점마다 어댑터, 잠금, 허가로 무장)은 S3-ON이 `RunTarget::Bench`와 함께 쓴다. S3-ON이 커지고 별도 검토가 무겁다. (b) 벤치 길을 앞 꾸러미에 쓰고 S3-ON은 켜기만: 켜는 스위치가 생긴다(AGENTS 3절) | (a). 단계 끝에 S3-ON이 없으면 P-1의 거부가 남고 정당하다 | b2, S3-N6, S3-ON |
| OD-proto-14 | 새 명령의 종료 코드와 인자(설계 7장은 `run`의 0~4만 정한다) | 제안: `pack test` 0 모든 벡터 통과, 1 벡터 실패, 2 오류. `pack enable` 0 허용함, 1 id가 다름(아무것도 쓰지 않음), 2 오류. `pack list [<프로젝트 폴더>]` 0, 2 오류(프로젝트 자리는 준 폴더의 `find_project`). `probe` 0 모든 질의 답함, 1 답하지 않은 질의, 2 오류. `safe --bench` 0 모든 채널 확인됨, 4 확인되지 않은 채널, 2 오류. 다른 선택: `run`의 표를 모두에 쓴다(뜻이 맞지 않는다) | 제안 표 | b2 |
| OD-proto-15 | `pack enable`의 상호작용과 `pack test`가 허용을 요구하는지 | (a) id는 stdin의 한 줄(시험은 파이프로 준다. 데스크톱 입력 합성이 아니다). 인터프리터를 선언한 팩은 `--interpreter <경로>`가 있어야 하고 없으면 사용법 오류(PATH를 찾지 않는다). `개발 중`은 3단계 명령줄에 없다(화면은 5단계). `pack test`는 기술 파일 팩에는 허용을 요구하지 않고(제품 실행기만 돈다), 코드 팩에는 허용이나 개발 중 상태를 요구한다(PCK-5). (b) `pack test`는 언제나 허용을 요구한다: 팩 작성자가 시험하려고 먼저 허용해야 한다 | (a) | b2 |
| OD-proto-16 | `--require verified`를 만족하지 못할 때 | (a) 사전 점검 거부(종료 2, 거절 줄): 검증 수준은 시작 전에 안다. 시뮬레이션 실행은 언제나 거부. 디버그 플래그(DEB-7)는 5단계에 실행 뒤 규칙으로 더한다. (b) 실행 뒤 종료 코드로(1이나 2): 만족할 수 없는 실행이 전원을 넣는다 | (a) | b2, R4 |
| OD-proto-17 | `check`, `plan`의 `--bench`, `--arm`, `--image`, `--require`(지금 `NotSupportedYet`) | (a) `Unknown`: 설계 7장은 그 선택을 `run`에만 적는다. 박아 둔 답을 바꾸는 것은 S3-N6이다. (b) `check --bench`로 정적 벤치 층을 보인다: 설계에 없는 기능이다 | (a) | b2 |
| OD-proto-18 | arch-3: 기록 길이와 통째로 읽는 fold(16장 #8) | (a) 흐르는 fold만: 메모리는 판정 줄과 열린 범위에 비례하고 디스크는 묶이지 않는다. (b) 쓰는 쪽의 기록 줄 상한만(코드 상수, 닿으면 "기록을 쓸 수 없음", HB-24): fold는 여전히 통째다. (c) 둘 다. (d) 계약 25의 표본 수 정적 상한: 스트림 사건 줄은 장비가 정하므로 묶지 못한다 | (c). 상한 값과 근거는 계약 행이 정한다. 결과의 크기가 판정 줄 수에 비례한다는 것은 문서가 적는다(뷰는 가상화한다, PF-2) | b3 |
| OD-proto-19 | 한계 4와 8을 닫아 바뀌는 바이트의 판(S2-C 결정 57절의 7 (2)) | (a) `RECORD_VERSION` 1 그대로, 판 줄 그대로. 이름 붙은 예외로 ADR에 적는다. 읽는 쪽은 옛 철자도 읽는다. 바뀌는 사례의 기준은 `fixtures\s3\runs\`에 다시 내고 1·2단계 파일은 얼린 기준으로 남는다(S2-C 결정 52절 전례). (b) `RECORD_VERSION` 2: 모든 기준 기록의 머리가 바뀌어 1·2단계 기준을 모두 다시 낸다 | (a), ADR | b3, b4 |
| OD-proto-20 | 한계 4, 5, 8을 닫는 낱말 | (a) 한계 4: 포트를 잃은 이유의 닫힌 표에 "받은 메시지가 포트를 잃게 해 버린 쓴 요청"의 낱말 하나. (b) 한계 5: 빈 구독 글의 낱말 하나(글 없음). 빈 `text` 허용(4.1절의 "빈 문자열을 쓰지 않는다"와 어긋남)이나 JSON 글로 바꾸기(있는 사례의 바이트가 바뀜)는 권하지 않는다. (c) 한계 8: `RefusalStage`에 정적 검사의 갈래, stderr의 거부 줄은 단계 라벨 `[정적 검사]`. 그대로 두고 문서로만 닫는 길은 정직성 규칙 3을 남긴다 | (a), (b), (c). 철자는 계약 행 | b3 |
| OD-proto-21 | 벤치의 종료 코드 4: `지령됨(확인 불가)`도 4인가 | (a) 벤치 대상에서 `confirmed`가 아닌 끝 상태는 모두 4다("확인되지 않았거나", 설계 7장). (b) `unknown`과 `failed`만 4 | (a). 시뮬레이션 실행의 규칙(S1-C OD-34)은 그대로 | b3 |
| OD-proto-22 | 한계 9: 판정 줄 없는 노드의 오류 원인 줄 | (a) 새 줄 종류 하나(단계, 원인의 낱말, 값): 오류가 난 노드의 줄이 증거의 자리다. (b) 그 범위 `leave`의 선택 멤버: 노드가 아니라 범위에 붙는다 | (a) | b3, S3-N2 |
| OD-proto-23 | 같은 `out`에 여러 실행이 함께 쓸 때 입력 저장(RS-7) | (a) 임시 이름에 쓰고 원자적으로 이름을 바꾼다. 같은 이름의 파일이 이미 있으면 바이트를 견주어 같으면 받는다. 반쯤 쓴 파일이 이름으로 보이지 않는다. (b) `out`마다 잠금 파일: 남은 잠금의 처리가 생긴다. (c) 실행마다 입력 폴더: 겹치는 것을 한 번만 두는 규칙(AR-7)을 버린다 | (a). 지금 4절의 "쓰다 만 파일은 다음 저장에 `Exists`"는 그대로 참이다(이름에 보이지 않을 뿐) | b3 |
| OD-proto-24 | 무장·플래그·일시 정지 줄의 주인(`hbs_record.md` 10절은 "계약 33") | (a) 3단계 기록 계약(1.4절)이 쓰고 10절의 문장을 고친다. 뜻의 원천은 계약 32. (b) 계약 33이 쓴다: 제어 메시지와 기록 줄이 한 계약에 섞이고 동결 시점이 엇갈린다 | (a) | b3 |
| OD-proto-25 | 벤치 머리의 내용 | (a) 역할마다 드라이버 id, 능력마다 검증 수준(TYP-10은 능력별), 장비마다 신원 상태(`일치`, `선언 없음`, `확인할 수 없음`, `불일치`)와 받은 신원 값, 허가 id, job 확인 결과, 개발 중인 팩. 신원 값은 가릴 머리 필드에 넣지 않는다(기록은 그 PC 안의 것이다. 기준 fixture는 `EXAMPLE0001`만 쓴다, FX-2). (b) 역할마다 한 수준: 능력별 규칙을 잃는다 | (a) | b3, 계약 34 |
| OD-proto-26 | 엔진이 거부를 말할 때 사용자 글은 어디에 사나 | (a) 답이 종류와 자료(논리용)와 엔진이 쓴 한국어 글(보이기용)을 함께 싣는다. 글의 표는 `hbs_cli.md` 하나이고 뷰는 글을 가르지 않는다(ER-1). (b) 종류와 자료만, 뷰가 글을 짓는다: 같은 글이 두 표에 산다. (c) 글만: 모델이 글로 가른다 | (a) | a2, 계약 36 |
| OD-proto-27 | 콘솔 제어 처리기와 절전 알림을 무엇으로 시험하고 누가 맡나(16장 #33) | (a) 처리기는 OS 사건을 호스트의 함수 하나로 옮긴다. 시험은 그 함수에 사건을 넣는다(주입). 실제 계기(`Ctrl+C`, 콘솔 닫기, 로그오프, 절전)는 자동 시험이 만들 수 없어 "자동 시험으로 확인할 수 없음"으로 남긴다(TS-17, AGENTS 4절). 처리기 설치는 S3-N4e, 절전 알림 뒤의 무장 풀림은 S3-ON부터. (b) 콘솔 사건을 자식 프로세스 무리에 보내는 시험: 데스크톱 입력 합성과 경계가 흐리고 시험 프로세스 자신에게도 닿는다 | (a) | b2, S3-N4e |
| OD-proto-28 | 앱이 `hbs.exe`를 찾는 곳 | (a) `hbs_engine_client`는 경로를 받기만 한다. 조립이 `hbstudio.exe` 옆의 `hbs.exe`로 짓는다(설치 배치, `hbs_cli.md` 4절과 같은 방식). 없으면 `쓸 수 없음(이유)`. (b) 클라이언트가 찾는다: 찾는 규칙이 IO 크레이트에 숨는다 | (a). 조립과 설치 배치의 문장은 G 부분과 계약 49 | a3, 계약 36 |
| OD-proto-29 | 제어 프로토콜의 판과 대화록의 꼴 | (a) `hbs_wire::control`에 따로 판 상수 1을 두고 악수에서 맞춘다. 기록 머리의 `protocol`은 장비 프로토콜 그대로다. 대화록 판 줄 `hbs-transcript 1 control`, `> `는 클라이언트, `< `는 엔진, 가림은 이름 붙은 목록(도구 판, 실행 id, `started_utc`, 경로), 심장박동 줄은 없다. 붙잡는 시뮬레이터로 결정성. (b) 장비 프로토콜의 `PROTOCOL`을 같이 쓴다: 두 프로토콜이 따로 자랄 수 없다 | (a) | a2, a4 |
| OD-proto-30 | `stageEndCrates`에서 `hbs_cli`를 뺄 수 있나(도구 일 2) | `src\load_text.rs`의 단위 시험이 `PreflightKind::NotSupportedYet`(5단계 코드 명령, `hbs_plan`의 표지)을 이름으로 부른다. (a) 3단계 끝에도 `hbs_cli`를 목록에 두고 까닭을 적는다(남은 것이 그 한 사례인지 단계 끝 검토가 본다). (b) 그 사례를 철자(`not-supported-yet`)로만 견주게 고친다: S3-N6이 한다. 그 뒤 `hbs_cli`를 뺀다. (c) gate가 남의 크레이트 표지를 부르는 것을 따로 센다: 도구 변경 | (b). 3단계 끝에 `hbs_cli`에 표지가 없고, 5단계 코드 명령의 표지는 `hbs_plan`에만 남는다 | S3-N6, 주도 세션의 도구 일 |
| OD-proto-31 | 번호 없는 계약의 번호와 이 부분의 꾸러미 나눔(16장 #10, #39) | (a) 3단계 명령줄 51, 3단계 기록 계약 52(arch-3 포함), `hbs_link`는 계약 32 안, 줄 비교는 계약 13 넓힘(번호 없음). 꾸러미는 S3-C2a와 S3-C2b, 물결은 S3-N8t, S3-N4w, S3-N4r, S3-N4l, S3-N4c, S3-N4e, S3-N6. 설계 12장 3단계 표, req 4장 대응 표, 등록부 3.4를 한 변경에서 고친다. (b) 번호를 G 계약 계획과 한 번에 매긴다(2단계 OD-7 전례) | (b)의 방식으로 (a)의 나눔. 번호는 주도 세션이 두 계획을 맞춘 뒤 준다 | Step 0 |
| OD-proto-32 | `hbs_link`를 들이는 행 | (a) S3-C1(계약 32 행): 등록부가 `hbs_link`를 계약 32의 크레이트로 적고 설계 16장 S3-C1이 그렇게 제안한다. 이 부분은 문서만 쓰면 문서를 두 꾸러미가 쓴다. (b) S3-C2b 행 b1: 호스팅은 프로토콜의 일이고 옮길 받기가 이 부분의 것이다. 장비 포트 trait만 계약 32에서 받는다 | (b). (a)를 고르면 b1은 없고 1.3절은 S3-C1의 지시서로 간다 | b1, S3-C1 |
| OD-proto-33 | `hbs pack test`의 결과를 이 PC에 남기나 | 무장과 `--require`는 "현재 해시로 안전·EOF 벡터를 통과했는지"를 알아야 한다(HB-27, 설계 4장). (a) 팩 다이제스트별로 PC 단위 저장에 남긴다(저장의 표면은 PC 단위 저장 부분). (b) 무장할 때마다 적합성을 다시 돈다: 무장이 느리고 그 동안 실장비 연결이 열려 있다 | (a) | b2, PC 단위 저장 계약 |
| OD-proto-34 | 줄 비교의 뜻과 한도 | (a) 같음: 내용이 같고 비교가 이은 줄이며 줄 번호가 같다. 옮겨짐: 내용이 같고 이었지만 줄 번호가 다르다. 사라짐: 잇지 못했다(지웠거나 고쳤다). 견주는 단위는 줄바꿈과 BOM을 뺀 내용 바이트. 이음은 가장 긴 공통 부분열. 한도(코드 상수)를 넘으면 "비교 한도를 넘음"이고 어느 줄도 사라짐이 아니다. (b) 같음은 줄 번호와 상관없이 이은 줄, 옮겨짐은 차례를 벗어나 옮긴 덩어리: 사용자가 "결과의 줄 번호가 지금도 맞는지"를 알 수 없다 | (a). 뜻은 설계 6.10절의 낱말만 있어 ADR이 필요하지 않고 `glossary.md`에 한 줄을 더한다 | a1 |
| OD-proto-35 | `--arm <허가 id>`의 허가를 3단계에 어떻게 얻나(16장 #12) | (a) 3단계 제품에는 발급 길이 없다(대화상자는 4단계). S3-ON 뒤 `--arm`은 허가가 없으면 이름 붙은 거부다. 시험은 PC 단위 저장의 시험용 표면으로 시험 자리에 허가를 쓴다. 4단계의 발급은 제어 메시지(무장 대화상자에서 엔진으로)로 오고 [OD-proto-1] (a)에 따라 그때 묶음에 든다. (b) 3단계에 `hbs permit` 같은 명령을 더한다: 설계 7장의 명령 목록 밖이고 무장이 사람의 동작이라는 규칙(HB-14)의 화면 몫을 건너뛴다 | (a) | b2, PC 단위 저장 계약, S3-ON |
| OD-proto-36 | 목록 프로필의 절차 파일(결정 40절의 2)을 3단계 명령줄이 읽나 | (a) 읽지 않는 한계를 그대로 둔다. 2단계 문서가 한계로 적었고 소비자 요구가 없다. (b) 읽는다: 실행 입력 다이제스트의 `procedure` 줄이 여럿이 되어 계약 26의 줄 목록이 바뀐다 | (a) | 없음 |

## 8. 주도 세션에

- 열린 결정은 36개다. Step 0 전에 답이 필요한 것: 1, 2, 4, 5, 10, 31, 32(행의 범위가 그것에 선다).
- ADR이 필요한 것: 1, 2, 12, 19. 소유자에게 묻는 것은 12의 (b)를 고를 때뿐이다(AGENTS 3절의 면제).
- 설계와 문서의 고침(한 변경): 설계 12장 3단계 표와 19행(묶음 C의 범위), 7장 프로세스 모델(엔진 모드의 시뮬레이션 세션), 등록부 3.4(계약 33의 이름, 새 번호, `hbs_link`의 문서), 5절과 lead.md 11절의 C 행, req 4장 대응 표, `hbs_record.md` 10절의 "계약 33", `hbs_text.md` 7절의 "계약 27과 함께", `glossary.md`의 기록의 줄 낱말.
- 도구: `wire-keys.txt`(두 계약 꾸러미 병합 뒤), invoke 훑기(S3-N4l 병합 때), `stageEndCrates`([OD-proto-30]).
