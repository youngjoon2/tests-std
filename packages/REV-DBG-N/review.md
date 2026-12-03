# REV-DBG-N 검토
- reviewed_commit: d77669b1b92bb2be4fa94220667437b76963cf45 | base: 8b624e56c977329fa659922742ff2c83bbe28615 | verdict: 수정 필요

판정 근거는 F1 하나다(주요로 봤다). 안전 쪽(볼 것 1, 2, 5)에서는 결함을 찾지 못했다. F1을 계약 변경으로 받아들일지는 주도 세션이 정한다. 그렇게 정하면 남는 것은 경미뿐이다.

## 수행한 검증
- **읽은 것.** `brief.md`, `review-brief.md`, `scope.txt`, `report.md`, `REV-DBG-C\report.md`, ADR 0068, `conformance.md`의 「RSP 가상 타깃 상대」 전체, `hbs_driver_gdb.md`의 REV-DBG-C/N 절, `hbs_bench.md` 36절.
- **diff.** 58개 파일 가운데 아래는 끝까지 읽었다.
  - `hbs_driver_gdb/src` (backend, session, target)
  - `hbs_link/src/conformance` (peer_rsp, runner/rsp, connection, safety, calls, opening, streams, preparation, runner, conformance.rs)
  - `hbs_plan/src/descriptor/rsp.rs`
  - `hbs_cli/src/packs` (testing.rs, projection.rs)
  - 템플릿, 벡터, 대화록 fixture
  - 시험 `conformance_process/rsp.rs`, `conformance_rsp/mod.rs`, `pack_commands/rsp.rs`, 세션 시험
- **훑기만 한 것.** `hbs_bench/src/descriptor/rsp.rs`(복호기 829줄)는 구조와 오류 삼킴만 봤다. `hbs_cli/src/packs/testing/tests.rs`, code-map, functional-spec은 줄 단위로 대조하지 않았다.
- **cargo와 gate는 돌리지 않았다.** gate PASS는 `report.md`의 주도 세션 기록을 그대로 믿은 것이다.
- **범위.** 바뀐 파일은 모두 `scope.txt`의 path 안이다. 보호 경로는 `docs/adr/0068` 하나이고 protected 줄에 있다. Cargo, lock, vendor, tools 변경은 없다. private 값은 없다(지은 주소 0x1000대, 터널).

검토 지시의 볼 것 1~7:

1. **잃은 대응 뒤의 disconnect: 결함 없음.**
   - `State::Halted`는 `observe_stop`이 정지 답을 받았을 때만 선다(`session.rs` 283행).
   - `lost_query_while_halted`는 `query`가 동기 상태에서 비동기로 넘어가는 순간에만, 그 질의를 쓰기 전 상태로 정해진다.
   - `desynchronized`는 한 번 서면 풀리지 않는다. 그 뒤 `raw_write`는 모두 거부되고, 쓸 수 있는 것은 `halt`의 0x03과 `safe_detach`의 D뿐이다. 그래서 표지가 선 뒤 타깃을 재개시키는 패킷은 나갈 수 없다.
   - `c`·`s`·`M`·`P`·`Z`·`qRcmd`는 `ask`나 `ack`로 가서 표지를 세우지 못한다. 돌고 있는 상태에서 잃으면 표지는 false이고 D를 쓰지 않는다.
   - 세션은 열 때마다 새로 만든다.
   - 터널 주소: `target::open`은 `TunnelAddress::parse`만으로 길을 고른다. 제품 쪽에서는 `hbs_plan`의 settings 검사가 주소의 전송 낱말을 드라이버의 `transports` 안에서만 받고, `TransportAddress::read`는 `tunnel`을 `TransportUnknown`으로 거부한다. `hbs_link`에서 터널 주소를 짓는 곳은 `connection.rs`의 적합성 연결뿐이다.
   - 상수 둘은 `opened.tunnel.is_some()` / `o.tunnel.is_some()` 가지에만 있고 TCP 길에 닿지 않는다. 그 반대쪽 문제가 F1이다.
