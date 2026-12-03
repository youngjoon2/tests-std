# P3-C2 검토
- reviewed_commit: d3039a4df45faeeb0d95cf7ab41b796990b6e0ef | base: 997706f644449cf6579fe6b72973a424e160c86d | verdict: 수정 필요

## 수행한 검증
- **읽은 것.** `brief.md`, `review-brief.md`, `scope.txt`, `report.md`, `git diff 997706f6...d3039a4d` 전체(47 파일, +2500)를 끝까지 읽었다.
- **대조한 곳.**
  - ADR 0061·0062의 P3-C1 몫, DRAFT-3 A~D, 판정 J113·J199·J202·J205
  - `quality-rules.md` 7장(HB-11~25)
  - `hbs_record.md` 5.1·5.3·7절, `hbs_wire.md` 24.2·26.1절과 오류 객체, `hbs_cli.md` 11.1절과 「엔진 제어의 벤치 세션」
  - `hbs_catalog.md`의 `stopped_by` 규칙, `hbs_files.md` 29.3절
- **손으로 다시 센 것(Git Bash `sha256sum`, `xxd`).** 모두 fixture와 같다.
  - `ramp.csv`, `trace.csv`(24 B), `dump.txt`(16 B)의 다이제스트
  - `digests.txt`의 `853a64cc…5723`. 29.3절의 글 꼴은 기존 견본 `a91d180c…`로 먼저 맞췄다.
  - `EXAMPLE-KEY-0001`과 `0a1b2c3d`의 16진
- **fixture 사이의 일치.** 어긋남이 없다.
  - `session.transcript`의 가상 시각(25 ms, 37 ms)과 집계 값(`count` 2, `max_gap` 10 ms, 근거 `[0, 25 ms]`)
  - `v7.lines` 머리의 `input_digest`와 `digests.txt`
  - `bench.transcript`의 호출 일련 `c1`과 `v7.lines`의 `artifact` 줄
- **범위와 커밋.** 바뀐 경로는 모두 `scope.txt` 안이다(보호 경로는 `protected` 줄의 여섯뿐). 작업 트리는 깨끗하고, 커밋 메시지에 귀속 줄이 없고, private 값이 없다(가짜 `EXAMPLE…`, `192.0.2.10`, `C:\EXAMPLE\…`).
- **돌리지 않은 것.** cargo와 gate는 돌리지 않았다. gate PASS는 보고의 글이다.

## 수용 기준 대조
1. **계약 문서의 예가 손 fixture로 있고 판 필드가 있다: 충족.** 대화록 둘, 변형 몸 24, 판 7 손 기록(머리 둘과 줄 27: 보고의 「줄 28」은 하나 많다), 가림·근거·잼 사례 모두 판 줄이 있고 손으로 쓴 값이다.
2. **골격이 컴파일되고 기존 시험이 통과한다: 보고대로.** 내가 확인하지 않았다. 골격은 `NotInThisStage` 하나씩이고 앞 타입은 건드리지 않았다.
3. **핵심 gate PASS: 보고대로.**

새 시험마다 잡는 변이:

