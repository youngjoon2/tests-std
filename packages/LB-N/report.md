# LB-N 보고 (수정 회차 1)
- rev: 23 | package: LB-N | status: done
- branch: pkg/LB-N | commit: cc2bfdcd00397512d2a8dc644e7291503f15ffbc | gate: PASS

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

## 변경 요약
- **F1(J131 a).** `local_layer`가 차례대로 묻는다.
  1. 링크를 따라가지 않고 그 이름의 항목을 묻는다(`symlink_metadata`). 항목이 있으면 읽고, 읽다가 실패하면 무엇이든 오류다.
  2. 항목이 없으면 폴더를 나열한다. 폴더가 답할 때만 「없음」이다.
  3. 그 밖의 답은 모두 오류다.
  - 시험: 대상이 없는 링크, 자기 자신을 가리키는 링크, 파일로 가는 링크(디스크). 폴더가 답하지 않는 경우(손으로 지은 답). `hbs check --bench`는 종료 2다.
- **F2(J131 b).** 세션 실행은 시작할 때 연결이 고정한 두 층과 지금의 두 층을 견주고, 다르면 거부한다(`inputs_changed`, 「연결한 벤치 파일이 바뀌어 벤치 재연결 필요」). `Destination::Session`은 공용 층의 다이제스트를 반드시 댄다.
- **J131 c.** 수동 세션 기록의 `inputs`에 `bench`와 `bench_local`의 바이트를 넣는다.
- **J131 d.** probe의 종료 코드는 그대로다.
- **F3.** 엔진 제어 시험 셋과 단위 시험 셋을 더했다.
  - `None` 갈래는 `connection::device_key` 하나로 모았다.
  - 변이 셋은 실제로 넣어 실패를 확인했다: 주소 없음 거부, 역할 거르기, `client_saw`.
- **F4.** 기본값 채우기를 지웠다.
- **main 합침.** ef978961을 합쳤다(eec5425b).
- **기존 시험 하나.** `only_human_approval_…`가 판정 b에 따라 거부를 확인하게 바꿨다. 되돌린 뒤의 시작이 도는 것도 본다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
7회차에 통과했다. 5회차는 위의 기존 시험, 6회차는 환경 문제로 떨어졌다.

## 리드에게 요청
- 기존 시험의 기대를 바꾼 것을 확인해 달라.
- 「벤치 재연결 필요」 문구를 확인해 달라.

REPORT LB-N cc2bfdcd00397512d2a8dc644e7291503f15ffbc gate=PASS