# FX-SAFE2 연결이 없을 때 상태 표시줄의 [안전 상태로]

## 문제

FX-DOC2가 찾았다(`packages/FX-DOC2/report.md`의 "계약과 다른 점" 2, 판정 「FX-DOC2의 요청에 대한 판정」 3).
- FX-SAFE의 목표 2는 "벤치 패널의 `통전 가능성 남음` 행과 상태 표시줄의 [안전 상태로]가 연결이 없어도 그 채널을 안전 상태로 보낸다"이다. `hbstudio.md` 857행도 그렇게 적는다.
- 그런데 셸은 그 단추를 연결이 있거나 확인하지 못한 지난 연결이 있을 때만 그린다(`hbs_shell/src/shell.rs`의 `connected_bench`, `assembly_bench.rs`의 `publish_bench_status`).
- 그래서 앞 세션이 전원을 남긴 채 죽고 앱을 다시 띄우면, 상태 표시줄에 [안전 상태로]가 없다. 길은 Ctrl+Shift+F12, 시작 물음, 벤치 패널 셋뿐이다.

## 목표

1. 연결이 없어도 Station이 지닌 기록부의 마지막 읽기에 채널이 남았으면, 상태 표시줄에 [안전 상태로]가 그려진다. 누르면 FX-SAFE의 연결 없는 길(`bench.recover`)로 간다.
2. 그 단추의 켜짐과 꺼짐, 그 이유는 Ctrl+Shift+F12와 벤치 패널의 것과 같은 한 판단에서 온다(`BenchSnapshot::recovery_unavailable`).
3. 채널이 없고 연결도 없으면 지금처럼 그리지 않는다.

## 판단 (주도 세션)

- 새 안전 길이나 우회로를 만들지 않는다. FX-SAFE의 길과 판단을 그대로 쓴다.
- 실장비나 포트를 열지 않는다. 시험은 손 상태와 재생 상대만 쓴다.
- `fixtures/README.md`는 고치지 않는다(공통 규칙 3절).

## 필독

- `AGENTS.md`(3절 장비 안전. 경로는 절대 경로만. 파일은 편집 도구로만 고친다. 범위 밖 파일은 잠시라도 고치지 않는다. 하위 에이전트를 띄우지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`
- `packages/FX-SAFE/report.md`, `report-r2.md`, `packages/FX-DOC2/report.md`
- `docs/interfaces/hbs_shell.md`(상태 표시줄), `hbs_station.md`(연결 없이 안전 상태로), `hbstudio.md`

## 범위

- 범위 파일의 경로다.
- `hbstudio`의 새 시험은 `tests/fx_safe/` 아래 새 하위 모듈로 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 창 없는 시험: 기록부에 채널이 남은 PC 상태(임시 폴더)로 앱을 시작하면 연결 없이 상태 표시줄에 [안전 상태로]가 있다. 누르면 손 대화록과 같은 `bench.recover` 요청이 간다.
2. 기록부에 채널이 없고 연결도 없으면 단추가 없다. 복구 요청이 걸린 동안에는 같은 이유로 꺼진다.
3. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-SAFE2\report.md`
