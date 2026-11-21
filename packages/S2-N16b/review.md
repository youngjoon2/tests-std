# S2-N16b 검토
- reviewed_commit: 9bfb6fa6a71955ba0a9eeaab8b573fd4013f51b3 | base: 94d86c468695c5da37f09d16c716f06eb366548c | verdict: 수정 필요

행 셋(r1 `4264a9f`, r2 `0268329`, r3 `9bfb6fa`)을 검토 에이전트 셋이 나눠 보았다. 이 파일은 그 결과를 하나로 묶었다. 결함마다 9bfb6fa의 트리에서 그 자리를 다시 읽어 사실인지 확인했고, 같은 결함은 합쳤으며, 등급은 AGENTS 9절로 다시 매겼다.

## 수행한 검증

**읽은 것**
- worktree 루트의 AGENTS.md(Instruction-Rev 14, `D:\hbstudio`의 것과 같다), `brief.md`, `scope.txt`, `report.md`(행 셋의 소절), 결정 S2-C 39·40·46~50절.
- 행 검토 셋의 결과. 행마다 diff를 끝까지 읽은 범위:
  - r1: `94d86c4..4264a9f`, 35개 경로
  - r2: `4264a9f..0268329`
  - r3: `0268329..9bfb6fa`, 4개 파일이고 `src/`에서는 `#[cfg(test)]`만 바뀌었다

**범위와 작업 트리**
- `git diff --name-only 94d86c4 9bfb6fa`의 41개 경로가 모두 `scope.txt`의 `path`나 `protected` 줄 안이다.
- `crates/hbs_cli/Cargo.toml`은 dev 의존 `hbs_files = { workspace = true, features = ["fixtures"] }` 한 줄만 바뀌었다(결정 50절의 3). `Cargo.lock`은 바뀌지 않았다.
- 작업 트리는 깨끗하다. `crates/hbs_cli`에 `NotInThisStage`는 없다(grep). `fixtures/`, `packs/`와 다른 크레이트의 fixture는 바뀌지 않았다(행 r3 검토의 diffstat).

**결함의 자리를 다시 읽은 것** (각각 사실로 확인했다)
- `session.rs`:
  - 337~390(`abort`), 453~468(`safing_order`), 524(`profile.safe_order`), 1306~1386(`the_safing_of_an_aborted_run_follows_the_stored_safe_plan`이 `[ign, main]`을 손으로 쓴다)
  - 958(`Waited::Lost`가 교환을 버린다), 90~97(`From<Failure> for Stop`은 `pending: None`이다), 344(`going = !link.stalled()`)
  - 994~1018(`Drive::stream`의 `instant >= self.now`만 보는 검사와 `self.now = at`)
- `link.rs`:
  - 442~479(`next`), 611~632(`Waiting::poll`이 메시지를 만나면 답을 poll하지 않고 돌려준다)
  - 1636~1658(`Flood`는 `Event::Stderr`만 낸다), 735~773(표 시험의 선언 파일과 그 글)
  - `hbs_rpc/src/deadline.rs` 47~56: 먼저 poll하고, Pending일 때만 한도를 본다.
  - `peer.rs` 256~261: "the `waiting` tests of `link` catch it whatever the speeds"
- `run.rs` 326~342(`refusing`)와 384~409(`refusal_line`). `hbs_plan/src/preflight.rs`:
  - 323~327: 쌍둥이 없는 역할의 `CannotSimulate`는 자리가 없고, subject가 역할 이름이다.
  - 552~559: 이미지 거절의 subject는 이미지 이름이다.
- `run_inputs.rs` 46~60과 `hbs_plan/src/roles.rs` 153~178: 타입 조회는 `uses` 줄에서만 한다. `hbs_sim.md` 1009행(19절의 7)은 프로필의 역할마다 `Found`만 받는다.
- 테스트 파일:
  - `tests/load/mod.rs`: 1~10행의 모듈 글과 414~465행의 시험(실행 폴더를 만든다)
  - `tests/streams/{mod,aborted}.rs`의 시험 목록: 이른 순간을 주는 경우, credit 거절, 연결의 끝을 주는 경우가 없다.
  - `tests/support/mod.rs` 177~203: `str::lines()`로 나눠 견준다.
- `hbs_cli.md`의 1014행(20.7절 8행), 1023행(20.7절 끝 글머리), 662행(16절), 9행(상태), 1101~1106행과 1062행(20.9절), 1354행(20.19절의 2), 1482행(21.7절), 1529~1535행(21.10절).
- 두 `supply.type.toml`(`packs/std/types/`와 `fixtures/s2/packs/std/types/`)을 diff했다. 2단계 판에만 다음이 있다:
  - `set`의 `confirmed_by`, `on`과 `off`의 `confirmed_by`·`pair`, `output`의 `not_known`
  - 그룹 다섯

