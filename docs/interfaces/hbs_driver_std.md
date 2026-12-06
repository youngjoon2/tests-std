# hbs_driver_std — 기술 파일 실행 파일 (계약 35)

설계 4장·14장, ADR 0032 D·O·P, S3-C 판정 24.9·29. `hbs-driver-std.exe`는 `hbs_bench::descriptor`의 글을 장비 바이트로 실행하고 `hbs_adapter`의 제품 런타임으로 묶음 A·B·C를 받는다. 장비 통신은 `hbs_transport`만 한다. DLL 적재, 공개 듣기는 지원하지 않는다. HID와 SLCAN의 2부 계약은 7절에 있다.

## 1. 실행 경계

```text
hbs-driver-std.exe --descriptor <팩 안 상대 경로> --manifest <팩 안 상대 경로>
```

두 옵션은 한 번씩 필수이며 순서만 자유다. 다른 옵션, 빠진 값, 겹친 옵션은 오류다. 경로는 매니페스트의 경로 규칙과 같다: `/` 구분 상대 경로이며 팩 밖, 절대 경로, `..`, 빈 조각을 받지 않는다. 작업 폴더는 팩 폴더다. 설치 배치의 실행 파일을 `SafeOnEof`로 띄우는 것은 link 계약 32b의 몫이며 PATH를 찾지 않는다. 환경 변수, 별도 설정, 경로 대안은 없다.

manifest와 descriptor는 `hbs_files`의 용도별 한도로 읽고, descriptor가 manifest의 files와 선택 driver에 나열된 파일인지 확인한다. 다른 파일은 읽지 않는다. 매니페스트/기술 파일 읽기·해석 실패는 초기화 실패이며 stdout에 사람이 읽는 글을 쓰지 않는다. stdout은 RPC 줄만, 부가 원인은 stderr와 기존 오류 객체의 detail이다. 실제 연결은 안전 관문과 ON 이전에 제품 경로에서 꺼져 있다.

## 2. 소유와 타입

템플릿 문법·모델은 bench, 의미 타입 검사는 plan의 `validate_descriptor`, 팩과 벤더 선언은 catalog, 파일은 files, 런타임은 adapter, IO는 transport다. driver_std에 plan/rpc 의존 간선을 더하지 않는다. 초기화 거부도 adapter의 `reject_initialize`를 통해 rpc 봉투를 쓴다.

타입 검사는 호스트에 한 벌이다(판정 24.9). 검사된 계획과 매 호출의 가드를 지난 `CheckedCall`만 link가 직렬화한다. 드라이버는 받은 값을 선언한 템플릿에 정확히 맞추고 다시 보내지 않으며, 별도의 타입 레지스트리를 추정하지 않는다. 이름 붙은 한계: 실행 파일 자체는 호스트의 타입 검사를 독립 재실행하지 않는다. 호스트의 가드와 팩 신뢰 경계를 대신하는 실행 파일이 아니다.

## 3. 열기와 안전 요청

열기 전 주소/전송/설정/프레이밍 한도를 검사한다. serial의 모든 설정은 선언한 상수 또는 검사를 마친 settings에서 온다. transport는 DTR·RTS를 명시한 수준으로 설정하며 그 효과를 지우지 않는다. 열기는 기술 파일의 identify 질의만 보낸다. `identify = "none"`이면 질의 바이트가 없다. 암묵적인 초기화, 출력 켜기, safe, kick, OPC, 오류 비우기를 열기 때 보내지 않는다. 신원 결과/부재/해석 실패를 만드는 engine 계약의 규칙을 따른다.

C3b f의 손 세션이 고정한 식별자: 열린 장비는 접속점 안에서 `d1`부터 증가하며, 끝점은 implements 배열 차례의 `ep1`부터다. 채널 선언이 없는 타입의 채널 id는 끝점 id와 같다. 정격은 기술 파일이 선언하지 않으므로 빈 목록이며 타입 쌍둥이의 가짜 정격을 장비 정격으로 옮기지 않는다. 직렬 상수는 serial을 열 때만 적용하고 TCP·적합성 터널은 직렬 제어선 관측을 보고하지 않는다.

안전 요청의 동작은 타입과 역할이 정한다. 고정 안전 상태의 verb 또는 선택한 안전 위치의 verb에 해당하는 **`[verb.<동작>].send`**를 실행한다. relay의 open 안전 위치는 verb.open, closed 위치는 verb.close다. 기술 파일의 `[safe]`는 바이트를 선택하지 않는다. optional이며 있으면 타입의 안전 동작 중 한 send와 TOML 해석 뒤 UTF-8 바이트로 같아야 한다. target 키를 더하지 않는다. 없는 안전 동작과 불일치 safe는 호스트 복호 진단이다(`hbs_bench.md` 32.4, 판정 29).

따라서 s2 relay8은 기존 바이트 그대로 두 안전 위치에 유효하고 설계 14장의 안전 관련 수정 후보는 없다. safe_plan의 저장/원자 교체/누락/빈 계획, delay·grace·EOF 기한, stderr, 취소와 중복 방지는 adapter 계약을 따른다. 안전 지령 완료를 물리적 안전 상태 확인으로 기록하지 않는다.

판정 32의 안전화 회차도 adapter 계약 3.1절을 따른다. 같은 접속점의 연속 device.safe와 사다리의 둘째 요청은 첫 요청의 공통 시작 시각을 쓴다. 회차 없는 EOF는 새 기준이고 열린 회차의 EOF는 같은 기준이다. device.safe 이외의 장비 요청이나 연결 끝은 회차를 닫되 kick/cancel/credit은 닫지 않는다. 드라이버가 항목마다 별도 상대 지연을 더하지 않는다. 기준은 `fixtures/s3/adapter/safety-round.cases`다.

## 4. 교환과 실패

