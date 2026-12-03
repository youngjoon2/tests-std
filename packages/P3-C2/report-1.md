# P3-C2 보고
- rev: 24 | package: P3-C2 | status: done
- branch: pkg/P3-C2 | commit: d3039a4df45faeeb0d95cf7ab41b796990b6e0ef | gate: PASS

## 변경 요약
- **ADR(보호 경로, 허락됨).**
  - 0061에 「전송·기록·호스트의 결정」(결정 16~23)을 더했다: 묶음 E, 안전 계획의 세션 항목, 세션의 기록, `basis`의 바이트와 판정, 아티팩트의 자리와 잼, 표 파일, J199 상수, 판 7.
  - 0062에 「가림의 바이트와 기록」(결정 10~13)을 더했다: 표지, 전송, 가림 규칙, 머리 `secrets`.
  - 두 ADR의 상태 줄이 이 새 절을 가리킨다.
- **설계(보호 경로, 허락됨).**
  - 4장: 코드 명령 매니페스트의 `artifacts`·`secret`, 묶음 E 요약, J199의 30 s.
  - 7장: 세션의 안전 계획 문단.
  - README: 「3단계 계약 2」 묶음.
- **계약 문서**(모두 각 파일의 새 절).
  - `hbs_wire.md`「P3-C2」: 묶음 E 표, 앞 묶음 몸에 더하는 멤버, 가상 시간 V7·V8, `basis`, 아티팩트, 비밀(전송·표지·가림), 표 인자, 판 7 줄의 바이트, 가림 목록, 손 기준.
  - `hbs_record.md`「기록 판 7」, `hbs_engine.md`「P3-C2」, `hbs_run_store.md`「P3-C2」, `hbs_adapter.md`·`hbs_link.md`·`hbs_cli.md`「P3-C2」.
  - `hbs_rpc.md`: 「바뀌지 않음」 한 문단.
  - `docs/architecture/interfaces.md` 3.14절, `fixtures/README.md`의 s15 절.
- **골격 코드.**
  - `hbs_wire::session`: 묶음 E 몸의 자료, 메서드 이름, `ArgSlot`, `Basis`, `ArtifactReport`, `SafeSession`.
  - `hbs_wire::secret`: 표지 글(진짜), `redact`(골격).
  - `hbs_record::version7`: `SessionWord`, `ArtifactOutcome`, `ArtifactEvent`, `Basis`, `SecretMarker`, `SecretsHeader`과 철자 상수.
  - `hbs_engine::resources`: `SessionSerial`(진짜 `r<n>`), `aggregate_cover`(골격).
  - `hbs_run_store::artifacts`: 상수, `create_artifact_dir`·`measure_artifact`(골격).
  - `hbs_link::PACK_START_DEADLINE_MS = 30_000`.
  - 골격이 아직 없는 몫은 `NotInThisStage`를 돌려준다.
- **손 fixture**(모두 판 필드 있음).
  - `fixtures/s15/bundle_e/`: `session.transcript`, `bench.transcript`, `variants.lines`.
  - `fixtures/s15/record7/`: `v7.lines`, `record-version.cases`, `digests.txt`, `files.txt`.
  - `fixtures/s15/aggregate/basis.cases`.
  - `fixtures/s15/artifacts/`: `outcomes.cases`, `trace.csv`, `dump.txt`.
  - `fixtures/s15/secret/redact.cases`.
- **정책.** `tools/policy/wire-fields.txt`에 메서드 이름 다섯과 `session_id`, `artifact_dir`를 더했다.
- **시험.**
  - 단위 시험: 철자와 골격.
  - `hbs_wire` `tests/bundle_e`, `tests/record7`, `tests/secret_cases`.
  - `hbs_engine` `tests/resources`, `hbs_run_store` `tests/artifacts`.
  - `hbs_link` `tests/surface`의 상수 시험.

