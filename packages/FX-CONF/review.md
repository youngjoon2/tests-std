# FX-CONF 검토
- reviewed_commit: 90ae4ce7c9d41eb4a767ca79af75ca45be7d9c91 | base: 3e3a75c75d5d1540dea9d736bfe91ea0f725c975 | verdict: PASS

## 수행한 검증

- `brief.md`, `scope.txt`, `report.md`, `FR/fix-common.md`, `FR/judgment.md`의 「FX-FMT의 검토와 요청에 대한 판정」, `FX-FMT/report-r1.md`의 요청 1~4, FX-FMT `review.md`의 F4(같은 종류의 절 자리 지적의 심각도)를 읽었다.
- `git diff 3e3a75c7...90ae4ce7`(41개 파일)를 끝까지 읽었다. 가지에는 이 커밋 하나뿐이고 작업 트리는 깨끗하다. worktree의 `AGENTS.md`는 main과 같다(Rev 16).
- 범위: 바뀐 경로는 모두 `scope.txt`의 `path` 줄 안이다. 보호 경로(`Cargo.toml`, `Cargo.lock`, `tools/`, `docs/design/` 등)와 `fixtures/README.md`는 바뀌지 않았다. 바뀐 파일 모두 LF이고 CR이 없으며 마지막 LF가 있다.
- 다이제스트를 코드 밖에서 다시 셌다(`sha256sum`, 팩은 정렬한 `file <경로> sha256:<값>` 줄을 LF로 이어서 셈). `fixtures/s9/conformance/template.digests`의 세 값과 `fixtures/s9/register/pack.digest`의 새 두 값이 모두 같다.
- 손 기준의 바이트를 손으로 다시 풀었다.
  - `integers.cases`의 `both` 22줄: 2의 보수, 네 차례 조합, s64의 0x0102030405060708, u64 최대.
  - `refuse` 10줄, `width` 4줄.
  - `peer.cases`: exchange 넷의 MBAP 길이(유닛+PDU), 텍스트 토큰을 그대로 돌려주는 것, `2e fb`(lsb) → -1234 → `fb 2e`(msb). 다시 연 뒤의 번호 1과 남는 상태, refused 12줄의 원인, wrong 5줄(번호+1과 0xFFFF→0, 예외 길이 3과 기능 코드|0x80, 코드 4).
- 상대의 `peer_register::positions`를 32비트 msw/lsw·msb/lsb 네 조합과 64비트 lsb/lsw로 손으로 따라가 계약 32.3.1의 배치와 같음을 확인했다.
- 범위 밖 크레이트 가운데 `ValueFormat`, `template::Register`, `RegisterWidth`를 쓰는 곳이 없음을 grep으로 확인했다(새 갈래와 `Register` 필드 이동이 범위 밖 빌드를 깨지 않는다). fixtures, templates, 문서에서 배율 없는 `reg(`를 key-missing으로 기대하는 다른 말뭉치도 없다.
- 장비 안전(AGENTS 3절)을 봤다.
  - 새 시험은 메모리 터널(`address: TUNNEL`)과 실제 `hbs-driver-std.exe`·`hbs-sim.exe` 프로세스만 쓴다. COM, HID, 벤더 DLL, 바깥 네트워크, 새 TCP는 없다.
  - 드라이버의 기존 양 레지스터 경로와 Modbus TCP 프레이밍 바이트는 그대로다. `encode`/`decode`/`arrange`는 인자 타입만 `RegisterLayout`으로 바뀌었고, `declared` 검사는 `spell`과 `read` 둘 다에 남는다. `worker.rs`는 바뀌지 않았다.
  - 바뀐 것은 새 정수 갈래와 범위 밖 거부 글 하나다. 범위 밖 정수는 보내기 전에 거부하며 감싸거나 깎지 않는다.
- 추가한 소스 줄에 `unwrap`, `expect`, `allow`, `dbg!`, `todo!`, `as` 변환, 기본값 채우기가 없다. `wrong_answer`의 색인은 앞의 길이 검사로 지켜진다.
- cargo와 gate는 돌리지 않았다(지시).

## 수용 기준 대조

공통 규칙 4절
1. 요청 1~3: 모두 "고침"이다. 시험 이름과 변이가 보고에 있다.
   - 요청 1: `fx_conf` 둘, `conformance::peer_tests::modbus` 넷, `wrong_answers_are_made_from_the_held_reply_alone`
   - 요청 2: `hbs_bench`·`hbs_plan`·`hbs_driver_std`·`hbs_link`의 정수 레지스터 시험
   - 요청 3: `hbs_plan` `descriptor_contract::registers`와 `hbs_cli` `fx_conf`
2. 계약 문서를 같은 커밋에서 고쳤다(`hbs_bench.md` 32.1·32.3·32.3.1·32.3.1.1·32.5.1, `hbs_plan.md` 19.3·19.3.1, `hbs_driver_std.md` 4.1·6절, `hbs_link.md` 새 하위 절, `hbs_cli.md` 22.6.1). `formats.cases` 판 2는 공통 규칙 2.5가 허용하는 기준 변경이고 보고에 적혔다.
3. 소유자 확인 필요: 실제 Modbus TCP 장비·게이트웨이(보고에 적힘).
4. gate PASS는 보고의 원문으로만 확인했다(직접 돌리지 않음).

