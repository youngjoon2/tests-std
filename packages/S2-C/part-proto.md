# S2 contract plan, part "Protocol and run": contract 29 (bundle B) and what wave 4 needs

- Author role: planning agent for the lead session. Nothing here was built or run. Statements about code come from reading the merged contract documents and the sources on main (`09904b8`).
- Covers: contract 29 (protocol bundle B: streams, credit, barriers, watermarks) and every widening the wave-4 packages need around it: the device side of `hbs_rpc` (contract 20), the record core (contract 19), the engine boundary (contract 21, engine part), the simulator host (contract 44, host part) and the engine host in `hbs_cli` (contract 21, CLI part).
- Does not cover (other parts of the stage-2 plan): grammar (22), TOML schemas (23), type files and twins as data (24), plan IR (25), registry snapshot (26), the `demo` pack files (30), the CLI command contract (S1-C OD-42). Section 0.3 lists exactly what this part needs from them.
- Every point the design does not decide is marked **[OD-P-n]**; section 8 lists options, impact, recommendation and what it blocks. The rest of the text assumes the recommendation.
- Sources are named as: D4 = `docs\design\04-packs.md`, D6.5 = design chapter 6 section 5, D7, D8, D12; `hbs_wire.md` 3 = section 3 of that contract document; S1-C plan/dec = `packages\S1-C\plan.md` / `decisions.md`.

## 0. Frame

### 0.1 Rules kept from stage 1