| 시험 | 잡는 변이 |
|---|---|
| `the_method_names_of_bundle_e_are_the_contracts` | 메서드 철자 오타, 앞 묶음과 겹치는 이름 |
| `the_markers_are_the_contracts_and_the_redaction_is_a_skeleton` | 표지 글의 꼴 |
| `the_transcripts_store_each_session_s_stop_before_its_start` | 저장 답 전에 나간 시작, 동작 항목 뒤의 세션 항목, 판 건너뜀, 끝난 세션이 남은 계획, `sessions`와 계획의 어긋남 |
| `the_events_and_the_places_keep_their_rules` | `seq` 0이나 건너뜀, 시뮬레이터에 간 자리나 비밀 값 |
| `the_variants_have_the_members_of_the_contract_in_its_order` | 멤버 차례, 거부 줄이 다른 규칙을 어김 |
| `the_lines_of_version_7_have_the_members_of_the_contract_in_its_order` | 판 7 줄의 멤버 차례, 모르는 상태 낱말, 머리의 `secrets` 자리 |
| `each_artifact_outcome_holds_what_the_host_knows` | 결과와 맞지 않는 `bytes`·`digest`·`reported`, 틀린 `path` |
| `no_line_holds_a_secret_s_value` | 손 기록에 남은 값, 값이 함께 든 표지, `redacted` 수 |
| `secret_cases::the_hand_cases_keep_the_rule` | 출력에 남은 값의 세 꼴, 틀린 수(F7) |
| `resources::the_hand_cases_keep_the_rule` | 규칙과 다른 근거 사례 |
| `a_session_s_name_is_its_serial` | `r<n>`의 꼴 |
| `the_record_s_session_words_are_the_registry_s` | 기록과 레지스트리의 상태 낱말 어긋남 |
| `artifacts::the_hand_cases_keep_the_rule` | 잼의 차례와 다른 사례, 결과에 없는 사례 |
| `the_hand_digests_are_the_files` | 파일과 다른 손 다이제스트 |
| `the_spellings_of_version_7_are_the_contracts` | 철자 오타 |
| `the_record_version_cases_end_with_version_7` | 앞 판 머리를 빠뜨린 사례 파일 |
| `the_added_spellings_are_not_read_by_the_earlier_labels` | 판을 올리기 전에 읽히는 새 철자 |
| `a_pack_process_starts_under_its_own_bound` | 상수의 값, 호출 기한보다 작은 시작 기한 |

골격 시험 셋(`the_aggregate_rule_is_a_skeleton`, `the_redaction_is_a_skeleton`, `the_place_and_the_bound_…`)은 답을 지어내는 골격만 잡는다. 앞 계약 꾸러미의 전례와 같다.

## 결함

F1 [주요] `hbs_wire.md`「P3-C2」의 `session_id`, `hbs_engine.md`「시작의 차례」 1, `hbs_adapter.md`「세션 표」. 세션 이름의 유일 범위가 서로 맞지 않는다.
   - 실패 방식: 엔진 제어의 벤치 세션(`bench.connect`)은 실행 사이에도 어댑터 연결과 장치를 연 채로 둔다. 엔진은 실행마다 첫 시작을 `r1`로 짓는다. 어댑터의 표는 장치를 닫을 때까지 끝난 세션도 지니고("이미 끝난 세션은 … 그 끝 상태"), 한 연결에서 같은 id의 두 번째 시작은 `rejected`다. 그래서 같은 벤치 세션의 둘째 실행은 첫 세션 시작이 `adapter_rejected`가 된다.
   - 앞 실행이 `r1`을 `unknown`으로 남겼으면 둘째 실행의 저장 계획과 안전 답의 `r1`이 어느 세션인지 기록에서 가릴 수 없다.
   - 기대: 한 연결의 수명 안에서 이름이 한 세션만 가리킨다.
   - `SESSIONS_MAX` 64가 사는 세션의 수인지 표 전체(끝난 것 포함)인지도 글에 없다. 표 전체면 한 실행의 65번째 시작이 거절된다.

