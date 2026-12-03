# SLOT-N2 회차 2 보고
- rev: 24 | package: SLOT-N2 | status: blocked (회차 2의 고침은 끝났으나 gate 결과가 아직 없음)
- branch: pkg/SLOT-N2 | commit: 350b58e0 (작업 트리 깨끗함) | gate: FAIL (PASS를 아직 확인하지 못함)

fix.md는 PASS를 확인한 뒤에 보고하라고 했지만, 하네스가 지금 넘기라고 강제해서 gate가 끝나기 전에 보고한다. 350b58e0의 핵심 gate는 분리된 프로세스(pid 55484)로 돌고 있고, 넘길 때는 `[gate] START format` 단계였다. 출력 파일은 C:\Users\venbo\AppData\Local\Temp\claude\4f60777b415b3086\0f60ca64-036c-4957-8a4c-4893d077fc71\scratchpad\gate4.txt이고, 끝나면 마지막 줄이 `GATE-EXIT <코드>`다. 그 파일의 끝을 확인하거나 gate를 다시 돌려 주기 바란다.

## 변경 요약
판정마다 한 일:
1. **판정 1 (`cases.timeline`의 일곱 사례): 고쳤다.**
   - 일곱 사례의 기대 줄을 계약 글에서 손으로 다시 썼다. 고친 까닭을 `cases.timeline` 머리 주석과 `hbs_engine.md`(「손 기준의 고침(회차 2, 판정 J189)」)에 적었다.
   - `ordered_*` 다섯 사례: 테스트가 한 step뿐이라 멈춤이 가리는 것이 없다. `leave 4`의 흐름만 `stopped_on_fail`로 바꿨다.
   - `overrun.hbt`와 `endread.hbt`: `on fail continue`를 넣었다. 실패한 슬롯 뒤의 슬롯이 기준점(`after_overrun`, `after_end_read`)을 계속 보이게 하려는 것이다. 첫 step은 `stopped_on_fail`로 떠나고, 줄 번호는 하나씩 내려갔다.
   - 손으로 처음 쓸 때 `end_read`의 줄 번호를 +2로 잘못 밀었다(`endread.hbt`의 `uses` 줄은 둘이다). 시험이 그것을 잡았고, 파일에서 줄 번호를 다시 세어 +1로 고쳤다.
   - `STOPPED_ON_A_FAILURE` 우회를 없앴다. `every_case_of_the_hand_timeline`은 이제 열두 사례를 손 줄과 그대로 견준다.
   - 변형 시험 둘(`an_overrun_alone_leaves_a_pass_and_exit_code_zero`, `a_slot_after_an_end_read_starts_at_the_reply`)을 새 줄 번호로 고쳤다. 실패 줄이 통과하면 그 step이 `ran_to_end`로 떠나는지도 본다.
2. **판정 2 (n=7/8 짝을 무관한 예시로 읽음): 받아들여졌으므로 바꾼 것 없음.**
3. **판정 3 (계약 표면의 바뀜): 별도 검토의 몫이라 바꾼 것 없음.**
4. **판정 4 (gate): 아직 확인 못 함.**
   - fa8b66c9의 gate 결과는 `FAIL [scans]`였다. 크레이트 `hbs_wire` 밖의 문자열 리터럴에 wire 필드 이름이 13번 나왔다.
   - 원인은 세 곳이었고 모두 고쳤다:
     - `hbs_cli tests/slot_run`: JSON 문자열 대신 `hbs_run_store::read_run`으로 기록을 타입 있는 줄로 읽는다.
     - `hbs_engine tests/slots`: 사례를 이름 대신 파일 `overrun.hbt`로 찾는다.
     - `hbs_record tests/slots`: 판 사례의 머리 줄을 JSON 키 없이 읽는다.
   - 350b58e0의 gate는 위에 적은 대로 아직 돌고 있다.
- 이 회차의 시험 결과(모두 통과): `hbs_engine` 슬롯 시험 10, `hbs_record` 슬롯 시험 6, `hbs_cli` `slot_run`.
- 문서: `hbs_engine.md`(구현 절과 시험 목록), `functional-spec.md` 4.8.

## 수용 기준별 근거
1. 이제 충족한다. `every_case_of_the_hand_timeline`이 열두 사례를 주입한 시계로 돌려 손 줄과 그대로 견주고, 쓴 기록을 판 6으로 다시 접는다.
2~8. 회차 1 보고 그대로다. 이 회차에서 바뀐 것은 `slot_run`이 기록을 읽는 방식뿐이고, 같은 것(기록 판 6, `slot` 줄의 값, 판정)을 본다.

## 설계 결정과 이유
- 순서 기대 다섯 사례에는 `on fail continue`를 넣지 않았다. 한 step뿐이라 멈춤이 가리는 줄이 없고, 결정 7의 기본 흐름(`stop`)을 그대로 보이는 사례로 남는다.
- 넘김 사례의 실패 줄은 남겼다. 넘김이 판정을 바꾸지 않는다는 것을 보이는 줄이기 때문이다.

## gate 출력
350b58e0: 아직 끝나지 않음(넘길 때 `[gate] START format`).
fa8b66c9(회차 1 커밋)의 요약부:
```
[gate] FAIL [scans]: 13 wire field(s) outside hbs_wire (listed above)
```

## 계약과 다른 점, 남은 것
없음. 손 fixture는 이제 계약을 따른다.

## 의존성과 lock 변경
없음

## 리드에게 요청
1. gate4.txt의 `GATE-EXIT` 줄을 확인하거나 핵심 gate를 다시 돌려 주기 바란다.
2. FAIL이면 그 단계를 고치는 회차를 주기 바란다.

REPORT SLOT-N2 350b58e0 gate=FAIL

## main 합침 (주도 세션 기록)
- main 9a3d3bd9를 합침(833fee3d, 충돌 없음)과 문서 고침(eecd83686fa6f2c116046afecca220c9dd0cd0af). 범위 파일 base를 9a3d3bd9로 옮김. 에이전트는 슬롯·CSV 시험을 돌려 통과, 핵심 gate는 주도 세션의 main 사본으로.
