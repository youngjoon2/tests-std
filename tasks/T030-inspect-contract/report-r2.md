Instruction-Rev: 9
# T030 r2 보고

- task: T030-inspect-contract | round: 2 | status: done
- branch: task/T030-inspect-contract | commit: 74ca1fcdd351b9c63f9a4f0d315d4e8414e93564 | gate: PASS
- base: 194c6f1b829a701a2bc9de8ddabf5dfaa29ef2ba

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 변경 요약

- r1 커밋 bea45d4c4c069199a48257ff1427de3b179afa16을 지정 기준 위로 rebase했다. 충돌은 없었다. rebase된 r1은 2bc69654d01c02020d2e7c08ef4b2886b6e09b9c이며 이번 수정은 그 뒤 별도 커밋이다.
- 이번 회차의 코드 변경은 tests/inspect_contract.rs 하나다. SessionRequest / SessionReady / Unavailable / UnavailableReason과 ready.inspect의 성공 도구 원문을 사용한다.
- 도구 문제 네 시나리오는 준비 성공 뒤 ready.inspect의 Err와 검사 호출의 동기 Unavailable을 확인한다. 준비 실패는 초기화 오류와 모르는 실행 파일 시나리오 둘뿐이다.
- 준비·연결 근거는 검사와 job의 합집합 51개, 검사 응답·검사 거절 근거는 기존 26개로 나눠 ID 순서와 미검증 상태를 대조한다.
- normal에서 start/get/cancel이 각각 ToolAbsent임을 추가로 단정한다. 대역 src/README와 조회 시험은 이번 회차에 변경하지 않았다.

## 수용 기준별 근거

시험 파일은 crates/hbs_hilbench_double/tests 아래다. r1에서 구현한 기준은 새 표면에서도 전체 gate로 다시 확인했다.

| 기준 | 근거 |
|---|---|
| 1 | inspect_contract.rs의 Double::new/request: 한글·공백 target 폴더의 네이티브 사본, 작업 폴더와 가짜 CSV, SessionRequest의 네 argv·CWD·Cooperative |
| 2 | assert_ready / assert_record / assert_inspection: 개정·도구 원문·오류 순서와 위치·송신 경로·잘림·LimitedStatic·build NotProvided. normal의 capabilities 표시와 세 job 기능의 ToolAbsent |
| 3 | exercise_scenario: close와 사건 EOF 소비, exit 0·빈 stderr. 도구 거절 네 경우는 close 직전 ready Some·end_reason None, close 뒤 ready None |
| 4·5 | every_mcp_scenario_obeys_the_independent_inspection_contract: 아래 30개 시나리오 표. 도구 부재/schema 거절과 MCP/도메인 중복 키의 두 층을 구분 |
| 6 | normal의 상대·상위 탈출·접두사 형제·다른 드라이브 경로 거절 뒤 같은 세션에서 정상 검사. 검사 근거 26개 유지 |
| 7 | invalid_executables_are_rejected_before_any_mcp_process_launch: 누락·빈 경로·RelativeExecutable·MissingExecutable·ScriptShim 및 원래 경로. 세션 근거 51개 |
| 8 | mcp-unknown-scenario: 준비 Unavailable/Mcp(NoResponse), stdout 메시지 없음·stderr의 실행 파일 debug 표기·exit 64 |
| 9 | mcp-ping: 사건 구동 전 두 inspect 호출, 둘째 Rejected -32002와 첫째 Inspection, 서버 ping 응답 사건 1개 |
| 10 | mcp.rs의 each_injection_uses_one_process_with_its_own_ordered_session 및 raw_member_checks_distinguish_nested_objects_and_array_elements: 겹친 키 다섯의 같은 객체 직접 멤버 검사 유지 |
| 11 | 아래 어긋남: 없음 |
| 12 | 아래 프로세스 수·시간과 실행 파일 경로를 사용한 잔존 확인 |
| 13 | 이 보고서와 통합 시험 첫 주석의 지정 문장 유지 |
| 14 | gate 개발 전용 의존 검사 PASS. 아래 cargo tree normal/dev 원문. 일반 의존 serde_json 하나, build 의존 없음 |

