Instruction-Rev: 9
# T030 r3 보고

- task: T030-inspect-contract | round: 3 | status: done
- branch: task/T030-inspect-contract | commit: 0710ec407fbb85f2146c6460a76cf134ca0a19d9 | gate: PASS
- base: 194c6f1b829a701a2bc9de8ddabf5dfaa29ef2ba

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 변경 요약

- r2 커밋 74ca1fcdd351b9c63f9a4f0d315d4e8414e93564 뒤에 별도 커밋했다. rebase와 기존 커밋 재작성은 없다.
- F1을 수정했다. `mcp-no-tools`에서 준비가 끝난 뒤 대역이 ping 응답을 실제로 받은 사실을 확인한다. 준비 직후 `end_reason()`을 한 번 읽던 검사는 제거했다.
- 대역의 `tools/list` 응답 뒤 경계 알림과 ping을 보내고, 맞는 빈 응답을 받으면 수신 확인 알림을 보낸다. 대역 자신의 계약을 README 259행·331~341행에 기록했다. 실제 hilbench의 동작을 주장하지 않는다.
- 해석기 소스는 I8 재현 때만 임시 수정했고 원래 바이트로 복원했다. 커밋 뒤 git status --short 출력은 비어 있다. 최종 변경은 대역의 README, `src/mcp.rs`, `tests/inspect_contract.rs`, `tests/mcp.rs` 네 파일이다.

## 수용 기준별 근거

시험 파일은 `crates/hbs_hilbench_double/tests/` 아래다. 최종 gate에서 기존 기준과 이번 수정 기준을 함께 확인했다.

| 기준 | 근거 |
|---|---|
| r3 결정 1·3, 원 기준 3 | `inspect_contract.rs`의 `drive_to_boundary`·`confirm_ready_input`·`exercise_scenario`: 준비 반환 뒤에만 ping을 처리하고, 대역의 수신 확인을 얻은 뒤 close·회수·exit 0 단정 |
| r3 결정 2 | 아래 I8 주입 시험: `mcp-no-tools` 행의 새 단정 실패, exit 101. 해석기 원본 SHA-256 일치 확인 |
| r3 결정 4 | README의 대역 전용 순서 계약과 `mcp.rs`의 같은 세션 시험. 클라이언트 ping 응답을 경계로 삼아 수신 확인의 조기 방출도 거절 |
| r3 결정 5 | 최종 git 변경 목록에 `hbs_hilbench` 없음 |
| 원 기준 1·2 | 기존 `Double::new/request`, `assert_ready/record/inspection`: 한글·공백 경로, 네 argv·CWD, 도구와 개정, 오류·위치·잘림·성격·원문·근거, capabilities 표시 |
| 원 기준 4·5 | `every_mcp_scenario_obeys_the_independent_inspection_contract`: 아래 30행, MCP와 검사 해석의 오류 층 구분 |
| 원 기준 6·7 | 정상 세션의 잘못된 검사 경로 거절 후 정상 검사, `invalid_executables_are_rejected_before_any_mcp_process_launch` |
| 원 기준 8 | 모르는 시나리오의 준비 NoResponse, stderr 원문, stdout 없음과 exit 64 |
| 원 기준 9·10 | 기존 `mcp-ping`의 두 동기 검사 호출과 -32002, `mcp.rs`의 같은 객체 중복 키 검사 유지 |
| 원 기준 11 | 어긋남 표: 없음 |
| 원 기준 12 | 아래 프로세스·시간·시험 폴더 확인 |
| 원 기준 13·14 | 보고서·시험 머리의 미검증 문구, gate 개발 전용 의존 검사와 아래 cargo tree |

## 시나리오별 결과

모든 행의 준비·검사 결과 기대는 r2와 같다. 공용 세션 근거는 접점 7 §9.5·§10.6의 합집합 51개(문서 명시 23·가정 28), 검사 근거는 §9.5의 26개(문서 명시 12·가정 14)이며 모두 미검증 상태와 순서를 대조한다. 별도 표기 외 종료는 명시적 close 뒤 exit 0, stderr는 비어 있다.