**합친 것과 고친 것** (뺀 결함은 없다)
- 합친 것:
  - 행 r1 F5와 행 r3 F1은 낡은 문서 문장이라 F9로 합쳤다.
  - 행 r3 F2와 F3은 같은 표 시험의 선언 파일에 대한 글이라 F10으로 합쳤다.
  - 행 r1 C1과 행 r3의 첫 계약 문제는 같은 20.14절 문장이라 C1로 합쳤다.
- 고친 것:
  - 행 r1 F4가 든 "hbs_sim.md 18.1절의 7"은 19절의 7(1009행)이다.
  - 행 r1이 "r3이 지웠다"고 한 `tests/exit/mod.rs`의 `NotInThisStage` 주석은 r2(`0268329`)에서 이미 없다. 결과는 같다.
- 행 r1 F1이 든 20.7절 끝 글머리의 글은 반만 틀렸다. 시험은 재생 상대의 일지로 `ecu_a`의 두 역할 이름을 본다. 다만 차례는 프로필에서 읽지 않고 손으로 준다. 그 부분만 F2에 적었다.
- 결정이 이미 정한 것은 결함으로 보지 않았다:
  - 결정 39절 F6의 답: 중단 길에서 credit 거절이나 답 없음이면 `device.safe`가 없다.
  - 결정 40절의 1, 2, 3, 4.
  - 결정 47절의 C4: `[identify]` 역할을 연다.

**돌리지 않은 것:** cargo, gate, 변이는 돌리지 않았다(지시대로). 통과와 변이 결과는 보고서의 출력과 구현자가 남긴 `target\r3\gate.log`, `target\r3\mut1~4.log`(행 r3 검토가 읽었다)에 기댄다. 아무 파일도 고치지 않았다.

## 수용 기준 대조