## 시나리오별 결과

모든 행이 최종 gate에서 통과했다. **Δ근거**는 r1 대비 모든 준비 성공·실패의 근거가 검사 목록 26개에서 공용 세션 목록 51개로 바뀐 것을 뜻한다. 검사 응답과 검사 호출의 Unavailable은 기존 26개다. **Δ동작**은 그 밖의 기대 변경이다. 이름 교체만 있는 경우는 Δ동작으로 세지 않았다.

세션 목록은 접점 7 §9.5와 §10.6 합집합의 DocumentedUnverified 23개·AssumedUnverified 28개를 HC ID 순서로 대조한다. 검사 목록은 §9.5의 DocumentedUnverified 12개·AssumedUnverified 14개를 대조한다. 별도 표기 외에는 명시적 close 뒤 exit 0과 빈 stderr를 확인한다.

| 시나리오 | prepare | 검사 / 관측 | r1 대비 |
|---|---|---|---|
| normal | SessionReady | Inspection; 오류 2개의 순서·위치 원문, NotTruncated, LimitedStatic, build NotProvided. 같은 사본 capabilities의 scenario normal. start/get/cancel 각각 Err(ToolAbsent) | Δ근거, Δ동작: job 도구 부재 단정 추가 |
| mcp-no-tools | SessionReady, inspect Err(ToolAbsent) | 검사 호출 Unavailable/ToolAbsent, 빈 목록 원문 보존. close 직전 ready Some·end_reason None, close 후 exit 0 | Δ근거, Δ동작: 준비 성공·검사 로컬 거절·명시적 close |
| mcp-no-path | SessionReady, inspect Err(ArgumentAbsent("path")) | 검사 호출 Unavailable/ArgumentAbsent("path"), 전체 목록 보존 | Δ근거, Δ동작: 준비 성공·검사 로컬 거절 |
| mcp-extra-required | SessionReady, inspect Err(UnsupportedRequired) | 검사 호출 Unavailable/UnsupportedRequired, placeholder-required 보존 | Δ근거, Δ동작: 준비 성공·검사 로컬 거절 |
| mcp-duplicate-properties | SessionReady, inspect Err(Shape) | 검사 호출 Unavailable/Shape(DuplicateKey path), $[0].inputSchema.properties·목록 전체·발췌 보존 | Δ근거, Δ동작: 준비 성공·검사 로컬 거절 |
| mcp-extra-tool | SessionReady | 정확한 검사 도구 선택, 정상 Inspection | Δ근거 |
| mcp-non-text | SessionReady | Invalid/envelope 자리 형태 오류 | Δ근거 |
| mcp-two-content | SessionReady | Invalid/envelope 자리 형태 오류 | Δ근거 |
| mcp-tool-error | SessionReady | ToolFailure, 안의 Envelope code/message를 원문과 대조 | Δ근거 |
| mcp-tool-error-text | SessionReady | ToolFailure, 안의 InvalidJson 및 원래 text 보존 | Δ근거 |
| mcp-busy | SessionReady | Envelope, busy와 message 원문 | Δ근거 |
| mcp-unknown-error | SessionReady | Envelope, 모르는 자리표시 code와 message 원문 | Δ근거 |
| mcp-schema-2 | SessionReady | Invalid/UnknownSchema, 2 원문 발췌 | Δ근거 |
| mcp-duplicate-envelope | SessionReady | Invalid/Shape(DuplicateKey ok), 객체 경로 $ | Δ근거 |
| mcp-duplicate-data | SessionReady | Invalid/Shape(DuplicateKey errors), 객체 경로 $.data | Δ근거 |
| mcp-duplicate-result | SessionReady | Mcp(InvalidResult/DuplicateKey isError), result | Δ근거 |
| mcp-duplicate-content | SessionReady | Mcp(InvalidResult/DuplicateKey text), result.content[0] | Δ근거 |
| mcp-null | SessionReady | Invalid/Null, $.data.truncated | Δ근거 |
| mcp-extra-keys | SessionReady | Inspection, 모르는 키 때문에 실패하지 않음 | Δ근거 |
| mcp-no-message | SessionReady | Inspection, message 없는 Location과 원문 | Δ근거 |
| mcp-location-type | SessionReady | Invalid, $.data.errors[1].tc·해당 위치 객체의 앞 512바이트 발췌 규칙 | Δ근거 |
| mcp-truncated | SessionReady | Inspection/Truncated | Δ근거 |
| mcp-no-truncated | SessionReady | Inspection/Unknown | Δ근거 |
| mcp-empty-errors | SessionReady | Inspection/빈 목록, LimitedStatic·build NotProvided 유지 | Δ근거 |
| mcp-ping | SessionReady | 첫째 Inspection, 둘째 Mcp(Rejected -32002), ping 응답 사건 1개 | Δ근거 |
| mcp-silent | SessionReady | stdin 닫기 뒤 Mcp(NoResponse), exit 0 | Δ근거 |
| mcp-exit | SessionReady | Mcp(NoResponse), exit 17 | Δ근거 |
| mcp-rpc-error | SessionReady | Mcp(Rejected -32000), 원래 Message | Δ근거 |
| mcp-init-error | Unavailable/Mcp(Rejected -32602) | 초기화 원문 보존, 검사 미호출 | Δ근거 |
| mcp-unknown-scenario | Unavailable/Mcp(NoResponse) | stdout 없음·stderr의 실행 이름 debug 표기·exit 64 | Δ근거 |

