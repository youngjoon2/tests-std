Instruction-Rev: 9
# T030 r1 보고

- task: T030-inspect-contract | round: 1 | status: done
- branch: task/T030-inspect-contract | commit: bea45d4c4c069199a48257ff1427de3b179afa16 | gate: PASS
- base: 7c0d3174a01c0e3790f025b2b6bba32e83ea7b2b

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 변경 요약

- tests/inspect_contract.rs: 실제 대역 사본에 InspectRequest로 연결하는 통합 시험. 30개 MCP 세션에서 준비·검사·오류·원문·미검증 근거·경로·종료를 확인한다.
- src/mcp_responses.rs와 README.md: properties 안 path 중복을 내는 mcp-duplicate-properties 시나리오 추가.
- tests/mcp.rs: 기존 중복 키 넷과 새 properties 중복을 같은 JSON 객체의 직접 멤버로 확인한다. 단순 토큰 세기를 제거했다.
- T029 r1 F1은 구조별 원문 검사로, F2는 mcp-ping 세션의 동시 두 호출 계약 시험으로 해소했다.

## 수용 기준별 근거

시험 파일은 모두 crates/hbs_hilbench_double/tests 아래다.

| 기준 | 근거 |
|---|---|
| 1 | inspect_contract.rs의 Double::new/request, exercise_scenario. 한글·공백 target 폴더의 네이티브 사본, 존재하는 작업 폴더와 가짜 CSV, 네 argv와 CWD 확인 |
| 2 | assert_ready / assert_record / assert_inspection / assert_contracts. 개정·도구 원문·오류 순서와 위치·송신 경로·근거 목록·제한된 검사. 정상 사본 capabilities를 추가로 한 번 호출 |
| 3 | exercise_scenario의 close와 사건 EOF 소비, exit 0 및 stderr 없음 |
| 4·5 | every_mcp_scenario_obeys_the_independent_inspection_contract와 아래 시나리오 표. 준비 성공/실패 자체도 기대값으로 고정 |
| 6 | normal의 네 거절 경로 뒤 같은 세션에서 정상 검사. 상대 경로, .. 탈출, 접두사 형제, 다른 드라이브 |
| 7 | invalid_executables_are_rejected_before_any_mcp_process_launch. 누락·빈 경로, RelativeExecutable, MissingExecutable, ScriptShim 및 원래 경로 |
| 8 | mcp-unknown-scenario. 준비 NoResponse, stderr의 입력 실행 파일 debug 표기, stdout 메시지 없음, exit 64 |
| 9 | mcp-ping. 사건 구동 전 두 inspect를 큐에 넣고 둘째 Rejected -32002, 첫째 Inspection, 서버 ping 사건의 reply Ok 확인 |
| 10 | mcp.rs의 each_injection_uses_one_process_with_its_own_ordered_session 및 raw_member_checks_distinguish_nested_objects_and_array_elements. 중복 다섯의 직접 멤버 확인 |
| 11 | 아래 어긋남 표: 없음 |
| 12 | 아래 프로세스 수·시간 및 경로로 한 잔존 확인 |
| 13 | 이 보고서와 새 통합 시험의 첫 주석에 지정 문장 |
| 14 | gate의 개발 전용 의존 검사 PASS, 아래 cargo tree normal/dev 원문. 일반 의존은 serde_json 하나, build 의존 없음 |

## 시나리오별 결과

모든 행이 최종 gate에서 통과했다. 준비 실패 행은 검사 호출을 하지 않는다. 각 검사 결과 및 준비 성공/실패의 근거는 접점 7 §9.5의 DocumentedUnverified 12개와 AssumedUnverified 14개를 정확한 순서로 대조한다. 명시한 예외 외에는 close 뒤 exit 0과 빈 stderr를 확인한다.

