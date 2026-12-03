# REV-DBG-N 보고
- rev: 24 | package: REV-DBG-N | status: blocked
- branch: pkg/REV-DBG-N | commit: 4025496bb3e5a591b597c8aac6a76432f78cc46f | gate: FAIL

The work is finished, but one test outside the package's scope now fails, so the core gate is FAIL. The scope has to be widened by one file (see 「리드에게 요청」 1).

## 변경 요약
- **hbs_bench**
  - `descriptor::rsp::decode_rsp_peer` now decodes the RSP peer table, following 36.2.
  - Two fields were added to `CallOrder`: `declarations_range` and `prime_range`. A finding about a whole order or a missing prime position stands at these ranges.
  - `block_bytes` is a new public function.
  - `DescriptorKind::NotInThisStage` is removed.
  - Shared schema reading: `decode::param_schemas`.
- **hbs_plan**
  - New `validate_rsp_peer(peer, types, groups, units) -> Decoded<RspBinding>`, with `RspBinding` and `GivenValue`.
  - Settings and target values are read with `read_setting_value`; call inputs with `read_typed_value`.
  - All findings are `template-type`. A driver that does not implement `debugger@1` alone gets one finding, at `framing`, and nothing else.
- **hbs_link**
  - `ConformanceRequest.descriptor` is replaced by `peer: TestPeer`:
    - `TestPeer` is `Descriptor(Box<Descriptor>)` or `Rsp(Box<RspTarget>)`.
    - `RspTarget` holds `peer`, `settings`, `target`, `inputs: Vec<GivenArgument>` and `blocking`.
  - New `conformance/peer_rsp.rs` (`VirtualTarget`). It computes frames, checksums, escapes and acknowledgments itself, from the closed packet list, and gives the refusal word for each case.
  - `connection.rs`:
    - New `BytePeer` (descriptor or RSP).
    - A held answer needs no acknowledgment (`kept`).
    - New `until_answer_or_write`.
  - New `runner/rsp.rs`:
    - The given values come before the selection rule, with source `pack conformance input`.
    - Calls follow `[order]` and `[order].prime`.
    - Error cases: `bad_checksum` and `no_stop_reply` are added. A resent request fails at once.
    - Safety bytes come from the RSP rule. The run state is compared with the twin (model observation).
    - The blocked call on a running target uses a console-output barrier (decision 1).
  - Branches added to `calls`, `opening`, `safety`, `streams` and `preparation`.
- **hbs_driver_gdb**
  - `target::Route` (Tcp or Tunnel) and `TunnelChannel`; `tunnel.read` now reaches the session.
  - New `Session::safe_detach`, using the `lost_query_while_halted` flag.
  - Two tunnel-only constants: `TUNNEL_SAFE_REPLY` (2 s) and `ANSWER_MARGIN` (100 ms). The TCP route is unchanged.
- **hbs_cli**
  - `src/packs/testing.rs`:
    - Chooses the peer decoder from `framing.kind`, then runs the binding check.
    - Gives the twin a Sim model input; the generated DUT profile names it with `sim = "conformance.sim.toml"`.
    - The refusal text for an executable driver without a peer is the new one.
  - `projection::rsp_model` and `profile(types, model)`.
- **Template `rsp_debugger`**
  - Carries the hand pack's `[driver.test_peer]` unchanged.
  - New `conformance-target.toml`, added to `files`.
- **Vectors**
  - `rsp_hand_bytes` moved into `conformance/debugger@1.vectors`.
  - The digest in `templates.digests` is now `sha256:0e2ceb875f…`; the file version is unchanged.
  - The `debugger_state` tests of `hbs_driver_t32`, `hbs_simhost` and `hbs_driver_gdb` now read only the first vector of that file.
- **Fixtures**
  - Added: `rsp-twin.transcript` and `twin-memory.sim.toml` (written by hand).
  - `rsp-bytes.vectors` removed (moved).
  - `rsp-eof-no-halt.transcript` corrected (decision 8).
