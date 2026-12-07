# GATE-DIAG 진단

- base: 6c3e99fcd39b1805c2365ad4403dcecdc08c819c | 커밋 없음, `git status` 깨끗함 | gate 안 돌림

## 결론

1. **흔들림 다섯은 원인이 둘이고, 모두 시험 쪽 결함이다.** 제품(엔진, 링크, rpc)의 결함은 찾지 못했다.
   - 넷은 한 부류다: 시험이 `shutdown`을 보낸 뒤 상대가 정상으로 끝난 것을 고장으로 본다.
   - 하나(`unread`)는 `hbs_testkit`의 도우미 안의 경합이다.
2. **`hbs_cli` 시간의 6할은 혼자 도는 차례다**: 혼자 도는 사례 44%, 그 앞에서 다른 사례가 끝나기를 기다리는 시간 17%. CPU는 병목이 아니다.
3. **`hbstudio`도 혼자 도는 차례가 7할이다**(50% + 18%). 여기서는 그 사례들이 CPU 한 개를 다 쓴다. 외부 크레이트가 최적화 없이(opt-level 0) 지어지는 것이 크다.
4. **잰 줄임**(모두 시험 통과, 대부분 한 번씩):
   - `hbstudio` 147 s → **85 s**: 외부 크레이트만 opt-level 1.
   - `hbs_cli` 261 s → **173 s, 193 s**(두 번): 혼자 도는 사례를 넷씩, 프로세스를 띄울 때의 스레드 찾기를 없앰.

## 잰 조건

