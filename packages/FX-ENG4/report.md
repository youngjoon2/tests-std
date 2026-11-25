# FX-ENG4 보고
- rev: 16 | package: FX-ENG4 | status: done
- branch: pkg/FX-ENG4 | commit: 591616882a076982e2befb9fcada855415b000dd | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

수정 회차 1(`fix.md`, reviewed_commit f052bb7c)의 보고다.
- 앞 회차의 커밋 f052bb7c8972c114091364c9ef5f3d1b9a17781a는 다시 쓰지 않았다.
- 그 위에 병합 커밋 하나를 더했다: 59161688, 부모 f052bb7c와 main 8665f0c1.

## 변경 요약

**F1 [주요] `crates/hbs_engine/src/stream.rs`의 FX-ENG3과의 병합 충돌: 고침.**
- 허락받은 대로 main `8665f0c188aa8d42cddea53fca644dddd388a060`을 이 가지에 `git merge`로 합쳤다.
- 충돌은 `stream.rs` 하나였다. 나머지 파일은 자동으로 합쳐졌다: `command.rs`, `walk.rs`, `tests/stage_two/mod.rs`, `tests/stage_two/streams.rs`, `hbs_engine.md`, `hbs_cli/tests/hbs_cli.rs`.
- 충돌 자리는 셋이었고, 모두 두 동작을 함께 살렸다.
  1. `EventLine`의 필드: FX-ENG4의 `weak_seen`과 FX-ENG3의 `derive`, `unread`를 모두 둔다.
  2. `EventLine::new`의 초기값: 셋 모두 `None`.
  3. `at_end`의 끝:
     - `let (value, unread) = self.unread_inside(span, verdict);`로 FX-ENG3의 몫을 받는다. 실패한 파생 줄의 못 읽은 원문과 그 출처다.
     - `origin`은 약한 항목의 출처(판정 불가(약한 근거)일 때만, FX-ENG4)이거나, 그것이 없으면 못 읽은 줄의 출처다.
     - 판정 줄은 `self.judged(verdict, None, value, origin, shown, span.end)`다.
     - 두 몫은 만나지 않는다. 앞은 실패에만, 뒤는 실패가 아닌 판정 불가에만 선다.
- `EventLine::item` 첫머리의 FX-ENG3 추출(`derive.take`, `Taken::Unread`)은 자동으로 합쳐져 그대로다. 추출이 만든 항목이 FX-ENG4의 `found`·`outcome`(`Found::Weak`)을 지나므로, 파생 줄의 약한 항목도 `expect`를 끝내지 않는다.
- 이 회차에 바꾼 것은 충돌 풀이뿐이다. 이 꾸러미의 다른 코드, 시험, 문서, fixture는 f052bb7c 그대로다. `hbs_catalog`, `hbs_plan`은 고치지 않았다.
- 확인:
  - 합친 뒤 `hbs_engine`의 시험이 모두 통과했다(353개 + 단위 6 + doc 9).
  - 그 가운데 FX-ENG3의 `stage_two::fx_eng3::*` 다섯이 통과했다: `a_derived_reading_is_judged_on_the_number_its_pattern_finds`, `never_on_a_derived_reading_meets_only_its_numbers`, `a_line_whose_number_cannot_be_read_fails_with_its_text`, `a_host_only_code_command_runs_in_a_simulated_session`, `a_test_the_selection_left_out_does_not_stop_the_chosen_one`.
  - FX-ENG4의 시험도 통과했다: `stage_two::streams::weak_item`, `a_strong_match_after_weak_items_passes_the_expect`, `stage_two::scenarios::stream_faults_gives_the_reference_lines`, `stage_three::fx_eng4::*` 열.
  - 이 가지는 main 8665f0c1을 품으므로 다시 합칠 충돌이 없다.

아래 절의 나머지 내용은 앞 회차 보고(`report-r1.md`)와 같다. 그 표와 결정, 남은 것, 요청은 바뀌지 않았다.
- 지적별 한 일: 비정상 끝의 `not_run`, FR-FNA-25 `let`의 원천, 명령줄 `stopped` 낱말, 사건 줄의 약한 항목. 넷 다 고침.
- 시험 이름, 변이 확인, 바꾼 기존 시험과 fixture.

## 수용 기준별 근거

- **fix.md의 실패 방식.** `git merge-tree --write-tree 8665f0c1 f052bb7c`의 CONFLICT는 병합 커밋 59161688로 풀렸다. 그 트리에서 FX-ENG3의 파생 읽기 시험과 FX-ENG4의 약한 항목 시험이 함께 통과한다(위). 핵심 gate도 통과한다(아래).
- 그 밖의 수용 기준 근거(공통 4절 1~4, 지시 1~3)는 `report-r1.md` 그대로다.

## 설계 결정과 이유

- **`at_end`의 `origin`.**
  - 판정이 판정 불가(약한 근거)이면 약한 항목의 출처다(FX-ENG4).
  - 아니면 `unread_inside`가 준 출처다. 그것은 FX-ENG3이 실패에만 싣는 못 읽은 원문의 출처다.
  - 둘을 `or`로 이었고, 판정이 둘을 가르므로 겹치지 않는다.
  - `unread_inside`는 지금처럼 늘 부른다. 그 안에서 `unread`를 비우는 것도 FX-ENG3의 동작 그대로다.
- 그 밖의 결정은 `report-r1.md` 그대로다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1902 file(s) from 43 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 695 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- base는 8665f0c1이다(바꾼 `scope.txt`). 바뀐 경로 53개가 모두 허락되었다.
- 선택:
  - 바뀐 파일의 소유 크레이트: hbs_cli, hbs_engine, hbs_record, hbs_wire
  - 범위의 크레이트 항목: hbs_cli, hbs_simhost, hbs_engine_client
  - 바뀐 fixture를 읽는 크레이트: hbs_cli, hbs_record, hbs_run_store
  - 풀리지 않은 읽는 쪽: hbs_bench
- 커밋 59161688 그대로의 작업 트리에서 돌렸다. 작업 트리는 깨끗하다. 전체 로그는 `D:\hbstudio-wt\n1\target\gate4.log`다.

## 계약과 다른 점, 남은 것

`report-r1.md`의 1~7 그대로다. 이 회차에 알게 된 것이 하나 있다.
- 합친 main에는 FX-ENG3의 `host_only` 코드 명령이 시뮬레이션에서 돈다(`stage_two::fx_eng3::a_host_only_code_command_runs_in_a_simulated_session`).
- 그래서 앞 보고의 "남은 것" 2(`let x = call …`을 걷기를 거쳐 시험하지 못함)는 이제 시험을 더할 수 있다.
- 이 회차는 fix.md의 결함만 고치므로 더하지 않았다(요청 2).

## 의존성과 lock 변경

없음. 이 회차에 보호 경로는 바꾸지 않았다. 병합으로 들어온 main의 변경은 이 꾸러미의 변경이 아니다.

## 리드에게 요청

`report-r1.md`의 1~3 그대로다. 요청 2를 갱신한다.
- 요청 2: FX-ENG3이 병합되어 `demo.spin_sample`(`host_only`)이 시뮬레이션에서 돈다.
- `let s = call demo.spin_sample …`과 `let w = $s`의 `let` 줄을 걷기를 거쳐 보는 시험을 다음 꾸러미에서 더할 수 있다.
- 줄을 짓는 쪽(`walk::output_let`과 `command_ended`의 `Let` 갈래)은 이미 있다.

REPORT FX-ENG4 591616882a076982e2befb9fcada855415b000dd gate=PASS