`hbs_bench.md` 32절이 키·자리표시·프레이밍·체크섬·sim의 유일한 문법이다. 절대 호출 기한과 선언한 reply_timeout 중 더 이른 것을 사용한다. 보조 OPC/오류 확인, 간격 기다림, 읽기의 부분 진행이 기한을 늘리지 않는다. 호출마다 장비 IO 하나만 진행하고 안전/취소의 독립 제어 길을 adapter에 제공한다.

C3b e의 바이너리 enum 보완도 32절을 따른다. 응답의 `hex(폭)` enum은 map이 지정한 원시 바이트 낱말만 받아 선언 enum으로 옮긴다. 숫자 값이나 enum 순서로 뜻을 만들지 않는다. sim의 명시한 capture와 reply_cases는 호스트 쪽 적합성 상대의 선언이며 driver_std가 실행하지 않는다. 네 템플릿과 표준 손 바이트 표의 계약은 `conformance.md` 4~6절이다.

- 값의 타입/단위/폭/정확 표현/문자·길이 검사에 실패하면 보내기 전에 `rejected` 또는 `out_of_range`다. 값을 깎지 않는다.
- 응답 없는 동작은 선언한 쓰기가 끝나면 지령 사실만 반환한다. 응답/OPC를 선언했으면 그것까지 받아야 호출이 끝난다.
- 바이트를 보낸 뒤 답이 기한 안에 없으면 `outcome_unknown`이다. 쓰기 일부 진행, 닫힘과 IO 오류도 전송 진행에 따라 보낸 사실을 보존한다. 재송신하지 않는다. 주 동작을 다 쓴 뒤 `*OPC?` 단계(쓰기 전의 취소·기한·간격 대기, 0바이트 쓰기 오류, 답 없음)가 실패해도 `not_sent`나 `rejected`가 아니라 `outcome_unknown`이고 세부는 `main action sent; OPC confirmation failed: <까닭>`이다(FR-FNB-1, 판정 96. 시험 `runtime::an_opc_step_that_fails_after_the_main_write_keeps_the_sent_action_unknown`).
- 템플릿/길이/CRC/주소에 맞지 않는 응답은 해당 호출의 타입 있는 실패와 받은 바이트 전체다. adapter의 received_hex detail 규칙을 따른다. 응답을 버리거나 0/빈 값/성공으로 바꾸지 않는다.
- 명시한 장비 거부(예: Modbus 예외)는 `Outcome::Rejected`다. 요청을 건드리기 전 거절인 오류 종류 Rejected와 구별한다.
- kick/health는 없으면 제공 안 됨이며 임의 바이트/정상 상태를 만들지 않는다. 상태 변화는 원문과 출처를 유지한다.
- 줄 스트림은 선언한 start/stop/reply로만 처리한다. credit와 mark는 adapter의 규칙이고 늦거나 잘못된 줄을 다른 호출의 응답으로 바꾸지 않는다.

적합성 터널의 드라이버 쪽 끝도 이 실행 파일이 가진다. 이곳만 wire와 transport에 모두 닿으므로 받은 터널 바이트를 메모리 채널로, 쓴 바이트를 터널 알림으로 옮긴다. transport/adapter에 상호 의존을 더하지 않는다. 터널 주소는 물리 TransportAddress가 아니며 이 경계에서 명시적으로 분리한다.

### 4.1 레지스터 값과 Modbus TCP (FX-FMT, 판정 99의 GEN-R-13)

문법과 진단은 `hbs_bench.md` 32.3.1(`reg`)과 32.5.1(`modbus_tcp`)이다. 이 실행 파일이 하는 일은 바이트 변환과 프레이밍이고, 장비 통신은 기존 `hbs_transport`의 TCP 채널 그대로다.

- `reg` 자리는 32.3.1의 정확한 규칙으로만 쓰고 읽는다. 배율의 정수배가 아닌 값, 형의 범위 밖 값, 다른 차원의 값은 보내기 전에 `rejected`다. 손으로 지은 `Register`도 폭과 차례가 맞지 않으면 쓰지 않는다. 받은 바이트의 폭이 다르면 원문과 함께 실패다.
- 배율 없는 `reg`(정수 레지스터, 32.3.1.1, FX-CONF)는 int 값만 같은 배치로 쓰고 읽는다: 형의 범위 밖 정수는 보내기 전에 `rejected`, `s`형의 답은 2의 보수다. 양·bytes 값은 받지 않고, 차례가 폭과 맞지 않는 손 `RegisterLayout`은 쓰지 않는다. 시험은 `codecs::registers`의 `integer_registers_spell_and_read_exactly_the_hand_bytes_and_refuse_the_rest`(손 기준 `fixtures/s9/register/integers.cases`)와 `an_integer_register_sits_at_its_fixed_width_in_a_whole_binary_template_only`다.
- Modbus TCP의 요청 바이트는 장비마다 하나인 IO 소유자가 쓰기 직전에 트랜잭션 번호를 매긴 것이다. 번호는 장비에 닿았을 수 있는 쓰기만 쓴다(`not_sent`로 끝난 요청은 쓰지 않는다). 답은 머리의 길이로 끝을 정하고 머리 전체와 기능 코드를 요청과 견준다. 예외 응답은 `Outcome::Rejected`이고 로그는 `Modbus TCP exception <코드>`와 받은 원문이며 응답 대응은 그대로다.
- 트랜잭션 번호가 다른 답, 길이 필드가 2~254 밖인 답은 `outcome_unknown`이고 받은 바이트(길이 필드가 밖이면 머리 6바이트)를 남기며 응답 대응을 잃은 것으로 둔다(5절). 그 뒤 정상 교환은 장비에 쓰지 않고 거부한다. 안전 지령은 계속 쓰고 그 답으로 확인하지 않는다.
- 시험: `src/main.rs`의 codecs가 `fixtures/s9/register/values.cases`와 `mbap.cases`의 손 바이트와 견주고, `worker::numbering_tests`가 쓰지 못한 요청이 번호를 쓰지 않음을 본다. `runtime::modbus_tcp`는 실제 실행 파일을 127.0.0.1 루프백 시험 상대에 붙인다. `session.lines`로는 열기의 번호 붙은 신원 질의(`sent`)와 여섯 요청 바이트, 레지스터 값, 다른 트랜잭션 답의 거부와 그 뒤의 거부를 보고, `replies.lines`로는 템플릿보다 짧은 예외 응답(`rejected`와 로그, 대응 유지)과 길이 필드 0·1·255의 거부를 본다. 실제 장비나 바깥 네트워크는 열지 않으며 Modbus TCP 장비와의 동작은 실장비 미검증이다.