| 시나리오 | prepare | 검사·관측 |
|---|---|---|
| normal | SessionReady | Inspection, 오류 둘·위치·원문, NotTruncated, LimitedStatic, build NotProvided. start/get/cancel은 각각 ToolAbsent, CLI capabilities는 scenario normal |
| mcp-no-tools | SessionReady, inspect Err(ToolAbsent) | 검사 Unavailable/ToolAbsent, 빈 목록 보존. **r3 보강: 준비 반환 뒤 ping 수신 확인을 얻고 명시적 close로 회수** |
| mcp-no-path | SessionReady, inspect Err(ArgumentAbsent) | 검사 Unavailable/ArgumentAbsent("path"), 전체 목록 보존 |
| mcp-extra-required | SessionReady, inspect Err(UnsupportedRequired) | 검사 Unavailable/UnsupportedRequired, placeholder-required 보존 |
| mcp-duplicate-properties | SessionReady, inspect Err(Shape) | 검사 Unavailable/Shape(DuplicateKey path), $[0].inputSchema.properties와 원문·발췌 |
| mcp-extra-tool | SessionReady | 정확한 검사 도구 선택, 정상 Inspection |
| mcp-non-text | SessionReady | Invalid, envelope 자리 형태 오류 |
| mcp-two-content | SessionReady | Invalid, envelope 자리 형태 오류 |
| mcp-tool-error | SessionReady | ToolFailure, 안의 Envelope code/message 원문 |
| mcp-tool-error-text | SessionReady | ToolFailure, 안의 InvalidJson과 원래 text |
| mcp-busy | SessionReady | Envelope, busy와 message 원문 |
| mcp-unknown-error | SessionReady | Envelope, 모르는 자리표시 code와 message 원문 |
| mcp-schema-2 | SessionReady | Invalid/UnknownSchema, 2 원문 발췌 |
| mcp-duplicate-envelope | SessionReady | Invalid/Shape(DuplicateKey ok), 객체 경로 $ |
| mcp-duplicate-data | SessionReady | Invalid/Shape(DuplicateKey errors), 객체 경로 $.data |
| mcp-duplicate-result | SessionReady | Mcp(InvalidResult/DuplicateKey isError), result |
| mcp-duplicate-content | SessionReady | Mcp(InvalidResult/DuplicateKey text), result.content[0] |
| mcp-null | SessionReady | Invalid/Null, $.data.truncated |
| mcp-extra-keys | SessionReady | Inspection, 모르는 키 허용 |
| mcp-no-message | SessionReady | Inspection, message 없는 Location과 원문 |
| mcp-location-type | SessionReady | Invalid, $.data.errors[1].tc와 해당 객체 발췌 |
| mcp-truncated | SessionReady | Inspection/Truncated |
| mcp-no-truncated | SessionReady | Inspection/Unknown |
| mcp-empty-errors | SessionReady | Inspection/빈 목록, LimitedStatic·build NotProvided |
| mcp-ping | SessionReady | 첫째 Inspection, 둘째 Mcp(Rejected -32002), ping 응답 사건 하나 |
| mcp-silent | SessionReady | stdin 닫기 뒤 Mcp(NoResponse), exit 0 |
| mcp-exit | SessionReady | Mcp(NoResponse), exit 17 |
| mcp-rpc-error | SessionReady | Mcp(Rejected -32000), 원래 Message |
| mcp-init-error | Unavailable/Mcp(Rejected -32602) | 초기화 원문 보존, 검사 미호출 |
| mcp-unknown-scenario | Unavailable/Mcp(NoResponse) | stdout 없음·stderr 실행 이름 원문·exit 64 |

## 어긋남

없음. 수정 대상은 계약 시험의 관찰 방법이며, 원래 해석기와 대역의 검사 결과가 가정 행에 어긋나는 결함은 발견하지 못했다. I8은 시험을 검증하기 위한 임시 변이다.

| 시나리오 | 조작 | 행 | 해석기의 결과 | 대역의 출력 | 판정 | 처리 |
|---|---|---|---|---|---|---|
| 없음 | — | — | — | — | 어긋남 없음 | 시험의 수명 관찰 보강 |

## 설계 결정과 이유