- **Docs:** conformance.md, hbs_bench.md, hbs_plan.md, hbs_link.md, hbs_driver_gdb.md, hbs_driver_t32.md, hbs_cli.md, the manual's 「디버거 팩」, functional-spec.md, code-map (README, pure, io), fixtures/README.md.

## 수용 기준별 근거
1. All 24 decode cases give their exact kind, layer and place: `hbs_cli` `packs::testing::tests::each_decode_case_has_exactly_its_hand_findings_in_order` (17 structure findings, 8 binding). `NotInThisStage` is removed.
2. The peer answers `rsp-peer.cases` line by line (72 exchanges, 2 notes, 7 refusals, 3 observations): `hbs_link` `conformance::peer_rsp::tests::the_virtual_target_answers_each_hand_case_line_by_line`, plus five more tests.
3. The template folder with the built `hbs-driver-gdb.exe` and the real `hbs-sim.exe` gives Base and SafetyEof `자기 시뮬레이션과 일치`, `rsp_hand_bytes` included. No port is opened: `tests/pack_commands/rsp.rs::the_rsp_template_matches_its_virtual_target_for_base_and_safety`.
4. The four wrong drivers each fail with their own text, and the two that keep the rules pass with their notes: `conformance::runner::tests::rsp` (four tests).
5. A wrongly declared copy fails at the twin comparison: `a_copy_whose_given_write_overlaps_a_read_fails_the_independent_twin` (`declared_base` fails at read16, Base is `선언됨`).
6. `rsp-safety.cases` (8 lines): bytes and end states match, `the_safety_bytes_and_end_states_are_the_hand_safety_cases`. The detach after a lost reply: `session::tests::the_safe_detach_after_a_lost_query_runs_only_from_a_confirmed_halt`.
7. TRACE32 is refused with the new text, exit 2, no record: `the_trace32_template_is_refused_with_the_result_of_having_no_peer`. The existing `code_adapter` test still passes (the old text is the head of the new one).
8. The existing `native` and `template` tests of the gdb driver pass (gate tests stage).
- Core gate: FAIL. The only failure is `hbs_view_bench` `setup::tests::a_copied_debugger_template_ends_the_missing_pack_guidance`, which is outside the scope (see below). Clippy passed, and every other selected crate's tests passed in the same run.

## 설계 결정과 이유
1. **Console-output barrier.** The contract says a blocked call that writes nothing (`wait_halt` on a running target) is sent and then stdin is closed. But the adapter handles the end of input (a loss) before a request still queued, so the call may never start. The noninterruptible grace check then failed for real. So the virtual target sends one `$O68627320636f6e666f726d616e63650a#03`, and the driver's `+` (its only write) proves the call is reading the tunnel before EOF.
2. **The twin starts halted.** The virtual target starts halted, but the `debugger@1` twin starts `disconnected`. The Sim model therefore also carries `[initial.r0_0] state = "halted"`, by the declared correspondence. Without it the leave position and the vectors after a reopen disagree.
3. **After the explicit safety, only the confirming reading is compared.** For RSP, only the safe verb's `confirmed_by` reading is compared with the twin, then the run state. A detached target refuses memory readings, so they are not confirmations.
4. **Held answers need no acknowledgment (`kept`).** Without this, the lost reply of a blocked query refuses the `$D#44` after it.
5. **`TUNNEL_SAFE_REPLY` (2 s).** After EOF no answer can come, so without this bound a safety item over the tunnel waits out the whole EOF deadline.
6. **`ANSWER_MARGIN` (100 ms).** The driver has to answer before the adapter's own deadline answer, or the raw bytes of `malformed` are lost.
7. **The wrong-state copy (criterion 5).** The twin's memory comes from the same declaration, so a changed declared state cannot disagree with it. The copy therefore puts a given write (write64) on the address a later read reads, which conformance.md itself names as an observed failure.
8. **The `rsp-eof-no-halt.transcript` fixture was corrected.** The open's safe plan of revision 0 was missing, so the stored revisions did not match the runner. One line was added and the rpc numbers after it moved by one. This changes a contract fixture.
9. Two smaller choices:
   - A preparation refusal is `LinkErrorKind::NotAllowed`, as a refusal of the run's preparation (`hbs_link.md`).
   - A path setting is sent to the driver in its written form `'…'`.