## 수용 기준별 근거
1. **계약 문서의 예가 손 fixture로 있고 판 필드가 있다.**
   - 대화록 둘(`hbs-transcript 1 bundle E`), 변형 몸 24(`hbs-lines 1 bundle E`), 판 7 손 기록(`hbs-lines 1 record`, 머리 둘과 줄 28), 가림 사례(`hbs-redact 1`)가 있다.
   - 근거 사례(`hbs-basis 1`), 아티팩트 사례(`hbs-artifact-outcomes 1`), 다이제스트(`hbs-digests 1`)도 있다.
   - 시험이 fixture를 계약 규칙에 대 본다:
     - 시작 전에 세션 항목이 든 계획의 저장이 확인된다.
     - 세션 항목이 동작 항목보다 먼저다. 판은 하나씩 오르고, 끝난 세션은 다음 계획에 없다.
     - 안전의 답 `sessions`가 계획과 같다.
     - 사건의 `seq`는 1부터 오른다. 자리와 비밀 값은 벤치에만 간다.
     - 몸과 판 7 줄의 멤버가 계약 차례다. 아티팩트 결과마다 지니는 멤버가 맞다.
     - 기록에 비밀 값이 없고 `redacted`의 수가 맞다.
     - 가림·근거·잼 사례가 규칙의 차례를 지킨다.
     - `files.txt`가 `hbs_files::digest`와 같다. 기록의 `SessionWord`가 레지스트리의 `SessionState`와 같다.
2. **골격이 컴파일되고 기존 시험이 통과한다.** 다섯 크레이트의 clippy(`--all-targets -D warnings`)와 gate의 시험 단계가 통과했다.
3. **핵심 gate PASS.** 아래 출력이다.

## 설계 결정과 이유
- **`session_id`는 호스트가 짓는다(`r<n>`).** 초안은 어댑터가 준다고 했다. 시작 전에 안전 계획에 그 세션을 실어야 하므로 이름이 시작보다 먼저 있어야 한다(ADR 0061 결정 6).
- **안전 계획의 꼴.**
  - 세션 항목은 `SafePlanEntry.session_id?`(뒤에 붙음)이다.
  - 답은 `channels`와 따로 `sessions` `{session_id, commanded, state, reason?}`에 싣는다.
  - 모르는 id는 `unknown`이다. 멈췄다고 하지 않는다.
  - 한 장치의 계획은 세션 항목, `stopped_by` 동작, 채널 항목의 차례다.
  - 기록의 `safe` 줄에도 `sessions?`를 더했다.
- **`basis` 꼴.** `{samples, lost, span:[from,to], clock}`이다. 초안의 `from_ns`·`to_ns` 대신 기록의 구간 꼴을 써서 기록과 같은 바이트로 했다.
- **근거가 없는 답.** 근거가 없거나 구간이 뒤집힌 집계 답은 알아듣지 못함이다(결과 `unknown`, 그래서 판정 불가). 근거가 있으면 `lost>0`이거나 구간 길이가 창보다 짧을 때 `samples_lost`다. 어댑터 시계라 길이만 견준다. 그런 표본은 약한 표본의 규칙으로 다룬다.
- **아티팩트 결과의 철자는 `saved`다.** `stored`는 안전 계획 답의 멤버라 `wire-fields.txt`가 `hbs_wire` 밖에서 막는다. 그래서 「저장됨」의 철자를 `saved`로 했다. 화면의 낱말은 그대로다.
- **잼의 차례**(같은 파일이 두 결과에 들지 않게): 보통 파일 없음, 선언 한도 넘음, 실행 합 넘음, 못 읽음, 보고 없음, 불일치, 저장됨.
- **아티팩트의 수와 자리.**
  - 한 실행의 합은 `MAX_RUN_ARTIFACT_BYTES` 16 GiB다.
  - 드라이브 여유가 부족하면 그 호출은 `not_sent`(`artifact_space`)다.
  - `artifact_dir`는 `device.invoke`, `device.session_start`, `command.run` 모두 맨 뒤에 둔다.
  - 시뮬레이터에는 자리를 주지 않는다. 시뮬레이션의 코드 명령에는 준다.