1. `tools/list` 응답 → `notifications/placeholder-ready-boundary` → `placeholder-ready-ping` 순서를 대역이 보장한다. 목록·검사 응답 fixture는 바꾸지 않았다.
2. 준비 driver는 future를 먼저 poll한다. 경계 알림을 소비했다면 준비가 반환할 때까지 사건 스트림을 더 poll하지 않는다. 목록 응답이 future poll과 event poll 사이에 도착하더라도 ping은 경계 뒤라 먼저 처리될 수 없다. 준비가 경계 알림보다 먼저 반환하는 순서도 안전하다. 이후 ping은 준비 반환 뒤에만 처리된다.
3. 준비와 로컬 검사 거절 뒤 사건 구동을 재개한다. 대역은 맞는 ID의 빈 ping 결과를 실제로 받은 뒤에만 `notifications/placeholder-ready-confirmed`를 보낸다. 로컬 쓰기 성공이나 종료 상태의 순간값 대신 수신 확인을 증거로 쓴다.
4. I8이면 준비 반환 전에 입력이 닫혀 경계 뒤 ping에 답할 수 없다. 시험은 확인 알림 없이 사건 EOF를 받아 false를 보관하고, 명시적 close·사건 소비·자식 회수를 끝낸 뒤 실패한다. sleep, 타이머, 생존 여부 관찰, 재시도, 강제 종료가 없다.
5. `mcp.rs` 자체 시험도 같은 시나리오의 기존 프로세스 안에서 경계·ping·확인을 읽는다. ping 응답을 보내기 전에 클라이언트 ping(20)의 응답을 확인하므로 대역이 확인 알림을 미리 방출하면 순서 단정이 실패한다. 새 시나리오·프로세스는 없다.

## I8 변이 확인

`crates/hbs_hilbench/src/session.rs`의 준비 성공 갈래에 다음만 임시 삽입했다. ready 대입과 성공 반환은 유지했다.

```rust
if ready.inspect.is_err() && ready.start.is_err() && ready.get.is_err() && ready.cancel.is_err() {
    self.client.close_stdin();
}
```

자기 worktree에서 `. .\ops\env.ps1` 뒤 실행한 명령:

```text
cargo test --locked -p hbs_hilbench_double --test inspect_contract every_mcp_scenario_obeys_the_independent_inspection_contract -j 4 -- --exact --nocapture
```

- cargo 종료 코드: **101**. libtest **19.51초**, 빌드 포함 명령 경과 **27.2489392초**.
- 실패한 시나리오는 **mcp-no-tools** 하나다. 나머지 29행도 끝까지 실행했다.
- 실패 위치: `tests/inspect_contract.rs:823:21`(개별 행), `:675:5`(행 집계).

실패 출력:

```text
mcp-no-tools: double must receive the post-prepare ping reply before explicit close
contract failures: ["mcp-no-tools"]
test every_mcp_scenario_obeys_the_independent_inspection_contract ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 19.51s
error: test failed, to rerun pass `-p hbs_hilbench_double --test inspect_contract`
T030_R3_I8_EXIT=101
T030_R3_SOURCE_RESTORED=True
```

`finally`에서 처음 저장한 원본 바이트 배열로 복원하고 전후 SHA-256 일치를 확인했다. 복원 직후 `git status --short`:

```text
 M crates/hbs_hilbench_double/README.md
 M crates/hbs_hilbench_double/src/mcp.rs
 M crates/hbs_hilbench_double/tests/inspect_contract.rs
 M crates/hbs_hilbench_double/tests/mcp.rs
```

변이 실행 뒤 이 worktree의 target 실행 파일 경로에 속한 잔존 대역 프로세스는 0개였다. 해석기 변경은 커밋에 들어가지 않는다.

## 프로세스 수와 시험 시간

- `inspect_contract.rs`: MCP 30개 + 정상 사본 capabilities CLI 1개 = **31개**. 실행 전 거절 시험은 0개다.
- `mcp.rs`: 기존과 같은 **44개**. 새 메시지는 기존 `mcp-no-tools` 세션에서 처리한다.
- 이번 회차에 추가한 프로세스 수 **0개**. T030이 원 기준에 추가한 수는 r1·r2와 같은 **32개**다.
- I8 검증과 정상 gate에서 검사 계약 시험은 각각 31개를 띄웠다. 별도 재시도 실행은 없다.
- 최종 gate 전체 경과: **113.332365초**. 대역 패키지 시험의 libtest 경과 합계: **46.89초**.