1. **부록 C 3.6절: 충족. 경미 F12가 붙는다.**
   - `tests/streams`가 `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `pair`, `demo_fan`을 실제 `hbs-sim.exe`와 재생 상대로 돌린다. `stream_faults`는 재생 상대로 돌린다.
   - 기록은 `assert_record`가 본다: `mask_header` 뒤의 머리, 그다음 줄마다 기준과 같은지.
   - `s3_cycle`의 첨부는 기준과 글 전체로 같고, 첨부가 하나뿐인 것도 본다.
   - 종료 코드는 손으로 만든 `exit_<id>()`이고, stdout은 `result_<id>()`의 줄이다.
   - 재생 상대의 일지는 대화록의 `> ` 줄과 같고(credit 줄 포함), `mask_transcript_line` 뒤에 견준다.
2. **충족.**
   - `pair`(`--tag pair`, 파일 둘)는 두 시뮬레이터로 돈다.
   - `demo_fan_limit`은 기록, 종료 코드, 사전 점검 거절 줄을 보고, 일지가 없는 것으로 자식이 없음을 본다.
   - 1단계 아홉의 `a_<id>`는 `scenarios::real`의 일곱과 `scenarios::peer`가 본다. `src/`의 단위 시험 셋도 `a_<id>`로 옮겼다(W-5, 행 r3).
3. **부분 충족. 주요 F2가 붙는다.**
   - `runs.txt`와 다이제스트 함수의 견줌: `tests/run_digests`, `tests/headers`(기준 열일곱), `scenarios::real::assert_digests`.
   - 걸린 교환이 있는 중단 길: `tests/streams/aborted`의 셋.
   - 중단 길의 차례(20.7절): `safing_order` 함수 수준에서만 시험한다. 프로필의 `safe_order`가 `run`의 중단 길에 닿는 것은 어떤 시험도 보지 않는다.
4. **충족(gate는 기록으로만 확인).**
   - `src/load.rs`, `Install::type_files`, `STD_TYPE_FILES`, `CliError::NotInThisStage`가 없다(grep).
   - 하류 크레이트(`hbs_simhost`, `hbs_run_store`, `hbs_wire`)의 시험과 핵심 gate는 보고서와 `target\r3\gate.log`에서 PASS다.

## 결함

F1 [주요] `crates/hbs_cli/src/link.rs` 611~632(`Waiting::poll`), 442~479(`Link::next`). 행 r2.
   어긴 요구:
   - `hbs_cli.md` 6.4절 265행: 한 묶음을 말한 뒤 응답과 한도를 본다. 쉬지 않고 쓰는 시뮬레이터도 와 있는 응답(긴급 칸의 `device.safe` 응답 포함)을 받는 것과 `sim_reply`의 한도를 막지 못한다.
   - 21.9절의 8: 그사이 온 스트림 메시지가 한도를 늘리지 않는다.
   - 5절과 `hbs_rpc.md`: 엔진 호스트는 한도 없이 기다리지 않는다.
   - `link.rs` 모듈 글의 같은 약속.

   실패 방식:
   - 원인:
     - `Waiting::poll`은 묶음 안에서 부른 쪽이 다룰 메시지(`device.event`나 어댑터의 요청)를 하나라도 만나면, 답의 future를 poll하지 않고 곧바로 `Ready(Got::Message)`를 돌려준다.
     - `next`는 요청이면 `unsupported`로 답하고 `continue`로 `wait_until`을 다시 부른다. 스트림 메시지면 부른 쪽이 `next`를 다시 부른다.
     - `wait_until`(`hbs_rpc` deadline.rs 47~56)은 먼저 poll하고, Pending일 때만 한도를 본다.
   - 입력:
     - 걸린 요청에 답하지 않으면서 어댑터의 요청 줄을 쉬지 않고 쓰는 상대(1단계 SILENT 상대가 쏟는 그 요청).
     - 또는 구독 둘 이상에 credit 안에서 번갈아 `device.event`를 보내는 상대.
   - 관찰:
     - poll마다 메시지가 하나라도 와 있으면 `sim_reply`가 지나도 `Elapsed`가 되지 않고, 이미 온 답도 poll되지 않는다. 호스트는 상대가 멈출 때까지 그 교환에 머문다.
     - 중단 길(`Host::settled`)에서는 `device.safe`도, 연 채널마다의 `알 수 없음` 줄도 쓰지 않은 채 머문다.
   - 기대: 한 묶음(`EVENTS_AT_ONCE`) 뒤에는 답과 한도를 본다.
   - 시험이 잡지 못하는 이유:
     - `link::waiting`의 `Flood`는 stderr 바이트만 낸다.
     - `peer::tests::without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit`는 요청을 다른 줄과 섞어 쓴다. 그래서 어떤 poll에 요청이 없을 만큼의 속도 차이에 기대어 통과한다. `peer.rs` 260행의 "the `waiting` tests of `link` catch it whatever the speeds"는 이제 사실이 아니다.
   - 닿는 범위: 2단계의 `hbs-sim.exe`는 요청을 보내지 않고, 한 요청 아래의 메시지가 유한하므로 제품 시뮬레이터로는 닿지 않는다. 21.3절은 이 받기를 3단계 `hbs_link`로 "동작을 바꾸지 않고 옮긴다"고 적는다. 그러면 벤치 어댑터에서 중단 길의 안전화가 끝없이 늦어질 수 있다. 3절의 안전으로 볼지는 주도 세션이 정한다.
   - 이 판정은 코드와 `wait_until`의 차례를 읽고 내린 것이고, 돌려 보지는 않았다.

F2 [주요] `crates/hbs_cli/src/session.rs` 524(`profile.safe_order`를 `abort`에 주는 곳), 시험 `session::aborted::the_safing_of_an_aborted_run_follows_the_stored_safe_plan`(1306~1386), `hbs_cli.md` 1023행(20.7절 끝 글머리), 20.19절의 11. 행 r1.
   어긴 요구:
   - 수용 기준 3 "중단 길의 차례(20.7절)"와 20.7절의 "6.1절의 안전화" 행: 프로필의 `safe_order`가 이름 짓는 연 역할이 먼저다.
   - AGENTS 9 "동작을 못 잡는 시험".

   실패 방식:
   - `session::run`이 `profile.safe_order` 대신 빈 목록이나 다른 목록을 `abort`에 주게 바뀌어도 모든 시험이 통과한다.
   - 차례를 보는 유일한 시험은 프로필을 읽지 않고, 손으로 쓴 `[ign, main]`을 `host.abort`에 바로 준다.
   - `run`을 거치는 중단 길 시험에서는 모두 연 차례와 저장한 안전 계획의 차례가 같다:
     - `streams::aborted`: `s3_cycle`이 main, bus 차례로 연다. `ign`을 열지 않으므로 `safe_order`가 차례를 바꾸지 않는다.
     - `scenarios::peer`: `board_a`, 역할 하나.
     - `session::aborted`의 첫 시험: 연 역할이 없다.
   - 그래서 `ecu_a`(`safe_order = ["ign","main"]`)로 main, ign 차례로 연 실행이 중단되는 경우를 보자. 지금 시험이 막지 못하는 회귀에서 `device.safe`가 main, ign 차례로 나간다. 기대는 ign, main이다.
   - 20.7절 끝 글머리는 "`safe_order`를 선언한 프로필의 두 역할로 재생 상대의 일지에서 그 차례를 본다"고 적는다. 그러나 시험은 프로필의 선언을 읽지 않는다.

F3 [경미] `crates/hbs_cli/src/session.rs` 994~1000, 1014~1017(`Drive::stream`). 행 r2.
   어긴 요구:
   - 21.2절: `sim.advance` 아래의 `at`은 그 진행이 멈춘 순간, 곧 답의 `delivered_through_ns`(V3)이고, V5로 `x ≤ to`다.
   - 결정 40절의 4: V1·V2를 어긴 메시지에 순간을 지어내지 않는다는 이유.
   - 21.9절의 4가 엔진 시계를 지키려고 세운 검사.

   실패 방식:
   - 입력: `sim.advance { to_ns: T }` 아래에서, 실행 시계의 워터마크나 항목 `t`가 T보다 늦은 메시지.
   - 관찰:
     - 검사는 `instant >= self.now`뿐이라 그 순간으로 `Input::Stream`이 엔진에 가고, 호스트의 `now`가 T를 지난다.
     - 엔진은 `at ≥ now`만 보므로 받는다. 그래서 엔진 시계가 `WaitUntil`의 목표를 지나고, 그 항목이 증거로 판정될 수 있다.
     - 그다음 답 `x ≤ T < now`라서 `reply::advanced`가 포트를 잃는다. 그러나 그 앞에 쓴 `event` 줄과 판정 줄은 기록에 남는다.
   - 기대: V3을 어긴 순간이므로 엔진에 넘기기 전에 포트를 잃는다(`not_understood`와 `params`). 이른 순간을 다루는 21.9절의 4와 같은 꼴이다.
   - 시험 없음.

F4 [경미] `crates/hbs_cli/src/session.rs` 958(`Waited::Lost`가 걸린 `Exchange`를 버림), 755~768(`perform`의 실패가 `Stop::from`으로 `pending: None`), 337~390(`abort`). 행 r2.
   어긴 요구:
   - 5절과 21.2절: 걸린 교환은 언제나 하나이고 요청은 하나씩 쓴다.
   - 21.3절 중단 길 2: 걸린 교환의 답을 `sim_reply`까지 기다린다.
   - 6.6절의 2: `Finished(PortLost)` 뒤에는 요청을 더 보내지 않는다.

   실패 방식:
   - 상태:
     - 받은 메시지로 포트를 잃었다(모르는 구독, 읽히지 않는 메시지, credit 거절). 그래서 걸린 `device.invoke`를 버렸다.
     - 그 뒤 엔진이 준 `PortLost`의 줄(그 교환의 `unknown`, `fault`, 끝 상태)을 덧붙이다 저장이 실패한다.
   - 관찰:
     - `Stop`에는 걸린 교환도 credit도 없다. 링크는 멈춘 것으로 표시되지 않았다(`stalled`는 한도에서만 선다).
     - 그래서 `abort`는 버린 요청이 시뮬레이터에 아직 걸린 채로 곧장 `device.safe`를 쓴다. 한 연결에 요청 둘이 걸린다.
     - 그 메시지가 credit을 쓰고 돌려받지 못한 구독의 것이면, 시뮬레이터는 V4로 어느 쪽에도 답하지 않는다. 그러면 첫 `device.safe`가 `sim_reply`를 다 기다리고 "끝내는 요청에 답이 없다"가 된다.
   - 기대: 포트를 잃은 연결에는 요청을 더 쓰지 않는다. 아니면 21.3절의 차례대로 걸린 답을 먼저 기다린다. 계약은 이 조합을 정하지 않았다(C9).
   - 시험 없음.

F5 [경미] `crates/hbs_cli/src/run_inputs.rs` 46~60(`for_simulator`), `hbs_cli.md` 1354행(20.19절의 2). 행 r1.
   어긴 요구:
   - 결정 17절: 계약 문서는 사실이어야 한다.
   - 정직성 7: 쓸 수 없는 기능은 "쓸 수 없음(이유)"다.

   실패 방식:
   - 20.19절의 2는 "`Missing`이나 `Ambiguous`인 역할은 … 결합의 진단으로 거부되어 시뮬레이터를 띄우지 않는다"고 적는다. 그러나 `hbs_plan`은 `uses` 줄의 타입만 찾는다(`roles.rs` 153~178).
   - 그래서 어느 `uses` 줄도 부르지 않는 프로필 역할의 타입을 레지스트리가 못 찾으면, 계획은 거부되지 않는다. `hbs-sim.exe`는 그 타입 입력 없이 띄워진다.
   - 시뮬레이터는 `hbs_sim.md` 19절의 7("`Found`만 받는다")로 시작에 실패한다. 프로필의 어떤 역할도 `Found`가 아니면 `type` 인자가 없어 18.1절의 사용 오류다.
   - 그 결과 기록은 `handshake_failed` 같은 고장이고, 이유는 시뮬레이터의 stderr에만 있다.
   - 기대: 문서가 적은 대로 띄우기 전에 이유와 함께 멈춘다. 적어도 문서가 실제 동작을 적는다(C3).

F6 [경미] `crates/hbs_cli/src/run.rs` 384~409(`refusal_line`의 `detail`). 행 r1.
   어긴 요구:
   - `hbs_cli.md` 1101행: 프로필의 이미지가 `Unreadable`이면 그 사실의 `detail`을 줄 끝에 붙인다. 1106행의 꼴은 `image-unreadable` 줄뿐이다.
   - 정직성 규칙 1: 선언한 대로만 안다.

   실패 방식:
   - `detail`은 자리가 없는 거절의 subject와 이름이 같은 `Unreadable` 이미지 사실에서 온다. 거절의 종류는 보지 않는다.
   - 쌍둥이 없는 타입의 역할에 대한 `CannotSimulate`는 자리가 없고 subject가 역할 이름이다(`preflight.rs` 323~327). 이미지 이름과 역할 이름은 프로필에서 다른 표라 같을 수 있다.
   - 그래서 쌍둥이 없는 타입의 역할 `fw`와 빈 이미지 `fw`가 함께 있는 프로필은 `사전 점검[cannot-simulate] …: fw (빈 파일)`을 쓴다.
   - 기대: `cannot-simulate` 줄에는 괄호가 없고, 괄호는 `image-unreadable` 줄에만 붙는다.

F7 [경미] `crates/hbs_cli/src/run.rs` 326~342(`refusing`), 20.19절의 6. 행 r1.
   어긴 요구: AGENTS 9의 시험의 질. 새로 정한 동작(다른 파일의 진단도 `refused` 줄에 싣는다)을 보는 시험이 없다.

   실패 방식:
   - `refusing`이 `plan.diagnostics()`(첫 파일)만 쓰게 바뀌어도 모든 시험이 통과한다. 기준 기록 가운데 `refused` 줄의 진단은 `a_limit_static`의 첫 파일 것뿐이다.
   - 그 회귀에서는 둘째 테스트 파일이나 import한 파일의 오류로만 거부된 계획이 `refused`의 `diagnostics: []`로 기록되고, stderr에는 "진단 0개"가 나간다.
   - 기대: 그 파일의 다이제스트와 자리를 지닌 진단이 그 줄에 들고, 그것이 빠지면 시험이 실패한다.

F8 [경미] `crates/hbs_cli/src/session.rs`의 고른 갈래 셋. 행 r2.
   - (a) 997행 `instant >= self.now`(21.9절의 4 앞 절반)
   - (b) 1018행 `device.credit`이 보내기 전에 거절되면 포트를 잃음(21.4절, 21.8절의 4)
   - (c) 345~351, 359~362행: 중단 길에서 credit 거절이나 연결의 끝이면 끝내기 줄을 쓰고 요청을 더 보내지 않음(21.3절 중단 길 4의 둘째 갈래)

   어긴 요구:
   - AGENTS 12 "시험은 동작이 깨지면 실패해야 한다".
   - 21.7절이 S2-N16b가 닫을 것으로 든 "걸린 교환이 있는 중단 길".

   실패 방식:
   - (a): 실행 시계의 순간이 지금보다 이른 메시지를 주는 시험이 없다. 가드를 지워도 통과해야 할 시험이 모두 통과한다. 그때 실제 결과는 엔진의 거절로 "내부 결함"의 글과 종료 4다.
   - (b), (c): credit 거절이나 연결의 끝을 만드는 시험이 없다. `streams::aborted`의 둘은 답이 오는 경우와 한도가 지나는 경우뿐이다. 그 갈래의 줄이나 "더 보내지 않음"을 빼도 잡히지 않는다.

F9 [경미] 낡은 문장. 결정 17절(크레이트 문서와 시험 글을 사실로 둔다)을 어긴다. 행 r1과 r3.
   - `hbs_cli.md` 1014행(20.7절 8행)
     - 문서: 아직 "`err`에 쓰는 거절의 글은 정하지 않았다(20.16절의 8)"라고 적는다.
     - 실제: 같은 꾸러미가 20.9절 1101~1106행에 그 글을 정했고, 20.16절의 8은 답을 받았다(결정 40절의 3).
   - `crates/hbs_cli/tests/load/mod.rs` 1~4행
     - 문서: 모듈 글이 "Each stops … no folder made"라고 적는다.
     - 실제: 같은 모듈의 `a_type_file_of_the_product_place_that_does_not_decode_is_a_registry_problem`(414~465)은 실행 폴더와 `refused` 기록을 만들고, 종료 2로 끝난다.
   - `hbs_cli.md` 662행(16절)
     - 문서: "`run`으로 만들 수 없는 8절의 행(설치가 타입 파일을 하나만 이름 짓는 `Registry(DuplicateType)`, …)은 글을 단위 시험으로만 본다"고 적는다.
     - 실제: 행 r1이 `CliError::Registry`와 그 글과 시험을 없앴다(417행, 20.19절의 13). 이제 `crates/hbs_cli`에 `같은 타입이 둘이다`를 보는 시험은 없다. 행 r3은 바로 앞 줄(661)을 고치고 "문서를 대조했다"고 보고했다.

F10 [경미] `crates/hbs_cli/src/link.rs` 735~748(표 시험의 모듈 글)과 773(`include_str!("../../../packs/std/types/supply.type.toml")`), `hbs_cli.md` 9행(상태), 1529행(21.10절 머리), 1533행(21.10절의 1), 보고서의 같은 주장. 행 r3.
   어긴 요구:
   - 정직성 1: 선언한 대로만 안다. 선언에 없는 것을 지어내지 않는다.
   - `fixtures/README.md` 덧붙임 5.

   실패 방식:
   - (a) 상태 줄과 21.10절 머리는 "이 크레이트의 시험은 물러난 1단계 기준(덧붙임 5)을 읽지 않는다"고 적는다.
     - 그러나 덧붙임 5의 표는 "`packs/std/types/supply.type.toml`의 1단계 바이트"를 물러나는 기준으로 든다(옮기는 꾸러미 S2-CX).
     - `link.rs` 773행의 표 시험은 그 파일을 읽는다. 그래서 S2-CX까지 2단계 세션 `a_peer_faults`를 1단계 선언에 대어 읽는다.
     - 21.10절의 1은 그 사실을 적지만, 상태 줄과 머리는 반대로 말한다.
   - (b) 모듈 글과 21.10절의 1은 "두 판의 `supply@1`은 동작 `set`, `on`, `off`와 읽기 `setpoint`, `output`을 같게 선언한다"고 적는다.
     - 두 파일을 diff하면 2단계 판에만 다음이 있다: `set`의 `confirmed_by`, `on`과 `off`의 `confirmed_by`·`pair`, `output`의 `not_known = ["unknown"]`.
     - 기대가 두 바이트로 모두 서는 근거는 구현자가 한 번 돌려 본 일뿐이고(기록에 어느 바이트로 돌았는지 없다), 글은 그것을 선언이 같다는 사실로 바꿔 적었다.

F11 [경미] `hbs_cli.md` 1482행(21.7절)과 1535행(21.10절의 3 "행 r1과 r2의 시험이 행의 항목을 모두 덮는다"), 보고서의 수용 기준 근거. 행 r3.
   어긴 요구: 20.14절·21.7절과의 대조. 시험 수단이 계약과 다르면 그 사실을 보고한다(AGENTS 8, 10).

   실패 방식:
   - 21.7절은 S2-N16b가 "`peer_faults`처럼 재생 상대로" 닫을 것에 "메시지 수준의 모르는 멤버"와 "모르는 시계의 워터마크"를 든다.
   - 지금 그 둘은 `intake::tests::a_member_unknown_at_message_level_or_an_unknown_clock_keeps_the_watermark_raw`(프로세스 없는 단위 시험)으로만 덮인다.
   - 재생 상대로 도는 시나리오 가운데 그런 메시지를 주는 것은 없다. `stream_faults`의 step 3은 아는 시계 `adapter`이고, 어떤 기준 기록에도 `through_raw`가 없다.
   - 21.10절과 보고서는 "모두 덮는다"고만 적는다.
   - 기대: 두 항목이 계약과 다른 수단으로 덮였다는 사실이 21.10절이나 보고서에 적힌다(C11).

F12 [경미] `crates/hbs_cli/tests/support/mod.rs` 177~203(`record_lines`, `assert_record`, 185행의 "byte for byte"), `tests/streams/mod.rs` 267~275(`journal`), `support::lines_of`. 21.10절의 시험 목록.
   어긴 요구: 수용 기준 1 "기준과 같다", AGENTS 12.

   실패 방식:
   - 기록과 재생 상대의 일지를 `str::lines()`로 나눈 줄끼리 견준다. `str::lines()`는 `\n` 앞의 `\r`를 지운다.
   - 그래서 호스트나 저장소가 기록 줄이나 요청 줄을 CRLF로 쓰거나, 줄 끝에 CR을 하나 더 붙여도 `streams::*`와 `scenarios::*`는 통과한다.
   - 기대: 기준의 바이트와 다르면 실패한다. 첨부만 글 전체로 견주어 바이트를 본다.
   - 덜어 주는 사정(확인하지 않음): 기록의 줄 끝은 `hbs_run_store`의 자기 시험이 바이트로 보고 gate가 그것을 돌린다. 이 helper는 1단계부터 있었다.

## 계약의 문제

- **C1. 20.14절의 넘김 목록(1233행)의 "그 밖의 1단계 시험(… `scenarios`)은 기대가 그대로다"가 사실이 아니다.**
  - 20.12절의 5와 20.17절의 9가 모든 2단계 run에 `hbs: 팩 자리 user: 쓸 수 없음(이 단계에서 읽지 않음)`을 쓰게 한다. 그래서 목록 밖의 시험 기대가 바뀌었다: `tests/load` 셋, `scenarios::real`의 stderr 기대, `scenarios::peer`의 `host_lines`.
  - W-5가 명한 `a_<id>` 옮김도 1단계 시험의 기대를 바꾼다:
    - `link::tests`의 표 시험: 다이제스트, 열기 답의 그룹과 정격, 엔진이 놓는 `off`, 교환 스물
    - `scenarios`의 `left-held`
    - 21.9절의 12가 든 `scenarios::peer`의 `aborted`와 `src/peer.rs`의 시험
  - 구현자는 바꾸고 보고했다(행 r1 요청 1, 행 r3 요청 7). 받아들일지는 주도 세션이 정한다.
- **C2. 20.9절 "이미지의 사실"의 머리글(1162~1164행)이 본문과 어긋난다.** 머리글은 detail을 "사전 점검이 거절의 subject에 싣는 글"이라고 적는다. 그러나 `hbs_plan.md` 6.2절의 subject는 이미지 이름이고, 1101행도 그렇게 적는다.
- **C3. A11은 Missing이나 Ambiguous인 프로필 역할 타입을 정하지 않았다**(`uses` 줄이 부르지 않는 역할, F5의 배경). 셋 가운데 하나로 정해야 한다:
  - 이름 붙은 적재 오류로 한다.
  - 계획 진단으로 한다.
  - 지금처럼 시뮬레이터의 시작 실패로 둔다.
- **C4. `CliError::Registry`를 없앤 것은 지시가 명시하지 않은 2절 표면의 축소다.**
  - 다만 6.1절 4번의 길을 없애면 그 갈래를 내는 곳이 없다. 남기면 AGENTS 10이 금하는 쓰지 않는 코드다.
  - hbs_cli 밖에 소비자도 없다. 결함으로 보지 않고 확인을 구한다(행 r1 요청 2의 13).
- **C5. 20.9절 머리말(1062행)과 사전 점검 거절 줄의 꼴이 맞지 않는다.**
  - 머리말은 "8절의 규칙(`hbs: `로 시작)"이라고 한다. 그러나 1104~1106행의 거절 줄은 7.3절 꼴이라 `hbs: `로 시작하지 않는다.
  - 7.3절의 심각도 자리에 빈칸이 든 라벨 `사전 점검`이 선다. 그래서 7.3절 줄을 첫 빈칸에서 가르는 도구는 심각도를 "사전"으로 읽는다.
  - 결정 40절의 3의 글을 확인할 때 함께 볼 것이다.
- **C6. 정적 검사의 거부와 사전 점검의 거절이 한 단계 이름을 쓴다.**
  - 계획 검사(결합)가 거부한 실행은 1단계 그대로 `refused.stage = preflight`로 기록되고, 8.5절의 "사전 점검이 계획을 거부했다"를 쓴다(`tests/load/mod.rs` 451~455가 그것을 기대한다).
  - 2단계에는 진짜 사전 점검 단계가 따로 생겼다. 그래서 정적 검사의 거부와 사전 점검의 거절이 기록의 stage와 stderr의 낱말을 함께 쓴다(정직성 3, `ux.md` 3절).
  - 1단계 기준과 계약 29c의 몫이라 이 꾸러미가 바꿀 수 없다.
- **C7. 21.9절의 5: 엔진이 받지 않는 때의 `device.event`.** 엔진이 돌기 전(`initialize`, 열기)과 `Completed` 뒤의 닫기 동안 1~3을 지나지 못한 메시지가 있다. 21.3절의 1·2(B9)가 포트를 잃음으로 정한 위반, 곧 모르는 구독과 읽히지 않는 메시지다. 이것은 기록에도 `err`에도 남지 않는다.
  - 이 읽기는 21.3절이 중단 길에만 적은 "기록에도 `err`에도 없다"를 넓혔다. 정직성 2·6과 맞지 않는다.
  - 적어도 `err` 줄이 필요한지 판정이 필요하다.
- **C8. 21.9절의 4는 한쪽만 막는다.** 지금보다 이른 순간은 막고, `to_ns`보다 늦은 순간은 막지 않는다(F3). 계약이 두 쪽을 함께 적을지 정해야 한다.
- **C9. 21.9절의 3과 6.6절의 2: 받은 메시지로 잃은 포트.**
  - 호출 줄의 낱말: 연결이 살아 있는데 호스트가 버린 교환을 `Written(ReplyLost)`로 넘기면, 호출 줄이 `unknown {kind: reply_lost}`가 된다.
    - 6.5절과 11.1절은 `reply_lost`를 "연결이 응답 전에 끝남"으로 정했다. 여기서는 연결이 끝나지 않았다.
    - 실제 이유는 `fault` 줄에 있지만, 호출 줄의 낱말이 그 뜻과 다르다.
  - 저장 실패와 겹칠 때: 그 뒤 저장이 실패하면 중단 길이 어떻게 할지를 계약이 정하지 않았다(F4).
- **C10. 6.4절, 21.9절의 8, 계약 29a.** 29a의 차례("와 있는 메시지를 답보다 먼저")와 "한 묶음 뒤에 답과 한도를 본다"가 함께 서려면, 한도를 보기 전에 받는 메시지의 수에도 상한이 있다고 계약이 적어야 한다(F1).
- **C11. 21.7절의 "재생 상대로" 목록에 기준이 없는 항목이 든다.**
  - 메시지 수준의 모르는 멤버와 모르는 시계의 워터마크에는 `through_raw`를 지닌 기준 기록도 재생 대본도 없다.
  - 결정 40절의 6은 앞의 것을 2단계에서 닿지 않는 한계로 정했다. 계약이 그 수단을 요구하려면 기준이 있어야 한다(F11).
- **C12. 21.9절의 6: `unsupported` 답의 쓰기 거절.**
  - 연결이 살아 있는데 보내기 칸이 차서 거절되면, 어댑터의 요청은 말없이 답을 받지 못한다.
  - 연결의 끝이 아닌 거절이므로, "걸린 교환이 만난다"는 이유가 서지 않는다.
  - 구현자가 이미 요청 3으로 물었다.
- **C13. `fixtures/README.md` 덧붙임 1이 `src/` 단위 시험에는 설 수 없다.**
  - 덧붙임 1은 "타입 파일의 바이트는 주인 크레이트의 fixture에서" 받으라고 한다. 그러나 gate의 층 규칙("Fixture paths")이 `src/`의 `#[cfg(test)]`에서 fixture 모듈을 막는다.
  - 그 결과 한 크레이트 안의 대역이 둘로 갈렸다: `intake`는 손으로 쓴 선언을, `link`는 바이트가 바뀌는 제품 자리 경로를 쓴다.
  - 규칙 문서가 그 경우를 정해야 한다(구현자 요청 9). F10은 이 틈에서 나왔다.
