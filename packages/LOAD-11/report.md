# LOAD-11 보고
- rev: 24 | package: LOAD-11 | status: done
- branch: pkg/LOAD-11 | commit: caaf0c287a34b9239936807ca9bf1cd4368dde26 | gate: PASS

(주도 세션이 옮김: 에이전트가 `target\load11\report.md`를 쓰지 못해 마지막 메시지의 본문을 줄여 옮겼다. 증거 파일은 `D:\hbstudio-wt\g2\target\load11\`의 `gate2.txt`, `twenty.txt`, `s1`~`s6`.)

## 변경 요약

`hbs_assist` `tests/operate.rs`에 결함 둘이 있었다.

1. **멈춤(시험의 결함).** 손님의 읽기를 시험 스레드 밖으로 옮겼다(`Guest::read`, `Guest::rest`가 `async`, 읽기는 따로 스레드에서, `off_thread`). 읽기 앞의 `cx.run_until_parked()`를 뺐다. 결정적 시험 `an_answer_whose_wake_comes_after_the_turn_reaches_the_waiting_guest`.
2. **긴 답 시험의 단언 실패(제품의 결함, 계약 59 10절 위반).** `hbs_control_mcp`의 `Shared::close_now`(`Closer::close`)가 처음의 끝일 때 상태 잠금 아래에서 `CancelIoEx`로 파이프 호출을 취소한 뒤 돌아온다. 쓰기는 같은 잠금 아래에서 끝을 다시 보고 시작한다(`pipe::write_all`의 `begin`). `pipe::overlapped`는 `ERROR_OPERATION_ABORTED`를 `Done::Stopped`로 읽는다. 결정적 시험 `host::tests::a_closer_ends_a_waiting_write_before_it_returns`.
3. 계약 문서 `hbs_control_mcp.md` 10절, `hbs_assist.md` 시험 절.

## 원인

- **멈춤.** 시험 스레드(gpui `TestScheduler`의 하나뿐인 스레드)가 `run_until_parked()` 뒤 동기 `ReadFile`에서 막힌다. 모델의 배경 일 `operate::link::drive`도 같은 스레드에서만 돈다. 채널 스레드의 `give.send`가 일을 SCHEDULED로 바꾼 뒤 실행 목록에 넣기 전에 선점되면, 시험 스레드의 깨움은 흡수되고 `run_until_parked`는 빈 목록으로 돌아온다. 시험은 읽기에서 막히고 늦게 들어온 일을 돌릴 스레드가 없다. 근거: 메모리 계측(실패한 `busy` 사례의 차례), 부하 아래 원래 바이너리 68회 중 9회 실패. 실제 앱의 배경 실행기에는 진짜 스레드가 있어 제품 경로는 옳다.
- **긴 답.** `close_now`가 끝을 적고 곧 돌아오고, 기다리던 쓰기의 취소는 쓰는 스레드가 깨어난 뒤에야 일어난다. 그 전에 손님이 읽으면 온전한 줄이 간다. 계약 59 10절 「서버를 기다리던 `reply`는 줄을 온전히 쓰지 않고 곧 `Err(Ended(Closed))`로 돌아온다」를 어긴다.

## 수용 기준별 근거

1. 원인과 근거: 위.
2. 결정적 시험 둘. 고치기 전 확인: `Guest::read`만 옛 동작으로 되돌리자 60.01 s 사례 한도로 실패(gate와 같은 모양). 제품 세 파일을 base로 되돌리고 닫기 시험만 넣자 `a whole line after the close (205305 bytes)`로 결정적 실패.
3. 스무 번 연속 20/20 통과(5 tests, 0.06~0.29 s). 부하(8개 고리) 아래 `operate` 320회 중 0 실패, `hbs_control_mcp` 소스 안 시험 200회 0, `control_mcp` 통합 60회 0.
4. 핵심 gate PASS.

## 설계 결정과 이유

- 멈춤은 시험에서 고쳤다(제품의 일은 배경 실행기에서 도는 것이 설계). 답이 끝내 오지 않으면 gpui 멈춤 한도(15 s)에서 이유와 함께 실패한다. 감독기 한도는 그대로.
- 닫기의 취소는 상태 잠금 아래: `finish`가 같은 잠금 아래에서 끝을 적은 뒤에야 핸들을 닫으므로 핸들이 열려 있다. `writer` 잠금은 잡지 않는다(계약의 「쓰기가 기다리며 잡는 잠금을 잡지 않는다」 그대로). 쓰기 시작도 같은 잠금 아래에서 끝을 다시 봐 틈이 없다.
- 시험에 `SuspendThread`를 쓰지 않았다(SRW 잠금 내부에서 멈춰 교착). 아무도 켜지 않는 기다림 사건을 쓴다.
- 새 설정, fallback, 재시도, 한도 변경 없음.

## gate 출력
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 공개 표면 그대로, 동작이 계약 문장에 맞게 강해짐.
- 범위 밖 낡은 글: `docs/architecture/code-map/app.md` 405·407줄, `docs/process/handover.md` 232·272줄(「막히는 파이프 읽기를 쓰는 네 시험」 → 다섯, 막히는 읽기 없음).
- 확인 안 함: `operate/link/tests.rs`의 `answers_taken_are_written_without_the_tasks_next_turn`도 막히는 읽기를 쓴다(멈춤 보고 없어 그대로).

## 의존성과 lock 변경

없음(`CancelIoEx`는 이미 켜진 `Win32_System_IO`).

## 리드에게 요청

1. `hbs_control_mcp`는 규약 크레이트이고 닫기 동작을 바꿨다. 별도 검토가 필요한지.
2. 범위 밖 문서 두 곳의 서술.

REPORT LOAD-11 caaf0c287a34b9239936807ca9bf1cd4368dde26 gate=PASS

## 수정 회차 1 (주도 세션이 옮김)

- 끝 88d6b6f6. F1: link 시험을 실행기 없이 손수 폴링(흡수될 깨움 없음), 같은 꼴의 다른 자리 점검. F2: `write_line` 앞머리 검사를 지워 `begin`이 유일한 끝 검사가 되게 해 기존 시험이 변이 (a)를 잡음, 끝 적기와 `CancelIoEx`를 `end_and_cancel(&self, &mut State)`로 묶어 취소가 잠금 밖으로 못 감(형식이 지킴, 변이 (b)의 실행 시험은 없음). 부하 200회씩 세 바이너리 0 실패, 스무 번 연속 통과(`target\load11\twenty-r1.txt`). 핵심 gate PASS.

