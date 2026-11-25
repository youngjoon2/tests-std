# FX-END 끝 자체를 적는 줄

## 문제

FX-ENG4가 비정상 끝마다 남은 선택 테스트를 `not_run`으로 남기게 했다. 그러나 정직성 틈이 하나 남았다(`packages/FX-ENG4/report-r1.md`의 "계약과 다른 점, 남은 것" 1).

- **어떤 끝인가.** 자기 줄이 없는 끝이다. 시뮬레이터의 「안전 상태로」, 절전, 유휴·일시 정지 만료, 저장되지 않은 안전 계획, 신원 불일치, 실행 오류가 그렇다.
- **무엇이 빠지는가.** 이런 끝이 마지막 테스트를 끊으면 남은 선택 테스트가 없어 `not_run` 줄도 없다. 그래서 기록 어디에도 그 끝이 적히지 않는다.
- **결과.** 끊긴 테스트는 `stopped_on_error`로 떠날 뿐이다. 그 전까지의 판정 줄이 통과였으면 접기가 통과나 판정 없음, 종료 0을 낸다.
- **설계와의 어긋남.** 설계 7장은 「중단」을 2로 본다.

제어 상실과 포트 상실은 자기 줄이 있어서 지금도 2다.

FX-DOC1이 찾은 결함 둘도 이 꾸러미가 고친다(판정의 「FX-DOC1의 요청에 대한 판정」 6c·6e).
- 명령줄의 채널 끝 상태 영어가 `Commanded (unconfirmed)`인데, ux 3절의 고정 어휘는 `Commanded (unverifiable)`다(`hbs_cli/src/output.rs`).
- 명령줄이 사전 점검 거부를 철자(`cannot-simulate`)로만 보인다. ux 3절의 `시뮬레이션할 수 없음`, `DUT 모델 없음` 같은 고정 어휘가 그 자리에 나오지 않는다.
- 계약: `hbs_record.md` 「내보내기 판 2」가 `dut` 등을 「clock 다음 속성」이라 적는다. 손 기준에서는 `<properties>` 안의 `<property>` 요소다.

벤치의 사건 `expect`도 이 꾸러미가 고친다(판정 「FX-BENCH의 요청에 대한 판정」 3, `packages/FX-BENCH/report.md`의 남은 것 2). 벤치에서 지연 없는 창의 항목 증거의 이른 쪽이 장벽의 끝이다. 그 시각은 동작을 보내기 전이라 항목이 늘 `js`에 걸친다. 그래서 공통 계수기가 검증되지 않은 벤치에서는 사건 `expect`가 통과할 수 없다(`hbs_engine.md` 16.4의 E3와 그 예외).

또 FX-ENG4가 남긴 시험 하나가 있다(요청 2). `let x = call …`의 `let` 줄을 걷기를 거쳐 보는 시험이다. FX-ENG3이 시뮬레이션에서 `host_only` 코드 명령을 돌리게 했으므로 이제 더할 수 있다.

## 목표

1. 실행을 끝낸 모든 끝이 기록에 줄로 남는다. 남은 테스트가 없어도 남는다.
2. 그 끝이 끊은 테스트는 `중단(그 끝의 이유)`로 접히고, 종료 2다.
3. JUnit·CSV·`hbs run` 콘솔이 같은 사실을 보인다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-1, 「FX-ENG4의 요청에 대한 판정」
- `packages/FX-ENG4/report-r1.md`, `packages/FX-ENG4/report.md`, `packages/FX-STOP/report.md`
- 설계 6.7절, 7장(종료 코드, 기록, 종료 경로)
- `docs/interfaces/hbs_record.md`(기록 판 2, FX-STOP 절과 FX-ENG4 하위 절), `hbs_wire.md`, `hbs_engine.md`(17.12, 17.12.1), `hbs_cli.md`(7.6)

## 판단 (주도 세션)

1. **끝의 줄.**
   - 자기 줄이 없는 끝도 끝 자체를 적는 줄을 남긴다.
   - 꼴은 정지 줄과 같다: 종류(그 끝의 이유 철자), 끝을 받아들인 때의 위치(테스트와 step), 시각, 시계 이름.
   - 정지 줄(`stop`)의 새 종류로 할지, 같은 꼴의 새 줄 종류로 할지는 네가 정한다. 새 철자와 필드는 `tools/policy/wire-fields.txt`와 `wire-keys.txt`에 더한다.
   - 이유 철자는 FX-ENG4의 `NotRunReason` 철자와 같은 것을 쓴다.
2. **접기.**
   - 그 끝이 끊은 테스트는 `중단(그 끝의 이유)`다. `TestResult::stopped`를 끝의 이유로 넓힌다.
   - 판정 줄의 미평가 이유는 FX-ENG2의 `stopped`를 그 끝의 이유로 넓힐지, 새 이유를 둘지 네가 정한다. 새 상태 낱말은 짓지 않는다.
   - 종료 2다.
   - 판 1 기록과 FX-STOP·FX-ENG4 기준 기록을 지금처럼 접는 시험이 남는다.
