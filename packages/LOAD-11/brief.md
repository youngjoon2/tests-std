# LOAD-11 `hbs_assist` operate 시험의 멈춤 (Opus, g2)

- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/LOAD-11`, base main `276e20c8487153fefe8ba2d4aadb54d275a8a636`.
- **보고.** 본문을 `D:\hbstudio-wt\g2\target\load11\report.md`에 쓴다(쓰지 못하면 마지막 메시지에 낸다). `AGENTS.md` 8절의 형식이다. 마지막 줄은 `REPORT LOAD-11 <커밋> gate=PASS|FAIL`.

## 문제

main `276e20c8`의 전체 gate가 두 번 연속 `hbs_assist`의 시험 바이너리 `tests/operate.rs`에서 실패했다. 네 시험 가운데 하나가 감독기의 사례 한도 60초에 걸린다. 걸린 시험은 실행마다 다르다:
- `a_look_operation_goes_from_the_pipe_to_its_card_and_back`(전체 gate 두 번)
- `a_second_request_while_one_waits_is_busy_on_the_pipe`(그 바이너리만 돌린 한 번)

같은 바이너리를 혼자 세 번 더 돌리면 모두 통과하고, 넷이 0.05초 안에 끝난다. 그러니 느려서가 아니다. 어떤 차례에서 끝없이 기다린다. 걸린 일꾼의 stdout은 `test … ` 뒤에 아무것도 없고 stderr도 비었다. 감독기가 남긴 사례 폴더는 `D:\hbstudio\target\testkit\case-28632-2`와 `case-1896-3`이다(읽기만 한다).

c95f9812 이후 이 바이너리가 쓰는 크레이트(`hbs_assist`, `hbs_control_mcp`, `hbs_rpc`, `hbs_agent`, `hbs_testkit`)에서 바뀐 것은 `hbs_assist/src/host_message.rs`의 12줄(설정 번호 필드)뿐이다. 그래서 전부터 있던 경합일 수 있다. main `9d047098`의 전체 gate는 통과했다.

## 목표

1. 멈춤의 원인을 찾는다: 어느 쪽이 무엇을 기다리고, 어떤 차례에서 그 깨움이 오지 않는가. 제품 코드(파이프 통로, 카드, 모델)의 결함인지 시험의 결함인지 가린다.
2. 원인을 고친다. 제품 코드의 결함이면 제품 코드를 고친다. 시험만의 결함이면 시험을 사건으로 촉발하게 고친다(`AGENTS.md` 12절, sleep 없음). 한도를 늘리거나 재시도로 넘기지 않는다.
3. 그 차례를 결정적으로 만드는 시험이 있다. 고치기 전에는 멈추거나 실패하고, 고친 뒤에는 통과한다.

## 수용 기준

1. 보고에 원인(기다리는 쪽, 오지 않는 깨움, 그 차례)과 근거가 있다.
2. 목표 3의 시험이 있고, 고치기 전의 코드로 실패(또는 멈춤)함을 확인한 방법을 적는다.
3. `.\tools\cargo.ps1 test -p hbs_assist --all-features --test operate`를 스무 번 연이어 돌려 모두 통과한 출력의 요약이 보고에 있다.
4. 핵심 gate PASS:
   `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\LOAD-11\scope.txt`

## 범위 밖

범위 파일 밖. 계약 문서는 동작이 바뀌는 경우에만 범위의 문서를 고친다.