| 대역 패키지 시험 | 개수 | libtest 시간 |
|---|---:|---:|
| src/main.rs | 2 | 0.00초 |
| tests/cli.rs | 10 | 21.56초 |
| tests/contract.rs | 4 | 11.07초 |
| tests/inspect_contract.rs | 2 | 5.94초 |
| tests/mcp.rs | 6 | 8.32초 |
| 합계 | 24 | 46.89초 |

최종 gate 뒤 Win32_Process를 대역 이름으로 좁힌 다음 ExecutablePath가 이 worktree의 target 아래인 항목을 확인했다. 잔존 대역 프로세스 **0개**, 검사 계약 시험·MCP 대역 시험 폴더 **0개**다. 창·화면·다른 프로세스의 창 상태는 읽지 않았다. sleep이나 강제 종료로 정리하지 않았다.

## gate 출력

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md -ChangeBase 194c6f1b829a701a2bc9de8ddabf5dfaa29ef2ba
```

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-5e0bed341dd64a1ea38eb09acbcd1ad6.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T030_R3_GATE_SECONDS=113.332365
T030_R3_GATE_EXIT=0
```

정상 코드의 gate 실패 없음. 최종 gate 한 번 실행했다. I8의 의도된 실패는 위 별도 절에 기록했다.

## cargo tree 출력

```text
> cargo tree --locked -p hbs_hilbench_double -e normal
hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_hilbench_double)
└── serde_json v1.0.154
    ├── itoa v1.0.19
    ├── memchr v2.8.3
    ├── serde_core v1.0.229
    └── zmij v1.0.23
```

```text
> cargo tree --locked -p hbs_hilbench_double -e dev
hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_hilbench_double)
[dev-dependencies]
├── futures v0.3.31
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_catalog)
├── hbs_hilbench v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_hilbench)
└── serde_json v1.0.154
```

## 접점

없음. 확정된 접점 7·10을 소비할 뿐 공개 표면·제품 코드·접점 설명 문서는 바꾸지 않았다. 새 메시지는 대역 자신의 시험용 계약이며 제품의 조건 분기나 설정을 추가하지 않았다.

## 지시서와 다른 점, 남은 것

범위 밖 변경 없음. 다른 시나리오의 결과·원문·근거 기대는 유지했다. 다만 도구 문제 네 행이 공유하던 `ended_before_close`의 순간값 단정을 제거했으므로 `mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`에도 그 단정 제거가 적용된다. 그 이유는 F1과 같이 stdin이 열려 있음을 입증하지 못하기 때문이다. ready 유지·로컬 검사 거절·목록 보존·명시적 close·종료 코드의 단정은 유지하고, 결정적 수명 검증은 수정 전달 결정 2가 지정한 `mcp-no-tools`에 세웠다.

보류된 대기 상한, 오류 경로 문서 철자, 기존 panic 경로 정리 순서는 이번에 바꾸지 않았다. 실제 hilbench·장비·AI CLI·데스크톱 입력·창 읽기는 사용하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

이번 회차 변경 없음. 이전 회차의 승인된 dev 의존 futures =0.3.31을 유지한다. 일반 의존은 serde_json 하나이며 build 의존은 없다. 새 외부 패키지·외부에서 가져온 코드 없음. Cargo.toml·Cargo.lock은 r2와 같다.

## "연동 미검증"으로 둔 가정

기존 검사·공용 세션 HC 목록의 미검증 상태를 유지한다. HC-193은 서버 ping에 관한 가정이며 실제 hilbench가 이 순서로 ping·알림을 보낸다는 뜻이 아니다. 준비 경계·수신 확인 메시지와 종료 0/17/64, 오류 -32002는 README의 대역 계약이다. 새 HC 행 제안 없음.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T030 r3: D:\hbstudio-wt\coord\tasks\T030-inspect-contract\fix-r3.md를 읽고 수행
