# SLOT-N2 회차 3 보고 (판정 J192)
- rev: 24 | package: SLOT-N2 | status: done
- branch: pkg/SLOT-N2 | commit: 7020baeb (eecd8368 위에 커밋 하나, 작업 트리 깨끗함) | gate: 돌리지 않음(지시대로 주도 세션의 main 사본 gate가 정한다)

fix.md의 항목은 모두 고쳤고 바뀐 크레이트의 시험이 앞에서 모두 통과했다. 계약 문서가 바뀐 곳이 있다(F1, F3, F5, 판정 7·8·9): 아래 「계약 바뀜」에 모았다.

## 변경 요약 (항목마다)

**F1 [주요] 실패에서 일시 정지한 기록을 접지 못함 → 고침.**
- 엔진 쪽을 고쳤고 접기 규칙 1은 그대로다.
- 슬롯 줄의 실패로 슬롯 끝에서 멈출 때, 판정 줄은 슬롯 끝에 쓰고 `slot` 줄은 `leave` 바로 앞에 쓴다. 이를 위해 새 단계 `SlotPhase::Judged`를 두었고, `cut`이 그 단계의 `slot` 줄을 쓴다.
- 디버거의 일시 정지(`pause` 줄)는 판정 줄과 `slot` 줄 사이에 선다.
- 유지·끝 읽기 중의 정지와 제어 상실의 자리도 `slot` 줄로 적는다(`slots::standing`). 앞 판은 자리를 비워서, 끊긴 슬롯의 미평가 줄을 접기가 거부했다. 이것은 F6 시험을 쓰다가 찾은 결함이다.
- 시험: `a_pause_at_a_failure_of_a_slot_keeps_the_record_foldable`.

**F2 [주요] 다음 격자 슬롯의 사건 줄이 너무 일찍 풀림 → 고침.**
- 준비할 때 값이 비어 있던 줄은 슬롯에 들어갈 때(`begin`) 그때의 값으로 다시 만들고 그때 무장한다.
- 값이 알려졌던 준비된 줄은 그대로 쓴다(`SlotRun::ready`).
- 끝내 값을 얻지 못한 `let`을 읽는 줄은 미평가(`earlier_failure`)다.
- 시험: `a_value_filled_in_the_hold_is_the_next_slots`. 값이 채워지면 통과(value=07), 비면 미평가를 본다.

**F3 [경미] 유지 중 일시 정지가 E 뒤에 풀려도 넘김이 아님 → 고침.**
- `SlotFacts`에 `released`(유지가 풀린 순간)를 더했다. 공개 표면이 바뀐다.
- 일시 정지가 든 슬롯의 「끝난 순간」은 줄이 끝난 순간, 다음 슬롯 준비가 끝난 순간, 유지가 풀린 순간 가운데 늦은 것이다. 일시 정지 없이 늦게 깨는 것은 지금처럼 넘김이 아니다.
- 계약 표(차례 2)를 이 뜻으로 고쳤다.
- 시험: 단위 시험 두 사례, `a_pause_in_the_hold_past_e_is_an_overrun`.

**F4 [경미] 슬롯 사이의 일시 정지 → 고침.**
- 일시 정지는 걷기 틀의 사슬에 `paused`를 세운다. 다음 슬롯이 관측자를 준비하는 동안의 일시 정지도 같다.
- 그래서 다음 슬롯은 `after_pause`이고, S는 일시 정지 뒤 걷기가 닿아 준비가 끝난 순간이다.
- 미리 준비된 사건 줄은 다시 준비하지 않고 그대로 쓴다. 장벽부터 끊기지 않고 관측했으므로 새 구간을 판정할 수 있고, 잡아 둔 항목이 상한을 넘으면 관측 공백이다. 판정 불가로 두는 대신 이 길을 고른 이유다.
- 시험: `a_pause_between_slots_starts_the_next_after_it`(둘째 step 줄의 중단점, 5 ms 뒤 이어 감).

**F5 [경미] 테스트 밖의 슬롯 → 쓸 수 있음을 확인하고 고침.**
- 확인: 그룹에 step과 `slot`을 두고 파일 `setup`이나 테스트 `setup`에서 부르면 계획기가 받는다(지적 없음).
- 접기: `FileResult::slot_overruns`를 더했다(공개 표면이 바뀐다).
- 실행 글: 파일 범위의 넘김은 그 파일의 줄(2a) 자리 바로 뒤에, 실행 묶음의 것은 묶음의 줄(3a) 바로 뒤에 2f 줄로 나온다.
- 내보내기: CSV는 `[run]` 행의 `warnings`에 싣는다. 실행에 다른 문제가 없어 `[run]` 행이 없던 실행이면 verdict와 reason이 빈 `[run]` 행 하나가 그 경고만 싣는다. JUnit은 묶음의 `<property name="warning">`이다.
- 시험: 엔진 `an_overrun_in_a_file_setup_is_the_files_warning`, 기록 `an_overran_slot_of_a_file_scope_is_a_warning_of_the_run`, 명령줄 `output.rs` 단위 시험.

