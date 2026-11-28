# AIC-F AI 조작의 남은 사실 (계약 변경, AIC-P 뒤, G)

## 문제

AIC-P(조립)가 동작 서른다섯을 사람의 명령과 같은 길로 이었다. 그 가운데 열두 조작은 조립이 닿는 표면에 그 값이 없어 `수행하지 못함(이 판에서 지을 수 없는 사실: {멤버})`로 끝난다(0이나 빈 목록으로 채우지 않았다). 목록은 `D:\hbstudio-wt\coord\packages\AIC-P\report-r2.md`(또는 그 뒤의 `report.md`)의 「지을 수 없는 사실」 표다. `get_state`는 프로젝트 밖의 탭을 빼기만 하고 그 수를 말하지 않는다. `get_run`의 판정 낱말에 철자가 없다.

## 목표

그 사실들을 계약 59의 3절 "결과" 칸대로 짓는다. 그러려면 범위 밖이던 크레이트에 공개 표면을 더해야 한다. 이 꾸러미는 그 표면을 더하는 계약 변경 꾸러미다(주도 세션이 허락한다). 표면은 사람의 화면이 이미 쓰는 같은 값을 주는 것이다. 새 판단이나 새 계산을 짓지 않는다.

## 판단 (주도 세션)

1. **같은 값.** 사실은 사람의 화면(탐색, 문제 패널, 단계 보기, 결과 보기, 벤치 패널, 중단점 목록, 실행 패널)이 보이는 같은 값에서 짓는다. 화면에 없는 값을 새로 계산하지 않는다. 화면이 그 값을 지니지 않으면 짓지 말고 보고한다.
2. **표면을 넓히기만 한다.** 공개 함수, 접근자, `pub use`를 더한다. 지금 표면의 서명과 동작을 바꾸지 않는다. 바꾼 표면을 각 크레이트의 계약 문서에 적는다.
3. **`get_state`의 프로젝트 밖 탭.** 경로는 싣지 않고(계약 59의 3절) 그 수를 싣는다(멤버를 더하는 사실 타입의 변경. 계약 59의 3.1절, `hbs_wire::operate`의 `Facts`, 손 기준의 바이트가 바뀌면 손으로 다시 쓰고 까닭을 적는다).
4. **판정 낱말의 철자.** `get_run`의 `verdicts[].verdict`에 판정 축의 철자를 싣는다. 그 철자를 주는 표면이 없으면 더한다.
5. **열둘을 모두 닫는다.** 이 꾸러미 뒤 트리에 `이 판에서 지을 수 없는 사실`이 남지 않는다. 닫을 수 없는 것이 있으면 그 까닭과 함께 막고 보고한다.

## 필독

- `AGENTS.md`(Rev 18)
- `docs/interfaces/hbs_control_mcp.md`의 3·7·10절
- `D:\hbstudio-wt\coord\packages\AIC-P\report.md`와 `report-r2.md`, `AIC-W\report.md`(사실의 입력 타입)
- 표면을 더할 크레이트의 계약 문서: `hbs_workspace.md`, `hbs_runs.md`, `hbs_station.md`, `hbs_plan.md`, `hbs_wire.md`의 「AI 조작」
- `packages/FR/judgment.md`의 「AIC-P」 절

## 범위

`scope.txt`의 경로다(AIC-P 병합 뒤에 주도 세션이 쓴다).

## 수용 기준

1. 열두 조작마다 사실을 짓는 창 없는 앱 시험이 있고, 그 사실이 같은 상태의 사람 화면이 보이는 값과 같다.
2. `get_state`의 프로젝트 밖 탭 수, `get_run`의 판정 철자를 보는 시험.
3. 트리에 `이 판에서 지을 수 없는 사실`이 없다.
4. AIC-P가 남긴 같은 길의 시험(판정 「AIC-P」 회차 3 요청 1): 명령과 조작이 같은 상태에서 같은 이유를 주는 사례를 AIC-P가 본 것 밖의 동작마다 하나(`list_tests`, `get_diagnostics`, `get_plan`, `list_packs`, `list_profiles`, `list_benches`, `new_project`, `open_example`, `new_test`, `import_test`, `export_test`, `debug_control`, `set_breakpoint`, `replay_plan`, `bench_discover`, `make_safe`), `save_document`의 화면(더러움이 풀림), 실행 전 확인의 [확인하고 실행] 뒤 시작, `pause_run`·`debug_control`의 수행 흐름, 사실이 줄 한도를 넘을 때의 `could_not_perform`(AIC-P 회차 2 판정 P4). 앱에서 차례를 정할 수 없는 것은 근거와 함께 남긴다.
5. AIC-P 수정 회차가 남긴 시험(판정 「AIC-P」 수정 회차 요청 1): `bench_connect`의 읽기 실패와 사람의 연결 검토 취소(`수행하지 못함(연결 검토 취소)`), `bench_close`의 실패, `bench_discover`의 세션 시작 실패에서 카드가 끝나고 답함, 멈춘 디버그 실행의 `get_run`의 `halt`, 읽지 못한 기록의 `list_records`의 `unreadable`. 손 재생 대본은 `crates/hbstudio/tests/` 아래에 둔다(AIC-P의 `tests/aic_p/*.script` 전례).
6. 핵심 gate PASS. 새 시험마다 잡을 변이를 보고에 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-F\report.md`
