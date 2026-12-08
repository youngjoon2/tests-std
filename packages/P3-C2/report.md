# P3-C2 보고 (수정 회차 1)
- rev: 24 | package: P3-C2 | status: done
- branch: pkg/P3-C2 | commit: fea645f3a17330fdd75f7d48fab43f8a3ed812db | gate: PASS
- 커밋을 둘 더했다: 211a4cdb1(J206), fea645f3a(J207). 앞 커밋은 다시 쓰지 않았다.

## 변경 요약
**fix.md 항목마다 한 일(모두 고침)**
1. **F1 세션 이름의 범위.**
   - `SessionSerial`(`r<n>`)은 이제 실행마다가 아니라 엔진의 세션 하나에서 1부터 이어 세고 다시 쓰지 않는다.
     - 시뮬레이션 실행과 명령줄 벤치 실행: 그 실행 하나.
     - 엔진 제어의 벤치 세션: `bench.connect`부터 끝까지의 모든 실행과 수동 조작.
     - 그래서 한 어댑터 연결의 수명 안에서 한 이름은 한 세션만 가리킨다.
   - 어댑터의 세션 표: 시작을 받은 순간 넣고, 정지의 답 뒤나 장치를 닫을 때 뺀다. `SESSIONS_MAX` 64는 표에 든 세션(시작 중, 도는 것, 정지 전의 끝난 것)을 센다.
   - 고친 곳: `hbs_wire.md`, `hbs_engine.md`, `hbs_adapter.md`, `resources.rs`·`session.rs`의 주석, ADR 0061 결정 24.
2. **F2 안전화가 멈추지 못한 세션.**
   - 기록 판 7의 접기에 「세션 끝」을 더했다. 실행이 받은 `done` 정지로 끝나지 않은 세션마다, 마지막 사실로 행 하나를 짓는다.
     - 끝 상태는 `commanded`(어댑터가 멈췄거나 끝났다고 말함), `failed`(정지를 해 봤는데 돈다), `unknown` 가운데 하나다.
     - 행은 `version7::SessionEndRow`, `RunResult::session_ends`다.
     - `confirmed`는 없다. 엔진에 확인 읽기가 없다(HB-17).
   - 행은 채널의 끝 상태처럼 종료 코드에 든다(벤치 4, 시뮬레이션 2).
   - 손 사례 `fixtures/s15/record7/session-ends.cases`(14개)를 더했다. 시험 `the_session_end_cases_keep_the_rule`은 규칙을 다시 지어 견준다.
   - 고친 곳: `hbs_record.md`, `hbs_engine.md`, 설계 7장, ADR 결정 25, `quality-rules.md` HB-17.
3. **F3 `safe` 줄의 까닭.**
   - `sessions` 원소는 `{session_id, commanded, state, reason?}`이다. `reason`은 채널의 것과 같은 `{kind, text?}`이고 받은 원문 그대로다(`version7::SafeSessionLine`).
   - `v7.lines`의 safe 줄에 멈춤, 까닭이 든 실패, `null`/`unknown` 셋을 실었다.
   - 시험 `tests/record7`이 원소의 차례와 까닭이 있는지 본다.
4. **F4 답에서 결과로의 표.**
   - `SessionReply`에 `outcome`(`done`, 장비의 `rejected`, `failed`)을 맨 앞에 더했다. 두 대화록과 변형 줄의 모든 세션 답에도 넣었다.
   - 변형 줄에 「장비가 거절한 시작」을 더해 25줄이 되었다.
   - `hbs_cli.md`에 「세션 메서드의 답」 표(11.1절 꼴)를 더했다.
   - `hbs_engine.md`에 「시작의 결과」 표를 더했다: 모든 결과(`refused`, `not_sent` 셋, `adapter_rejected`, 장비 거절·실패, `done`, `unknown`)에서 핸들과 세션 항목을 어떻게 하는지.
   - 받는 쪽 규칙(모두 알아듣지 못함):
     - 모르는 상태 철자.
     - 표에 맞지 않는 답.
     - 계획과 어긋나는 `sessions`. 이 경우 답 전체가 알아듣지 못함이다.
     - 알아듣지 못한 사건.
   - 대화록 시험이 세션 답이 `outcome, state`로 시작하는지 본다. ADR 결정 27.