**F6 [경미] 시험이 없던 길 → 시험을 더함(`crates/hbs_engine/tests/slots/round3.rs`).**
- 늦은 준비(`prepare`): 구독 응답을 3 ms 늦춤.
- 늦은 도착(`arrival`): 유지가 2 ms 늦게 깨고 다음 슬롯은 1 ms.
- `paused` 넘김: F3 시험.
- 유지 중 사람의 정지로 끊긴 슬롯.
- E 뒤 포트 상실로 끊긴 슬롯: 줄의 넘김 2 ms와 `not_evaluated/port_lost`.
- `MAX_HELD_ITEMS` 초과: `never`가 `observation_gap`.
- 스트림 공백: 순서 기대와 `never`.
- 넘긴 슬롯의 끝 읽기: `read_late=2000000`과 `slot_overrun` 표지.
- setup 안(그룹의 step)의 슬롯 실패: 준비 실패, 테스트는 오류, 본문은 돌지 않음.
- 시험이 찾은 엔진 쪽 고침 하나: 공백 시험에서 순서 기대가 공백 하나에 모든 자리를 판정 불가로 두는 것을 찾았다. 계약 글(「그 자리부터」)대로, 공백 앞에 받은 사건이 채운 자리는 판정하게 고쳤다(`EventLine::keyed_before_break`).
- 시험이 닿지 않은 길: `cut`에 reason이 `None`인 길(건너뛴 정리)이다. 슬롯 step은 setup·teardown에 직접 서지 못하고 그룹 호출로만 선다. 그 길에 열린 슬롯이 남는 경우는 시험하지 않았다.

**판정 7 (슬롯 줄의 오류는 미루지 않음) → 고침.**
- 판정 실패만 슬롯 끝까지 미룬다.
- 오류는 걷기의 다음 걸음에서 `slots::erred`가 찾아 멈춘다(`Stop::Error`). 끊긴 슬롯의 규칙대로 결정된 줄(그 오류 줄 포함), 미평가(`earlier_error`), `slot` 줄을 쓰고 `stopped_on_error`로 떠난다.
- 남은 동작 줄은 나가지 않는다.
- 슬롯이 열리자마자 오류인 줄이면 step의 첫 줄을 막는다(`top_erred`).
- 끝 읽기의 오류 뒤에는 남은 끝 읽기를 묻지 않는다.
- 시험: `an_error_under_a_slot_cuts_it_at_once`(읽기 실패 뒤 `wait`, 둘째 `send`, 다음 step이 없음).
- 설계 6.7은 보호 경로(`docs/design/`)라 고치지 않았다.

**판정 8 (시각을 찍지 않는 사건) → 문서만 고침.** 구현은 그대로다. 계약 문장을 구현과 같게 고쳤고, 「이름 붙은 한계」(사슬의 둘째 이후 슬롯의 사건 기대가 `edge_straddle`이 되기 쉬움, CSV 변환에서 특히)를 적었다.

**판정 9 (판 6 `mark` 자리) → 고침.**
- 접기는 열린 범위 안의 줄이거나, 가장 안쪽 열린 step의 바로 다음 형제 step의 줄만 받는다(`Open::next_sibling_step`).
- 둘 뒤의 step, 다른 테스트, 다른 파일의 줄은 `Misplaced`다.
- 시험: `a_barrier_names_its_step_or_the_next_one_only`.

**10 (결과 패널):** 하지 않음(SLOT-G의 몫).

## 계약 바뀜
- `hbs_engine.md` 「SLOT-C」: 넘김 표, 오류, 일시 정지, 실패 뒤의 줄 차례, 구현 절, 시험 목록.
- `hbs_record.md` 「기록 판 6」: 접기 규칙 3, `mark` 자리, 규칙 1의 엔진 쪽 설명, 내보내기 판 3의 실행 경고, 표면에 `FileResult::slot_overruns`.
- `hbs_cli.md`: 행 2f.
- 그 밖에 설명서(슬롯 절, 내보내기), `functional-spec.md` 4.8, 코드 지도 `pure.md`를 고쳤다.

## 돌린 시험 (`tools\cargo.ps1`, `--all-features`)
모두 통과했다.
- `hbs_engine`: 458(round3 시험 14 포함)
- `hbs_record`: 218
- `hbs_view_results`: 56 + 12
- `hbs_cli` lib: 214
- `hbs_cli` 통합 가운데 `slot_run`, `export`, `fx_meas`: 22
- `clippy -D warnings`: engine, record, cli, view_results에서 깨끗함.
- `cargo check --workspace --tests`: 통과.

## 의존성과 lock 변경
없음

## 리드에게 요청
- 7020baeb에 대해 핵심 gate를 돌려 주기 바란다.
- 설계 6.7(보호 경로)에 「슬롯 줄의 오류는 미루지 않는다」를 적을지 판단해 주기 바란다.

REPORT SLOT-N2 7020baeb gate=FAIL

## main 합침 (주도 세션 기록)
- main a5a8448a를 합침(33a1ee314f714afbab70d537ee95a4f9c11ae558, 충돌은 code-map/pure.md 한 곳, 둘 다 남김). 범위 파일 base를 a5a8448a로 옮김.