| 시나리오 | prepare | 검사 / 관측 |
|---|---|---|
| normal | InspectReady | Inspection; 오류 2개 원래 순서·위치 원문, NotTruncated, LimitedStatic, build NotProvided. 같은 사본 capabilities의 scenario normal |
| mcp-no-tools | InspectUnavailable / ToolAbsent | 검사 미호출, 빈 목록 원문 보존 |
| mcp-no-path | InspectUnavailable / PathArgumentAbsent | 검사 미호출, 전체 목록 보존 |
| mcp-extra-required | InspectUnavailable / UnsupportedRequired | placeholder-required, 검사 미호출 |
| mcp-duplicate-properties | InspectUnavailable / Shape(DuplicateKey path) | $[0].inputSchema.properties, 전체 목록·발췌 보존 |
| mcp-extra-tool | InspectReady | 정확한 검사 도구 선택, 정상 Inspection |
| mcp-non-text | InspectReady | Invalid / envelope 자리 형태 오류 |
| mcp-two-content | InspectReady | Invalid / envelope 자리 형태 오류 |
| mcp-tool-error | InspectReady | ToolFailure; 안의 Envelope code/message를 원문과 대조 |
| mcp-tool-error-text | InspectReady | ToolFailure; 안의 InvalidJson 및 원래 text 보존 |
| mcp-busy | InspectReady | Envelope; busy 및 message 원문 |
| mcp-unknown-error | InspectReady | Envelope; 모르는 자리표시 code 및 message 원문 |
| mcp-schema-2 | InspectReady | Invalid / UnknownSchema, 2 원문 발췌 |
| mcp-duplicate-envelope | InspectReady | Invalid / Shape(DuplicateKey ok), 객체 경로 $ |
| mcp-duplicate-data | InspectReady | Invalid / Shape(DuplicateKey errors), 객체 경로 $.data |
| mcp-duplicate-result | InspectReady | Mcp(InvalidResult / DuplicateKey isError), result |
| mcp-duplicate-content | InspectReady | Mcp(InvalidResult / DuplicateKey text), result.content[0] |
| mcp-null | InspectReady | Invalid / Null, $.data.truncated |
| mcp-extra-keys | InspectReady | Inspection; 모르는 키 때문에 실패하지 않음 |
| mcp-no-message | InspectReady | Inspection; message 없는 Location과 원문 |
| mcp-location-type | InspectReady | Invalid; $.data.errors[1].tc, 해당 위치 객체의 앞 512바이트 발췌 규칙 |
| mcp-truncated | InspectReady | Inspection / Truncated |
| mcp-no-truncated | InspectReady | Inspection / Unknown |
| mcp-empty-errors | InspectReady | Inspection / 빈 목록, LimitedStatic·build NotProvided 유지 |
| mcp-ping | InspectReady | 첫째 Inspection, 둘째 Mcp(Rejected -32002), ping 응답 사건 1개 |
| mcp-silent | InspectReady | stdin 닫기 뒤 Mcp(NoResponse), exit 0 |
| mcp-exit | InspectReady | Mcp(NoResponse), exit 17 |
| mcp-rpc-error | InspectReady | Mcp(Rejected -32000), 원래 Message |
| mcp-init-error | InspectUnavailable / Mcp(Rejected -32602) | 초기화 원문 보존, 검사 미호출 |
| mcp-unknown-scenario | InspectUnavailable / Mcp(NoResponse) | stdout 없음, stderr의 실행 이름 debug 표기, exit 64 |

## 어긋남

없음. 해석기와 대역의 계약 불일치는 발견하지 못했다. 이번 소스 변경은 결정 2의 새 시나리오 추가뿐이다.

| 시나리오 | 조작 | 행 | 해석기의 결과 | 대역의 출력 | 판정 | 처리 |
|---|---|---|---|---|---|---|
| 없음 | — | — | — | — | 어긋남 없음 | 요청된 시나리오·시험 추가 |

## 프로세스 수와 시험 시간

- 새 inspect_contract.rs: MCP 30개 + 정상 사본 capabilities CLI 1개 = **31개**. 실행 전 거절 시험은 사본만 만들고 프로세스는 0개다.
- 기존 mcp.rs: 새 시나리오 때문에 43개에서 **44개**로 1개 증가. 새 순수 구조 시험은 0개다. 이번 작업으로 한 번의 전체 시험에서 추가된 프로세스 수는 총 **32개**다.
- MCP 세션은 시나리오마다 하나다. 정상 capabilities의 추가 CLI 프로세스는 결정 4에 따른다. 경로 거절, ping 두 호출은 같은 세션을 재사용한다.
- 최종 gate 전체 경과 시간: **158.57545초**.
- 대역 패키지 시험의 libtest 경과 시간 합: **84.17초**. 빌드·다른 패키지·gate 검사 시간은 이 합에 포함하지 않는다.

| 대역 패키지 시험 | 개수 | 경과 시간 |
|---|---:|---:|
| src/main.rs 단위 시험 | 2 | 0.00초 |
| tests/cli.rs | 10 | 41.22초 |
| tests/contract.rs | 4 | 21.66초 |
| tests/inspect_contract.rs | 2 | 14.83초 |
| tests/mcp.rs | 6 | 6.46초 |
| 합계 | 24 | 84.17초 |

최종 gate 뒤 Win32_Process에서 대역 이름으로 좁힌 후보의 ExecutablePath가 **이 worktree의 target 아래인지** 확인했다. 남은 대역 프로세스는 **0개**다. 창 목록·화면·창 상태는 읽지 않았다. 이 시험이 만든 검사 계약 시험 / MCP 대역 시험 폴더도 **0개**다. sleep이나 강제 종료로 정리하지 않았다.

## gate 출력

최종 실행 명령:

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md
```

최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-4083e344e7d948de8d3489841b4493b7.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T030_GATE_SECONDS=158.57545
```

개발 중 gate 실패는 아래 세 번이며 모두 시험 코드에서 수정했다. 제품이나 대역의 기존 계약을 바꾸거나 실패를 무시하지 않았다.

1. 임시 String 참조 수명 오류. 값을 바인딩해 수정했다.