## 5. N5c 실행 경계

실행 파일은 argv와 나열된 팩 바이트를 읽어 정확한 pack digest를 만들고, 설치 폴더의 제품 팩 표가 정한 타입과 그 팩이 선언한 타입을 읽는다. 설치 제품 팩은 자체 hash 검사도 통과해야 한다. 사용자 자리·환경 변수·다른 경로는 찾지 않는다. 선언 적재 실패는 첫 initialize에 `rejected`(code 2)와 실제 원인을 답하고 종료 2다. 이 실패를 기다리고 쓰는 기한은 코드 상수 5초다. 입력 EOF·잘못된 첫 메시지·쓰기 실패·기한 실패는 stderr 원인과 종료 74다. 적재 성공 뒤 초기화의 protocol/hash 비교와 모든 메시지 처리는 제품 adapter가 한다. 틀린 hash에는 성공 초기화를 내지 않으며 이후 open도 초기화 전 오류다.

장비마다 IO 소유 스레드 하나와 8개 한도의 전달 큐를 둔다. 응답 대기는 절대 기한을 유지한 10 ms 이하 조각으로 읽으며 중간에 취소와 선언한 kick을 처리한다. 유휴 스트림이 없으면 큐 사건을 기다린다. 불완전 응답·취소·기한 뒤에는 응답 대응을 잃은 것으로 남겨 정상 교환을 거부하고 close를 요구한다. 안전 지령은 계속 시도하되 대응을 잃은 답으로 OPC나 안전 응답을 확인하지 않는다. 완성된 답의 값 해석 실패는 원문 오류이고 다음 정상 교환을 막지 않는다. 남은 바이트·늦은 바이트·잘못된 스트림 줄을 다음 호출의 답으로 사용하지 않는다.

판정 34: RTU 주소는 벤치의 device.open.unit 하나이며 target.unit과 누락·범위 밖 주소를 열기 전에 거부한다. 판정 35: health는 필수 map만 건강을 정하며 healthy 결과가 하나 이상 있어야 한다. 없는 map·통과 가능한 답 없음·중복 원시 글은 복호 진단이다. map에 없는 답·읽기 실패·기한은 unknown이며 모든 결과 detail에 received_hex와 실패 이유를 남긴다. 템플릿의 실제 장비 건강 뜻을 추가하지 않았다. 새 health 시험 장치는 Invented 표시가 있는 독립 손 fixture다.

## 6. 시험 표와 가정 금지

| 사례 | 관찰 | 주인 |
|---|---|---|
| argv 누락의 손 initialize 줄 | 정확한 rejected 본문·id와 종료 2, stderr의 실제 원인 | N5c 감독기 시험 |
| 입력 EOF/다른 첫 메시지 | 성공 응답 없음, 원인과 종료 74 | 이 행의 감독기 시험 |
| relay8의 안전 위치 open/closed | 각각 verb.open/verb.close 바이트. safe 표를 고정 실행하는 변이를 잡음 | N5c |
| ASCII·SCPI·hex 세 checksum·RTU | 독립 손 바이트와 프레이밍 일치, 잘못된 CRC/주소/길이는 원문 실패 | N5c, C3b e |
| `reg` 값·Modbus TCP(4.1절) | 손 바이트와 일치, 표현 못 하는 값은 보내기 전 거부, 다른 트랜잭션 답은 원문 실패와 대응 상실 | FX-FMT |
| 정수 레지스터(4.1절) | 손 바이트와 일치, 범위 밖 정수와 다른 폭의 답은 거부 | FX-CONF |
| 응답 불일치·짧은 응답·기한·부분 쓰기 | 원문·진행 보존, 재송신 없음 | N5c |
| 열기·신원 없음·신원 질의 | 식별 질의 및 명시적인 정상 열기 순서, control_lines 선언 보존 | N5c |
| 여러 채널·스트림·kick·health·safe_only | 채널/상태 분리, credit, 별도 제어, 저장 안전 계획 실행 | N5b/N5c |
| 터널과 루프백 | 같은 템플릿/장치 구현 사용, 실제 COM/HID/DLL 없음 | N5c/N6c |