10. The `TestPeer` variants are boxed because of clippy's `large_enum_variant`.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2425 file(s) from 58 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 751 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] FAIL [tests]: cargo test failed (exit 101)
```
The failing test: `setup::tests::a_copied_debugger_template_ends_the_missing_pack_guidance` (left: None, right: Some((true, NotEnabled, 1))).

## 계약과 다른 점, 남은 것
- Decisions 1–4 and 8 above differ from or add to the contract. They are recorded in conformance.md and the other docs.
- Not changed because outside the scope: `docs/architecture/interfaces.md` line 219 and ADR 0068 still say the byte vector "will move".

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **Widen the scope by one file:** `path crates/hbs_view_bench/tests/setup/mod.rs`. Its `debugger_rig` (around line 939) copies the template's files but not `conformance-target.toml`, which the template now lists, so the pack no longer reads. The fix is one more entry: `(".hbstudio/packs/example.rsp_debugger/conformance-target.toml", include_bytes!("../../../../templates/rsp_debugger/conformance-target.toml").as_slice())`. Then the gate needs to run again.
2. Confirm the correction of the contract fixture `rsp-eof-no-halt.transcript` (decision 8).
3. Fix `interfaces.md` line 219 and ADR 0068 (both still say the byte vector will move).
4. Where the separate review should look:
   1. The detach after a lost reply:
      - `crates/hbs_driver_gdb/src/session.rs`: `Session::query`, `Session::safe_detach`.
      - `crates/hbs_driver_gdb/src/backend.rs`: the `safe_item` disconnect branch, `TUNNEL_SAFE_REPLY`, `ANSWER_MARGIN`.
      - That a tunnel address cannot be made on the product path: `target.rs` `open`, where `Route::Tunnel` comes only from `TunnelAddress::parse`.
   2. Independence: `crates/hbs_link/src/conformance/peer_rsp.rs` (its own `frame`, `checksum`, `VirtualTarget::packet`/`answer`) does not call `hbs_driver_gdb` or `debugger_layout`.
   3. Wrong answers made only from the held answer, and the resend check: `runner/rsp.rs` `wrong_answer`, `rsp_fault_wait`, `rsp_fault_answer`; `connection.rs` `until_answer_or_write`.
   4. After EOF: `runner/rsp.rs` `observe_run_state`, `rsp_safe_bytes`, `rsp_blocked_call` (the console barrier); `peer_rsp.rs` `safe_bytes`, `kept`, `console`.
   5. Given values come before the selection rule and do not leak into device defaults: `runner/rsp.rs` `given_first`, `given_input`; `calls.rs` `parameters`; `preparation.rs` (`rsp`, selection skipped for given parameters).
   6. The twin memory projection is computed apart: `crates/hbs_cli/src/packs/projection.rs` `rsp_model`, checked against `fixtures/s14/debugger/twin-memory.sim.toml`.
   7. The refusal text names no reason from the driver's name: `crates/hbs_cli/src/packs/testing.rs` `run` (the first refusal).

REPORT REV-DBG-N 4025496bb3e5a591b597c8aac6a76432f78cc46f gate=FAIL

## 범위 넓힌 뒤 (J185, 주도 세션 기록)
- `hbs_view_bench` 시험의 템플릿 복사에 `conformance-target.toml`, `interfaces.md` 219행과 ADR 0068 결정 8·결과를 고침(d77669b1). 핵심 gate PASS.
- REPORT REV-DBG-N d77669b1b92bb2be4fa94220667437b76963cf45 gate=PASS