```text
error[E0716]: temporary value dropped while borrowed
   --> crates\hbs_hilbench_double\tests\inspect_contract.rs:432:30
[gate] FAIL [clippy]: cargo failed (exit 101)
```

2. ToolFailure 안의 code에 지시서가 정하지 않은 placeholder 접두사를 요구했던 시험 오류. HC-207의 요구대로 안쪽 Envelope code/message와 원문을 대조하도록 수정했다.

```text
thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (62772) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:363:17:
assertion failed: code.starts_with("placeholder")
[gate] FAIL [tests]: cargo failed (exit 101)
```

3. MCP 오류의 field를 도메인 오류처럼 $.result로 적은 시험 오류. 접점 10 T026 조사표 C2/C4의 result / result.content[0] 표기를 다시 대조해 수정했다.

```text
thread 'every_mcp_scenario_obeys_the_independent_inspection_contract' (14148) panicked at crates\hbs_hilbench_double\tests\inspect_contract.rs:330:13:
[gate] FAIL [tests]: cargo failed (exit 101)
T030_GATE_SECONDS=116.5453714
```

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

## 설계 결정과 이유

- 기대 결과는 HC-207~212, 접점 7 §9, 접점 10의 T026 조사표, 대역 README에서 정했다. 제품의 wire 코드·fixture를 가져오지 않는다. 신규 properties 응답도 손으로 쓴 JSON이다.
- 정상과 28개 MCP 시나리오 및 모르는 이름을 각각 한 MCP 세션으로 확인한다. 정상 세션 안에서 상대·상위 탈출·접두사 형제·다른 드라이브 경로를 거절한 뒤 유효한 검사를 이어서 수행한다.
- prepare의 성공/실패를 시나리오별로 먼저 고정한다. 이 단정 때문에 properties 중복이 잘못 Ready로 통과해도 시험이 실패한다.
- 준비·검사·닫기 future와 사건 스트림을 futures 실행기로 함께 구동한다. 닫기가 끝난 뒤 사건도 EOF까지 비워 stderr 전체를 확인한다. payload 단정 전에 자식을 회수하며 각 시나리오의 실패를 모아 마지막에 보고한다.
- ping의 두 inspect 호출은 첫 호출의 future나 사건을 poll하기 전에 모두 동기적으로 큐에 넣는다(접점 7 §9.1). 같은 stdin FIFO에서 두 tools/call이 ping 응답보다 앞선다. 둘째 결과를 먼저 구동해 Rejected를 확인하고 첫째 결과를 받아 Inspection을 확인한다. 잘못된 대역이 둘째로 첫째를 덮어쓸 때는 stdin을 닫아 첫째의 NoResponse를 얻은 다음 시험을 실패시키므로 그 회귀를 무한 대기로 숨기지 않는다.
- silent는 이미 수락한 쓰기를 배출한 뒤 stdin을 닫는 접점 10의 정책으로 끝낸다. 시간 제한·sleep·재시도·강제 종료는 없다.
- 허용된 새 dev 의존은 futures뿐이다. 재공개되지 않은 RPC 타입은 generic Stream의 타입 추론과 공개 Debug의 변형 이름·필드·Message 원문으로 검사한다(T024의 실행 오류 종류 검사와 같은 경계). 도메인 결과는 enum 패턴과 필드를 직접 검사한다. 오류 문구로 결과 종류를 추정하지 않는다.
- 대역 자체 시험의 중복 검사는 JSON 문법 검증 후 원문을 직접 멤버로 나눈다. 문자열·중첩 객체·배열을 구분하고 키의 JSON escape를 푼다. 서로 다른 객체로 옮긴 키를 같은 객체의 중복으로 세지 않는 순수 시험도 추가했다.
- MCP serverInfo를 대역 표시로 쓰지 않는다. 지시서 결정 4대로 정상 사본에만 capabilities CLI 호출 하나를 추가한다.

## 접점

기존 접점 7(T027)과 접점 10(T020·T026)을 소비했다. 공개 표면 변경·새 접점 제안은 없다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. hbs_hilbench와 hbs_rpc, 조회(T024) 구현 및 기대값은 수정하지 않았다. 실제 hilbench, 장비, AI CLI, 데스크톱 입력·창 읽기를 실행하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 dev 의존 futures =0.3.31만 추가했다(default-features=false, std/async-await/executor). Cargo.lock 변경은 hbs_hilbench_double 항목의 futures 연결 한 줄이다. 새 외부 패키지 및 일반·build 의존 변경은 없다. 외부에서 가져온 코드는 없다. 사건 구동 구조는 지시서가 지정한 저장소 내부 inspect_tests.rs의 공개 사용 예를 참고했다.

## "연동 미검증"으로 둔 가정

HC-163·164·166·167·192·193·196·200·207~212 및 접점 7 §9.5의 문서 명시 목록 모두 미검증 상태를 유지한다. 새 HC 행 제안 없음. 오류 코드 -32002와 종료 0/17/64는 대역 계약이며 실제 hilbench의 의미로 주장하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T030 r1: D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md를 읽고 수행


