# hbs_driver_std — 기술 파일 실행 파일 (계약 35)

설계 4장·14장, ADR 0032 D·O·P, S3-C 판정 24.9·29. `hbs-driver-std.exe`는 `hbs_bench::descriptor`의 글을 장비 바이트로 실행하고 `hbs_adapter`의 제품 런타임으로 묶음 A·B·C를 받는다. 장비 통신은 `hbs_transport`만 한다. DLL 적재, 공개 듣기, HID, SLCAN은 이 계약에 없다.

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
- 바이트를 보낸 뒤 답이 기한 안에 없으면 `outcome_unknown`이다. 쓰기 일부 진행, 닫힘과 IO 오류도 전송 진행에 따라 보낸 사실을 보존한다. 재송신하지 않는다.
- 템플릿/길이/CRC/주소에 맞지 않는 응답은 해당 호출의 타입 있는 실패와 받은 바이트 전체다. adapter의 received_hex detail 규칙을 따른다. 응답을 버리거나 0/빈 값/성공으로 바꾸지 않는다.
- 명시한 장비 거부(예: Modbus 예외)는 `Outcome::Rejected`다. 요청을 건드리기 전 거절인 오류 종류 Rejected와 구별한다.
- kick/health는 없으면 제공 안 됨이며 임의 바이트/정상 상태를 만들지 않는다. 상태 변화는 원문과 출처를 유지한다.
- 줄 스트림은 선언한 start/stop/reply로만 처리한다. credit와 mark는 adapter의 규칙이고 늦거나 잘못된 줄을 다른 호출의 응답으로 바꾸지 않는다.

적합성 터널의 드라이버 쪽 끝도 이 실행 파일이 가진다. 이곳만 wire와 transport에 모두 닿으므로 받은 터널 바이트를 메모리 채널로, 쓴 바이트를 터널 알림으로 옮긴다. transport/adapter에 상호 의존을 더하지 않는다. 터널 주소는 물리 TransportAddress가 아니며 이 경계에서 명시적으로 분리한다.

## 5. 골격과 채울 꾸러미

S3-C3a d의 실행 파일은 argv나 파일/장비를 열지 않고 첫 initialize에 기존 `unsupported` 오류(code 5), detail `NotInThisStage: hbs-driver-std`를 답한 뒤 종료 코드 2로 끝난다. 묶음 A에 오류 종류를 더하지 않는다. 구현이 아직 제공되지 않는다는 뜻이라 unsupported를 골랐다. initialize를 기다리고 응답을 쓰는 전체 기한은 코드 상수 5초다. 입력 EOF·잘못된 첫 메시지·쓰기 실패·기한 실패는 원인을 stderr에 쓰고 74로 끝난다. 성공을 뜻하는 initialized는 만들지 않는다.

이 골격은 S3-N5c가 모두 채운다. S3-N5d는 순수 복호/템플릿, S3-N9d는 호스트 타입 검사/적재, S3-N5b는 adapter 본문, S3-N5a는 transport 본문이다. S3-C2b b1과 N4l은 호스팅을 잇고 S3-C3b e와 N6c는 독립 표준 바이트/적합성 기준을 잇는다.

## 6. 시험 표와 가정 금지

| 사례 | 관찰 | 주인 |
|---|---|---|
| 손 initialize 줄, stdin EOF | 정확한 unsupported 본문·id와 종료 2, stderr 없음 | 이 행의 감독기 시험 |
| 입력 EOF/다른 첫 메시지 | 성공 응답 없음, 원인과 종료 74 | 이 행의 감독기 시험 |
| relay8의 안전 위치 open/closed | 각각 verb.open/verb.close 바이트. safe 표를 고정 실행하는 변이를 잡음 | N5c |
| ASCII·SCPI·hex 세 checksum·RTU | 독립 손 바이트와 프레이밍 일치, 잘못된 CRC/주소/길이는 원문 실패 | N5c, C3b e |
| 응답 불일치·짧은 응답·기한·부분 쓰기 | 원문·진행 보존, 재송신 없음 | N5c |
| 열기·신원 없음·신원 질의 | 열기는 identify 외의 쓰기 없음, control_lines 선언 보존 | N5c |
| 여러 채널·스트림·kick·health·safe_only | 채널/상태 분리, credit, 별도 제어, 저장 안전 계획 실행 | N5b/N5c |
| 터널과 루프백 | 같은 템플릿/장치 구현 사용, 실제 COM/HID/DLL 없음 | N5c/N6c |

이 행은 네트워크를 열지 않는다. N5c의 시험 TCP는 그 지시가 허용한 127.0.0.1뿐이다. 적합성 통과는 실장비 검증이 아니다. 제품에 실리는 기술 파일은 `템플릿(미검증)`, 능력별 검증 수준의 최대는 이 단계의 `자기 시뮬레이션과 일치`다. 실제 제어선·시리얼 타이밍·장비 동작은 소유자 확인 필요다. desk3의 미선언 settings 문제는 bench 32.7절의 설계 후보로 남는다.

손 대화의 바이트는 `tests/startup/data/startup.lines`다. `hbs-driver-startup 1` 뒤 네 줄은 차례로 정상 initialize 요청, 오류 답, 요청 id 없는 알림, 잘못된 첫 요청이다. UTF-8/LF이며 시험이 판·줄 수·정확한 응답과 끝을 본다. 봉투 키 순서는 RPC의 순서(error, id, jsonrpc), 본문 순서는 wire 표의 순서다. 제품 코덱이 만든 파일을 기대값으로 쓰지 않았다.