도구 문제 네 행에서 ready.inspect와 실제 검사 호출의 이유를 각각 같은 문서 기대에 대조한다. 검사 호출이 서버에 나가지 않는 것은 동기 Unavailable과 검사 응답이 없다는 구분으로 확인한다(수정 전달 결정 2). 대역은 요청을 기록하지 않는다. 이 네 행의 Unavailable에는 요청 경로와 받은 목록 전체가 붙는다.

## 어긋남

없음. 해석기와 대역의 계약 불일치는 발견하지 못했다. 대역의 응답 생성과 README는 r1 상태를 유지했다.

| 시나리오 | 조작 | 행 | 해석기의 결과 | 대역의 출력 | 판정 | 처리 |
|---|---|---|---|---|---|---|
| 없음 | — | — | — | — | 어긋남 없음 | 승인된 공개 표면에 시험을 맞춤 |

## 프로세스 수와 시험 시간

- inspect_contract.rs: MCP 30개 + 정상 사본 capabilities CLI 1개 = **31개**. 실행 전 거절 시험은 프로세스 0개다. r2에서 늘어난 수는 0개다.
- mcp.rs는 r1과 같은 **44개**다. T030 전체가 기준에 추가한 프로세스 수는 r1과 같은 **32개**다(검사 계약 31개 + properties 시나리오 1개).
- 시나리오마다 하나의 MCP 세션이다. 경로 거절과 ping 두 호출은 같은 세션을 재사용한다. 추가 CLI 1개는 원 지시서 결정 4에 따른다.
- 최종 gate 전체 경과 시간: **195.2765839초**.
- 대역 패키지 시험의 libtest 경과 시간 합: **95.45초**. 빌드·다른 패키지·gate 검사 시간은 이 합에 포함하지 않는다.

| 대역 패키지 시험 | 개수 | 경과 시간 |
|---|---:|---:|
| src/main.rs | 2 | 0.00초 |
| tests/cli.rs | 10 | 56.76초 |
| tests/contract.rs | 4 | 20.53초 |
| tests/inspect_contract.rs | 2 | 7.19초 |
| tests/mcp.rs | 6 | 10.97초 |
| 합계 | 24 | 95.45초 |