C-1 (skeleton bodies return the stage stub `NotInThisStage` through the crate's own error enum), C-2 (fixtures behind the feature `fixtures`, built by hand, in `src/fixtures/`), C-4 (pure crates embed data with `include_str!`), C-5 (plain data, `#[non_exhaustive]` on what later contracts widen), C-6 (gate naming limits), C-7 (`NotSupportedYet` is the subset marker, not the stage stub) of S1-C plan section 0 hold unchanged. ADR 0026 holds: the contract writes by hand only the references that cross crate borders (scenario files, records, transcripts); cases that close inside one crate are written by that crate's wave package from the contract document. Every crate this part touches (`hbs_rpc`, `hbs_wire`, `hbs_engine`, `hbs_simhost`, `hbs_cli`) is on ADR 0026's separate-review list; `hbs_record`, `hbs_sim`, `hbs_run_store` are not.

### 0.2 What is frozen and what "widening" means here

Bundle A and the record core freeze at the end of stage 1 (S1-C OD-41: method set, member names and order, error object, record line kinds and members). Bundle B adds methods and record line kinds; it changes nothing of A except the three points below, each of which is an addition foreseen in the merged documents:

| Point | Stage-1 text | Bundle B |
|---|---|---|
| virtual time rule 3 | `hbs_wire.md` 6 rule 3: "`delivered_through_ns` equals `to_ns`. (Bundle B adds: every event up to `to_ns` is delivered before the reply.)" | section 2.5: with at least one subscription the simulator may stop early. Without a subscription the stage-1 rule holds byte for byte, so all stage-1 transcripts stay valid **[OD-P-4]** |
| the served side sends | `hbs_rpc.md` "받는 쪽 연결": "받는 쪽에서 요청과 알림을 보내는 것은 묶음 B와 C(계약 29, 33)가 더한다" | section 3.1: `Server::notify` |
| record values | `hbs_record.md` 4.5: `Int`, `Bool`, `Text` have no spelling; "그런 값을 쓰는 타입을 들이는 계약이 철자를 정한다" | section 3.3.2: a member `as` added beside `value`; quantity and word lines keep their bytes **[OD-P-10]** |

Whether additions raise `PROTOCOL`, `RECORD_VERSION` and the version line of the reference files is **[OD-P-1]**.

### 0.3 What this part needs from the other stage-2 contracts

The numbers R-n are cited later. If another part decides differently, the lead reconciles before the contract-29 units start.

| # | Needed | From | Used by |
|---|---|---|---|
| R-1 | Type file: an event reading (`class = "event"`) declares its fields with types, its default field (D6.4 "안 고르면 타입이 정한 기본 필드"), its origin ceiling, and for each reading argument whether it is a query argument or an event filter (D6.4). A stream is named by its reading: one name space per type, as for verbs and level readings (S1-C OD-2) | 24 | 2.1, 3.2, 3.4 |
| R-2 | Value types beyond stage 1 in `hbs_schema` (`ValueType` and `Value` are `#[non_exhaustive]`): bytes (`hex"…"`), address, and the wire spelling of a `Bool` argument (`hbs_wire.md` 12 last row) | 22 (value forms), 24 (types that use them) | 3.2.3, 3.3.2 |
| R-3 | Plan IR: nodes for `never`, `expect … for`, delayed and `full` windows, several windows per action, block and call windows, `watch`, `let`, `wait until`, `start`/`stop`/`attach`, `repeat`, `for each`, steps, file scope, `on fail`, `duts`/`needs` skip, expansion map of groups; `ScopeSeg` spellings for step, call, iteration, file setup and teardown (`hbs_schema.md` 8.3: "step, 그룹, 반복의 `ScopeSeg`: 계약 25"); per observer: class (level or event), field, filter arguments, poll period; per observer the static flag "stimulus unconfirmed" (2.6 rule E7) | 25 | 3.3, 3.4 |
| R-4 | Twin data: `emit` in the simulation model (D14), event emission by twin verbs, twin state for the four new types, the key that names the enumeration word meaning "not known" (S1-C OD-44), holding pairs of a type (`on`/`off`, `close`/`open`, D6.7 "상태 쌍") and "started" readings (`capture`, `log`, D3) | 24 | 2.13, 3.5 |
| R-5 | The pure world surface for events: section 3.5.1 gives the surface this part assumes. It is contract 24's skeleton (`hbs_sim.md` widens 44 under 24, interfaces.md 3.3) | 24 | 3.5 |
| R-6 | Registry digest and header inputs when packs are loaded through manifests; whether the stage-1 references (`fixtures/s1/runs`, `transcripts`) are rewritten when the std pack grows to five type files (the registry digest of S1-C plan 3.11 covers every loaded type file) | 23, 24, 26 | 4, 9 |
| R-7 | `hbs run` with several test files, `--test`, `--tag`; how a project pack is admitted without the machine store of stage 3 **[OD-P-12]** | CLI contract (S1-C OD-42), 23, 30 | 3.6, 5 |
| R-8 | The `demo` pack: one namespaced type with a twin and at least one event reading, one group command that calls a verb of that type and attaches a window | 30 | 1, 4 |

## 1. The slice of this part

What must run through real processes before bundle B freezes (D12 "실제 소비자가 써 본 뒤", interfaces.md 5 "묶음은 한 타입만 보고 얼리지 않는다").

| Id | Driven by | Test file (owner: contract 22 corpus unless noted) | What it gives bundle B and the run semantics |
|---|---|---|---|
| `boot` | `hbs.exe` + real `hbs-sim.exe` | D6.11 S1 (supply, relay, console) | one event stream (`uart.line`), subscribe, barrier before `ign.close`, an event that ends a window early, a polled level with `for 200 ms` in the same window, steps, teardown |
| `cycle` | real simulator | D6.11 S3 (supply, can) | group expansion, `for each` iterations, a call-attached window, an event filter (`frame id=0x123`), a frame before the barrier ("창 이전"), `start`/`stop`/`attach` with an attachment, credit refills (more event messages than the initial credit) |
| `suite` | real simulator | new file of this part (`fixtures/s2/project/tests/suite.hbt`, written by the contract-29 record unit) | file `setup`/`teardown`, three tests; `watch never` with a violation; `let` in and out of a window; `never` passing at a window end; `within D .. T`; `full`; two windows on one action; block-position window; `wait until` pass and timeout; `on fail continue`; `repeat`; a test skipped by `duts`; a holding left at test end released by the engine |
| `demo` | real simulator | contract 30's test file | a pack type's verbs, event stream and twin; a pack group via `call demo.<name>`; recorded with the pack in the header (R-6, R-8) |
| `stream_faults` | replay peer as `hbs-sim.exe` | new file of this part (`stream_faults.hbt`) | what the real simulator never produces: an item before the barrier that would satisfy the `expect`; a sequence gap; a window end without a watermark (`never` and failing `expect` become 판정 불가); a watermark on a clock the run does not use; an item with an unknown member, an unknown `origin`, a value that does not fit; an event message without credit; a `device.subscribe` and a `device.mark` answered with an error; a `log` notification |
| `sim_streams` | simulator test only (as `sim_faults` in stage 1) | none (requests sent one by one) | subscribe with credit 1, the simulator waiting for `device.credit` inside `sim.advance`, mark with nothing pending, a second subscribe of the same stream, credit for an unknown subscription, early stop of `sim.advance` |

Scenario S2 of D6.11 (flash through the debugger twin) depends on **[OD-P-11]** (guard for `destructive` verbs in stage 2). With the recommendation it is the sixth real-simulator scenario `flash`; its files are owned by contract 24's unit (debugger twin, image fixture), and the contract-29 units write only its record and transcript.

The stage scenario the lead runs at the stage end (lead.md 3 step 5) is `boot`.

## 2. Semantics the description documents must state

Statements are numbered so that tests can cite them. "Run clock" is `RunTarget::clock()` (`hbs_engine.md` 2); in stage 2 it is always `virtual`.

### 2.1 Subscriptions

- B1. A stream is one event reading of one endpoint channel. `device.subscribe` names it by `device`, `endpoint`, `stream` (the reading's name, R-1) and `channel`. The request carries no filter and no reading argument: matching is done by the engine (D3: "줄 조립과 스트림 대조는 엔진이 한다. 그래서 창은 한 곳에서만 판정된다").
- B2. The answer gives the subscription id (a string chosen by the adapter). Every later `device.event`, `device.mark` and `device.credit` names it. A subscription id is never reused on a connection.
- B3. The engine subscribes a stream the first time an observer, a watch or a started capture needs it, before it arms that observer, and keeps the subscription to the end of the run. The sketch of D4 has no message that ends a subscription; `device.close` ends all subscriptions of the device **[OD-P-3]**.
- B4. At most one subscription exists per (device, endpoint, stream, channel). A second `device.subscribe` for the same stream is the error `rejected`.
- B5. A twin keeps no buffer for a stream nobody subscribed: items emitted before the subscription are not delivered later (callers must not assume a real instrument behaves so; the barrier exists for that case).

### 2.2 Credit

- B6. Credit counts `device.event` messages, not items **[OD-P-5]**. Each `device.event` consumes one credit of its subscription, with or without items. An adapter with no credit for a subscription sends nothing for it and keeps what it has (bounded on its side; what it drops it must show by a sequence gap, B12).
- B7. `device.subscribe` carries the initial credit. `device.credit` (a notification) adds to it. Credit never expires and is never taken back.
- B8. The host's rule is a host constant, not wire shape: initial credit `STREAM_CREDIT` = 1 per subscription; after the host has handed a message to the engine and the engine's records are appended, it sends `device.credit {credit: 1}` for that subscription. At most `STREAM_BUDGET` = 8 subscriptions per connection; one more is refused before sending (`Input::Subscribed` with `NotSent`, detail kind `stream_budget`). Reason to state with the constants (ST-3): on a device connection a `Normal` message that finds the 16-slot receive queue full ends the connection (`hbs_rpc.md` "받는 쪽 분류"), so the sum of credits outstanding on one connection must stay below `EVENT_CAPACITY` minus the slots replies and faults need. This is what makes D4's sentence true: "스트림은 credit 안에서만 온다. 원격 측정이 safe를 싣는 연결을 넘치게 하지 못한다."
- B9. A `device.event` that arrives for a subscription with no credit, or for an unknown subscription, is a protocol violation: the host stops using the port (`Input::PortLost`, detail kind `credit_exceeded` or `subscription_unknown`, outstanding as it was). Nothing of that message is evidence.

### 2.3 Sequence numbers and barriers

- B10. `seq` counts the `device.event` messages of one subscription from 1, without gaps.
- B11. `device.mark {subscription}` is the barrier of D4: the adapter first sends, as `device.event` messages within credit, everything the device had accumulated for that stream, then answers `{mark_seq, t, clock}`: `mark_seq` is the `seq` of the last message sent for that subscription (0 when none was ever sent). While it waits for credit to finish the flush it does not answer; the host keeps granting credit while a mark is outstanding (D7 "그동안 엔진이 credit을 계속 채운다" applied to the barrier).
- B12. The engine checks continuity: a message whose `seq` is not the previous one plus 1 is a gap. A gap is not an error of the run. It makes the coverage of every observer armed on that stream incomplete from the last good message to the gap message (2.6 E5).
- B13. An item of a message with `seq` at or below the barrier's `mark_seq` is before the window ("창 이전"): it is recorded and never evidence for the observers armed by that barrier (D6.5). "Before the window" is a relation between an item and an observer, not a property of the item: the same item can be inside another window or a watch. The record therefore marks the barrier (`mark` line), not the item.
- B14. The `t` of the mark answer is the adapter's own report and carries a `clock` member. D4's sketch shows `t` without a clock; honesty rule 4 gives every time a clock **[OD-P-2]**. The engine uses its own interval of the exchange (`Input::Marked::at`), never the reported one (D7).

### 2.4 Watermarks

- B15. `through_ns` on a `device.event` means: the adapter has seen everything of this stream up to that time and holds nothing back. The message then also carries `clock`, the name of the clock `through_ns` is on **[OD-P-2]**. A message may carry `through_ns` with an empty `items` list.
- B16. The engine keeps one watermark per subscription, on the run clock: the largest of (a) `through_ns` values received with `clock` equal to the run clock, (b) the engine-clock end of every answered barrier of that subscription (a barrier that flushed everything is a watermark at that instant), (c) in a simulated run, `delivered_through_ns` of every `sim.advance` answered on the connection that carries the subscription (2.5 V3). A `through_ns` on another clock is recorded and not used; how a bench adapter's monotonic stamp becomes the engine clock is contract 32 (D7 "제품의 어댑터 런타임은 읽은 순간을 시스템 공통 단조 카운터로 찍고").
- B17. A `through_ns` lower than one already received on the same clock changes nothing and is recorded as received. Nothing is repaired or reordered.

### 2.5 Virtual time rule, widened (bundle B part of `hbs_wire.md` 6)

- V1. Items of a twin are stamped `t` = [instant, instant], `clock` = `virtual`, where the instant is the virtual time at which the twin produced them.
- V2. Before the simulator answers any request, it sends every pending item of every subscribed stream as `device.event` messages, in the order (instant, subscription open order, emission order), one message per subscription and instant, each with `through_ns` equal to that instant. So an item a verb produces races with that verb's reply and is counted by a window on it (D6.5 "응답과 경주하는 사건도 세고").
- V3. `sim.advance {to_ns}`: the simulator moves time forward to the first instant, not above `to_ns`, at which a subscribed stream gets an item, delivers by V2, and answers `delivered_through_ns` = that instant. With no such instant it answers `to_ns`. With no subscription the answer is always `to_ns` (stage-1 rule 3 unchanged). The answer is a watermark for every subscription on the connection (B16 c) **[OD-P-4]**.
- V4. When the simulator has no credit for a message it must send, it waits for `device.credit`. While it waits it reads the input; a request that arrives is answered after the request in progress, in arrival order. End of input while waiting ends the session as in `hbs_sim.md` 23.
- V5. The host turns `Effect::WaitUntil { at }` into `sim.advance { to_ns: at }`. For the answer `delivered_through_ns` = `x`: `now < x ≤ at` gives `Input::TimeReached { now: x }` after every `Input::Stream` of that advance; anything else is `Input::PortLost` as in stage 1 (`hbs_cli.md` 11.3). `x < at` without a stream message received during that advance is also `PortLost` (detail kind `not_understood`).
- V6. Rule 7 (equal inputs and equal request order give byte-equal output) holds for the output sequence of each side. The host's request order is fixed by B8 and by "one exchange outstanding" (`hbs_engine.md` 4.1).

### 2.6 Judging an event observer in a window

Judgment interval `[js, je]` as D6.5: `[s, d + T]`, or `[d + D, d + T]` for `within D .. T`; `s` = `d` for a call window and a block window.

- E1. Arming happens before the attached line is sent (D6.5): for every stream an observer of the window needs, subscribe if needed (B3), then one `Effect::Mark` per stream, in line order. Only when every mark is answered is the action issued. For a block or call window, arming happens when execution reaches the `within` line; `s` is the engine time after the last mark answer.
- E2. A mark or subscribe that does not end `done` leaves the observers of that stream unarmed: each gets 판정 불가(관측 공백) at once, with the detail on the `mark` or `subscribe` line. The action is still issued (the window has other lines; an `expect` that cannot be observed is not a reason to skip a stimulus the test wrote).
- E3. The evidence interval of an item is `[e, a]` on the run clock: `a` is the instant the host handed the message to the engine; `e` is the item's reported earlier bound when the item's `clock` is the run clock, else the engine-clock end of the barrier. An item counts for a pass only when `[e, a]` lies inside `[js, je]` (D6.5 "통과는 증거 구간이 판정 구간 안에 통째로 들어갈 때만").
- E4. Matching: the engine applies the observer's filter arguments, then the condition on the chosen field (default field by R-1; no comparison means "occurs"). A field the item does not carry, or a value that cannot be compared, makes the line 오류 as a sample that cannot be judged does in stage 1 (`hbs_engine.md` 5.3 second to last item).
- E5. Coverage of `[js, je]` is complete when the watermark (B16) is at or above `je`, no gap (B12) touches a message received after the barrier, and the port is alive. Otherwise it is incomplete.
- E6. `expect`: 통과 at the first matching item inside; a matching item whose interval straddles `je` (or `js` for a delayed window) is 판정 불가(가장자리에 걸침); at `je` with no match: 실패 when coverage is complete, 판정 불가(표본 없음) when nothing at all was observed since the barrier (no item and no watermark), else 판정 불가(관측 공백).
- E7. `never`: 실패 at the first matching item inside; a straddling match is 판정 불가(가장자리에 걸침); at `je`: 통과 when coverage is complete, else 판정 불가 as in E6. A passing `never` (and a passing absence in a watch) whose plan observer carries "stimulus unconfirmed" (R-3, D6.7 "약한 근거") gets the note `stimulus_unconfirmed` on its verdict line. The engine does not derive that flag.
- E8. An item whose origin is 알 수 없음 or 지령(미확인) and that would decide the line makes it 판정 불가(약한 근거) (D6.7). An item with a weak origin that does not match decides nothing.
- E9. `always` and `expect … for` on an event reading do not reach the engine (D6.6: `always … for` and such forms are plan errors, R-3). The engine has no code path for them.
- E10. The window ends when all its lines are decided, or at `je` when it is `full` (D6.5). With V3 an event that decides the last line ends the window at the event's instant.

### 2.7 Level observers: additions to `hbs_engine.md` 5.3

Polling stays the way a level is observed in stage 2; a level judged from a stream (`telemetry`) is not in this stage **[OD-P-6]**.

- L1. `never` on a level: 실패 at the first sample inside that holds; 통과 at the end under the `always` rule (complete coverage, at least two samples), with the same 판정 불가 cases.
- L2. `expect C for D`: the engine looks for a run of consecutive samples that all hold, each asked no later than `p` after the one before, whose first evidence start and last evidence end are at least `D` apart and inside `[js, je]`. 통과 at the last sample of the first such run. At `je` without one: 실패 with complete coverage; a holding run that reaches `je` but is shorter than `D` is 실패 (the hold did not fit); a run of one sample when `D` is shorter than `p` is 판정 불가(표본 부족) (D6.5 "그 길이를 덮는 표본이 둘 이상").
- L3. Delayed window: the first sample is asked at `d + D`; coverage counts from `js` = `d + D`.
- L4. A reading with arguments (`read32 addr=…`, `var name=…`) is read with those arguments in `args` of `device.invoke`. Bundle A already carries `args`; `hbs_wire.md` 3 "읽기 … `args`는 `{}`" is widened by one sentence, no member changes.
- L5. Where a level reading's value is the type's "not known" word (R-4), a condition over it is neither true nor false: the line is 판정 불가(약한 근거). Until contract 24 gives that key, the stage-1 behaviour stands (no meaning read from a word).

### 2.8 Several windows, their order

- W1. All windows under one action are armed before it is sent; they run together; the next node runs when all have ended (D6.5).
- W2. Sampling instants and stream inputs of all open windows and watches are served in time order; at one instant: stream inputs first (they arrived before the time answer, V5), then samples in line order. This fixes the record order the references show.

### 2.9 `watch`

- T1. A watch is armed after the test's setup and disarmed before its teardown (D6.6). Event watch: subscribe, mark at arming. Level watch: samples at arming and every `p` after it; an instant that passed while a call was outstanding is visited late, not skipped (as `hbs_engine.md` 5.3).
- T2. Violation (`never` matches, `always` sample does not hold): verdict 실패 with the violation instant, the body stops, remaining judging lines are 미평가(앞의 실패), teardown runs, also under `on fail continue` (D6.7 "오류와 `watch` 위반은 언제나 정리로 간다"). Flow word `stopped_on_watch`.
- T3. At disarming without violation: 통과 when coverage up to the disarming instant is complete (E5 for events with `je` = that instant, after one closing `Effect::Mark`; the stage-1 coverage rule for levels with at least two samples), else 판정 불가 with the reason.
- T4. Stream data that arrives while no observer is armed is recorded and is no evidence (D8 says so for pause; the same holds between windows).

### 2.10 `let`, `wait until`

- X1. `let` outside a window: one read; the value is recorded on a `let` line with origin, evidence and the reading; a read that does not end `done` is 오류 by context (D6.6 "읽지 못하면 오류").
- X2. `let` in a window: the first sample inside (level) or the first item inside that passes the filter (event). No value at `je`: verdict line with mode `let`: 실패 with complete coverage, else 판정 불가. A `let` that got its value writes no verdict line and is no check: a test with only `let` lines stays 판정 없음 (D6.4 "판정 없이 값만 남기는 측정", D6.7).
- X3. A later `$name` reads the recorded value with its unit and origin; a condition whose right side comes from a weak-origin `let` is 판정 불가(약한 근거). A `$name` whose `let` produced no value makes the line that reads it 미평가(앞의 실패) or 오류 by what stopped it; in `on fail continue` the engine never substitutes a value.
- X4. `wait until C timeout D`: samples at the line and every `p`; proceeds at the first holding sample and writes a `wait` line (lateness = time from the line to that sample is not lateness; the line records `t` and no `late`); at timeout a verdict line with mode `wait_until`, 실패 (D6.6), 판정 불가 when coverage is incomplete. A wait that succeeded is no check.

### 2.11 Scopes, flow, selection

- S1. `enter` and `leave` are written for file setup, file teardown, each test, each step, each iteration of `repeat` and `for each`, and each `call` (so that a result row can say `off_time=1 s`, `37/1000`, D6.8). An iteration's `enter` carries index, count and the loop variables.
- S2. `on fail stop` and `continue`, step-level 미평가, as D6.7. The parent takes the heaviest child (D6.7); the fold does this, the engine only writes lines.
- S3. File setup failure: file teardown runs; every selected test of the file gets `enter` and `leave` with flow `file_setup_failed` and no line in between; the fold gives each 오류 ("파일 준비 실패", D6.7).
- S4. A test skipped by `duts` or `needs` gets `enter` and `leave` with flow `skipped` and the reason (`not_applicable`, `feature_missing`); nothing of it runs, also not its setup. If every selected test of a file is skipped, file setup and teardown do not run.
- S5. Resources of file setup belong to the file scope and stay across tests (D6.7).
- S6. No deadline for a whole teardown exists in the design beyond the words "기한이 있다" (D6.7); stage 1 left it open (`hbs_engine.md` 10). It stays open **[OD-P-13]**; every call keeps its own deadline.

### 2.12 Resources and scope release

- H1. A holding is created by a verb the type declares as the first of a state pair, on (role, channel), and by `start … as h` (R-4, D6.7). It is ended by the pair's second verb, by `stop h`.
- H2. At the end of a scope (test: after teardown; file: after file teardown) the engine releases what the scope still holds, newest first: a state pair by the role's safe verb through the guard, a handle by its stop. Each release is recorded with `release` = `engine` and the fold sets `engine_released` on that test or file (D6.7 "엔진이 해제"를 경고로 기록). A release that does not end `done` is 정리 실패.
- H3. `start` whose action does not end `done`: the handle is recorded as not started; a later `stop h` or `attach h` writes a line with outcome `not_started` and the run goes on (D6.6 last row but two).
- H4. A capture writes the items of its stream, from its start to its stop, to one attachment file while they arrive **[OD-P-8]**; `attach h` adds the line that makes the file part of the result. Engine-side cost per item is constant; nothing is kept in memory until the end.
- H5. The safing at the end of a run (`hbs_engine.md` 5.7) is unchanged and comes after all scope releases.

### 2.13 Guard in stage 2

The guard keeps taking every check from the declarations (`hbs_engine.md` 6, 8.3). Stage 2 adds only checks whose inputs exist after contracts 23 and 24: device ratings against arguments (`hbs_engine.md` 10 "장비 정격과의 비교: 계약 24"), and, by **[OD-P-11]**, the checks that let `destructive` and `unguarded` verbs through on the simulated target. Freshness memory, arming, tokens, undefined verbs counted as `energize` stay with contract 32. Engine-issued releases (H2), watch samples, `let` reads and `wait until` reads all pass the guard (HB-11).

## 3. Contract 29, by unit

Legend as S1-C plan 4: `// S` = skeleton body returns the stage stub; `// real` = delivered working by the contract unit with its test; no mark = plain data.

### 3.1 Unit 29a: device side of `hbs_rpc`, sending from the served side (widens contract 20)

- **Covers.** The adapter side must send `device.event` and `log`; the host must send `device.credit` so that it is not stuck behind queued invokes (D4 queue order: "safe, kick, cancel과 credit, invoke").
- **Surface.**

```rust
impl Server {
    pub fn notify(&self, method: &str, params: Option<&RawValue>) -> Result<Receipt, Error>;       // S
}
#[non_exhaustive] pub enum Lane { Urgent, Flow, Normal }          // send order is the variant order; `Flow` is new
impl Connection {
    pub fn notify_in(&self, lane: Lane, method: &str, params: Option<&RawValue>) -> Result<Receipt, Error>;   // S
}
```

- **Behaviour the document must state.** `Server::notify` writes one notification frame through the same send queue as `respond`, in call order with it; after `close_output` it is `Closed`. `Lane::Flow` has its own send slots outside the 16 (count is a constant with its reason, ST-3; recommendation 8 = `STREAM_BUDGET`, one credit line per subscription can be waiting); the writer takes `Urgent`, then `Flow`, then `Normal`; a frame being written is not interrupted. A full `Flow` lane refuses before sending. `notify_in(Lane::Normal, ..)` equals `notify`. `request_in(Lane::Flow, ..)` is accepted and counts against the normal pending limit (bundle C's `device.cancel` is a notification; no request uses `Flow` in stage 2).
- **Callers must not assume.** That a notification was received; that `Flow` overtakes a frame in progress or an `Urgent` frame; that the served side may send requests (bundle D).
- **Fixtures.** None. This crate knows no method name (interfaces.md 4.10).
- **Tests of the contract unit.** Signature and send-order test in `tests/contract.rs` (as `device_surface_keeps_the_contract_signatures_and_send_order`).
- **Wave package closes.** Process tests under `hbs_testkit::supervise`: a served child sends notifications between replies and the parent receives them in write order; with 16 normal requests queued, a `Flow` notification is the next frame after an `Urgent` one in the peer's journal; `Flow` full refuses before sending; `notify` after `close_output` is `Closed`.
- **Policy.** `Lane` gains a variant between two existing ones: `Urgent < Flow < Normal`. `Lane` is `#[non_exhaustive]`, so no downstream `match` breaks; the document's sentence "변형의 순서가 보내는 순서다" stays true.

### 3.2 Unit 29b: `hbs_wire`, bundle B bodies

#### 3.2.1 Messages

| Method | Direction | `params` | `result` | Class |
|---|---|---|---|---|
| `device.subscribe` | host to adapter, request | `device`, `endpoint`, `stream`, `channel`?, `credit` | `subscription` | host sends `Normal`; adapter intake `Normal` |
| `device.mark` | host to adapter, request | `subscription` | `mark_seq`, `t` [ns \| null, ns], `clock` | `Normal` |
| `device.credit` | host to adapter, notification | `subscription`, `credit` | none | host sends `Flow`; adapter intake `Normal` (dropping it would stall the stream for ever) |
| `device.event` | adapter to host, notification | `subscription`, `seq`, `items` [{`t` [ns \| null, ns], `clock`, `origin`, `data` {field: {`value`, `unit`?}}}], `through_ns`?, `clock`? | none | host intake `Normal` (within credit, B8) |
| `log` | adapter to host, notification | `level`, `text` | none | host intake `Lossy` (D4 "손실 허용") |

- Member order is the order written. `credit`, `seq`, `mark_seq`, `through_ns` are JSON non-negative integers. The message-level `clock` is present exactly when `through_ns` is. `items` is always present and may be `[]`.
- Differences from the D4 sketch, each to be accepted with **[OD-P-2]**: `clock` on the mark result; message-level `clock` with `through_ns`; `origin` on each item (the type gives the ceiling and "어댑터는 낮출 수만 있다", honesty rule 5, HB-25: an item needs a place to say it).
- `data` uses the value spelling of `values` in bundle A without `origin`, `t`, `clock` (those are per item): `value` raw JSON, `unit` for quantities. Decoding against the declared field types is the same function as for `Invoked` values (`value_from_wire`); R-2 adds the new value types to both at once.
- `log.level` is `Known<LogLevel>` with spellings `error warn info debug` (the design names the member, not the values **[OD-P-9]**); `text` is free text.
- Errors use the bundle A error object. `device.subscribe`: unknown device, endpoint or stream is `unsupported` when the type has no such stream and `rejected` otherwise (B4, wrong channel); `device.mark` and a credit for an unknown subscription: `rejected` (a notification gets no answer; the adapter counts it).
- `device.cancel`, `device.kick`, `device.health` stay with bundle C (S1-C OD-17, accepted).

#### 3.2.2 Surface

```rust
pub mod device {
    // Method gains: DeviceSubscribe, DeviceMark, DeviceCredit, DeviceEvent, Log   (ALL: [Method; 13])
    #[non_exhaustive] pub enum MessageClass { Urgent, Flow, Normal, Lossy }     // + Flow, Lossy
    pub enum Direction { HostToAdapter, AdapterToHost }                         // + Copy
    pub enum MessageKind { Request, Notification }                              // + Copy
    impl Method { pub fn direction(&self) -> Direction; pub fn kind(&self) -> MessageKind; }   // real
    pub struct Subscribe { pub device: String, pub endpoint: String, pub stream: String, pub channel: Option<String>, pub credit: u64 }
    pub struct Subscribed { pub subscription: String }
    pub struct Mark { pub subscription: String }
    pub struct Marked { pub mark_seq: u64, pub t: TimeInterval, pub clock: Known<ClockName> }
    pub struct Credit { pub subscription: String, pub credit: u64 }
    pub struct EventItem { pub t: TimeInterval, pub clock: Known<ClockName>, pub origin: Known<Origin>, pub data: Vec<(String, DataValue)> }
    pub struct DataValue { pub value: RawJson, pub unit: Option<String> }
    pub struct Through { pub ns: u64, pub clock: Known<ClockName> }             // the two members `through_ns` and `clock`
    pub struct Event { pub subscription: String, pub seq: u64, pub items: Vec<EventItem>, pub through: Option<Through> }
    pub enum LogLevel { Error, Warn, Info, Debug }                              // + Copy, as_str, parse
    pub struct Log { pub level: Known<LogLevel>, pub text: String }
    // impl Body for Subscribe, Subscribed, Mark, Marked, Credit, Event, Log                    // encode, decode: S
    pub fn data_from_wire(raw: &DataValue, expected: &ValueType, units: &UnitTable) -> Result<Value, ValueFault>;   // S
    pub fn data_to_wire(value: &Value) -> Result<DataValue, WireError>;                                            // S (simulator side)
    pub const EVENT_ITEMS_MAX: usize = 32;                                      // decode refuses more: WrongType { field: "items" }
}
```

- `Method::class()` keeps `device.safe` urgent; `device.credit` is `Flow`; `log` is `Lossy`; the rest `Normal`. The hosts build their `DevicePolicy::classify` from `Method::parse` and `class()`, so the classification lives in one table.
- `WireError::NotInThisStage` and `ValueFault::NotInThisStage` return for the stage (they were removed by S1-12) and leave with the wave package.
- `EVENT_ITEMS_MAX` bounds one line well below `hbs_rpc`'s 256 KiB line limit for items of the declared types; a simulator instant with more items is split into several messages (each costs one credit).

#### 3.2.3 What the document must state, what callers must not assume

- Everything of `hbs_wire.md` 5 ("받은 것을 버리지 않는다") applies to the new bodies: duplicate key at any depth, missing member, wrong type by member name, unknown members by path (`items.0.extra`, `items.0.data.text.quality`), unknown spellings kept in `Known` for `clock`, `origin`, `level`.
- What the host makes of them (contract 21, `hbs_cli.md` 11): a `device.event` with an unknown member, an unknown `origin` or item `clock`, or a value that does not fit the declared field, is handed to the engine as a message whose affected items are "not understood": they are recorded with the raw text, are no evidence, and make coverage of the observers armed on that stream incomplete for that message (OD-41 of stage 1 applied to streams: a reply with an unknown member is not read as fact).
- Callers must not assume: that a subscription delivers what happened before it; that `mark_seq` says anything about time; that `through_ns` is on the engine clock; that items inside one message share an instant outside a simulated run; that `log` lines all arrive; that credit bounds items (it bounds messages).

#### 3.2.4 Fixtures, tests, what the wave closes, policy

- **Reference files (owner contract 29, hand-written):** `fixtures/s2/transcripts/{boot,cycle,suite,demo,sim_streams,stream_faults}.transcript` (and `flash` with OD-P-11), first line `hbs-transcript 1 bundle B`; `fixtures/s2/transcripts/variants.lines`, first line `hbs-lines 1 bundle B`: every member and spelling of 3.2.1 that no session holds (an event with `items` `[]` and a watermark, `t` with `null`, each `LogLevel` and an unknown one, an unknown item member, `through_ns` with clock `adapter`, `channel` absent, `mark_seq` 0, an item with two fields and a quantity).
- **Transcript format.** Unchanged for the replay peer (`hbs_testkit.md` 6.2): a `> ` line is any line the host writes (request or notification), a `< ` line any line the adapter writes (reply or notification); the peer writes the `< ` lines under the k-th `> ` line after it received the k-th line and does not read content. B8 makes the host's k-th line a function of the lines received before it, so the interleaving of a session is unique. `hbs_testkit.md` needs one sentence ("a `> ` line may be a notification and may have no `< ` line; a `< ` line may be a notification"), no code change, hence no widening of contract 47.
- **Tests of the contract unit:** spelling tables (`Method::ALL`, `direction`, `kind`, `class`, `LogLevel`) against hand-written literals; a fixture self-test per reference file (first line, LF, ASCII or UTF-8 without BOM, no tab, every `< ` reply id equals the request above it or the line has no `id`).
- **Wave package (`hbs_wire`) closes:** every `params` and `result` of every bundle B line of the transcripts and of `variants.lines` decodes into its struct and encodes back to the same bytes (lines with unknown members excepted and listed, as in stage 1); `data_from_wire(data_to_wire(v)) == v` for every value type; the pin test of stage 1 gains the five method spellings and the bundle B version lines; `mask_transcript_line` is the identity on every bundle B line.
- **`tools\policy\wire-fields.txt`** (the contract unit, protected entry): `through_ns`, `mark_seq`. **`wire-keys.txt`** (the lead, after the merge, as in stage 1 requests 64, 76, 83): `subscription stream credit seq items data level text` and the record names of 3.3.

### 3.3 Unit 29c: record core, part B (`hbs_record`, `hbs_wire::record`, `hbs_run_store`; widens contract 19)

#### 3.3.1 Line kinds and members

Existing lines keep their member order; new members are appended before `source` in the order written here. Members marked `?` follow `hbs_record.md` 4.1 ("없음은 없다").

| `k` | Change | Members (new ones in the order written) | Rule |
|---|---|---|---|
| `header` | widened | existing; `inputs[].kind` gains the kinds contract 23/24/26 define (R-6); `packs` is theirs too | this part adds no header member |
| `enter` | widened | `scope` gains `file_setup`, `file_teardown`, `step`, `call`, `iteration`; `title` becomes `title`? (present for `test`, for a titled `step`, for `call` = the qualified group name); `iter`? {`index`, `count`?, `vars` {name: value}} for `iteration` | S1 |
| `leave` | widened | `flow` gains `stopped_on_watch`, `skipped`, `file_setup_failed`; `reason`? (with `skipped`: a `SkipReason` spelling) | S3, S4, T2 |
| `subscribe` | new | `stream` (engine id `s<n>`), `reading` (`role.reading`), `t`?, `clock`?, `outcome`, `detail`? | one per subscription; outcome words of `safe_plan` |
| `mark` | new | `stream`, `step` (the `within` line or the `watch` line it arms or closes), `mark_seq`?, `t`?, `clock`?, `outcome`, `detail`? | `mark_seq` only with `done`; `t` is the engine-clock interval of the exchange |
| `event` | new | `stream`, `seq`, `at`, `clock`, `items` [{`t` [ns \| null, ns], `clock`, `origin`, `data` {field: value}} \| {`raw`}], `through`? [ns, clock name] | one per `device.event` handed to the engine **[OD-P-7]**; `at` is the hand-over instant on the run clock; item `t` and `clock` are the adapter's (as read values keep theirs); an item the host did not understand is `{"raw": "<received JSON text>"}`; `through` as received, whatever its clock |
| `let` | new | `step`, `name`, `reading`, `value`, `origin`, `evidence`? [ns \| null, ns], `clock`? | X1, X2 |
| `resource` | new | `step`? (absent for an engine release), `op` (`start` \| `stop` \| `attach`), `handle`, `reading`? (`role.reading`, with `start`), `outcome` (`done` \| `not_started` \| `failed`), `release`? (`engine`), `path`? (with `attach`: `attachments/<handle>.jsonl`), `items`? (with `stop` and `attach`: lines captured), `detail`? | H1 to H4 |
| `action` | widened | `release`? (`engine`) after `detail` | an action the engine issued to release a holding at a scope end (H2); `step` is then the scope's step |
| `read` | widened | `cause` gains `watch`, `let`, `wait_until`; `args`? after `reading` (reading arguments, L4) | |
| `wait` | widened | `late` becomes `late`?; `until`? (`met`) | X4: a `wait until` that was met has `until` and no `late` |
| `verdict` | widened | `mode` gains `never`, `watch_always`, `watch_never`, `let`, `wait_until`; `hold`? (ns, the `for` length) after `window`; `through`? (ns, the watermark on the run clock when the line was decided, event observers only) after `gap`; `notes`? [`stimulus_unconfirmed`] after `reason` | for an event observer `samples` is the number of items inside the judgment interval that passed the filter, and `gap` is absent |

New closed spelling tables: `ScopeKind` (+5), `Flow` (+3), `ReadCause` (+3), `Mode` (+5), `ResourceOp`, `ResourceOutcome`, `VerdictNote`, `WaitUntil`. No `InconclusiveReason` is added: `no_sample`, `observation_gap`, `edge_straddle`, `weak_origin`, `too_few_samples` cover section 2.

#### 3.3.2 Values **[OD-P-10]**

`{"value": …}` with `unit` is a quantity and without is a word, as frozen. Added: a member `as` after `value` (and after `unit`): `{"value":"BOOT OK","as":"text"}`, `{"value":"291","as":"int"}`, `{"value":true,"as":"bool"}`, `{"value":"0102","as":"bytes"}` (lowercase hex, no separator), `{"value":"536870912","as":"address"}` if R-2 makes address its own type. A value without `as` is never read as text. `encode_line` stops refusing these types; `Unencodable` for them (`hbs_wire.md` 8 "쓰지 않는 것") goes away. Reading a quantity whose unit is a pack unit needs the run's unit table: `decode_line` and `encode_line` gain a `&UnitTable` argument (`hbs_wire.md` 12 "팩이 더하는 단위의 기록 줄 읽기: 계약 24, 26"); `hbs_run_store::read_run` takes the table from its caller. This is a signature change of two frozen functions and is listed in section 9.

#### 3.3.3 Surface (additions)

```rust
// hbs_record
pub struct IterInfo { pub index: u32, pub count: Option<u32>, pub vars: Vec<(Name, Value)> }
pub struct SubscribeEvent { pub stream: StreamRef, pub role: Name, pub reading: Name, pub t: Option<TimeSpan>, pub clock: Option<ClockName>,
    pub outcome: LineOutcome, pub detail: Option<Detail> }
pub struct StreamRef(pub u32);                                           // + Copy, Hash; text `s<n>`
pub struct MarkEvent { pub stream: StreamRef, pub step: StepRef, pub mark_seq: Option<u64>, pub t: Option<TimeSpan>, pub clock: Option<ClockName>,
    pub outcome: LineOutcome, pub detail: Option<Detail> }
pub enum StreamItemLine { Understood { t: TimeInterval, clock: ClockName, origin: Origin, data: Vec<(Name, Value)> }, Raw(String) }
pub struct StreamEvent { pub stream: StreamRef, pub seq: u64, pub at: Nanos, pub clock: ClockName, pub items: Vec<StreamItemLine>,
    pub through: Option<(Nanos, ClockName)> }
pub struct LetEvent { pub step: StepRef, pub name: Name, pub role: Name, pub reading: Name, pub value: Value, pub origin: Origin,
    pub evidence: Option<TimeInterval>, pub clock: Option<ClockName> }
pub enum ResourceOp { Start, Stop, Attach }                              // + Copy
pub enum ResourceOutcome { Done, NotStarted, Failed }                    // + Copy
pub struct ResourceEvent { pub step: Option<StepRef>, pub op: ResourceOp, pub handle: Name, pub reading: Option<(Name, Name)>,
    pub outcome: ResourceOutcome, pub engine_release: bool, pub path: Option<String>, pub items: Option<u64>, pub detail: Option<Detail> }
// EventBody gains Subscribe, Mark, Stream, Let, Resource (the enum is #[non_exhaustive])
// Enter gains `iter: Option<IterInfo>` and `title: Option<String>`; Leave gains `reason: Option<SkipReason>`;
// ActionEvent gains `engine_release: bool`; ReadEvent gains `args: Vec<(Name, Value)>`;
// WaitEvent: `late: Option<u64>`, `until_met: bool`; VerdictEvent gains `hold: Option<u64>`, `through: Option<Nanos>`, `notes: Vec<VerdictNote>`

pub struct ScopeResult { pub step: StepRef, pub scope: ScopeKind, pub title: Option<String>, pub iter: Option<IterInfo>,
    pub verdict: Verdict, pub children: Vec<ScopeResult>, pub lines: Vec<LineResult> }
// TestResult gains: scopes: Vec<ScopeResult>, engine_released: bool, file_setup_failed: bool
// RunResult gains: files: Vec<FileResult { input: Digest, setup_failed, cleanup_failed, engine_released }>, attachments: Vec<String>
pub fn fold(events: &[Event]) -> Result<RunResult, FoldError>;         // widened body: S for the new lines (FoldError::NotInThisStage returns for the stage)
```

Adding fields to the frozen event structs breaks struct literals in stage-1 fixtures and tests; the contract unit updates `hbs_record::fixtures` and the stage-1 wave tests that build these structs are updated by the wave packages of the crates that own them (listed in section 5). The bytes of every stage-1 line are unchanged (every added member is optional and absent there).

#### 3.3.4 Fold rules, part B

1. Only an `enter` with scope `test` opens a `TestResult`. Steps, iterations and calls nest inside it and give `ScopeResult`s; a scope's verdict is its heaviest child (D6.7); `checks` counts weighted verdict lines of the body at any depth, watch verdicts included.
2. A `let` line, a met `wait until`, a `resource` line and an `event` line carry no weight. A `verdict` line with mode `let` or `wait_until` carries its verdict's weight.
3. `leave` flow `skipped` gives `Verdict::Skipped(reason)`; `file_setup_failed` gives `Error` with `file_setup_failed`; `stopped_on_watch` decides nothing by itself (the watch's verdict line does).
4. `subscribe` and `mark` lines that are not `done` give no candidate of their own; the observers they failed already carry 판정 불가.
5. A release by the engine sets `engine_released`; it changes neither verdict nor exit code. A release that is not `done` sets `cleanup_failed` (test scope) or the file's `cleanup_failed`.
6. Exit code: a test whose verdict is `Skipped` was not run. Code 3 when no test ran (none selected, or all skipped). A file's `setup_failed` already gives `Error` tests, hence 2. Everything else as `hbs_record.md` 7.
7. `Misplaced` is widened by the path grammar of contract 25 (R-3): a line belongs to the innermost open scope whose path is a prefix of its path; `subscribe`, `event` and step-less `resource` lines may appear anywhere between the header and the tail.

#### 3.3.5 Run store

```rust
impl RunStore {
    pub fn append_attachment(&mut self, handle: &Name, body: &EventBody) -> Result<u64, StoreError>;   // S: creates `attachments\<handle>.jsonl` on the first call, appends one record-shaped line, flushes
}
pub fn read_attachment(folder: &Path, handle: &Name, units: &UnitTable) -> Result<Vec<EventBody>, StoreError>;   // S
```

The attachment file holds `event` lines in the record's line shape: each line is a full record line (same codec, same `source`) whose `n` counts within the file from 0 **[OD-P-8]**. The store never deletes it. Two handles of one run cannot share a name (the plan refuses a second `start … as` of a live handle; a reused name after `stop` appends to the same file with the count continuing).

#### 3.3.6 Fixtures, tests, wave

- **Reference files (owner contract 29):** `fixtures/s2/runs/<id>.run.jsonl` for `boot`, `cycle`, `suite`, `demo`, `stream_faults` (and `flash`); `fixtures/s2/runs/cycle.trace.jsonl` (the attachment of `cycle`); `fixtures/s2/runs/variants.lines` (first line `hbs-lines 1 record`): every new kind, member and spelling no scenario holds (each new flow and scope, `resource` with `not_started`, a raw item, `through` on another clock, each `as` value, `notes`, a `let` verdict that is 판정 불가, `iter` without `count`); `fixtures/s2/digests/runs.txt` under the digest rule contracts 23/26 fix (R-6).
- **Code fixtures:** `hbs_record::fixtures::events_<id>()`, `result_<id>()`, `exit_<id>()` for the five scenarios, `line_variants_b()`.
- **Tests of the contract unit:** spelling tables; `exit_code` table with the skipped rows (real); the self-test that every step reference of `events_<id>()` names a node of contract 25's plan fixture for the same scenario (rule 8 of S1-C plan 5), if contract 25 ships `runnable_<id>()` for them; otherwise this check moves to the engine wave package.
- **Wave packages close:** `hbs_record`: `fold(events_<id>()) == result_<id>()`, `exit_code` for every scenario, the fold rules 1 to 7 each by a table case written from this section. `hbs_wire` (same package as 3.2): every line of the stage-2 records and of `variants.lines` decodes to the matching fixture event and encodes back to the same bytes; all stage-1 record lines still do (pin). `hbs_run_store`: append and read back of an attachment; a run folder with an attachment compared with the reference after `mask_header`; the stage-1 store tests unchanged.

### 3.4 Unit 29d: engine boundary (`hbs_engine.md`; widens contract 21, engine part)

#### 3.4.1 Surface (additions)

```rust
pub struct StreamId(pub u32);                                            // + Copy, Hash, Ord; as_text() = "s<n>", n from 1 in subscribe order   // real
pub struct StreamItem { pub values: Vec<(Name, Value)>, pub origin: Origin, pub t: TimeInterval, pub clock: ClockName }
pub enum ItemIn { Understood(StreamItem), Raw(String) }                  // Raw: the host could not read it against the declarations
pub struct StreamBatch { pub seq: u64, pub items: Vec<ItemIn>, pub through: Option<(Nanos, ClockName)> }
#[non_exhaustive] pub enum Input { /* stage 1 */
    Subscribed { stream: StreamId, outcome: ExchangeOutcome, at: TimeSpan },
    Marked { stream: StreamId, outcome: ExchangeOutcome, mark_seq: Option<u64>, at: TimeSpan },
    Stream { stream: StreamId, batch: StreamBatch, at: Nanos } }
#[non_exhaustive] pub enum Effect { /* stage 1 */
    Subscribe { stream: StreamId, role: Name, reading: Name },
    Mark { stream: StreamId },
    Capture { handle: Name, body: EventBody } }
// EngineError::NotInThisStage returns for the stage; Engine::new and handle keep their signatures
// (what `new` takes if a run holds several files is contract 25's RunnablePlan, R-3)
```

#### 3.4.2 Driving model the document must state

- `Subscribe` and `Mark` are terminal effects like `Call`: exactly one exchange is outstanding at a time, also in stage 2 (parallel safing and cancel stay with contract 32). `Capture` is a non-terminal effect like `Record`.
- `Input::Stream` is the only input that answers no effect. It is accepted any time after `Started` and before `Finished`, for a stream whose `Subscribed` was `done`. `handle` then returns zero or more `Record` and `Capture` effects and no terminal effect; the outstanding exchange stays outstanding. A `Stream` for an unknown stream, or before its `Subscribed`, is `UnexpectedInput`.
- `TimeReached { now }` with `now` below the `at` of the outstanding `WaitUntil` is accepted only when at least one `Stream` input was handled since that `WaitUntil` was issued (V5); the engine then judges and, if it still has to wait, issues a new `WaitUntil`. Otherwise it is `UnexpectedInput` as in stage 1.
- The engine does not know credit (B8 is the host's). It knows `seq` (B12), barriers (B13) and watermarks (B16): they decide verdicts and must be testable with the injected clock (TS-13).
- A decision an event makes is recorded when the event is handled (the verdict line follows the `event` line), but the engine moves to the next node only on the answer of the outstanding exchange. So in a simulated run the window ends at the event's instant (V3); on a bench the wait would run to its end, which contract 32 solves with a cancellable wait. Stage 2 must not preclude that: nothing in the record depends on when the next node starts except its own times.
- Determinism (guarantee 4 of `hbs_engine.md` 8) includes stream inputs: equal inputs in equal order give equal effects.
- What D8 needs later and stage 2 must not preclude: a pause between commands makes windows that span it 판정 불가(창 안에서 일시 정지) and stream data during it is recorded without being evidence. The engine's observers therefore keep "armed" and "counting" apart from "recording" (T4), and `InconclusiveReason::PausedInWindow` stays reserved. Breakpoints move from an observing line to the line the window is attached to; `MarkEvent::step` and `Observer::step` already keep the two apart.

#### 3.4.3 Behaviour

Sections 2.6 to 2.13 are the text of the widened `hbs_engine.md` 5 and 6. The verdict-line table of `hbs_engine.md` 5.4 gains rows:

| Line and result | `evidence` | `value`, `origin` | `samples`, `gap`, `through` |
|---|---|---|---|
| event `expect`, 통과 | the matching item's interval (E3) | the chosen field of that item; its origin | items inside so far; no `gap`; `through` when known |
| event `expect`, 실패 | absent | absent | items inside; `through` (at or above `je`) |
| event `never`, 통과 | absent | absent | items inside; `through` |
| event `never`, 실패 | the matching item's interval | that item's | items inside so far; `through` when known |
| event line, 판정 불가 | absent, or the straddling item's interval | absent; `origin` for 약한 근거 | items inside; `through` when known (below `je` for 관측 공백) |
| `expect … for`, 통과 | from the first to the last sample of the run | the last sample's | samples so far; `gap`; `hold` |
| `let` in a window, no value | absent | absent | as the observer kind |
| watch | as the matching window line; `window` is [arming, disarming or violation] | | |

#### 3.4.4 Process-free cases (written by the wave package from this table, ADR 0026)

| Id | Scripted | To observe |
|---|---|---|
| `event_pass_early` | item at `s + 300 ms`, window 3 s | 통과 at the item; next node starts at that instant |
| `event_before_barrier` | flush of one matching item with `seq` 1, mark answers `mark_seq` 1, no later item, watermark at `je` | 실패; the item is recorded and is not evidence (D6.5, ACC-3.6 "장벽 이전의 밀린 사건이 기대를 만족시키지 못한다") |
| `absence_without_watermark` | `never`, no item, time reaches `je`, watermark below `je` | 판정 불가(관측 공백), never 통과 (ACC-3.6 "워터마크 없는 부재는 통과가 되지 않는다") |
| `absence_nothing_observed` | `never`, no item, no watermark, no barrier answer usable | 판정 불가(표본 없음) |
| `fail_without_watermark` | `expect`, no match, watermark below `je` | 판정 불가(관측 공백), not 실패 |
| `seq_gap` | `seq` 1 then 3 inside the window, watermark at `je` | `never` 판정 불가(관측 공백) |
| `foreign_clock_watermark` | `through` on clock `adapter` above `je` | not used; 판정 불가(관측 공백); the `event` line shows it |
| `edge_item` | matching item handed over after `je` with reported earlier bound inside | 판정 불가(가장자리에 걸침) |
| `unknown_earlier_bound` | item on clock `adapter` right after the action | evidence starts at the barrier end, which is before `s`: 판정 불가(가장자리에 걸침) |
| `raw_item` | a `Raw` item | recorded raw; coverage incomplete |
| `weak_item` | matching item with origin `commanded_unconfirmed` | 판정 불가(약한 근거) |
| `mark_failed`, `subscribe_failed` | each outcome other than `done` | observers 판정 불가(관측 공백); the action is still issued |
| `delayed_window`, `full_window`, `two_windows`, `block_window`, `call_window` | per 2.6 to 2.8 | intervals, order, end instants |
| `hold_*` | L2: run found; run cut by a gap; `D` below `p` | 통과 with `hold`; 실패; 판정 불가(표본 부족) |
| `watch_*` | T1 to T3: violation in the body, in a wait, clean end, incomplete coverage at disarm | flow `stopped_on_watch`, teardown runs under `on fail continue` too |
| `let_*`, `wait_until_*` | X1 to X4 | lines, no check counted |
| `scope_*` | S1 to S5: `on fail continue`, file setup failure, skip, nested loops | enter and leave lines, 미평가 reasons |
| `release_*` | H2, H3: holding left at test end; at file end; release fails; `stop` of a handle not started | `release` lines newest first, 정리 실패, `not_started` |
| `stream_outside_window` | items while nothing is armed | recorded, no evidence (T4) |
| `port_lost_in_stream` | `PortLost` while a mark is outstanding | as `hbs_engine.md` 5.8; armed observers 판정 불가; flow `port_lost` |

- **Callers must not assume** (additions): an event decides the instant the next line is sent; `mark_seq` or reported `t` is used for judging; the engine keeps items (only counts, the first match and the last watermark per observer; memory per stream is constant, AGENTS 11); a `Subscribe` is repeated after a failure; a subscription ends before the run ends.
- **Fixtures of the contract unit.** None of its own (stage 1's `tests/steps/` pattern continues in the wave package). The skeleton keeps the stage-1 engine working: the stage-1 process-free cases must pass unchanged in the contract commit (the new `Input` variants answer `Err(NotInThisStage)`; new plan node kinds make `Engine::new` answer `Err(NotInThisStage)`, which settles S1-11 F5's question for the stage).
- **Wave package (`hbs_engine`) closes:** ACC-2.5 engine part: every row of 3.4.4; the five scenarios run against `hbs_sim::World` as the twin port (dev dependency, as stage 1) and give `hbs_record::fixtures::events_<id>()` (for `stream_faults`: a scripted port); a pack type and a pack group run with the registry fixture of contract 30; property: for random interleavings of `Stream` inputs between effects, a `never` line is 통과 only if the watermark reached `je` and no gap occurred.

### 3.5 Unit 29e: simulator (`hbs_sim.md`; the host part widens contract 44 under contract 29)

#### 3.5.1 World surface this part assumes (owner: contract 24, R-5)

```rust
pub struct TwinEvent { pub role: Name, pub reading: Name, pub at: Nanos, pub values: Vec<TwinValue> }   // origin per value as declared
impl World {
    pub fn next_event_time(&self, limit: Nanos) -> Option<Nanos>;   // the first instant in (now, limit] at which any twin or rule emits
    pub fn take_events(&mut self) -> Vec<TwinEvent>;                // emitted since the last call, in (at, role order, emission order)
}
```

`invoke` and `advance` keep their signatures; both may queue events. Guarantee 4 of `hbs_sim.md` 9 ("`advance`는 나누어도 같다") must hold with events: splitting an advance gives the same events with the same instants. The host, not the world, knows subscriptions: the host advances to `next_event_time`, takes the events, drops those of streams nobody subscribed (B5), and repeats until a subscribed stream got an item or the limit is reached. If contract 24 shapes this differently, V1 to V4 are the requirement, not these two functions.

#### 3.5.2 Host serving (`hbs_sim.md` 20 to 23, widened)

- Session state gains: subscriptions (id `u<k>` from 1 in subscribe order, device, stream, remaining credit, last `seq`), pending items per subscription.
- `device.subscribe`: checks the device, `endpoint` = `twin`, `channel` = `1`, `stream` is an event reading of the role's type (else `unsupported`), not yet subscribed (else `rejected`); answers `subscription` = `u<k>`.
- `device.mark`: V2 first (flush pending within credit, waiting by V4), then `mark_seq` = last `seq`, `t` = [now, now], `clock` = `virtual`.
- `device.credit`: adds; unknown subscription: one stderr line, no answer (it is a notification), keeps serving.
- `sim.advance`: V3. `device.invoke`: V2 before the reply.
- `device.close`: ends the device's subscriptions; pending items are dropped.
- Classification: `device.credit` is `Normal` (not `Lossy` as other notifications in `hbs_sim.md` 20: losing it would stall for ever); the table comes from `hbs_wire::device::Method::class()` plus this one intake override, stated in the document.
- The simulator sends no `log` (determinism, V6).
- Error answers: `hbs_sim.md` 22 gains the rows above; an error answer still changes nothing.
- **Callers must not assume:** the twin buffers before a subscription; the simulator stops an advance for an unsubscribed stream; `through_ns` of a twin is anything but the instant of the message.
- **Reference:** `sim_streams.transcript` and the real-simulator sessions of section 1. Test method as S1-14: the test sends the `> ` lines one at a time and compares the `< ` lines that must follow, byte for byte.
- **Wave package (`hbs_simhost`) closes:** every real-simulator transcript of `fixtures/s2/transcripts/`; the stage-1 transcripts unchanged (subject to R-6); stdin end while waiting for credit ends with code 0 after the earlier answers; determinism across two runs.
- **Wave package (`hbs_sim`, contract 24's surface)**: listed in section 5 because wave 4 names it (D12: "DUT 규칙이 든 쌍둥이 다섯"); its acceptance is ACC-2.5's twin part and is written by the contract-24 part of the plan; this part adds one criterion: the split-advance property with events.

### 3.6 Unit 29f: engine host in `hbs_cli` (`hbs_cli.md` 6.5, 9, 11; widens contract 21, CLI part)

- **Effects and inputs** (added rows of `hbs_cli.md` 6.5):

| Effect | Host sends | Input |
|---|---|---|
| `Subscribe { stream, role, reading }` | `device.subscribe` (`device` and `endpoint` of the role, `stream` = reading, `channel`, `credit` = `STREAM_CREDIT`); remembers `stream` ↔ `subscription` | `Subscribed { stream, outcome, at: [now, now] }`; budget exceeded: `NotSent` without sending (B8) |
| `Mark { stream }` | `device.mark`; while waiting, `device.event` messages are handed over and credit is granted (B11) | `Marked { stream, outcome, mark_seq, at }` |
| `Capture { handle, body }` | `RunStore::append_attachment` | none; a write failure ends the run as a record write failure does (`hbs_cli.md` 8.3) |
| (none) `device.event` received | decode; map `subscription` to `stream`; check credit (B9); decode each item against the reading's declared fields and origin ceiling (`data_from_wire`; an item that fails is `ItemIn::Raw`); `Input::Stream`; perform the returned effects; then `device.credit {credit: 1}` on lane `Flow` | `Stream { stream, batch, at: now }` |
| (none) `log` received | counted; one stderr line per message with a fixed prefix; never in `run.jsonl` (lossy input must not make a record differ between runs) **[OD-P-9]** | none |

- While any exchange is outstanding the host serves the connection's events in arrival order; stream messages that arrived before a reply are handed to the engine before the input for that reply (V5, W2).
- A request from the adapter (bundle D) is answered with the error object `unsupported`; an unknown notification is counted like `log`.
- Reply mapping (`hbs_cli.md` 11) gains `device.subscribe` and `device.mark` rows with the same rule as `device.safe_plan` (`ExchangeOutcome`; a result with an unknown member or spelling is `Unknown(NotUnderstood)` with the raw text).
- Constants (`limits.rs`, each with its reason, ST-3): `STREAM_CREDIT` = 1, `STREAM_BUDGET` = 8.
- Detail words added to `hbs_record.md` 5.4 ("포트를 잃은 이유" and host details): `credit_exceeded`, `subscription_unknown`, `stream_budget`.
- stdout gains nothing from this part except what the CLI contract (R-7) decides for steps and iterations; the verdict words and the stage label rule of `hbs_cli.md` 7 stay. The message table (`hbs_cli.md` 8) gains the Korean texts for the three detail words.
- **Wave package (`hbs_cli`) closes:** ACC-2.5 and ACC-2.6 through processes: `hbs run … --simulated` for `boot`, `cycle`, `suite`, `demo` gives a `run.jsonl` equal to the reference after `mask_header`, the attachment of `cycle` equals its reference, exit codes 0 or 1 as the references say; with the replay peer placed as `hbs-sim.exe`, `stream_faults` gives its reference record and the peer's journal equals the `> ` lines of the transcript (so the credit lines are checked as sent); every stage-1 scenario still gives its stage-1 reference (R-6 decides which bytes).

## 4. Fixtures and reference files of this part

| Files | Owner | Version field | Compared how | Read by |
|---|---|---|---|---|
| `fixtures/s2/project/tests/{suite,stream_faults}.hbt` | 29 (record unit); bytes follow contract 22's corpus rules | `hbt 1` | parsed by contract 22's tests if that part adopts them into its corpus; otherwise read only as run inputs | `hbs_cli`, `hbs_engine` (through plan fixtures) |
| `fixtures/s2/runs/*.run.jsonl`, `cycle.trace.jsonl` | 29 | `record` in the header | header after `mask_header`, other lines byte-equal | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s2/runs/variants.lines` | 29 | `hbs-lines 1 record` | decode equals `line_variants_b()`, encode gives the bytes | `hbs_wire` |
| `fixtures/s2/transcripts/*.transcript` | 29 | `hbs-transcript 1 bundle B` | per line after `mask_transcript_line` | `hbs_wire`, `hbs_simhost`, `hbs_cli` (replay peer script) |
| `fixtures/s2/transcripts/variants.lines` | 29 | `hbs-lines 1 bundle B` | decode and encode back | `hbs_wire`, `hbs_cli` |
| `fixtures/s2/digests/runs.txt` | 29 | `hbs-digests 1` | as stage 1, with the texts hashed | `hbs_files` |

- The rules of S1-C plan 5 hold (hand-made, read-only for wave packages, LF without BOM, invented names, masks are named lists). `fixtures/README.md` gains the `s2` rows (contract unit).
- Private values: bundle B needs no address or serial; `variants.lines` reuses the documentation address range and `EXAMPLE0001` only where a bundle A member is repeated.
- Writing order: the records and transcripts of one scenario are two hand-made forms of one timeline (rule 8 of stage 1). Give 3.3 (records) and 3.2 (transcripts) to one agent or to two agents in sequence, records first. The `hbs_wire` wave package compares the typed events with the bytes before the engine wave package starts.
- DUT profiles, simulation models, bench files, type files and the `demo` pack used by the scenarios are owned by contracts 23, 24 and 30. The contract-29 record unit starts after those files and their digests are merged (records cite digests).

## 5. Wave packages of this part

Ids are placeholders for the lead. Scope of every package, for its crate only: `path crates/<crate>/src/*.rs`, `path crates/<crate>/src/<dir>/**` for implementation directories the brief grants (never `src/fixtures/`), `path crates/<crate>/tests/**`. No protected entry. All N lane.

| Id | Design-12 wave | Crate | Starts after | Extra `crate` entries | Reads | Acceptance | Separate review (ADR 0026) |
|---|---|---|---|---|---|---|---|
| S2-P1 | 1 (pulled forward) | `hbs_rpc` | unit 29a merged | `hbs_simhost`, `hbs_cli` | `hbs_rpc.md` (contract 20 and 29a), `hbs_testkit.md` | 3.1 "wave package closes"; the `Server::notify` and `Flow` stubs gone | yes |
| S2-P2 | 3 (pulled forward) | `hbs_record` | units 29c, contract 25 skeleton | `hbs_engine`, `hbs_wire`, `hbs_run_store` | `hbs_record.md` | 3.3.6 record part | no |
| S2-P3 | 3 (pulled forward) | `hbs_wire` | units 29b, 29c | `hbs_run_store`, `hbs_simhost`, `hbs_cli` | `hbs_wire.md`, `hbs_record.md` | 3.2.4 and 3.3.6 wire part: all stage-2 and stage-1 references byte-equal | yes |
| S2-P4 | 4 | `hbs_sim` | contract 24 merged, wave 2 (`hbs_catalog`, `hbs_bench`) merged | `hbs_engine`, `hbs_simhost` | `hbs_sim.md`, `hbs_catalog.md`, `hbs_bench.md` | ACC-2.5 twin part (contract-24 part of the plan) plus the split-advance property with events | no |
| S2-P5 | 4 | `hbs_run_store` | S2-P3 | `hbs_cli` | `hbs_run_store.md`, `hbs_record.md`, `hbs_wire.md` | 3.3.6 store part | no |
| S2-P6 | 4 | `hbs_engine` | `hbs_plan` full (design wave 3), S2-P2, S2-P4 | `hbs_cli` | `hbs_engine.md`, `hbs_plan.md`, `hbs_record.md`, `hbs_sim.md`, design 6.5 to 6.8 | 3.4.4 "wave package closes" (ACC-2.5 engine part, ACC-2.6 process-free part) | yes |
| S2-P7 | 4 | `hbs_simhost` | S2-P1, S2-P3, S2-P4 | `hbs_cli` | `hbs_sim.md` host part, `hbs_wire.md`, `hbs_rpc.md` | 3.5.2 | yes |
| S2-P8 | 5 (new last wave) | `hbs_cli` | S2-P5, S2-P6, S2-P7, the CLI contract (R-7) | `hbs_simhost`, `hbs_run_store`, `hbs_wire` | `hbs_cli.md` and all of the above | 3.6 (ACC-2.5, ACC-2.6 through processes); the scenario `boot` is the stage scenario | yes |

- D12's stage-2 table names one wave-4 row ("`hbs_engine`과 `hbs_sim` 확장, `hbs_wire` 묶음 B"). This cut keeps its content and makes it eight packages over waves 1, 3, 4 and a last wave 5, for the reasons of S1-C OD-23: the codec compares the two hand-made forms before the engine is written, and bundle B needs `hbs_simhost` and `hbs_cli` as its real consumers before the freeze (ACC-2.8). The lead amends the wave table when the contracts merge **[OD-P-14]**.
- S2-P1 has no dependency on other stage-2 work and can run in wave 1 beside `hbs_script`.
- The last package of each crate removes that crate's `NotInThisStage` variants. After S2-P8 the lead runs `gate.ps1 -Mode full -StageEnd`, runs `boot`, and freezes bundle B.
- If the CLI contract moves `hbs run` options into its own package for `hbs_cli`, that package and S2-P8 touch one crate and must run one after the other; recommend one `hbs_cli` package for stage 2 with both contract documents in its reading list.

## 6. Manifest and policy changes

No crate enters the workspace through this part. The contract-29 package still edits protected files, so it runs alone among packages that touch shared files (interfaces.md 1).

| File | Change | By |
|---|---|---|
| `tools/policy/wire-fields.txt` | add `through_ns`, `mark_seq` | contract unit 29b (protected entry) |
| `tools/policy/wire-keys.txt` | add the bundle B and record part B key names (`subscription stream credit seq items data level text mark_seq through as iter index count vars op handle release notes hold until raw reason` and any name the units add) | the lead, after the merge (as S1-C dec 9.64) |
| `tools/policy/layers.json` | no change. `hbs_engine` keeps `extraDeps ["hbs_record", "hbs_sim"]`; `hbs_simhost` and `hbs_cli` deps unchanged; `testBins` unchanged (`hbs_cli` needs `hbs_simhost`, `hbs_testkit`) | - |
| `crates/hbs_wire/Cargo.toml` | none expected (`hbs_schema`, `hbs_record`, `serde`, `serde_json` suffice) | - |
| `crates/hbs_run_store/Cargo.toml`, `crates/hbs_cli/Cargo.toml` | none expected; if `read_run` takes a `UnitTable`, `hbs_schema` is already a dependency | - |
| `crates/hbs_record/Cargo.toml` | `fixtures` feature forwards to `hbs_plan/fixtures` only if the record fixtures cite plan fixtures; stage 1 avoided that edge (`hbs_record` does not depend on `hbs_plan`), and this part keeps it: no change | - |
| root `Cargo.toml`, `Cargo.lock` | no change from this part; no new external crate | - |
| `fixtures/README.md` | rows for `fixtures/s2/` | contract unit (path entry) |

Scope of the contract-29 package (one package, units in rows, one commit per row, as S1-C dec 2.5): `path` entries `crates/hbs_rpc/src/**`, `crates/hbs_wire/**`, `crates/hbs_record/**`, `crates/hbs_run_store/src/**`, `crates/hbs_engine/src/**`, `crates/hbs_simhost/src/**`, `crates/hbs_cli/src/**`, `fixtures/s2/runs/**`, `fixtures/s2/transcripts/**`, `fixtures/s2/digests/runs.txt`, `fixtures/s2/project/tests/suite.hbt`, `fixtures/s2/project/tests/stream_faults.hbt`, `fixtures/README.md`, `docs/interfaces/{hbs_rpc,hbs_wire,hbs_record,hbs_run_store,hbs_engine,hbs_sim,hbs_cli,hbs_testkit}.md`; `protected` entry `tools/policy/wire-fields.txt`. `hbs_sim.md` is also edited by the contract-24 unit: the two units must not run at the same time, or the lead gives sections 17 to 27 (host part) to this package and 1 to 16 to the other.

Row order: 29a (`hbs_rpc`) and 29c-types (`hbs_record` structs and spellings) first, in parallel; 29b (`hbs_wire` bodies) and 29d (engine boundary) after 29c-types; the reference records and transcripts after contracts 23, 24, 25, 30 are merged (section 4); 29e and 29f (host documents and skeleton edits) last.

## 7. Where the stage-1 deferrals of this area land

| Deferred item (source) | Lands in |
|---|---|
| `device.subscribe`, `device.mark`, `device.credit`, `device.event`, `through_ns` (`hbs_wire.md` 12; `hbs_sim.md` 27; S1-C plan 3.8) | 3.2 |
| `log` (S1-C OD-17: bundle B) | 3.2, 3.6 |
| `device.cancel`, `device.kick`, `device.health` (OD-17: bundle C) | still open for stage 3, contract 33 |
| "Bundle B adds: every event up to `to_ns` is delivered before the reply" (`hbs_wire.md` 6 rule 3) | 2.5 |
| served side sends requests and notifications; lanes for cancel, kick, credit (`hbs_rpc.md` "이 단계에 없는 것") | 3.1 (notifications, `Flow`); requests from the served side and the kick slot: contracts 33, 39 |
| "credit과 스트림 도우미는 호출자에 남는다" (`hbs_rpc.md`) | 3.6 (the host owns credit) |
| stream judging instead of polling, `device.mark` and watermarks (`hbs_engine.md` 10; S1-C OD-12) | 2.6, 3.4 for events; levels from streams: **[OD-P-6]**, open |
| steps, groups, repeat, `let`, `watch`, several windows, delay and `full` executed (`hbs_engine.md` 10) | 2.6 to 2.12, on contract 25's IR (R-3) |
| deadline of a whole teardown (`hbs_engine.md` 10 "정하는 계약이 아직 없다") | still open: **[OD-P-13]** |
| the word `unknown` as "not known" (S1-C OD-44) | key: contract 24 (R-4); engine rule L5 |
| device ratings in the guard (`hbs_engine.md` 10) | 2.13, on contract 24's data |
| debugger regions, image segments, board identity, allow list (`hbs_engine.md` 10: contracts 23, 24, 32) | **[OD-P-11]** |
| freshness memory with invalidation events, channel-selecting calls, `RunTarget::Bench`, ladder, parallel safing, control input | stage 3 (contracts 31 to 33); nothing in section 3 blocks them |
| record lines for `let`, `watch`, repeats, groups, attachments (`hbs_record.md` 10) | 3.3; arming, flags, pause lines: contract 33 |
| `Int`, `Bool`, `Text` record spelling; `Bool` argument on the wire (`hbs_record.md` 4.5, `hbs_wire.md` 12; decisions name contract 24) | 3.3.2 proposes the record spelling **[OD-P-10]**; the `Bool` argument spelling stays with contract 24 (R-2) |
| record lines read with pack units (`hbs_wire.md` 8 "값", 12) | 3.3.2 (unit table argument) |
| `attachments\` not created in stage 1 (S1-C plan contract 19) | 3.3.5 |
| the EOF observable for "the twin becomes safe" (`hbs_sim.md` 23, 27: contract 24 or 31) | not needed by stage 2; still open for contract 31 |
| twin fault modes (TS-19, stage-3 gate) | not in this part; contract 24 or a stage-3 contract, the lead assigns |
| several test files, `--test`, `--tag` (`hbs_cli.md` 15, S1-C OD-42) | CLI contract (R-7); S2-P8 needs it |
| S1-11 F5 (which role a node of a later contract names in `ContextMismatch`) | 3.4.4 (fixtures of the contract unit): unknown node kinds are `NotInThisStage` in the skeleton; the final error shape is contract 25's (R-3) |
| S1-C OD-43 (energize without a setting), S1-8 requests 2 and 3 | contract 25, not this part |

## 8. Open decisions

"Blocks" names the unit or package that cannot be written without the answer.

| # | Question | Options and impact | Recommendation | Blocks |
|---|---|---|---|---|
| OD-P-1 | Do the additions of stage 2 raise `PROTOCOL`, `RECORD_VERSION` or the version lines? S1-C OD-41 (accepted) says any added member raises the version line of the reference files; D12 and interfaces.md 5 freeze bundles one by one inside protocol 1 | (a) nothing rises: bundle B and record part B are the staged growth the freeze schedule foresaw; new reference files carry `bundle B`; a build reads all of it. Stage-1 files stay byte-identical. (b) `record` 2 and `protocol` 2: every stage-1 reference is rewritten in its header and `initialize` lines. (c) `record` rises, `protocol` stays | (a), with the rule written into interfaces.md 5: "a frozen bundle's messages and lines do not change; a later bundle adds methods, lines and optional members without a version step until the public stability statement of stage 7". The optional members added to frozen lines (`title` becoming optional, `as`, `release`, …) are the cost to accept | 29b, 29c |
| OD-P-2 | Three members the D4 sketch does not show: `clock` on the mark result, message-level `clock` with `through_ns`, `origin` on each item | (a) add all three; (b) follow the sketch: times without a clock name on the wire, origin taken from the type; (c) name the stream's clock once in the subscribe result | (a). Honesty rules 4 and 5; each line stays readable alone (hand-written transcripts); the watermark must name its clock because the engine may use it only on the run clock (B16) | 29b |
| OD-P-3 | How a subscription ends | (a) run-long, ended by `device.close`; no new method; items between windows flow and are recorded; (b) add `device.unsubscribe` (a method outside the sketch); (c) widen `device.cancel` in bundle C | (a) for stage 2. With (a) a busy stream costs record lines for the whole run; D7's record is append-only and the budget B8 bounds the rate. Contract 33 can add (c) without touching bundle B | 29b, 29d |
| OD-P-4 | Does `sim.advance` stop at the first instant a subscribed stream gets an item? | (a) yes (V3): windows end early in virtual time as on a bench (D6.5, D14 "창은 … 일찍 끝난다"); the stage-1 host rule "`delivered_through_ns` ≠ `at` is `PortLost`" is relaxed for sessions with subscriptions; (b) always run to `to_ns`: an event-only window decides early but the next line is sent at the window end, so simulated timelines differ from bench timelines; (c) the engine steps virtual time in a fixed quantum | (a). The reply member exists in the D4 sketch because the two times can differ | 29b (rule text), 29d, 29e |
| OD-P-5 | Unit and refill of credit | (a) messages; grant 1, refill 1 per consumed message; budget 8 subscriptions per connection (B8); (b) items, with batches split at the credit edge; (c) messages with a larger grant refilled at half | (a). The receive queue of `hbs_rpc` holds 16 events and ends the connection when a `Normal` message overflows it, so the bound that protects `device.safe` is on messages. Lockstep makes every session's interleaving unique and hand-writable. Throughput on a bench is a host constant contract 32 can change without touching the wire | 29b, 29e, 29f, all transcripts |
| OD-P-6 | Are levels judged from streams (`telemetry`) in stage 2? | (a) no: levels are polled as in stage 1, bundle B's consumer is the event streams of four types and the demo type; (b) yes for `supply.telemetry`: needs a declared stream period, a sample-interval rule on watermarks (D6.5 "표본 간격이 선언한 주기 안"), a twin stream | (a). (b) adds a second judging path with no scenario of D6.11 or D14 behind it; the wire shape already carries level items (`data` with fields), so the freeze does not preclude it. Risk to state at the freeze: bundle B is frozen without a level stream consumer | 29d |
| OD-P-7 | Which stream items go into `run.jsonl` | (a) every message handed to the engine, as `event` lines (3.3.1); (b) only items that decide a verdict; (c) only while an observer is armed | (a). "창 이전" must be drawable (D6.5) and D8 says stream data is recorded even when it is no evidence. Cost: a chatty bus makes long records; captures go to attachments (H4) and the same messages still appear as `event` lines, which is double writing; the lead may prefer (c) plus attachments | 29c |
| OD-P-8 | Format and life of a capture's attachment | (a) `attachments\<handle>.jsonl`, record-shaped `event` lines, written while captured, kept whether or not `attach` is written; `attach` only adds the `resource` line; (b) a text log per type (console lines as text); (c) buffer in memory and write at `attach` | (a). No new format, no unbounded memory, the store never deletes (AR-7). A capture never attached leaves a file that the result does not list; the `resource` line of its `stop` (or engine release) names it, so it is not hidden | 29c, S2-P5 |
| OD-P-9 | `log`: level spellings and where received logs go | levels `error warn info debug` or free text; logs to stderr only, or to a file in the run folder, or into the record | closed spellings kept in `Known`; stderr with a count, nothing in the record or the run folder in stage 2. Persisting adapter logs is decided with contract 32 (bench adapters are the ones that log) | 29b (spellings only) |
| OD-P-10 | Record spelling of text, integer, bool and bytes values, and who owns it (stage-1 decisions name contract 24) | (a) member `as` beside `value` (3.3.2), written by the contract-29 record unit; (b) one key per kind (`text`, `int`, …) instead of `value`; (c) contract 24's unit writes it | (a), owned by 29c: `hbs_record` and `hbs_wire` are this package's crates, and the first lines that need it are event lines. Contract 24 only declares which types exist (R-2). D14's printed verdict line gets its `value` from this (ADR 0027 C4) | 29c, every stage-2 record |
| OD-P-11 | `destructive` and `unguarded` verbs on the simulated target in stage 2 (stage 1 refuses both, `hbs_engine.md` 6.1; D12 puts the guard in stage 3 wave 2) | (a) stage 2 adds the three checks whose data exists after contracts 23 and 24: debugger regions for writes and for `load` (image segments read by `hbs_files`, handed to the engine as data), `[identify]` before the first `destructive` call, `allow_unguarded`; scenario `flash` (D6.11 S2) and the D14 example run; (b) keep refusing until contract 32: the debugger twin runs only its non-destructive verbs in stage 2 and S2 and D14's example are refused at run time with `effect_refused` | (a), restricted to the simulated target (no other target exists before the gate). Without it the stage-2 corpus (D12: "S1~S3, 14장 예제") cannot run. If the lead prefers (b), `flash` leaves section 1 and ACC-2.5 "쌍둥이 다섯" is read as "five twins loaded and their non-destructive rules run" | 29d guard table, the `flash` references, S2-P6 |
| OD-P-12 | How `hbs run --simulated` admits a project pack (`demo`) in stage 2: D4's lifecycle puts 허용 (per PC) before use, and the store for it (`hbs_machine_store`, `hbs pack enable`) is stage 3 | (a) a pack that declares no `run` anywhere (no code, no process) is loaded from `<project>\.hbstudio\packs\` for static checks and simulated runs without the allow step; the header lists it; anything with code, and any bench use, waits for stage 3; (b) pull a minimal allow record into stage 2; (c) ACC-2.6 is closed process-free only (engine and twin with the pack's registry), `hbs.exe` loads only the std pack until stage 3 | (a), written as an ADR because it narrows a design sentence: a simulated session starts no pack process (HB-23) and reads only files the manifest lists. This is a trust rule, so the lead may want the owner's word (section 9). (c) is the fallback that needs no decision | S2-P8 `demo` scenario, contract 30's run references |
| OD-P-13 | Deadline of a whole teardown (D6.7 "기한이 있다") | (a) an engine constant per teardown scope, exceeded → remaining nodes not run, 정리 실패, end safing still runs; (b) leave to contract 32 with the ladder | (b). In a simulated run every call returns at once and the per-call deadline bounds a broken simulator; the constant matters on a bench | nothing in stage 2 |
| OD-P-14 | Wave cut of this part (section 5) against D12's single wave-4 row | (a) as section 5: `hbs_rpc` in wave 1, `hbs_record` and `hbs_wire` in wave 3, engine, sim, store and simulator host in wave 4, `hbs_cli` in a wave 5; (b) the row as printed with an inner order | (a) | the schedule, not the contracts |
| OD-P-15 | Under which contract number the widenings of 19, 20, 21 and 44 (host part) are registered | (a) all as units of contract 29, with interfaces.md 3.3 row 29 listing the crates `hbs_wire`, `hbs_rpc`, `hbs_record`, `hbs_run_store`, `hbs_engine`, `hbs_simhost`, `hbs_cli` and the documents they widen; (b) new numbers 48 and up | (a): one package freezes together at the end of stage 2 (bundle B and its run semantics) | interfaces.md only |

## 9. Follow-ups for the lead, and what may need the owner

Lead (documents and policy, not the agents):

1. interfaces.md: row 29 (OD-P-15), section 4.10 (the served side sends notifications; lane `Flow`), section 5 (the growth rule of OD-P-1).
2. Design amendments with one decision record: D4 sketch (the three members of OD-P-2; credit counts messages; no unsubscribe), D7 "시뮬레이션과 사전 점검" (early stop of `sim.advance`, OD-P-4), D12 stage-2 wave table (OD-P-14), D14's verdict line (`value` with `as`, OD-P-10) and its `step:1` segment once contract 25 fixes the spelling.
3. `wire-keys.txt` after the merge (section 6).
4. Cross-part reconciliation before the units start: R-1 to R-8, in particular R-5 (world surface), R-6 (does the registry digest change the stage-1 references, and which unit rewrites them: recommended contract 24's unit, as a content-only change that raises no version line, S1-C plan 5 rule 4), and the split of `hbs_sim.md` between two units.
5. The signature change of `hbs_wire::record::{encode_line, decode_line}` and `hbs_run_store::read_run` (unit table argument, 3.3.2) touches functions frozen with the record core; it is a change of Rust surface, not of bytes. Confirm it is covered by OD-P-1's rule or list it as the one contract change of bundle A's crates.
6. Briefs: S2-P6 gets D6.5 to D6.8 and D8 (what not to preclude) as required reading; S2-P7 and S2-P8 get S1-C dec 9.61 (sorted envelope keys) and the lockstep rule B8 under "추측 금지"; the engine's process-free cases of 3.4.4 are acceptance text, not fixtures.
7. Tools: the gate's stage-end check should also count `NotSupportedYet` (S1-C OD-45, still open); this part adds no new marker.
8. At the freeze: record in the decision file that bundle B freezes without a level-stream consumer (OD-P-6) and without a bench clock mapping for watermarks (B16), both named as stage-3 work for contract 32.

Owner:

- None of O1 to O9 is touched. O9 (after a failed expectation: stop and clean up; `on fail continue` changes it) is implemented as recommended (2.11 S2). O5 (no mixed runs) is respected: every subscription of a simulated run is on the one simulator connection.
- OD-P-12 option (a) relaxes the trust step of D4 for code-free packs in simulated runs. It is a design change about trust; by lead.md 13 the lead decides whether to ask. Option (c) needs no one.
- OD-P-11 option (a) lets `destructive` verbs reach a twin before the stage-3 safety gate. No device can be reached (the bench target does not exist before the gate, HB-22), so this is within the lead's authority; it is named here because it touches AGENTS section 3.
- Design changes that need an ADR but not the owner: OD-P-1, OD-P-2, OD-P-4, OD-P-5.