지시의 수용 기준
1. 충족.
   - 통과: `the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`가 FX-FMT 팩과 새 템플릿을 `Passed`, base·safety_eof `자기 시뮬레이션과 일치`, `선언됨` 없음으로 본다.
   - 틀린 답: `modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`가 예외 답·틀린 값·길이가 다른 답의 사본을 원인 글과 `received=`로 본다.
   - "실제 `hbs.exe`" 대신 `main.rs`가 부르는 `hbs_cli::pack_test`를 시험 저장 뿌리로 부르는 것은 기존 `pack_commands`와 같은 방식이다. 이유(실제 PC 저장소에 씀)가 보고에 있다.
   - 목표 1의 "트랜잭션 어긋남"은 요청 쪽만 원인 글이 시험에 묶였다(`peer.cases` refused). 답 쪽은 러너 코드와 보고의 임시 변이 M1으로만 보였다(F1).
2. 충족. `formats.cases`의 `int` 6줄과 정수 `bad` 4줄, `integers.cases`(22/10/4)를 `hbs_bench`, `hbs_driver_std`, `hbs_link`가 같은 손 값으로 읽는다. 부호와 네 차례 조합을 모두 다룬다.
3. 충족.
   - `hbs_plan`: int 자리 셋과 enum 자리 둘에서 진단 하나, Binding 층, 토큰 범위를 본다. 같은 차원의 양 자리를 통과 대조군으로 둔다.
   - `hbs_cli`: 실제 템플릿 파일에서 enum 자리의 양 `reg`와 양 자리의 정수 `reg`를 본다.
4. 보고와 gate 출력에 따름(확인하지 못함).

## 결함

F1 [경미] `crates/hbs_link/src/conformance/runner/calls.rs` `failure_cases`의 Modbus TCP 두 사례(`another_transaction`, `exception`)와 그 판정. 어긴 요구는 지시 목표 1의 셋째 항목(틀린 답을 원인과 함께 실패로 보인다)을 지키는 시험이다.
   실패 방식: 러너를 두 가지로 바꿔 본다. (가) `faults.extend(["another_transaction", "exception"])`를 지운다. (나) `another_transaction` 뒤 "쓰기 전 거부" 검사나 `exception`의 `Rejected` 검사를 항상 통과하게 바꾼다. 그래도 커밋된 시험은 모두 통과한다. `fx_conf` 통과 시험은 올바른 제품 드라이버에만 대고 두 사례가 돌았다는 것을 보지 않는다. `wrong_answers_are_made_from_the_held_reply_alone`은 바이트만 본다. 기대: 다른 트랜잭션의 답 뒤에도 대응을 지키는 드라이버, 또는 예외 답을 `outcome_unknown`으로 내는 드라이버가 원인 글과 함께 실패하는 것을 잡는 커밋된 시험이 있어야 한다. 보고의 M1은 임시 편집이었고 커밋에 없다.

F2 [경미] `docs/interfaces/hbs_plan.md` 1621–1633행. 어긴 요구는 fix-common 3절이다(새 절은 다루는 절의 하위 절로 둔다). FX-FMT F4와 같은 종류다.
   실패 방식: 새 19.3.1이 19.3의 사례 표와 19.3의 맺는 문단 사이에 들어갔다. 그래서 19.3의 문단 "S3-N9d의 시험은 위 표와 말뭉치 세 binding 사례를 실제 함수에 대고…"가 제목상 19.3.1 아래에 놓인다. 그 "위 표"는 이제 레지스터 형식 표를 가리키는 것처럼 읽힌다. 기대: 19.3의 기존 본문이 19.3 아래에 그대로 남는다.

F3 [경미] `crates/hbs_cli/tests/fx_conf/mod.rs` 3행의 모듈 주석. 어긴 요구는 계약 문서와의 일치다.
   실패 방식: 주석은 `hbs_cli.md` 22.9.1을 가리키는데, 이 꾸러미가 더한 절은 22.6.1이다. 22.9.1이라는 절은 없다. `hbs_link.md`는 22.6.1로 바르게 적었다. 기대: 시험이 가리키는 절 번호가 실제 절과 같다.

## 계약의 문제

- `docs/interfaces/conformance.md`(범위 밖)는 이제 바뀐 동작과 맞지 않는다. 보고의 요청 2와 같다.
  - 7절의 "RTU의 국번 1"이 TCP에도 쓰인다.
  - 5절의 공통 오류 사례에 TCP의 두 사례가 빠졌다.
  - 6절의 "일곱 팩"이 맞지 않는다.
  - `fixtures/s4/transport/templates.digests`와 `conformance_data`의 템플릿 목록에 새 템플릿을 넣을지(요청 3)도 리드가 정한다.
- 시험 유닛 1(`MODBUS_UNIT`)은 대표값 하나다. 그래서 열기의 `unit`을 쓰지 않고 1을 박은 드라이버는 잡지 못한다. `hbs_link.md`의 문장("다른 값을 박은 드라이버는 실패")은 정확하고 RTU와 같은 한계다. 계약을 바꿀 일은 아니라고 보며 기록으로 남긴다.
- 적합성 실패 글과 상대 글이 영어만인 것(요청 5)은 공통 규칙 2.6의 범위 판정이 필요하다.

## 확인하지 못한 것

- cargo 빌드와 시험, 핵심 gate의 통과(보고의 원문만 봄). 보고한 시험 수(415 등)와 하류 크레이트(`hbs_files`, `hbs_sim`, `hbs_simhost`)의 시험 통과.
- 보고의 변이 M1, M3, M4의 실제 결과.
- 템플릿 머리의 공개 규격 URL이 지금 열리는지. 같은 URL을 기존 `templates/modbus_relay`도 쓴다.
- 실제 Modbus TCP 장비·게이트웨이와의 동작(소유자 확인 필요, 실장비 미검증).

REVIEW FX-CONF 90ae4ce7c9d41eb4a767ca79af75ca45be7d9c91 verdict=PASS