F2 [주요] `hbs_record.md`「기록 판 7」의 접기 1~6과 종료 코드, `hbs_engine.md`「끝 상태표」, ADR 0061 결정 18. 안전화가 멈추지 못한 세션이 결과 어디에도 없다.
   - 실패 방식: `device.safe`의 답이 세션을 `commanded: true, state: running, reason: device_rejected`(`variants.lines`의 `r3` 꼴)나 `commanded: false, state: unknown`으로 말한다. 기록에는 `safe` 줄의 `sessions`만 남는다. 접기에는 `sessions`를 읽는 규칙이 없고(경고 「세션 끝」은 `ended` 줄에서만 선다), 세션은 `end_state`가 없고, 종료 코드는 바뀌지 않는다.
   - 관찰: 채널의 확인 읽기가 맞으면 그 벤치 실행은 `Clean`(0)으로 접히고 결과에 그 세션의 경고조차 없다. 채널은 `confirmed`가 아닌 끝 하나로 4(`Unconfirmed`)다.
   - 기대: 안전화 뒤에도 돌거나 상태를 모르는 세션이 결과에서 그 이름으로 보인다(정직성 2·6, HB-17, DRAFT-3 A3의 「끝 상태표의 세션 줄」).
   - 결정 18의 "`unknown`이 된 세션은 결과의 경고"도 이 길에서는 지켜지지 않는다. 세션의 실패를 경고로만 두는 결정 자체는 `h.state` 기대가 판정의 길이라는 점에서 정직성과 맞는다. 문제는 안전화가 끝내지 못한 세션이다.

F3 [주요] `hbs_record.md`「넓힌 줄과 멤버」의 `safe` 줄, `hbs_wire.md`「기록 판 7의 줄」. 기록의 `sessions` 원소는 `{session_id, commanded, state}`뿐이다.
   - 실패 방식: 어댑터가 정지를 끝내지 못하고 `reason: {kind: device_rejected, detail: "EXAMPLE busy"}`를 답한다. 관찰: 기록에 그 까닭과 원문이 남지 않는다. 기대: `channels`의 `reason?`(26.1절)처럼 받은 까닭이 기록에 그대로 남는다(정직성 2).

F4 [주요] `hbs_record.md`「세션의 `resource` 줄」, `hbs_engine.md`「시작의 차례」 5, `hbs_cli.md`·`hbs_link.md`「P3-C2」. 세션 답을 결과로 옮기는 대응표가 없고, 적은 결과 가운데 전송으로 올 수 없는 것이 있다.
   - **올 수 없는 결과.** 세션 답(`SessionReply`)에는 `outcome`이 없다. `hbs_cli.md` 11.1절에서 `device_rejected`와 `failed`는 결과의 `outcome` `rejected`·`failed`에서만 온다. 세션 호출의 "결과 철자 일곱" 가운데 이 둘은 어느 답에서 오는지 글에 없다. 장비가 시작을 거절했을 때 어댑터가 `{"state":"failed"}`(= `done`, 핸들 잡힘)로 답할지 오류로 답할지 구현이 고르게 된다.
   - **시작의 차례 5에 없는 결과.** `done`, 거절 둘, `unknown`만 있다. 계획을 저장한 뒤 호스트가 보내지 않은 시작(`not_sent`: `artifact_space`, 자리를 만들지 못함)과 `failed`에서 핸들과 세션 항목이 어떻게 되는지 없다.
   - **받는 쪽 규칙이 없는 꼴.** 모르는 상태 철자(`paused`: 전송은 지니지만 기록의 `SessionWord`는 닫힌 다섯이다), 계획에 세션 항목이 있는데 안전의 답에 `sessions`가 없거나 수·id가 다른 경우.
   - 기대: 세션 메서드마다 11.1절 같은 표가 있고, 시작의 모든 결과에 핸들과 계획 항목의 처리가 적혀 있다.

F5 [주요] `hbs_wire.md`「비밀」의 가림, ADR 0062 결정 12, `redact`의 계약. 빈 값과 아주 짧은 값의 처리가 없다.
   - 실패 방식: 민감한 읽기의 타입에는 제한이 없다(`int`, `bool`도 된다). 값이 `1`이면 규칙대로 그 실행의 모든 글 속 `1`과 `31`이 표지로 바뀐다. 기록의 글, 일지, 제어 통로의 몸이 읽을 수 없게 되고 `redacted`가 부풀며, 손 사례 `marker-kept`와 달리 이미 선 표지 글의 안도 바뀔 수 있다. 빈 값(길이 0)은 "값이 선 자리"가 정의되지 않는다.
   - "제어 통로의 몸"에 가림을 직렬화한 바이트에 하는지 글 멤버에 하는지도 없다. 바이트에 하면 짧은 값이 JSON의 키와 수를 깬다.
   - 기대: 빈 값과 짧은 값에서 일어나는 일이 계약에 있고 손 사례가 있다.