N5c의 시험 TCP는 그 지시가 허용한 127.0.0.1뿐이다. 적합성 통과는 실장비 검증이 아니다. 제품에 실리는 기술 파일은 `템플릿(미검증)`, 능력별 검증 수준의 최대는 이 단계의 `자기 시뮬레이션과 일치`다. 실제 제어선·시리얼 타이밍·장비 동작은 소유자 확인 필요다. 제어선과 kick·health가 프로세스를 지난 범위는 [묶음 C 동결 기록](hbs_wire.md#142-묶음-c의-동결-계약-33-acc-313-3단계-끝)에 있다. desk3의 미선언 settings 문제는 bench 32.7절의 설계 후보로 남는다.

손 대화의 바이트는 `tests/startup/data/startup.lines`다. `hbs-driver-startup 1` 뒤 네 줄은 차례로 정상 initialize 요청, 오류 답, 요청 id 없는 알림, 잘못된 첫 요청이다. UTF-8/LF이며 시험이 판·줄 수·정확한 응답과 끝을 본다. 봉투 키 순서는 RPC의 순서(error, id, jsonrpc), 본문 순서는 wire 표의 순서다. 제품 코덱이 만든 파일을 기대값으로 쓰지 않았다.

판정 36의 한계: identify·health·kick의 channel 자리는 복호 진단이다. 워치독이나 건강을 채널마다만 다루는 장비는 3단계 기술 파일로 적지 못한다. 채널별 호출·집계를 만들지 않으며 해당 그룹이 없는 장비의 무장 규칙을 따른다. 4단계 실장비에서 다시 볼 항목이다.


기술 파일의 장비당 채널 수는 `hbs_bench::descriptor::MAX_CHANNELS`(1,024개) 이하이며 끝 제외 경계 `first + count`가 u32 안이어야 한다(`MAX - 1, 1`은 채널 하나, `MAX, 1`은 넘침 진단). 수백 채널 장비를 지원하면서 열기 답의 채널 이름을 256 KiB RPC 줄 안에 담기 위한 한도다. 복호 시 넘침을 진단하고, 드라이버도 같은 검사로 열린 범위만 열거한다.

### 탐침의 수신 바이트 (판정 44)

식별 질의를 실제로 읽으면 프레이밍이 소비한 종결 바이트를 포함해 device.open 답의 received에 읽은 원문을 순서대로 싣는다. 식별 객체는 해석 결과로 따로 보낸다. 읽지 않은 열기는 received를 생략하고 시뮬레이터도 이 멤버를 쓰지 않는다.

안전 동작의 주 바이트를 모두 썼으면 뒤따르는 응답 불일치·기한·OPC 실패에도 commanded는 true이며 상세를 reason에 보존한다. 주 동작 전에 실패한 error_drain과 부분 쓰기는 미지령이다. EOF 종료의 지령 여부도 같은 관찰로 정한다.

안전 동작의 기한에서 IO 소유자가 아직 주 전송을 시작하지 않았으면 그 전송을 철회한다. 이미 채널 쓰기에 들어갔으면 그 쓰기의 결과로 commanded를 정한다. 터널의 사후 관찰·출력 실패, 장비 응답 또는 `*OPC?`의 실패는 주 전송 사실과 함께 남긴다.

## 7. HID와 SLCAN 기술 파일

HID 프레이밍은 보고서 ID, 입력 크기, 출력 크기를 기술 파일에 명시한다. 크기는 ID를 포함한다. 송신과 고정 길이 응답의 본문은 16진 바이트 문법을 사용한다. HID 보고서는 한 번에 전송하며 응답의 ID와 크기를 바이트 템플릿 대조 전에 확인한다. 장비의 안전 동사와 확인 질의는 팩에 선언한 템플릿과 타입에서 온다.

SLCAN 데이터 프레임은 `t`의 11비트 식별자(16진 3자리)와 `T`의 29비트 식별자(8자리)를 구별한다. 이어서 DLC 한 자리(0~8), 그만큼의 바이트 쌍, CR을 쓴다. 짧은 텍스트, 범위를 넘는 식별자·DLC, 길이 불일치, 잘못된 16진 문자를 거절한다. 고전 CAN 원격 요청(r/R)은 DLC와 빈 페이로드를 검사한 뒤 원문과 함께 건수를 남긴다. CAN FD와 타임스탬프 확장은 지원하지 않는다. 장비의 거절 BEL과 형식별 송신 확인 z/ Z + CR을 구별한다. 채널을 내리는 요청은 C + CR이다. 응답만으로 상태가 측정되었다고 기록하지 않는다. 확인 읽기를 선언하지 않은 실제 어댑터에는 안전 확인값이 없다. [LAWICEL CANUSB 설명서 2장](https://www.canusb.com/files/canusb_manual.pdf) · [손 벡터](../../fixtures/s4/transport/slcan.cases)

템플릿의 적합성 판정은 실린 기술 파일과 별도로 해석한 바이트 상대의 실제 교환으로 낸다. 검증 표시는 능력별이다. 템플릿 자체의 팩 상태는 `템플릿(미검증)`이다. 장비 목록과 실제 연결이 없는 동안 실장비 검증 수준을 올리지 않는다.

HID의 `[transport]`에는 `kind = "hid"`와 방향별 `input_id`, `output_id`(0~255), `input_bytes`, `output_bytes`(ID 포함 1~65,535)가 있다. 기술 파일 상수와 선언된 설정에서 같은 키를 두 번 공급하면 열기를 거절한다. TCP와 시리얼에 HID 키를 쓸 수 없다. 템플릿의 16진 본문과 별도로 실제 보고서의 첫 바이트를 전송 층이 다룬다.


### 7.1 SLCAN의 명시적 표기와 수신 전용 구독

기술 파일의 프레이밍 단어는 `slcan`이고 줄 끝은 CR 한 바이트다. `slcan_standard_id`는 `t`와 세 자리 0~7FF, `slcan_extended_id`는 `T`와 여덟 자리 0~1FFFFFFF다. 기본 `send`는 0~7FF를 표준, 800~1FFFFFFF를 확장으로 보낸다. 작은 ID도 확장으로 보낼 때는 `send_extended`를 쓴다. 기본 `frame`과 `log`는 ID 크기에 관계없이 표준과 확장의 전체 값을 받는다. 확장 형식만 구독할 때는 `extended_frame`이나 `extended_log`를 쓴다. 두 구독을 열면 같은 확장 프레임이 두 곳에서 관찰될 수 있다. `slcan_data`는 0~8바이트의 길이와 데이터 쌍을 함께 낸다. 수신 필드에서 `slcan_dlc`는 한 자리 길이이고 `slcan_octets`는 데이터 쌍이다. 프레임 전체에서 길이가 일치해야 한다. 형식은 명시한 인자/필드에만 결합한다. 기한 전에 독립 BEL이 오면 거절 응답이다. 미완성 프레임 중간의 BEL은 원문을 보존하는 통신 오류다.

송신 확인은 기술 파일이 선언한다. LAWICEL CANUSB는 표준과 확장 프레임에 각각 소문자 z와 대문자 Z를 응답한다. ACCES CAN232+FD의 고전 CAN 템플릿은 일반 CR 응답과 소문자 f의 확장 상태 조회를 사용한다. 이 조회는 열림·닫힘을 별도 필드로 읽을 수 있다. C 쓰기, 일반 확인 응답, 오류 플래그만으로 닫힘을 확인할 수 없다. 예제는 명목 속도 6, 고전 CAN, 시각 표시 꺼짐, 자동 시작 꺼짐인 상태 응답만 해석한다. 다른 응답은 원문과 함께 남긴다. 템플릿은 특정 소유자 장비를 전제하지 않는다. [ACCES CAN 인터페이스 프로토콜 1.1](https://aiofiles.blob.core.windows.net/files/MANUALS/CAN232FD_Reference.html)

자발적으로 올라오는 프레임은 `[stream.<이름>] passive = true`와 `reply`로 선언한다. 이 선언에 start/stop을 함께 쓸 수 없다. 구독과 종료는 장비에 0바이트를 쓴다. 장비의 채널 열기·재초기화는 구독의 효과가 아니다. `[sim.samples]`의 같은 이름에 줄 끝을 제외한 손작성 메시지 본문을 둔다. 적합성 상대는 구독이 성립한 뒤 이 본문을 입력하고 선언된 필드, credit과 barrier를 검사한다. 장비에 조회 바이트를 지어내지 않는다. 동작 명령이 있는 구독은 기존 start/stop 계약을 따른다. [손 대조값](../../fixtures/s4/transport/slcan-session.cases)

정상 열기는 식별 성공 뒤 기술 파일의 `[open] query/reply`를 실행하고 각 교환에서 보낸 바이트와 받은 바이트를 순서대로 보존한다. SLCAN의 열기 선언은 `open_effects`의 `bytes`와 `bus_on`을 함께 요구한다. ACCES 예제의 정상 열기는 `O CR`과 `CR`, 안전 상태는 `C CR` 뒤 독립 `f CR` 되읽기다. `O`는 이미 열린 채널에서 재초기화를 일으킬 수 있다. 탐침과 안전 전용 재열기는 식별만 수행한다. 정상 열기의 답을 확인할 수 없으면 수신 원문과 버스 상태 미확인을 오류로 보이고 열기 실패로 끝낸다. 그 시점에는 저장된 안전 계획이 없다. 메모리 상대는 자동 시작이 꺼진 닫힘에서 출발하고 정상 열기의 요청을 받아 열림으로 바꾼다. 타입 쌍둥이는 정상 열기 직후의 상태를 돌려준다. [ACCES CAN 인터페이스 프로토콜 1.1](https://aiofiles.blob.core.windows.net/files/MANUALS/CAN232FD_Reference.html)

명령 또는 안전 쓰기의 응답 대기 중에 도착한 유효한 버스 프레임은 일치하는 구독마다 전달한다. 수신자가 없는 프레임은 원문과 누적 건수를 남긴다. 단독 BEL은 명령 거부이며, 미완성 바이트와 섞인 BEL 또는 유휴 상태의 BEL은 원문을 남기고 일반 교환을 중단한다.

HID·RTU 등 이진 프레이밍은 자발적 스트림 표본을 제공하지 않는다. 기술 파일의 스트림 선언을 해석할 때 원인과 함께 거부한다. HID의 방향별 단발 요청·응답은 별도로 지원한다. HID·시리얼 Win32 장비 동작은 실장비 미검증이다.

## 꾸러미 FU3-ENG: 팩 읽기의 글

매니페스트를 읽지 못한 글은 사람이 읽는 글이다(handover 3.4 「FU-LIM 요청 1」). 앞에는 `manifest read: {e:?}`라 넘은 한도에서 `Limit { .. }`의 `Debug` 꼴이었고, 그 stderr는 세션이 일찍 끝나면 고장의 `detail`로 기록에 들었다(기록의 판 있는 필드는 아니다).

- 넘은 한도: `manifest read: <경로> · Unavailable (input limit): size <n> bytes, limit <m> bytes`(`InputError::message_in`, `InputLimitExceeded::message_in`의 영어). 그 밖의 읽기 실패: `manifest read: <경로> · OS message: <운영체제 원문>`(`hbs_files`의 `InputError::message_in` 영어. 그 표지 `OS message`는 화면 쪽 시험이 글자 그대로 견주어 꾸러미 UXR-L1 뒤에도 그대로다).
- 같은 자리의 다른 글도 `Debug` 꼴이 아니다: TOML이 아닌 매니페스트·타입·기술 파일은 `TomlError::message_in`, 디코더의 발견은 발견마다 `<종류> <시작>..<끝>: <메시지>`(`; `로 이음. 예: `key-unknown 0..11: EXAMPLE_KEY: Unknown key at this location.`), 나열한 파일의 문제는 파일마다 `<파일>: <까닭>`(`missing`, 운영체제 원문, `a link, not followed`, `not UTF-8 after byte <n>`, `TOML syntax <시작>..<끝> · Parser raw text: <해석기 원문>`. 꾸러미 UXR-L1 앞에는 `parser message:`)이다. 발견의 종류 철자와 바이트 자리, 파서의 자리는 남는다(FU3-ENG F5: 앞의 수정 전 글은 메시지만 남겼다). 타입 선언의 레지스트리 문제(`type declarations: …`)는 그대로다.
- 드라이버는 언어를 고르지 않으므로 글은 영어다. 그 글은 `initialize` 거부의 `detail`과 stderr다(꾸러미 UXR-L1 뒤 안에서는 짝으로 짓고 영어 글을 내보낸다. 끝의 「UXR-L1」).
- 시험: `src/load.rs`의 `a_manifest_the_driver_cannot_read_is_said_in_words`(1 MiB를 넘는 매니페스트와 파일이 아닌 매니페스트), `listed_files_and_syntax_faults_are_said_in_words`(나열한 파일, TOML이 아닌 파일의 자리), `a_manifest_finding_keeps_its_kind_and_its_range`(발견의 종류와 자리, 손으로 센 바이트).
- **뒤에 바뀜(꾸러미 FU3-FIX-C, 독립 리뷰 C-F23).** `listed_files_and_syntax_faults_are_said_in_words`의 값은 모두 손으로 만든다(TS-5). 앞에는 TOML이 아닌 파일의 자리와 파서 원문을 `hbs_files::parse_toml`의 출력에서 가져와 기대 글도 그 출력으로 지었다. 그래서 파서가 빈 원문을 내도 통과했고, 자리 없이 답하면 대상 코드와 상관없는 곳에서 멈췄다.
  - 이제 손으로 만든 `TomlError::Syntax`(자리 없음, `EXAMPLE parser message`)와 `TomlError::InvalidUtf8`로 `not_toml`의 글을 본다. TOML이 아닌 나열 파일의 글은 `syntax`(`<파일>: TOML syntax[ <시작>..<끝>] · Parser raw text: <원문>`, 자리는 파서가 준 때만. 꾸러미 UXR-L1 앞에는 `parser message:`)가 짓고, 그 글을 손 자리 `3..5`로 본다. `unlisted`가 자리 없는 `PartProblem::NotToml`을 그 꼴로 잇는지도 본다.
  - 자리 있는 `PartProblem::NotToml`은 이 크레이트에서 손으로 만들 수 없다. 그 자리의 타입 `hbs_text::ByteRange`가 이 크레이트의 의존성에 없다(`Cargo.toml`은 이 꾸러미의 범위 밖이다). 그래서 `unlisted`가 그 자리를 `syntax`에 넘기는 한 줄은 시험이 직접 보지 않는다.

## 꾸러미 LOAD-9: 사례 한도가 짧은 프로세스 시험 (판정 J191, J193)

`tests/runtime`의 `five_shipped_packs_initialize_with_exact_bytes_and_reject_wrong_digest`는 제품 팩 다섯(`ascii_relay`, `hex_relay`, `modbus_relay`, `scpi_supply`, 데모)을 한 감독된 사례(한도 `LIMITS`의 30 s) 안에서 잇달아 돌렸다. 팩마다 드라이버 실행 파일과 팩을 새 자리에 복사하고 드라이버를 두 번 띄운다. 쉬는 PC에서 약 3.6~5.4 s였고, 다른 worktree의 빌드·시험과 겹친 main의 전체 gate에서 `the case limit passed before the worker exited`로 떨어졌다(J191). 원인은 코드가 아니라 한 사례에 묶인 일의 양이다: 사례의 시간은 다섯 팩의 합이고, 부하는 그 합을 한꺼번에 늘린다.

- **고침.** 한 사례에서 여러 팩 사본(또는 한 사본의 여러 드라이버 세션)을 잇달아 쓰던 시험을 사본이나 세션마다 한 사례로 나눴다. 보는 것과 손 바이트, 사례 한도(30 s, 45 s), 제품의 기한과 상수, 시험 환경은 그대로다. 혼자 돌리기(`supervise_alone`)는 쓰지 않았다: 걸린 것은 사례 안의 일의 합이지 제품 기한이 아니다.
  - `runtime::shipped::<팩>_initializes_with_exact_bytes_and_rejects_a_wrong_digest`(다섯, `tests/runtime/shipped.rs`).
  - `runtime::relay_eof::{ascii_relay,hex_relay}_eof_finishes_all_eight_channels_with_the_observer_paused_until_exit`: 손 파일 `relay-eof.cases`의 가족이 정확히 그 둘임을 사례마다 본다(가족이 늘거나 줄면 떨어진다).
  - `runtime::modbus_tcp::{an_exception_reply_ends_by_its_mbap_length_and_is_a_refusal, an_mbap_length_of_1_loses_the_reply_and_the_association, an_mbap_length_of_255_loses_the_reply_and_the_association}`: 손 파일 `replies.lines`의 세션이 정확히 그 셋임을 사례마다 본다.
  - `runtime::{a_mismatched_reply_preserves_failure_and_is_never_resent, an_absent_reply_preserves_failure_and_is_never_resent}`.
  - `runtime::{scpi_requires_opc_after_the_action_and_the_safe_verb, hex_replies_validate_checksum_and_whole_length}`.
  - `runtime::slcan::{a_safe_only_open_skips_bus_on, a_bel_refusing_the_normal_open_preserves_the_controller_byte, an_unconfirmed_bus_state_after_the_normal_open_keeps_the_controller_bytes}`.
  - 같은 꼴의 디버거 드라이버 시험도 나눴다. 옛 이름의 설명서 자리(`hbs_driver_t32.md`, `safety-gate.md`, `hbs_driver_gdb.md`)는 이 꾸러미의 범위 밖이다.
    - `hbs_driver_t32`의 `tests/native`: `dll_admission_fails_before_any_target_operation`가 DLL 결함 넷(`a_dll_of_another_digest_…`, `a_relative_dll_path_…`, `a_dll_without_the_exports_…`, `a_dll_of_another_machine_…` `fails_admission_before_any_target_operation`)으로, `selected_dll_errors_preserve_the_status_and_no_operation_is_retried`가 호출 넷(`an_attach_error_…`, `a_state_error_…`, `a_read_memory_error_…`, `a_halt_error_…` `preserves_the_status_and_is_not_retried`)으로, `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof`가 세션 셋(`…_after_idle_operations`, `the_native_driver_issues_the_saved_halt_once_on_eof_while_it_waits_for_a_halt`, `…_after_refused_operations`)으로, `native_symbols_and_halted_pc_use_the_selected_elf_and_named_register`가 ELF 셋(그 이름, `a_little_endian_elf_against_a_big_endian_target_reads_no_symbol`, `an_elf_of_another_machine_reads_no_symbol`)으로.
    - `hbs_driver_t32`의 `tests/template`: `the_completed_template_opens_and_the_shipped_one_loads_no_library`가 셋(`the_completed_template_opens_with_its_digest`, `the_shipped_template_loads_no_library`, `the_driver_under_a_name_the_template_does_not_list_is_refused`)으로.
    - `hbs_driver_gdb`의 `tests/native`: `refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes`가 결함 넷(`a_refused_rsp_read_…`, `a_lost_rsp_read_…`, `a_cancelled_rsp_wait_…`, `a_disconnected_rsp_read_…` `preserves_its_outcome_and_bytes`)으로, `native_symbols_and_halted_pc_use_the_selected_elf_layout_and_negotiated_stop`가 ELF 셋(그 이름과 위의 두 이름)으로.
- **고른 기준.** 한 사례에서 팩 사본을 여럿 쓰는 시험은 모두 나눴다. 사본 하나에서 세션 여럿을 도는 시험은 옛 코드가 부하 아래에서 한도의 45 %를 넘은 것만 나눴다. 그대로 둔 것 가운데 가장 가까운 것은 `hbs_driver_gdb`의 `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof`(45 s 가운데 가장 길게 19.9 s)다.
- **한도가 묶는 것.** 사례 한도는 이제 팩 사본 하나(드라이버 실행 한두 번)가 고장 났을 때를 묶는다.
- **그대로 둔 것.** 사본 하나에 세션 하나인 시험. 부하 아래 그 시험들의 가장 긴 사례는 다른 시험과 같은 때에 함께 늘었다(PC 전체가 멈춘 구간). 사례를 나눠서 줄일 일이 없다.
- **같은 꼴이 아닌 실패(고치지 않음).** 부하 아래에서 드물게 팩의 응답 기한(`reply_timeout`, 200~250 ms) 안에 시험이 터널 입력을 넣지 못해 `absolute exchange deadline`으로 떨어진 사례가 옛 코드와 새 코드에 하나씩 있었다(`scpi_…`, `slcan`의 BEL 사례, `actual_loopback_…`). 사례 한도가 아니라 팩의 기한이고, 시험이 기다리는 창이 그 사례의 뜻과 얽혀 있어 이 꾸러미에서 바꾸지 않았다.
- **근거.** 시간은 감독기가 잰 사례의 시간이다(일시 계측, 커밋하지 않음). 부하는 공용 PC의 규칙대로 걸었다: 부하 스크립트, burner 8개, 시험 프로세스 트리를 모두 Idle로, 한 번 9분.
  - 쉬는 때(다른 worktree의 gate가 돌던 때 한 번): 옛 `five_shipped_…` 5.4 s.
  - 부하 아래 같은 때 옛 실행 파일과 새 실행 파일을 함께(두 번): 옛 `five_shipped_…`는 사례 한도로 8/31, 4/16 실패(평균 27.1 s, 25.8 s). 새 다섯은 0/245, 0/125(평균 6.0~6.8 s, 가장 길게 12.5 s). 나눈 다른 시험의 옛 평균 9~19 s가 새 사례마다 4~7 s가 되었고, 새 쪽 실패는 사례 한도로 떨어진 것이 없다.
  - 기제: 사례의 시간은 사본과 드라이버 실행의 수에 비례한다(드라이버 실행 파일의 복사와 첫 실행). 쉬는 PC에서 다섯 팩이 3.6~5.4 s인데 부하에서 25~30 s였고, 새 사례 하나는 그 약 5분의 1이다.

## 꾸러미 LOAD-10: 팩 응답 기한 안의 시험 입력 (판정 J196)

부하 아래에서 드물게(옛 코드와 새 코드에서 25회에 한 번꼴, 꾸러미 LOAD-9의 「같은 꼴이 아닌 실패」) 시험이 팩의 응답 기한(`reply_timeout`, 템플릿과 데모의 200 ms·250 ms) 안에 장비의 바이트를 넣지 못해 교환이 `absolute exchange deadline`으로 끝났다. 드라이버의 교환 기한은 `min(호출 기한, 지금 + reply_timeout)`이다. 터널 사례에서는 시험이 `tunnel.write` 줄을 읽고 `tunnel.read` 줄을 쓰는 일, 루프백 사례에서는 시험 프로세스 안의 상대가 답을 쓰는 일이 그 200~250 ms 안에 있었다. Idle 우선순위의 시험 프로세스 트리는 부하 아래에서 그만큼 멈출 수 있다. 제품의 동작과 상수, 손 바이트와 단언, 사례 한도는 그대로다.

- **고침.** `tests/runtime`의 `Layout::patient`: `Layout::new`의 사본에서 기술 파일의 `reply_timeout`(200 ms나 250 ms, 정확히 하나)을 `"30 s"`로 바꾸고, 그 사본의 팩 다이제스트를 손 값 `PATIENT`에서 쓴다(`hbs_cli`의 `Case::patient_driver`, 꾸러미 LOAD-2와 같은 방법). 그러면 교환마다 호출 기한(5 s, 열기와 호출의 `deadline_ms`)이 묶는다. 손 다이제스트는 두 도구로 계산했다: Git Bash의 `sed` 편집에 `sha256sum`, PowerShell의 .NET SHA-256. 둘 다 바꾸지 않은 팩의 기록된 다이제스트(`templates.digests`, `DEMO_HASH`)를 그대로 낸다. 데모의 값은 `Case::patient_driver`의 것과 같다.
  - 다이제스트(파일 줄 `file <경로> sha256:<파일>`을 바이트 순으로 늘어놓은 것의 SHA-256): `demo` `9b0d8d478553ec46f6863804864e7f7217756222189dc31bdf0aed6705fd6b53`, `hex_relay` `cab7ab9d75c772ffaa0ebfe678233873d87013cd787d093f07537eab04dd75e0`, `modbus_relay` `261d112b948295161f6886385e63ef1ccf26cf618ef67b8a18b59d21c67aff56`, `scpi_supply` `0d4957704c504f2c312fa565faccdf5f0348d804d7b4458fb170aaa905692721`, `slcan_can` `7d63891856527a3ac97a9a1747cbffc3e3d4d7665b807090c6aa4b104bd05d1f`. `rejected_identification_…`의 사본(인내 사본에 그 시험의 `identify`를 더함)은 `39281ee39db97defe0a7893a536d6fcbf012a9547a59d9b0ff92ea671369379c`다.
- **바꾼 시험(결과가 장비의 바이트에 달린 것).** `actual_loopback_identify_readings_and_safe_verbs_match_hand_bytes`(데모, 루프백), `stream_samples_mark_and_stop_use_declared_bytes_and_adapter_clock`(데모), `scpi_requires_opc_after_the_action_and_the_safe_verb`(`scpi_supply`), `hex_replies_validate_checksum_and_whole_length`(`hex_relay`), `rtu_requires_bench_unit_and_rejects_target_before_any_tunnel_write`(`modbus_relay`), `rejected_identification_retains_the_exact_exception_frame_in_the_open_error`(`modbus_relay`), `slcan`의 다섯(`bel_is_a_framed_rejection_…`, `interleaved_can_frames_…`, 꾸러미 LOAD-9가 나눈 셋이 함께 쓰는 `initialized`). 각 시험이 보는 것은 그대로다. 그 바이트가 오면 드라이버는 기한을 기다리지 않고 판정한다(합계와 길이, BEL, `*OPC?`의 `0`, 예외 틀, 다른 거래).
- **그대로 둔 것(응답 기한이 사례의 뜻이거나 결과가 그것에 달림).**
  - `mismatched_and_absent_replies_…`: 없는 답은 응답 기한이 끝내는 것이 사례다. 어긋난 답 `nonsense
`도 터미네이터(`
`)가 없어 응답 기한이 끝낸다.
  - `an_opc_step_that_fails_after_the_main_write_…`: 명령 간격 1000 ms가 응답 기한 250 ms를 넘는 것이 사례다.
  - `full_safe_write_with_failed_opc_…`: EOF 뒤의 안전 항목은 `*OPC?`의 답이 올 수 없어 응답 기한으로 끝나는 것이 사례다(30 s면 EOF 기한 5 s와 어댑터의 기한 답이 경주한다).
  - `eof_after_timeout_…`, `eof_during_a_proven_pending_read_…`, `health_…`, `failed_pre_action_…`, `modbus_tcp`의 시험: 응답 기한이 1 s인 손 팩(`health`, `drain`, `register`)이거나 응답 기한이 사례의 뜻이다.
  - `relay_eof`, 제품 팩 다섯의 초기화: 시험이 넣는 장비 바이트가 없다.
- **근거.** 부하 아래(부하 스크립트, burner 8개, 시험 프로세스 트리를 모두 Idle로, 한 번 7~8분) 옛 실행 파일과 새 실행 파일을 같은 때 함께 `runtime::`로 돌렸다. 가벼운 부하(34회씩)에서는 둘 다 0이었다. 무거운 부하(`hbs_cli`의 `bench_run::` 두 줄과 함께, 15회씩)에서 옛 `stream_samples_…`는 2회 열기의 신원 교환이 응답 기한으로 끝나 떨어졌고(`device_opened` 없음), 새 것은 0이었다. 두 쪽 다 떨어진 `five_shipped_…`(옛 3, 새 4, 사례 한도 30 s)는 꾸러미 LOAD-9가 나눈 시험이다.
- **꾸러미 LOAD-9와 합침.** main e69884a4를 합칠 때 LOAD-9가 나눈 `hex_replies_…`와 slcan의 `initialized`(셋)에도 `Layout::patient`를 썼다.

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **안의 짝.** 드라이버의 실패 글은 `LocalizedText`다: `io::Fault { kind, detail: Option<LocalizedText>, received }`, 인자와 팩 읽기(`load::arguments`, `load::load`의 `Result<_, LocalizedText>`), 설정·틀·코덱·동작 결합의 거부, 어댑터의 실패(`io::adapter_words`), 코덱이 거부한 값(`io::wire_words`).
- **경계 하나.** `io::wire_text(LocalizedText) -> String`이 글이 프로세스를 나가는 유일한 자리다: `hbs_adapter::DeviceError`의 `detail`(`From<Fault> for DeviceError`), 건강과 안전의 이유, 일지 줄, 거부된 `initialize`, stderr. 영어 글만 나가고 그 바이트는 짝 앞과 같다(기록과 다른 크레이트의 시험이 견준다. 어댑터의 실패는 늘 쓰던 `Debug` 꼴).
- **한국어 글은 아직 나가지 않는다.** 전송(`hbs_wire`)과 어댑터(`hbs_adapter`)는 이름 붙은 한계의 크레이트이고 글 하나를 싣는다(`ux.md` 13.1). 두 글을 싣게 되면 바뀌는 것은 `wire_text` 한 줄이다.
- **원문 표지.** 한국어 글에서 어댑터가 준 `DeviceError`의 세부는 `엔진 원문: ` 뒤에, 시스템의 글은 `운영체제 원문: ` 뒤에 선다. 표지는 선언(`hbs_schema::language::RawSource`)에서 읽는다(꾸러미 UXR-L3: `io::korean_raw`, `load.rs`의 `syntax`와 팩 경로의 글, `main.rs`의 시작 실패. 앞에는 글 리터럴에 쳤다. `hbs_cli`의 언어 원본 시험의 `reads_markers`가 이 크레이트도 읽는다). 팩 읽기의 글은 `hbs_files`의 표지를 따른다: `OS raw text: `, `Parser raw text: `(위 「꾸러미 FU3-ENG」). 전송 오류의 한국어는 `hbs_transport::words`의 `description_in(true)`이다.
- **시험.** `tests/words/mod.rs`(`src/main.rs`의 `mod words`로 실행 파일의 단위 시험에 붙는다): `startup_configuration_and_codec_failures_are_said_in_both_languages`, `the_boundary_sends_the_english_half_and_keeps_debug_bytes`. `src/load.rs`의 시험은 새 표지를 보고, `tests/codecs`는 거부의 영어 글(`.english`)을 앞과 같은 바이트로 견준다.