- **C14. 범위 밖의 낡은 문장.** `hbs_plan.md` 6.3절의 "이 판의 `hbs run`은 사전 점검을 아직 부르지 않는다"는 사실이 아니다(보고서가 이미 적었다).
- **참고, 결함 아님.** 결정 39절 F6의 답에 따른 동작이 있다: 중단 길에서 credit이 거절되거나 걸린 답이 오지 않으면 `device.safe`를 하나도 보내지 않는다. 계약대로이고, B8과 함께 3단계 안전 관문의 항목이다(결정 39절의 5). F1이 3단계로 옮겨지면 같은 관문에서 함께 볼 것이다.

## 확인하지 못한 것

- **직접 돌리지 않은 것.** cargo, gate, 변이를 돌리지 않았다. 통과와 변이 결과(행 r1 열다섯 가운데 열넷, 행 r2 열 가운데 열, 행 r3 넷 모두)는 보고서와 `target\r3\*.log`에 기댄다.
- **F1의 실제 동작.** 요청만 쏟는 상대로 호스트가 실제로 멈추지 않는지 돌려 보지 않았다.
- **열기 답의 `ratings`가 엔진에 닿는지.**
  - 그 갈래는 `session.rs` 577~586의 `OpenedRole`이다. 행 r3의 변이 4(그룹과 정격을 버림)는 `reply::opened` 쪽을 `link::tests`가 잡는다고 보고했다.
  - 세션이 `OpenedRole`에 옮기는 줄을 빼는 변이를 잡는 시험이 있는지는, 기준 기록에 정격 때문에 생긴 줄이 없어 읽기만으로 정할 수 없었다.