- 다른 worktree(n1, g1)와 `D:\hbstudio`의 빌드·gate가 잰 시간 대부분에 함께 돌았다. 이 PC의 다른 프로그램도 늘 돈다(평균 CPU 44~55%). 표의 `hbstudio` 147 s 줄과 `hbs_cli` 261 s 줄을 잰 때에는 rustc가 거의 없었다.
- 계측은 감독기에 시각과 Job의 CPU·프로세스 수를 적는 것이었고 되돌렸다. 바꾼 내용은 `target\gate\instrumentation.diff`, 원자료는 `target\gate\`에 있다.
- **이 조건의 `hbs_cli` 기준선은 255~263 s로, gate 로그의 199~205 s보다 느리다.** 까닭은 확인하지 못했다. 그래서 비율은 옮길 수 있어도 초는 그대로 옮길 수 없다. `hbstudio` 기준선(147 s)은 gate(142 s)와 비슷하다.

## 1. 시간이 어디로 가는가

### 1.1 `hbs_cli` (261.4 s, 시험 540, 감독된 사례 355)

| 몫 | 초 | % | 까닭 |
|---|---|---|---|
| 혼자 도는 사례 22개 | 114 | 44 | 하나씩 돈다. `pack_commands::rsp` 45, `pack_commands::shipped` 37, `fx_conf` 21, `calc` 6, 그 밖 6 |
| 혼자 차례를 기다리는 빈 시간 | 45 | 17 | 무리가 셋(`calc`, `fx_conf`, `pack_commands`)이라 세 번 비운다(약 18, 10, 18). 앞에 25~36 s짜리 사례가 돌고 있어서 길다 |
| 14개 이상 함께 도는 시간 | 91 | 35 | 사례 시간의 합 1,722 s. 그 가운데 `bench_run::interactive` 737 s |
| 나머지 | 11 | 4 | |

그 안의 까닭:

- **제품 기한의 실제 기다림.** `protection_faults` 열은 하나에 32~36 s이고 혼자 조용히 돌려도 32.4 s다. 결함 넷을 차례로 도는데, 하나의 실제 일은 0.2 s쯤이고 입력을 닫은 뒤 엔진이 끝나기까지 5.0~5.4 s(`Silent`는 답까지 5 s, 끝까지 10 s)다. 안전 재시작이 바로 실패한 뒤의 사다리 기한(5 s)으로 본다(코드로 본 것). `rsp`의 한 사례 27 s 가운데 약 20 s도 호출 기한(`Declarations` 11.8 s)과 EOF 뒤 2 s씩이다.
- **프로세스 띄움.** 한 번 도는 데 4,604개(conhost 포함)를 띄운다. `hbs.exe --help` 띄우기는 스레드 4개부터 초당 약 30개에서 더 늘지 않았다. 콘솔 없이(`DETACHED_PROCESS`) 띄우면 약 70개다.
- **띄울 때의 스레드 찾기.** `hbs_testkit`과 `hbs_rpc`는 멈춘 채 띄운 자식의 첫 스레드를 PC 전체 스레드 목록(지금 약 8,800개)에서 찾는다. 한 번에 63~66 ms이고, 함께 하면 수백 ms다. 이것을 없애니 시험의 CPU 합이 343 s에서 198 s로 줄었다. **제품도 엔진·시뮬레이터·드라이버를 띄울 때마다 같은 값을 치른다.**
- 아닌 것: `hbs.exe` 복사(7 ms)와 새 복사본의 첫 실행(+25 ms).

### 1.2 `hbstudio` (147.0 s, 시험 507, 감독된 사례 116)

| 몫 | 초 | % | 까닭 |
|---|---|---|---|
| 혼자 도는 사례 18개 | 74 | 50 | 벽시계 73 s에 CPU 66 s: 그리기와 갱신이 한 스레드를 다 쓴다 |
| 혼자 차례를 기다리는 빈 시간 | 27 | 18 | 주로 `run::stage_five`가 `run::real`(약 30 s)이 끝나기를 기다린다 |
| 나머지 | 46 | 31 | 감독되지 않은 시험 391개와 나란한 사례 98개 |

한 스레드로 돌리면 476 s다: 감독되지 않은 시험 262, 나란한 사례 142, 혼자 사례 71.

## 2. 줄일 수 있는 것

| # | 무엇 | 잰 결과 | 잃는 것, 확인할 것 |
|---|---|---|---|
| S1 | 외부 크레이트의 dev 프로필을 opt-level 1로 | `hbstudio` 147 → **84.5 s**(1회) | 지키는 것은 없다(debug assertion과 넘침 검사는 dev 그대로). 외부 크레이트를 한 번 다시 짓는다: `hbstudio` 시험까지 `-j 2`로 약 8분, worktree마다. 다른 gpui 크레이트의 이득은 재지 않았다 |
| S2 | 혼자 도는 사례를 몇 개씩 함께 | `hbs_cli` 4개씩 → 217 s(1회), `hbstudio` 3개씩 → 119 s(1회) | `supervise_alone`이 지키는 격리가 약해진다. `hbs_cli`는 팩의 200~250 ms 답 기한과 4~5 s 호출 기한, `hbstudio`는 3 s 임대다. `hbs_cli` 다섯 번(사례 110개)과 `hbstudio` 한 번(18개)에서 실패 0이지만 일부러 건 부하에서는 재지 않았다 |
| S3 | 첫 스레드를 목록에서 찾지 않기 | `hbs_cli` 255 → 239 s(1회). S2와 함께 **173, 193 s** | 계약 문서(`hbs_rpc.md` 91줄)가 지금 방식을 적는다. 「Job에 넣기 전에는 한 명령도 돌지 않는다」를 지켜야 한다. 잴 때 쓴 `NtResumeProcess`는 문서에 없는 API라 그대로 쓰라는 뜻이 아니다 |
| S4 | 혼자 사례를 한 무리로, 긴 사례는 나누기 | 재지 않음. 위는 빈 시간 45 s(`hbs_cli`)와 27 s(`hbstudio`) | 없음(같은 시험). 새 시험 실행 파일로 나누면 링크가 는다 |
| S5 | 혼자일 까닭이 없어 보이는 사례를 나란히 | 재지 않음. 몇 초와 `calc` 앞의 빈 시간 일부 | 후보: 아무것도 띄우지 않는 `calc::product::a_product_calc_pack_whose_declarations_changed_is_not_run`과 `rsp::the_trace32_template_…`. `uxr_fin2::engine`과 `uxr_run::fix2`의 다섯은 LOAD-8의 기준(멈춘 실행을 쥔 동안 일함)에 들지 않는 듯하나 하나씩 확인해야 한다 |
| S6 | 제품 기한을 기다리는 결함 조합 | 재지 않음. `protection_faults`만 사례 시간 약 340 s | 주입한 시계의 엔진 시험으로 옮기면 실제 프로세스로 보는 조합이 준다. 넷을 사례 넷으로 나누면 잃는 것이 없고 S4의 빈 시간도 준다 |
| S7 | `hbs_cli`만 스레드 32 | S2, S3, 콘솔 없이 띄우기와 함께 139.5 s(1회) | 동시 부하가 늘어 흔들림이 늘 수 있다. 3절을 고친 뒤에 볼 일이다 |

콘솔 없이 띄우기만의 이득은 잰 흔들림에 묻혔다(S2+S3에 더해 200 s). 권하지 않는다.

**권하는 차례:** 3절의 흔들림 → S1 → S3 → S4·S5 → S2. S2는 격리를 약하게 하므로 앞의 것을 한 뒤 남은 시간을 보고 정하는 것이 좋다.

## 3. 흔들림

### 3.1 `shutdown` 뒤 상대의 정상 끝을 고장으로 봄 (네 시험)

| 시험 | 증상 | 확인한 정도 |
|---|---|---|
| `hbs_cli` `fx_live::a_halt_carries_…` | `lease.rs:38`, `transport ended` | 재현함 |
| `hbs_cli` `control::handshake_alone_…`(더해 준 것 1) | 같음 | 같은 코드 경로(`call`). 이 시험으로 따로 재현하지는 않음 |
| `hbs_cli` `fx_simmon::the_record_of_a_monitored_run_…` | 같음 | 같은 코드 경로. 남은 자료 없음 |
| `hbs_simhost` `bundle_b::a_session_writes_the_same_lines_twice_…`(더해 준 것 2) | `sessions.rs:454`, `Ended(StdoutClosed)` | 지연을 넣어 재현함. 자리는 다르고 부류는 같다 |

**`hbs_cli`의 셋.** `call`은 요청을 보낸 다음, 답을 보기 전에 `Lease::keep`을 부른다. 요청이 `engine.shutdown`이면 엔진은 약 0.35 ms 만에 답하고 끝난다. 그 사이 시험 스레드가 밀리고 심장박동의 0.5 s가 마침 차면, `keep`이 이미 끝난 통로에 보내고 `unwrap`이 실패한다. 답은 이미 와 있다.

- 자연 재현: 심장박동이 `shutdown` 뒤 0~15 ms에 차게 두고 엔진을 948번 띄워 **4번** 같은 글로 실패했다. 연결의 끝 이유는 `StdoutClosed`였다.
- main의 실패가 남긴 폴더(`case-54192-253`)에서 두 실행의 기록이 같은 크기(8,131바이트)로 끝까지 쓰였고, 실패는 마지막 기록 19 ms 뒤다. 두 실행이 끝난 뒤의 `shutdown` 자리와 맞는다.
- 제품은 이렇게 하지 않는다: `hbs_station`의 `end_session`은 심장박동을 먼저 멈추고 `shutdown`을 보낸다.
- 같은 꼴이 있는 곳: `tests/control`의 `call`로 `shutdown`하는 시험 모두, `fx_ask2`, `fx_live`, `fx_simmon`. `bench_run`의 `Client`는 끊긴 쓰기를 받아들여 걸리지 않는다.

**`hbs_simhost`.** `replay`는 답마다 `no_message_waits`로 남은 사건을 본다. 마지막 요청 `shutdown`의 답 뒤에는 시뮬레이터가 끝나므로 `Ended(StdoutClosed)`가 와 있을 수 있는데, 그것을 고장으로 본다. `finish`는 같은 사건을 정상으로 받는다.

- `shutdown`의 답 뒤에 5, 20, 100 ms를 넣으면 각 **20/20** 같은 글로 실패한다. 1 ms는 0/20, 다른 답 뒤의 2 ms는 0/8이다.
- 지연 없이는 250번에서 0번이다. gate의 실패가 이 자리라는 것은 글과 남은 폴더(`suite_first`에서 멈춤)가 맞는 것까지다. `bundle_b`의 다른 재생 시험도 같은 자리를 지난다.

### 3.2 `hbs_testkit` `unread::a_program_whose_stdout_is_full_…`

`Unread::finish`는 사례 한도가 지나 프로그램을 끝낼 때, **stdout을 읽기 시작한 다음에** 트리를 거둔다. 그 틈에 막혀 있던 2 MiB 쓰기가 풀려 프로그램이 `filled`까지 말하고, 시험은 그 글이 없어야 한다고 본다.

- gate 로그(`uxr-c4-full.txt`)의 프로그램 stderr가 `filling`, `filled`다.
- 읽기와 거두기 사이에 0.5 ms를 넣으면 10/12, 1 ms부터 **12/12** 실패한다. 지연 없이는 102번(한도 1 s)에서 0번이다.
- 같은 파일의 `abort`는 먼저 거두고 나중에 읽는다.

## 4. 고칠 때 건드릴 파일

| 무엇 | 파일 |
|---|---|
| 3.1 `hbs_cli` | `crates/hbs_cli/tests/support/lease.rs`, `tests/{control,fx_ask2,fx_live,fx_simmon}/mod.rs` |
| 3.1 `hbs_simhost` | `crates/hbs_simhost/tests/support/sessions.rs` |
| 3.2 | `crates/hbs_testkit/src/unread.rs`, `docs/interfaces/hbs_testkit.md` 14절 |
| S1 | `Cargo.toml`(보호 경로) |
| S2 | `crates/hbs_testkit/src/{turns,supervisor}.rs`, `docs/interfaces/hbs_testkit.md` 18절 |
| S3 | `crates/hbs_testkit/src/{job,bounded}.rs`, `crates/hbs_rpc/src/windows.rs`, `docs/interfaces/hbs_rpc.md`. 방법에 따라 `crates/hbs_rpc/Cargo.toml`(보호 경로) |
| S4·S5 | `crates/hbs_cli/tests/{calc/product,fx_conf/mod,pack_commands/*}.rs`, `crates/hbs_cli/tests/hbs_cli.rs`, `crates/hbstudio/tests/{uxr_fin2/engine,uxr_run/fix2,run/real}.rs` |
| S6 | `crates/hbs_cli/tests/bench_run/interactive/{protection_faults,exchange_faults,opening,manual,protection}.rs` |
| S7 | gate의 시험 단계(`tools/`, `crates/hbs_gate/`, 보호 경로) |

## 5. 확인하지 못한 것

- gate의 199~205 s와 여기의 255~263 s가 다른 까닭.
- S2의 격리 약화가 부하에서 판정을 뒤집는지(FU3-CONF와 LOAD의 조건으로 재지 않았다).
- 변형마다 대부분 한 번씩 쟀다. 여러 번 잰 것은 `hbs_cli` 기준선(255, 261, 263 s), `hbstudio` 기준선(147, 183, 204 s: 뒤의 둘은 다른 빌드와 겹침), S2+S3(173, 193 s)이다.

REPORT GATE-DIAG 6c3e99fcd39b1805c2365ad4403dcecdc08c819c gate=NOT-RUN
