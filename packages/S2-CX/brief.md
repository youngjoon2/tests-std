# S2-CX 2단계 전환(계약 변경): 옮겨 둔 std 팩을 제품 자리로, 물러난 1단계 기준 지우기
- package: S2-CX | 단계: 2 | 물결: 5 뒤(S2-N16b 바로 뒤, 그 사이에 병합 없음) | 차선: N(계약 변경)

## 문제

2단계의 std 팩(매니페스트와 타입 파일 여섯)은 1단계 기준을 그대로 두려고 `fixtures\s2\packs\std\`에 옮겨 두었다(계획 W-5, OD-1). 제품 자리 `packs\std\`에는 1단계의 `types\supply.type.toml` 하나뿐이고 매니페스트가 없다. 물결 꾸러미들이 저마다 자기 크레이트의 시험을 2단계 기준으로 바꿨다(S2-N4a, N9b, N15, N16b). 이 꾸러미가 전환을 끝낸다(계획 L-8).

## 목표 (계획 L-8 그대로, 이것만 한다)

1. `fixtures\s2\packs\std\`를 `packs\std\`로 옮긴다. 바이트는 같다(다이제스트는 바뀌지 않는다).
2. `hbs_files::fixtures::product_place()`가 새 자리를 답한다.
3. `packs\std\types\supply.type.toml`의 1단계 바이트를 `fixtures\s1\` 아래의 얼린 파일로 베끼고, 1단계 타입 fixture의 `include_str!`(`TEXT_SUPPLY_V1`)가 그 파일을 가리키게 한다. 1단계 타입 fixture(`supply_v1()`, `registry_two_majors()`, `registry_with_destructive()`)는 손으로 만든 값 그대로다.
4. W-5가 물러났다고 이름 붙인 파일 가운데 이제 어느 시험도 읽지 않는 것을 지운다: `fixtures\s1\script\diag\*`(S2-N4a부터), 팩과 함께 머리나 악수 다이제스트가 바뀐 1단계 프로세스 기준(`hbs_simhost`는 S2-N15부터, `hbs_cli`는 S2-N16b부터), OD-20 아래의 1단계 계획 fixture. 어떤 시험이든 아직 읽는 파일은 지우지 않고 보고한다.
5. `fixtures\README.md`를 맞춘다(옮긴 자리, 지운 것, 덧붙임 1의 예외가 끝남).
6. 결정 24절의 3: `fixtures\s2\digests\std.txt`의 경로 칸과 그것을 견주는 시험 셋을 경로만 바꾼다(내용 다이제스트는 그대로).

## 손댈 파일 (주도 세션의 조사, S2-N16b 병합 뒤 다시 확인한다)

옮긴 경로를 글로 적은 파일(main `f4f5eae` 기준, S2-N16b 병합 뒤 다시 확인함):
- `crates/hbs_catalog/src/fixtures/mod.rs`, `src/fixtures/std_pack.rs`, `tests/build/mod.rs`, `tests/std_files/mod.rs`
- `crates/hbs_files/tests/registry_digests/mod.rs`, `tests/registry_load/mod.rs`, `tests/std_pack_files/mod.rs`
- `crates/hbs_files/src/fixtures/mod.rs`(`product_place()`)

이 목록 밖에서 고칠 곳이 나오면 고치기 전에 보고서에 적는다. 첫 일로 목록을 worktree에서 다시 찾아 보고서에 크레이트마다 적는다.

## 필독

- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절의 W-5, 7.2절의 S2-CX 행과 그 아래, 11절의 L-8. `S2-C\decisions.md` 24절의 3.
- `fixtures\README.md`(덧붙임 1), `docs\interfaces\hbs_files.md`(제품 자리, 11절의 다이제스트), `hbs_catalog.md`(std 팩 fixture).

## 계약과 접점

- **어떤 시험의 기대도 바꾸지 않는다.** 바꿔야 하는 기대가 나오면 그것은 결함이고 고치지 않고 보고한다(L-8). 경로 글만 바뀐다.
- 다이제스트(팩, 레지스트리, 실행 입력)는 바뀌지 않는다. 바뀌면 멈추고 보고한다.
- G 차선 크레이트는 고치지 않는다. G의 시험은 `product_place()`로만 자리를 부르므로 그대로 통과해야 한다(C-10). 이 꾸러미의 수용은 주도 세션이 돌리는 전체 gate다.
- 스캔(계획 L-7): 제품 소스가 데모 팩을 이름 짓지 않는다는 규칙은 그대로 지킨다.

## 수용 기준

1. 위 목표 1~6.
2. 어떤 시험의 기대도 바뀌지 않았다(바뀐 것은 경로 글뿐이다). 다이제스트가 그대로다.
3. 핵심 gate가 통과한다. 주도 세션의 전체 gate가 통과한다.

## 검토

- 계약 변경이라 별도 검토가 하나 있다(계획 7.2절). 받아들인 결함은 한 번의 수정 회차로 고친다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-CX\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