F6 [경미] `hbs_run_store.md`「잼」의 「읽는 것」. 재분석 지점 규칙이 잎(`<dir>\<name>`)에만 걸려 있다.
   - 실패 방식: 팩이 `artifacts\<call>\` 폴더 자체를 다른 곳을 가리키는 접합점으로 바꾸고 그곳에 선언 이름의 보통 파일을 둔다. 호스트는 실행 폴더 밖의 파일을 재고, 보고와 같으면 `saved`와 `path: artifacts/<call>/<name>`을 적는다. 기대: 실행 폴더 안에 없는 파일을 「저장됨」으로 적지 않는다.

F7 [경미] `crates/hbs_wire/tests/secret_cases/mod.rs`의 `the_hand_cases_keep_the_rule`. 「긴 값 먼저」와 「왼쪽부터」를 보지 않는다.
   - 실패 방식: 사례 `longer-first`의 출력을 `[secret:short]-KEY and [secret:short]`로 고쳐 써도 통과한다(남은 값 없음, 수 2). 근거 사례와 잼 사례의 시험은 규칙을 다시 지어 견준다. 보고의 "가림 … 사례가 규칙의 차례를 지킨다"는 이 시험으로는 서지 않는다.

F8 [경미] `crates/hbs_record/src/version7.rs`의 `ArtifactEvent` 주석 둘이 계약과 다르다.
   - `reported`: 주석은 "with `Mismatch` only"다. 계약과 `v7.lines`는 `missing`, `too_large`, `incomplete`에도 싣는다.
   - `step`: 주석은 엔진이 해제한 세션만 든다. 계약은 안전 순서가 멈춘 세션도 든다.

F9 [경미] `fixtures/s15/record7/digests.txt`를 읽는 시험이 없다. 값은 내가 따로 세어 맞았다. `fixtures/README.md`와 `hbs_cli.md`가 "따로 세어 같았다"고 적은 것 말고는 그 값을 지키는 것이 P3-N4 전까지 없다.

## 계약의 문제
- **세션의 끝과 HB-17·HB-25.** `safe`의 `sessions`가 말한 `stopped`는 어댑터의 말이고 엔진의 확인이 없다. DRAFT-3 A3은 끝 상태표에 「정지 확인됨 / 지령됨(확인 불가)」를 두었다. P3-C2는 끝 상태 줄을 없앴고 그 까닭(세션은 채널이 아니다)만 적었다. 확인 없는 `stopped`를 결과가 어떤 낱말로 보일지는 F2와 함께 정해야 한다.
- **시작이 걸려 있는 동안의 안전화.** 어댑터가 id를 표에 넣는 때(시작을 받은 때인지, 드라이버가 답한 때인지)가 글에 없다. 답한 때라면 진행 중인 시작과 겹친 `device.safe`의 세션 항목은 "그 id가 없음"으로 아무것도 보내지 않고, 어댑터에 사는 세션이 안전화 뒤에 돌기 시작할 수 있다. 「같은 id의 두 번째 시작은 장비 IO 전에 `rejected`」는 받은 때를 암시할 뿐이다.
- **안전 항목 상한과 세션.** 세션 항목과 `stopped_by` 항목이 장치의 안전 항목 상한(128)을 넘기면 저장이 거절된다. 「시작의 차례」 4대로면 그 실행은 17.10절의 안전화로 간다(코드로 확인하지 않은 추론이다). 한계에 닿은 시작 하나의 거절이 아니라 실행 전체의 안전화가 뜻한 것인지 글에 없다.
- **가림의 이름 붙은 한계에 기대는 곳.** 아래는 L-SECRET-DERIVED에 든다고 읽을 수 있으나 변형한 쪽이 팩이 아니라 호스트이거나 흔한 꼴이다. 한계의 목록에 이름으로 적을 만하다.
  - `bytes` 타입 민감 값(진단 seed가 전형이다): 「값의 바이트」가 답의 철자다(`Held::Sensitive`). 실제 바이트의 대문자 16진(`0A1B2C3D`)과 날 바이트는 가려지지 않는다.
  - `not_understood`의 `text`와 `unknown_fields.raw`는 받은 JSON 글 그대로다. 값에 `"`, `\`, 비ASCII가 있으면 이스케이프된 꼴이 가림을 비켜 간다.
  - 가림과 자르기(발췌, 줄 상한)의 차례가 없다. 자른 뒤 가리면 값의 앞부분이 남는다.
  - 가림 자리의 목록에 `hbs.exe` 자신의 stdout·stderr(진행 줄, 진단)가 없다. 「디스크와 통로」라는 일반 문장만 덮는다.