- **표 인자.** 값은 호스트가 저장한 입력(`<out>\inputs\<64 hex>`)의 절대 경로이고 `as` `path`다. 표는 10만 행까지라 한 줄에 실을 수 없다. 기록에는 쓴 경로와 머리의 `table` 입력이 남는다. 다이제스트에는 `listed_dut` 뒤, `registry` 앞에 `table` 줄이 선다. 견본은 `853a64cc…5723`이고 `sha256sum`과 `Get-FileHash`로 따로 세어 같았다.
- **비밀.**
  - 벤치에는 값이 `{"value":…,"as":"text"}`로 간다.
  - 시뮬레이션에는 표지 `{"secret":…}`가 간다. 민감한 값은 `{"sensitive":"<역할>.<읽기>"}`다(이름의 모양에서 뜻을 읽지 않으려고 멤버를 갈랐다).
  - 글 안의 표지는 `[secret:…]`·`[sensitive:…]`이다.
  - 가림은 값의 바이트, 소문자 16진, 대문자 16진을 왼쪽부터, 긴 값부터 바꾼다. 줄의 `redacted`가 바꾼 수다.
- **세션의 기록은 `resource` 줄을 넓혔다**(P3-C1 초안대로). `op`에 `update`·`ended`, 결과에 동작 줄의 철자, `t`/`at`/`state`/`values` 등을 더했다. 세션의 실패나 `unknown`은 결과의 경고이고 판정과 종료 코드를 바꾸지 않는다. 내보내기 판은 바꾸지 않았다(아티팩트를 내보내기에 싣는 것은 P3-G2의 요청).
- **어댑터의 처리 차례.** `device.session_stop`은 Flow와 Normal 사이(`SessionStop`)다. RPC 칸은 그대로다.
- **J199.** `PACK_START_DEADLINE_MS` = 30 s(LOAD-10의 최장 5.3 s의 다섯 배 남짓, 측정 근거는 없다고 ADR에 적음). 시작하지 못한 팩의 명령은 `not_sent`(`pack_unavailable`)다.
- **앞 타입은 건드리지 않았다.** `Method`·`ResourceEvent` 같은 앞 타입에 갈래와 멤버를 더하지 않았다(P2-C·SLOT-C의 전례). 그 목록은 각 문서에 적었다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1714 file(s) from 27 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 614 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
첫 두 회차는 FAIL이었다.
- `[scans]`: `version7.rs` 시험의 JSON 키 글자 `"k"`. 글자 없이 고쳤다.
- `[clippy]`: 시험의 `type_complexity`. 타입 별칭으로 고쳤다.
- 이 PASS는 커밋 d3039a4df의 것이다.

## 계약과 다른 점, 남은 것
- 범위 밖이라 쓰지 못한 문서가 있다. 규칙은 범위 안 문서에 적었다.
  - `hbs_plan.md`: `PlanInput`의 표 파일 멤버, 사전 점검 `artifact-space`.
  - `hbs_files.md` 29.3: `table` 줄.
  - `hbs_bench.md` 35절: 코드 명령 매니페스트의 `artifacts`·`secret` 키(설계 4장과 `hbs_wire.md`에 적음).
  - `hbs_schema.md`: `InconclusiveReason::SamplesLost`.
  - `hbs_sim.md`: 시뮬레이터 호스트의 V7·V8을 가리키는 줄.
  - 코드 지도: 새 모듈과 시험의 수.
- `device-protocol.md`는 저장소에 없어서 만들지 않았다. 묶음 E는 `hbs_wire.md`에 두었다.
- `ux.md` 3절의 낱말은 P3-C4다.
- 시험 `the_added_spellings_are_not_read_by_the_earlier_labels`는 P3-N3이 철자를 라벨로 옮기면 바뀐다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **범위 밖 문서의 반영**(위 「남은 것」). `wire-keys.txt`에 흔한 낱말을 넣어 주십시오: `session`, `state`, `seq`, `basis`, `span`, `samples`, `lost`, `artifacts`, `bytes`, `sha256`, `digest`, `reported`, `sessions`, `secret`, `sensitive`, `secrets`, `store`, `names`, `redacted`, `media`, `at`.
2. **Fable 별도 검토에서 볼 곳.**
   - 시작 전 계획 저장과 세션 항목의 차례: `hbs_engine.md`「P3-C2」, `hbs_wire.md`의 「앞 묶음의 몸에 더하는 멤버」, `hbs_adapter.md`「P3-C2」.
   - 모든 종료 경로와 `unknown`의 유지: 엔진 표.
   - 안전 전용 재시작 뒤 `stopped_by`.
   - 근거 없는 답을 알아듣지 못함으로 받는 것.
   - 아티팩트 잼의 경로 규칙(재분석 지점, 장치 이름)과 결과의 차례.
   - 가림의 자리와 L-SECRET-DERIVED.
   - 비밀의 시뮬레이션 표지.
   - 철자 `saved`.
   - 30 s와 16 GiB의 수.