최종 gate 뒤 Win32_Process를 대역 이름으로 좁히고 ExecutablePath가 이 worktree의 target 아래인지 확인했다. 남은 대역 프로세스는 **0개**다. 검사 계약 시험 / MCP 대역 시험 폴더는 **0개**다. 창 목록·화면·창 상태는 읽지 않았으며 sleep·강제 종료로 정리하지 않았다.

## 설계 결정과 이유

- 문서 §9.5·§10.6의 두 목록에서 공용 세션의 정렬 합집합을 별도 상수로 옮겼다. 검사 전용 목록을 늘리지 않아 준비의 근거와 특정 기능 결과의 근거가 섞이면 시험이 실패한다.
- 도구 문제 네 시나리오는 세션 준비 결과와 검사 가능 여부를 독립적으로 확인한다. 기존 검사 결과 해석(assert_inspection / assert_outcome)의 기대값은 바꾸지 않았다.
- 응답 없이 반환되는 검사 거절도 먼저 보관하고 자식을 close로 회수한 뒤 단정한다. close 직전 ready·종료 이유를 기록하고 close 뒤 준비 상태 해제·exit 0을 확인한다. 사건과 future는 기존 drive로 함께 구동하며 EOF까지 사건을 소비한다.
- 정상 세션에서 start/get/cancel의 ToolAbsent만 검사한다. 실행 기능의 호출·결과 계약 시험은 T037 이후 범위이므로 추가하지 않았다.
- ping의 두 inspect 호출은 첫 응답 future나 사건을 poll하기 전에 동기적으로 큐에 들어간다. FIFO에서 두 tools/call이 ping 답보다 먼저 나가므로 둘째 거절과 첫째 성공 순서를 유지한다.
- 공개 RPC 타입은 기존과 같이 generic Stream과 공개 Debug의 변형·필드·Message 원문으로 확인한다. 새 의존성·내부 fixture·wire 구현에서 기대값을 가져오지 않았다.

## gate 출력

최종 실행 명령:

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md -ChangeBase 194c6f1b829a701a2bc9de8ddabf5dfaa29ef2ba
```

최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-09cc60528c134b3da61842976acd9533.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T030_R2_GATE_SECONDS=195.2765839
```

이번 회차 gate 실패: 없음. 이번 회차는 gate 한 번에 통과했다.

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

T036이 병합한 접점 7의 공용 SessionRequest / Session / SessionReady / Unavailable을 소비한다. 공개 표면 변경·새 접점 제안 없음. 접점 10과 조회 계약은 유지한다.

## 지시서와 다른 점, 남은 것

없음. 지정 브랜치와 기준으로 rebase했고 수정 가능 경로 안에서만 변경했다. 실제 hilbench·장비·AI CLI 실행, 데스크톱 입력·창 읽기는 하지 않았다. 실행 기능 계약 시험과 실제 hilbench 연동 확인은 이 작업 범위 밖이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

이번 회차의 추가 변경 없음. r1의 승인된 dev 의존 futures =0.3.31(default-features=false, std/async-await/executor)을 유지한다. 새 기준과의 Cargo.lock 차이는 hbs_hilbench_double 항목의 futures 한 줄뿐이다. rebase 충돌이 없어 lock 재생성은 필요하지 않았다. 일반·build 의존 변경·새 외부 패키지·외부에서 가져온 코드 없음.

## "연동 미검증"으로 둔 가정

검사의 HC-163·164·166·167·192·193·196·200·207~212 및 공용 세션에 포함된 job 목록의 추가 가정 HC-165·168·169·170·171·173·215~222는 모두 미검증 상태로 단정한다. 문서 명시 목록도 DocumentedUnverified다. 실제 hilbench의 실행 기능을 검증했다는 뜻이 아니다. 새 HC 행 제안 없음. -32002와 종료 0/17/64는 대역 계약이다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T030 r2: D:\hbstudio-wt\coord\tasks\T030-inspect-contract\fix-r2.md를 읽고 수행
