# SLOT-N1 회차 2 (막힘의 판정 J177)

- reviewed_commit: fe1554be99a8a271aa445a10e03dc18ac534ff2f (네 보고 `report-1.md`)

## 판정
1. **막힘 1: 범위를 넓힌다.** 계약 타입 셋(`WindowEntry::Ordered`, `MarkMode`의 두 갈래, `ProjectedKind::Step`의 슬롯)을 이 꾸러미에서 넣는다. 범위 파일에 `crates/hbs_debug/**`, `crates/hbs_engine/**`, `crates/hbs_wire/**`, `crates/hbs_view_steps/**`, `crates/hbs_view_diagram/**`, 그 계약 문서, 보호 경로 `tools/policy/wire-fields.txt`를 더했다. 엔진·디버그·뷰의 몫은 새 갈래를 빠짐없이 받는 데까지만이다. 엔진의 슬롯 실행(SLOT-N2)과 화면 그림(SLOT-G)은 하지 않는다.
2. **막힘 2: 엔진이 슬롯을 돌리기 전에는 실행을 거부한다(네 길 b와 c 사이).** SLOT-N2가 병합되기 전까지, 슬롯·순서 기대·끝 읽기가 든 계획은 어떤 대상(시뮬레이션, 벤치, 디버그, 사전 점검의 실행 부분)으로도 시작되지 않고, 사람과 기록에는 그 이유가 보인다. 조용히 빠진 채 도는 길이 하나도 남지 않는 것이 기준이다. 이유의 이름과 자리는 네가 정한다. 다만 새 고정 낱말을 지어내지 말고 이미 있는 「이 단계에 없음」(`NotInThisStage`) 길을 쓴다. SLOT-N2가 그 거부를 없앤다고 계약(`hbs_engine.md` 또는 `hbs_plan.md`의 SLOT 절)에 적는다. 이것은 주도 세션이 허락한 계약 변경이다. 이 거부를 보는 시험을 둔다(사건 촉발, 시뮬레이션 실행이 거부되고 그 이유가 보임).
3. **계약 확인.** `observed_key(&ObservedReading) -> ObservedKey`(Result 아님)와 「`StepSlotError` 열거째 없앰」을 받는다. 열쇠의 인자를 「읽기의 인자 전부, 이름 차례」로 하는 것도 받는다(파생 읽기의 pattern·unit이 열쇠에 드는 것 포함). `hbs_plan.md`의 열쇠 규칙 문장을 그 규칙으로 고치고 까닭을 적는다. 계획 글의 `step_slot` 줄에 자리가 없는 것도 받는다.

## 절차
같은 worktree와 가지(`D:\hbstudio-wt\g2`, `pkg/SLOT-N1`)에 커밋을 더한다. 범위 파일(`scope.txt`)은 주도 세션이 고쳤다: base는 그대로이고 경로가 늘었다. 핵심 gate PASS 뒤 보고를 「회차 2」로 새로 쓴다. 「변경 요약」 맨 앞에 판정마다 한 일을 적는다. 마지막 줄은 `REPORT SLOT-N1 <커밋> gate=PASS|FAIL`.