- **시뮬레이터 인자의 차례**(type, units, 잎 먼저의 dut 사슬, sim)를 argv로 견주는 시험.
  - 1단계 `a_<id>`(타입 하나, 단위 없음, 사슬 없음)에만 있다.
  - 타입 여럿, units, 사슬이 있는 경우는 실제 `hbs-sim.exe`가 받는지로만 본다(`demo_fan`, `s3_cycle`). 재생 상대 쪽 `tests/streams`는 `# arg` 줄을 버린다.
- **20.7절의 9의 시험.** 선택이 아무 테스트도 고르지 않는데 계획에 테스트가 있는 실행(종료 3, 건너뛴 범위)을 `hbs_cli`에서 보는 시험을 찾지 못했다. `the_selection_is_written_as_given`은 테스트 없는 계획(`nothing.hbt`)의 길이다.
- **글과 낱말.** 20.9절 표의 사전 점검 거절 글과 8.3절 첨부 이름의 글이 설계 낱말에 맞는지는 주도 세션이 받아들일 때 본다(결정 40절의 3).
- **S2-CX 뒤의 표 시험.** 행 r3이 "`link` 단위 시험 열여섯을 2단계 `supply.type.toml`의 바이트로도 돌려 통과했다"고 했다. `target\r3\test3.log`에는 어느 바이트로 돌았는지 적혀 있지 않다.
- **`hbs_wire`의 `unknown_fields` 경로 꼴.** `items.<n>.`은 `variants.lines` 33~35줄을 다루는 시험 기대로만 확인했다.
- **재생 대화록과 칸별 쓰기 순서.** 재생 대화록의 credit 줄 순서가 `hbs_rpc`의 칸별 쓰기 순서와 맞는지는, 재생 시험이 통과했다는 보고에 기댄다.

REVIEW S2-N16b 9bfb6fa6a71955ba0a9eeaab8b573fd4013f51b3 verdict=수정 필요