3. **`let`의 걷기 시험.** 시뮬레이션에서 `host_only` 코드 명령으로 `let s = call …`과 `let w = $s`를 돌린다. 기록의 `let` 줄(원천 `command`와 `from`)을 엔진 시험으로 본다. FX-SIMCMD가 병합되었으면 그 꾸러미의 `fx_simcmd::a_host_only_code_command_runs_to_its_verdict_and_record`의 둘째 테스트에 같은 단정을 더한다(`packages/FX-SIMCMD/report.md`의 남은 것 2).
4. **낡은 문장(FX-SIMCMD 요청 1).** `hbs_engine.md` 「시뮬레이션 세션의 `host_only` 코드 명령」의 호스트 항목("범위 밖이라 아직 없다 … `code-host-unavailable`")을 `hbs_cli.md`의 「시뮬레이션 실행의 `host_only` 코드 명령」 절을 가리키게 고친다. `fixtures/README.md`에 `s8/multi_profile`과 `s9/sim_command` 행을 더한다.
5. **고정 어휘(6c·6e).** 명령줄은 끝 상태와 사전 점검 거부를 ux 3절의 고정 어휘로 보이고, 철자를 함께 적는다.
6. **벤치 사건 증거의 이른 쪽.** 벤치에서 지연 없는 창의 항목 증거의 이른 쪽은 엔진이 동작을 보낸 순간이다(FX-ENG2의 `counted_from_send`). 보낸 뒤에 받은 항목만 그 창의 증거다. 보내기 전에 받은 항목은 지금처럼 다룬다. `hbs_engine.md` 16.4를 고치고, FX-BENCH의 `fx_bench::an_event_that_decides_the_window_ends_it_on_a_bench` 기대(판정 불가)를 통과로 바꾼다.
7. **걸린 교환이 없을 때의 스트림(FX-BENCH 수정 회차의 남은 것 2).** 걸린 교환이 없을 때(`pending`이 `Nothing`, 예: 권한 대기) 온 `Stream`이 엔진 오류(`run.rs`의 `lost_place`)로 실행을 끝낸다. 벤치에서는 스트림 메시지가 언제든 온다. 엔진은 그 메시지를 오류로 끝내지 않는다. 그 항목은 기록에 남고, 줄 판정 규칙대로 다룬다. 조용히 버리지 않는다. 재생하는 벤치 호스트로 재현한다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-SIMCMD가 `hbs_cli`의 시뮬레이션 세션(`run.rs`, `session.rs`, `engine_control.rs`)을 고칠 수 있다.
- 같은 때 FX-GEN2가 `hbs_cli`의 적재와 선택, `hbs_record`의 머리를 고칠 수 있다.
- 이 꾸러미는 FX-SIMCMD와 FX-BENCH가 병합된 main에서 시작한다.
- 이 꾸러미는 엔진의 끝 경로, 기록 줄과 접기, 전송, `hbs_cli/src/output.rs`·`text.rs`의 끝 낱말만 고친다.
- 화면(`hbs_runs`, `hbs_view_*`)은 고치지 않는다(N 차선). FX-UI2e가 화면 낱말을 `hbs_runs/src/words.rs` 한 표에 모았다. 끝의 새 이유나 `TestResult::stopped`의 꼴이 바뀌면 그 표와 쓰는 곳이 따라야 한다. 그 일은 뒤의 G 꾸러미가 한다. 기록 API는 넓히기만 해서 그 크레이트들이 컴파일되게 한다. 깨질 수밖에 없으면 그 자리를 보고한다.
- 기록 판은 FX-GEN2가 3으로 올렸다. 끝의 줄을 판 3의 새 철자로 더할지, 판을 올릴지 네가 정한다. 판을 올리면 `hbs_wire`의 고정 시험(`pin`)과 판을 박은 시험을 함께 바꾼다.
- 새 명령줄 시험은 `crates/hbs_cli/tests/fx_end/`에 두고, `mod fx_end;` 줄을 `tests/hbs_cli.rs`의 `mod fx_eng4;` 줄 바로 뒤에 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 끝마다 마지막 테스트를 끊는 시뮬레이션·연습 시험이 있다. 끝은 안전 상태로, 절전, 유휴 만료, 일시 정지 만료, 저장되지 않은 안전 계획, 신원 불일치, 실행 오류다. 각 시험은 다음을 본다:
   - 끝의 줄이 있다.
   - 끊긴 테스트는 `중단(이유)`다.
   - 종료 2다.
   - JUnit·CSV가 같은 사실을 보인다.
2. 기준 기록을 새로 손으로 쓴다(새 파일).

## 보고

`D:\hbstudio-wt\coord\packages\FX-END\report.md`