- **16 GiB의 뜻.** `MAX_RUN_ARTIFACT_BYTES`는 `saved`의 합만 센다. `too_large`와 `incomplete` 파일은 남으므로 한 실행의 디스크 사용을 묶지 않는다. 드라이브 여유 점검은 호출 하나의 선언 합과만 견주고 기록 자신의 몫을 남기지 않는다. 디스크가 차면 HB-24의 기록 실패로 간다. 수의 근거가 없다는 것은 ADR에 적혀 있다.
- **범위 밖 문서 하나 더.** `quality-rules.md` HB-18의 처리 차례("safe, kick, cancel과 credit, invoke")에 `SessionStop`이 없다. 보고의 「남은 것」 목록에 없다.
- **`session_id`를 호스트가 짓는 결정.** 옳다고 본다. 시작 전 저장이 가능하려면 이름이 먼저 있어야 하고, 초안과 달라진 것과 까닭이 ADR 결정 16에 적혀 있다. F1만 풀리면 된다.
- **앞 묶음 몸에 붙는 멤버.** 모두 맨 뒤의 선택 멤버이고 새 멤버 없는 몸의 바이트는 그대로다. 세션을 모르는 옛 어댑터가 세션 항목을 동작 항목으로 읽어도 `target`이 동작이 아니라 저장이 거절되고 시작은 나가지 않는다(안전 쪽).
- **근거 없는 답을 알아듣지 못함으로.** 출력의 선언 대조와 같은 규칙이고 판정은 판정 불가로 간다. 정직성과 맞는다.
- **철자 `saved`.** 까닭(`wire-fields.txt`의 `stored`)이 적혀 있다. 문제 없다.

## 확인하지 못한 것
- 컴파일, 시험, gate. 돌리지 않았다.
- `hbs_plan.md`·`hbs_sim.md`의 「P3-C1」과 V7·V8의 맞물림. `hbs_sim.md`는 읽지 않았고 대화록의 수로만 대 봤다.
- `hbs_engine.md` 17.9~17.12의 기존 본문 전체와 새 종료 경로 표의 줄마다의 대조. 표와 7장, HB-16만 대조했다. 기록 실패(HB-24)의 길은 "안전 순서"에 든다고 읽었다.
- 앞 묶음의 요청 몸에서 모르는 멤버를 코덱이 실제로 어떻게 받는지. 코드는 읽지 않았다.
- 실장비에서의 세션 거동, 30 s와 16 GiB와 64의 적정성. 측정 근거가 없다고 ADR이 적었고, 소유자 확인 몫이다.

REVIEW P3-C2 d3039a4df45faeeb0d95cf7ab41b796990b6e0ef verdict=수정 필요