2. **독립성: 결함 없음.** `peer_rsp.rs`는 `hbs_bench::descriptor::rsp`의 선언 타입만 쓴다. 프레임, 합계, 탈출, 16진은 자체 함수다. `hbs_link`에 `hbs_driver_gdb`와 `debugger_layout` 참조가 없다(주석뿐). `rsp_model`은 `hbs_cli`에 따로 있고 손 기준과 견준다.
3. **잘못된 답과 재송신: 결함 없음, 시험 빈자리는 F2.**
   - `wrong_answer`는 `held.pop()`의 바이트만 받는다.
   - 붙잡는 동안의 답은 `event(.., false)`로 전부 held에 가고 드라이버에 닿지 않는다. `bad_checksum` 뒤 `-`에 대한 재전송도 같다.
   - 재송신은 `written_since(start)`의 첫 패킷 뒤 바이트로 두 번(기다리는 중, 답 뒤) 본다.
   - 거짓 통과의 길은 찾지 못했다.
4. **EOF 뒤와 콘솔 장벽: 결함 없음.**
   - 안전 바이트 기대는 EOF 전 가상 타깃 상태에서 짓는다.
   - 장벽의 `+`는 `start`를 재기 전이라 안전 바이트에 들지 않는다.
   - `kept()`는 드라이버에 닿지 않은 답에만 불린다.
   - `opened()`가 연결 상태를 되돌린다.
5. **`[given]`: 결함 없음.** 값은 `ConformanceRequest`와 적합성 세션의 `device.open`에만 간다. 스키마의 `default`(`'target.toml'`)와 벤치는 그대로다. 통과는 지금처럼 `자기 시뮬레이션과 일치`이고 수준을 정하는 코드는 바뀌지 않았다.
6. **낱말과 거부 글: 결함 없음.** 상대 없는 드라이버의 거부 글은 모든 실행 드라이버에 같은 글이고 이름에서 까닭을 짓지 않는다.
7. **시험의 변이:** 아래 「수용 기준 대조」와 F2, F3.

## 수용 기준 대조
1. **복호와 binding 24사례.** `each_decode_case_has_exactly_its_hand_findings_in_order`. 변이: 진단의 자리나 층이 바뀜. `NotInThisStage`는 없어졌다. (이 시험은 훑기만 했다.)
2. **상대가 `rsp-peer.cases`를 줄마다.** `the_virtual_target_answers_each_hand_case_line_by_line`. 변이: 탈출 푼 본문의 합계, 레지스터 바이트 차례, 멈춘 타깃의 인터럽트에 즉답. 나머지 다섯 시험도 각자 변이가 있다(kept, withhold, 콘솔, frame).
3. **템플릿 e2e.** `the_rsp_template_matches_its_virtual_target_for_base_and_safety`. 변이: 드라이버가 터널을 거부, 안전 벡터 실패. 포트는 열지 않는다.
4. **틀린 넷과 지키는 둘.** `conformance_process/rsp.rs`의 넷. 변이: 합계 틀린 패킷을 받아들임, ACK로 정지 확인, EOF에서 03 기대 없음, 다시 쓴 요청을 기다려 줌.
5. **틀린 선언 사본.** `a_copy_whose_given_write_overlaps_a_read_fails_the_independent_twin`. 변이: 읽기를 쌍둥이가 아니라 상대의 답과 견줌. 보고의 결정 7대로 「메모리를 틀리게 선언」이 아니라 「쓰기 주소가 읽기와 겹침」이다. 계약의 `wrong_sim` 꼴과 같은 실패를 내지만 초안 5의 글자와는 다르다(주도 세션 판단).
6. **안전 8줄과 잃은 대응 뒤 D.** `the_safety_bytes_and_end_states_are_the_hand_safety_cases`와 `the_safe_detach_after_a_lost_query_runs_only_from_a_confirmed_halt`. 변이: 모든 손실 뒤 D, 손실 뒤 D 없음, D를 확인됨으로 보고. F3 참조.
7. **TRACE32 거부.** `the_trace32_template_is_refused_with_the_result_of_having_no_peer`. 변이: 글의 결과 부분이 빠짐, 기록을 씀.
8. **기존 gdb 시험.** 고친 것은 `debugger_state` 벡터를 읽는 자리뿐이다. 통과 여부는 gate 기록에 기댄다.