5. **F5 비밀 가림.**
   - 가림은 글 하나에 건다: 타입 있는 몸의 글 멤버, 일지와 stderr의 줄, `hbs.exe` 자신의 stdout·stderr. 직렬화한 JSON 바이트에는 걸지 않는다.
   - 찾는 꼴은 넷이다: UTF-8 글, 그 JSON 이스케이프, 소문자 16진, 대문자 16진. `bytes` 값은 푼 바이트로 센다.
   - 이미 있는 표지 글은 통째로 옮기고 안을 찾지 않는다.
   - `REDACT_MIN_BYTES` = 4보다 짧은 값(빈 값 포함)은 글에서 찾지 않는다.
   - 자르기는 가린 뒤에 한다.
   - 이름 붙은 한계 L-SECRET-SHORT, L-SECRET-ESCAPED를 더했다.
   - `redact.cases`는 판 2, 사례 14개다.
   - 고친 곳: `hbs_wire.md`, `secret.rs`, ADR 0062 결정 14·15, `hbs_link.md`.
6. **F6 경로의 마디.** 잼은 실행 폴더 아래의 모든 마디(`artifacts`, 호출 폴더, 파일)에서 링크와 재분석 지점을 따라가지 않는다. 마디마다 연 핸들로 다음 마디를 연다. 걸리면 `detail` `outside_run_folder`다. `outcomes.cases`에 사례를 하나 더해 11개가 되었다. 고친 곳: `hbs_run_store.md`, `artifacts.rs`, `hbs_record.md`의 detail 낱말.
7. **F7 가림 시험.** `the_hand_cases_are_what_the_rule_gives`가 규칙(왼쪽부터, 긴 꼴 먼저, 표지 건너뜀, 최소 길이)을 시험 안에서 다시 지어 출력과 수를 그대로 견준다. 「왼쪽 먼저」 사례를 더했다.
8. **F8 주석.** `ArtifactEvent`의 `reported`(보고가 있고 `saved`가 아닌 모든 결과)와 `step`(엔진의 해제와 안전화)의 주석을 계약에 맞췄다.
9. **F9 다이제스트.** `hbs_run_store` 시험 `the_digest_sample_is_its_text_and_the_record_cites_it`를 더했다. 견본이 그 해시한 글의 SHA-256이고, 줄의 낱말 차례가 맞고, 판 7 머리 둘이 그 값을 쓰는지 본다.

**계약의 문제 10~14**
10. **걸려 있는 시작.** 어댑터가 시작을 받은 순간 id를 표에 넣는다. 그래서 진행 중인 시작은 안전화나 EOF를 비켜 가지 않고, 끝나거나 취소된 뒤 멈춘다. 모르면 `unknown`이고 정지를 시도한다. 고친 곳: `hbs_adapter.md`, `hbs_engine.md`, ADR 결정 28.
11. **안전 계획 상한.** `SAFE_PLAN_ENTRIES_MAX` = 128을 엔진 상수로 두었다. 넘는 시작 하나만 `not_sent`(`safe_plan_full`)이고 실행은 안전화하지 않는다. 저장된 판은 그대로 온전하다. ADR 결정 29.
12. **가림의 한계.** 위 5와 같다. 정한 규칙은 자르기 차례와 `hbs.exe` 출력이다. 이름 붙인 한계는 짧은 값과 이스케이프 꼴이다. UTF-8이 아닌 바이트는 16진 두 꼴만 찾는다.
13. **아티팩트의 합과 여유.**
   - `MAX_RUN_ARTIFACT_BYTES`는 잰 모든 파일의 합이다(결과와 상관없이).
   - 선언 합이 남은 양을 넘거나, 여유가 선언 합 + `ARTIFACT_DISK_RESERVE_BYTES`(1 GiB, 기록의 몫)보다 작으면 그 호출은 `not_sent`(`artifact_space`)다.
   - 팩이 선언 밖에 쓰는 것은 묶지 못한다고 적었다. ADR 결정 30.
14. **HB-18.** `quality-rules.md` HB-18의 차례를 safe, kick, cancel과 credit, 세션의 정지, invoke로 고쳤다. ADR 결정 31.