3. **수용 기준 초안(지금 사실로 고침).**
   - **P3-N2**(engine, sim, simhost; 별도 검토; 주입 시계)
     - `CallKind` 세션 갈래, 세션 답·사건 입력.
     - 시작 전 저장 답 뒤에만 시작한다. 저장이 실패하면 시작을 보내지 않고 17.10 안전화다.
     - 계획에서 세션 항목이 먼저이고, 장비에 사는 세션이면 `stopped_by` 항목이 있다. 끝나면 그 항목을 뺀 새 판을 저장한다.
     - 범위의 해제는 새것부터이고 「엔진이 해제」다.
     - 종료 경로 표 전부에서 세션이 멈추거나 `unknown`으로 남는다.
     - `h.state`는 사건으로 평가하고 폴링하지 않는다. `h.<필드>`는 `session_read`로 폴링한다.
     - `aggregate_cover` 본문이 `basis.cases`를 지난다. `samples_lost`는 약한 표본 규칙이다.
     - `InconclusiveReason::SamplesLost`(hbs_schema 범위 필요).
     - 제품이 정의하지 않은 세션은 무장에서 energize 이상이다.
     - 쌍둥이가 `session.timeline`의 호출마다 그 답과 사건을 낸다. simhost의 V7·V8로 `session.transcript`를 재생한다.
     - 엔진 쪽 단계 거부를 없앤다.
   - **P3-N3**(wire, record, run_store; 범위에 `hbs_adapter`·`hbs_cli`·`hbs_simhost`의 `Method` 짝 필요)
     - 묶음 E와 앞 몸의 새 멤버의 코덱. `variants.lines` 19줄의 왕복과 거부 5줄의 그 멤버 거부.
     - 대화록 둘의 왕복(`@HASH@`, `@TABLE@`, `*` 가림). `MASKED_TRANSCRIPT_FIELDS`에 `artifact_dir`.
     - 판 7: `RECORD_VERSION` 7과 읽는 판 1~7, `v7.lines` 줄마다의 왕복.
     - 판 1~6 속 판 7 줄은 `Misplaced`다. 접기 규칙 1~6.
     - 정리가 `artifacts\`를 그 실행의 것으로 센다.
   - **P3-N4**(adapter, link, cli; 별도 검토; 재생 상대)
     - 어댑터의 세션 표와 `SessionStop` 차례. EOF와 `device.safe`에서 세션이 먼저 멈추고 일지 줄이 남는다. 모르는 id는 `not live unknown`이다.
     - safe_only의 거부와 그 뒤 `stopped_by`로의 정지.
     - `measure_artifact`·`create_artifact_dir`이 `outcomes.cases`를 지난다. 재분석 지점과 장치 이름은 열지 않는다.
     - 근거·아티팩트·사건의 알아듣지 못함 대조.
     - `redact`가 `redact.cases`를 지난다. 가짜 비밀이 기록·일지·제어 통로 어디에도 없다.
     - 팩 프로세스가 실행 시작에 뜨고 호출 기한에 들지 않는다. 시작 실패는 `pack_unavailable`이다.
     - 표 파일의 적재, 입력 `table`, 다이제스트 견본 `853a64cc…`.
     - 드라이브 여유가 부족하면 `artifact_space`다.
   - **P3-N6**(machine_store, cli secret)
     - 값이 어디에도 없다.
     - 사전 점검 `secret-not-set`(이름)과 `artifact-space`. hbs_plan 범위가 필요하다.
     - 시뮬레이션은 저장소를 읽지 않고 머리가 `not_read`다. 벤치의 머리는 `read`와 이름들이다.

REPORT P3-C2 d3039a4df45faeeb0d95cf7ab41b796990b6e0ef gate=PASS