## 결함
F1 [주요] `crates/hbs_driver_gdb/src/backend.rs`의 `ANSWER_MARGIN`(`invoke`의 `exchange_end`). 계약 `hbs_driver_gdb.md` 「터널 통로」의 "세션의 규칙(… 기한)은 TCP와 같다", 정직성 8.
   실패 방식: 잘린 RSP 답(`+$T…#1`)을 받은 호출이 나머지 바이트를 교환 기한까지 기다린다.
   - 터널 세션은 호출 기한보다 100 ms 먼저 끝난다. 드라이버의 답(`outcome_unknown`과 `received_hex`)이 나가고 `malformed`가 노트 「원문과 함께 outcome_unknown」으로 통과한다.
   - 제품의 TCP 길은 호출 기한 그대로다. 드라이버가 기한에 돌아오면 어댑터가 그 답을 `device callback returned after its deadline`으로 바꾼다(`hbs_adapter/src/workers.rs` 205행). 원문 바이트는 사라진다.
   - 기대: 적합성이 통과시킨 성질(원문 보존)이 벤치 길에도 있거나, 그 차이가 판정에 드러난다.
   - 지금은 적합성 전용 가지가 그 성질을 만들어 낸다. 문서는 "TCP 길의 기한은 그대로다"까지만 적고 TCP에서 원문이 사라진다는 것은 적지 않았다.
   - `outcome_unknown` 자체는 두 길 모두 지켜진다. 안전 결함이 아니라 판정의 정직성 문제다.
   - TCP 길의 손실은 코드 읽기로 확인했고 실행으로 확인하지는 않았다.

F2 [경미] `crates/hbs_link/src/conformance/runner/rsp.rs`의 실패 가지들. 시험 규칙(변이를 잡는 시험).
   실패 방식: 아래 가지를 지워도 지금의 시험은 모두 통과한다. 틀린 드라이버로 그 글을 내는 시험이 없고, e2e는 통과 쪽만 본다.
   - `rsp_fault_wait`와 `rsp_fault_answer`의 `bad_checksum` 위반 판정(틀린 합계의 답에 `+`를 쓰거나 값을 받아들인 드라이버).
   - `rsp_blocked_call`의 「확인 응답이 아닌 것을 썼다」.
   - `observe_run_state`의 「EOF 뒤 상태가 독립 쌍둥이와 다르다」.
   - 수용 기준 4의 넷에는 들지 않는다. `conformance.md`가 「어기면 …」으로 적은 판정들이다.

F3 [경미] `crates/hbs_driver_gdb/src/session.rs`의 `the_safe_detach_after_a_lost_query_runs_only_from_a_confirmed_halt`. 수용 기준 6의 "정지를 확인하지 못한 세션에서는 D를 쓰지 않는다".
   실패 방식: 시험의 세 경우는 정지에서 잃은 질의, 정지에서 잃은 쓰기, 연결 전에 잃은 질의다. 계약이 이름 붙인 「`c` 뒤 도는 중에 잃은 대응」이 없다(`RunningUnconfirmed`에서 `wait_for_stop`이 잘린 답으로 대응을 잃은 뒤의 `safe_detach`). 지금 코드는 그 경우 쓰지 않는다(읽어서 확인). 그 길을 지키는 시험이 없다.

F4 [경미] `docs/interfaces/hbs_cli.md` 2927행. 「지금 있는 시험」 줄이 여전히 "RSP 상대 복호는 골격이며"라고 적는다. 골격은 이 꾸러미가 없앴고, 바로 아래 「REV-DBG-N」 줄과 어긋난다.