**J207: P3-C1 손 기준 셋을 바로잡음**(판 필드는 그대로, `fixtures/README.md`에 적음)
- (a) `plan-refused.hbt`: `stop log`를 `wait 20 min` 앞(34행)으로 옮겼다. 33행까지의 바이트와 `plan-refused.diag`는 그대로다.
- (b) `session.hbt`: 그룹에 `param port rig.bus`를 더하고 몸을 `port.unlock`, 부름을 `call unlock_with port=bus key=…`로 고쳤다. 7행부터 한 줄씩 밀렸다.
- (c) `session.hbt`: 창을 `within 100 ms .. 1 s full`로 고쳤다.
- gate가 이 파일들을 읽는 `hbs_plan`·`hbs_script`의 시험도 함께 돌렸다.

## 수용 기준별 근거
- 계약 문서의 예가 손 fixture로 있고 판 필드가 있다. 이번 회차에 더한 것: `session-ends.cases`(`hbs-session-ends 1`), `redact.cases`(판 2), 변형 25줄, 잼 사례 11개, `v7.lines`의 safe 줄.
- 골격은 컴파일된다. 기존 시험과 새 시험이 gate에서 통과했다.
- 핵심 gate PASS(커밋 fea645f3a).

## 설계 결정과 이유
- **세션 답의 `outcome`.** 세션 답에 `outcome`을 더했다. 장비의 거절을 `device.invoke`와 같은 자리에서 받아야 결과 철자 일곱을 모두 전송에서 얻는다. 어댑터가 장비 전에 거절한 것은 지금처럼 오류 답이다.
- **세션 끝 행.** 세션 끝을 새 줄 종류가 아니라 접기 규칙으로 두었다. 엔진이 쓰는 줄은 그대로이고, 기록의 사실(정지, 끝남, 안전 답)에서 결과를 짓는다. 그래서 확인 없는 「stopped」는 `commanded` 낱말로 드러난다.
- **이름의 범위.** 이름 범위를 실행마다로 두지 않았다. 앞 실행의 `unknown` 세션이 같은 연결에 남아 있을 수 있으므로, 연결 수명을 덮는 엔진 세션 단위가 필요하다.
- **안전 계획 상한.** 상한에 닿은 시작은 엔진이 보내지 않는다. 그 세션 없이도 저장된 판이 온전하므로 실행 전체의 안전화는 과하다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2748 file(s) from 41 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 729 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 범위 밖 문서는 앞 보고의 목록 그대로다(`hbs_plan.md`, `hbs_files.md` 29.3, `hbs_bench.md` 35절, `hbs_schema.md`, `hbs_sim.md`, 코드 지도). 이번에 더할 것이 둘 있다.
  - `ux.md` 3절: 「세션 끝」 행의 낱말. 채널의 끝 상태 낱말을 쓴다(P3-C4).
  - `hbs_plan.md`의 `hbs_plan.md` 「P3-C1」: `plan-refused.hbt`의 줄 수 설명. 바뀐 줄 번호는 34~36행뿐이고 진단 표는 그대로다.
- 저장소가 8바이트보다 짧은 비밀을 거부하는 규칙은 P3-C4의 몫이다(본문에는 「그보다 짧은 비밀을 받지 않는다」로 적었다).

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **수용 기준 초안에 더할 것.**
   - P3-N2: 「시작의 결과」 표, 엔진 세션 단위의 일련, `SAFE_PLAN_ENTRIES_MAX`.
   - P3-N3: 판 7의 접기에 「세션 끝」 행과 종료 코드(`session-ends.cases`), `safe` 줄 `sessions`의 `reason`, 세션 답 `outcome`의 코덱(변형 25줄).
   - P3-N4: 「세션 메서드의 답」 표, `redact.cases` 판 2, 잼의 마디 규칙과 `outside_run_folder`, 합과 여유의 `artifact_space`, 어댑터가 받는 순간 표에 넣는 규칙.
2. **`wire-keys.txt`.** 앞 목록에 `outcome`, `reason`을 더해 주십시오(이미 있으면 그대로).

REPORT P3-C2 fea645f3a17330fdd75f7d48fab43f8a3ed812db gate=PASS