F5 [경미] `crates/hbs_link/src/conformance/peer_rsp.rs`의 `byte`(`Framing::Body`). 근거 문서의 탈출 규칙.
   실패 방식: 드라이버가 본문에 `}` 바로 뒤 날것의 `#`을 쓰면 상대는 그 `#`을 탈출된 본문 바이트로 받고 패킷을 잇는다. 규격에서는 `#`이 늘 본문의 끝이고 탈출한 꼴은 `}\x03`이다. 그런 드라이버는 합계만 맞으면 상대에게 거부되지 않는다. 템플릿 드라이버에는 해당 없다.

## 계약의 문제
- **쓰기 계열은 독립 견줌이 없다.** 쓰기, 중단점, `step`, `wait_halt`, `reg`는 쌍둥이 항목이 없어 「형식만 본다」다. 쓰기 값의 바이트 차례는 손 벡터 `rsp_hand_bytes`만 잡는데, 그 벡터는 드라이버 `example.rsp_debugger`에만 붙는다. 드라이버 id가 다른 RSP 팩은 쓰기를 상대의 `OK`만으로 통과해 Base `자기 시뮬레이션과 일치`를 얻는다. 실행 노트에는 남지만 이름 붙은 한계(L-CONF-RSP-*)에는 없다.
- **`TUNNEL_SAFE_REPLY`(2 s).** 터널의 안전 항목만 2초로 묶는다. EOF 뒤에는 답이 올 수 없다는 까닭(L-CONF-EOF-REPLY)은 맞다. 다만 명시 안전화(`safe_explicit`)에도 걸려서 적합성이 TCP 길과 다른 기한으로 돈다. F1과 같은 종류의 「적합성 전용 가지」이고, 판정 결과를 바꾸는 경우는 찾지 못했다.
- **쌍둥이의 시작 상태.** 쌍둥이 모델에 `[initial] state = "halted"`를 넣는다(결정 2). 그래서 `leave` 위치의 EOF 관찰은 양쪽이 같은 전제에서 나온 값을 견준다. 틀릴 수 없는 비교다.
- **`-`의 재전송.** 계약은 「한 번 다시 보낸다」이고 구현은 `-`마다 다시 보낸다. 「`-` 하나에 한 번」으로 읽으면 맞는다. 글이 모호하다.
- **계약 fixture 수정.** `rsp-eof-no-halt.transcript`를 고쳤다(결정 8: 0판 줄을 더하고 rpc 번호를 옮김). 요청 줄은 문서이고 견주지 않는다. 범위 안이다. 주도 세션의 확인 몫이다(보고의 요청 2).
- **템플릿의 시험용 배치.** `conformance-target.toml`에 `[reset] dedicated_target = true`가 있다. 벤치 파일이 `target_layout`으로 이 파일을 고르면 reset이 열린다. 사람이 명시해야 하고 주석과 설명서가 「그대로 두고 벤치는 target.toml」이라고 적는다. 알려 둔다.

## 확인하지 못한 것
- cargo, gate, e2e를 다시 돌리지 않았다. gate PASS와 시험 통과는 보고와 주도 세션 기록에 기댄다.
- `hbs_bench`의 `decode_rsp_peer` 본문을 36.2의 키 표와 줄마다 대조하지 않았다.
- `hbs_cli`의 `testing/tests.rs`, `twin-memory.sim.toml`의 값, `rsp_hand_bytes`의 합계는 손으로 다시 세지 않았다.
- `transports = ["tunnel"]`을 선언한 팩의 매니페스트가 어디서 거부되는지는 끝까지 따라가지 않았다. 주소는 `TransportAddress::read`가 `TransportUnknown`으로 거부하고, 실행 연결은 `tunnel.write`를 처리하지 않는다. 그래서 장비에 닿는 길은 아니라고 봤다.
- F1의 TCP 쪽 손실은 `workers.rs`를 읽고 내린 결론이다.

REVIEW REV-DBG-N d77669b1b92bb2be4fa94220667437b76963cf45 verdict=수정 필요
