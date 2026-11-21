# S2-D3 보고
- rev: 14 | package: S2-D3 | status: done
- branch: pkg/S2-D3 | commit: a72d5b9aa2d7c9749f1b44d9e79313bf5d84cac3(행 r3. 행 r2는 ee9a1cf022e01b422e1b77aa485a7354c1d98bc7, 행 r1은 d5d5be07dabad5f6dbb06db0c49069fe26f060ea) | gate: PASS

## 변경 요약

### r1 설계와 등록부

- **커밋.** `d5d5be07dabad5f6dbb06db0c49069fe26f060ea`(가지 `pkg/S2-D3`, base `1b1b651476855814a31bc20d4e252f6344329e30`). 고친 경로 열여섯: 설계 3, 4, 5, 6, 7, 11, 14장(보호 경로, 범위 파일이 정확히 적은 것), `docs/architecture/interfaces.md`, `docs/spec/ux.md`, `docs/interfaces/hbs_bench.md`, `hbs_plan.md`, `hbs_script.md`, `fixtures/README.md`, `crates/hbs_bench/tests/example/mod.rs`, `crates/hbs_bench/tests/ecu_a_model/mod.rs`, `crates/hbs_plan/tests/checks/mod.rs`. 제품 코드, fixture 파일, 결정 기록은 고치지 않았다.

**한 일 (inventory.md 1절, 항목마다 출처의 결정 절)**

설계 문서:

1. 설계 3장, `console`과 `can`의 안전 동사와 아무것도 보내지 않는 위치의 끝 상태(S2-C 결정 7절, 계획 OD-63 (a), OD-64 (a)): 고침. 표의 `console@1`에 `close`(de_energize, `state`로 확인)와 읽기 `state`(open / closed), `can@1`에 `bus_off`와 `state`(on / off), 두 안전 상태 칸에 그 동작과 확인 읽기. 표 아래 글머리 둘: 두 안전 동작의 등급(ADR 0028 G), 아무것도 보내지 않는 위치(`leave`)의 역할은 안전 계획에 항목이 없고 안전 요청·확인 읽기·끝 상태표 줄이 없으며 `safe_plan` 줄이 위치를 이유로 적고 종료 규칙은 그대로(`hbs_engine.md` 16.12절). 안전 상태가 없는 타입(`raw`)도 같다는 것은 16.12절과 그 절의 읽기 10을 따랐다.
2. 설계 3장과 14장의 타입 발췌(S2-C 결정 23절, d2 6): 고침. 3장의 표를 `hbs_catalog.md` 17.2절에 맞췄다: `confirmed_by`의 읽기, 상태 쌍 `output`과 `contact`, `output`의 "모름" 낱말, `trip{cause}`, `sense(mode)`, `pulse`의 등급과 쌍, `metering`의 `current`, `flash`의 레벨 `image`, `target_power`의 `power_on(voltage)`·`power_off`, 디버거의 위치 이름 셋, `error_frame{kind}`, `raw`의 인자. 표 아래에 17.2절과 16.3절을 가리키는 문장. "쌍둥이도 데이터다"에 표, 정격, 규칙. 14장의 발췌는 6번에 적었다.
3. 설계 4장, 매니페스트의 꼴·`program` 구분자·`[[unit]]`·검증되지 않은 제품 팩·메시지 스케치(S2-C 결정 7절, 계획 L-1, OD-17, OD-41 (a), OD-46 (a), OD-52 (a)): 고침. `[[type]]`의 `file`, `[[command]]`의 그룹 꼴(`id`, `file`)과 코드 꼴, `[[unit]]`은 2단계에 `unit-in-manifest`이고 열린 결정, 경로 규칙(`/` 구분, `path-form`, `files`에 나열), `run`의 `bin/adapter.exe`(`hbs_bench.md` 24절). "2단계의 읽기"에 `제품 자리(미검증)`과 3단계 관문의 전제(`hbs_catalog.md` 23.3절). 스케치의 `device.mark` 답에 `clock`, `device.event`의 항목에 `origin`, 메시지에 `clock?`, 시각의 이른 쪽 `null`. 글머리 셋: credit은 메시지를 센다, 구독을 끝내는 메시지는 없다(`device.close`가 끝낸다), 시계와 출처(`hbs_wire.md` 17.1, 17.2절).
4. 설계 5장, 심각도 `hint`(S2-C 결정 7절, 계획 OD-21 (a)): 고침. 검사 목록 아래 문단 하나: 심각도 `error`, `warning`, `hint`와 따로인 `unresolved`, 경고와 힌트는 계획을 멈추지 않음, 화면 낱말(`hbs_schema.md` 9.2절, ADR 0028 I).
5. 설계 6.9, 말뭉치의 자리(S2-C 결정 7절, 9절 행 b의 4): 고침. 목록의 위치를 `boot.messages`의 위치로 바꾸고 차례를 파일과 위치의 차례로 했다.
6. 설계 6.9, 새 종류 이름(S2-C 결정 9절 행 b의 10, S1-C 보고 요청 34): 고침(읽기 있음). 목록 열 줄의 종류 이름은 이미 병합된 철자였다. 요청 34는 "설계 6.9절에 없는 종류 이름"이 계약에서 고정되니 설계 쪽을 맞추라는 것이라, 6.9절에 종류 이름의 전체 목록이 어디 있는지(구문과 구조 `hbs_script.md` 20절, 결합 `hbs_plan.md` 4.12절)를 적었다. 목록에 줄을 더하지 않았다(아래 7).
7. 설계 6.9, 목록과 `(12행)`, 설계 밖의 말뭉치 줄 넷(S2-C 결정 31절의 2): 고침. `(12행)`은 `(6행)`. 넷(`boot.hbt` 6행 `role-undeclared`, `left-held` 셋)은 목록에 넣지 않고 목록 아래 글로 적었다: 그 줄들의 글은 `boot.messages`에 없어 목록에 넣으려면 새 글을 지어야 하고, 결정은 "규칙이 그 줄을 준다"는 것을 받아들였을 뿐 글을 정하지 않았다.
8. 설계 7장, `sim.advance`의 이른 멈춤과 `safe_order`가 빠뜨린 역할(S2-C 결정 7절, OD-65 (a)): 고침. 이른 멈춤의 규칙(`hbs_wire.md` 6.1절의 V3, V5), 빠뜨린 역할의 차례와 `safe-order-incomplete`(`hbs_engine.md` 16.12절, `hbs_plan.md` 4.13.1절), 끝 상태표 문장에 아무것도 보내지 않는 역할(3장으로).
9. 설계 10장 31행: 하지 않음. inventory가 닫힘으로 적었다(S2-D2).
10. 설계 11장 11행(S2-C 결정 7절, 9절 행 b의 10): 고침. "임의 깊이" → `MAX_DEPTH`까지, 상한에 닿은 줄은 `depth-limit`과 깨진 줄(`hbs_script.md` 17.10절).
11. 설계 14장, 타입 발췌의 그룹과 사건·`hbstudio.toml`·`[role.<r>.limits]`·이미지 표·`value`와 `as`(S2-C 결정 7절, 계획 L-1): 고침. 발췌는 std 파일의 줄과 차례(그룹 `protection`, 사건 `trip`, `confirmed_by`, `pair`, `not_known`, 쌍둥이의 `groups`, 정격, 규칙. 줄인 자리는 주석으로 표시). 프로젝트 파일 블록을 첫 TOML 블록으로 더했다. `[role.<r>.limits]`와 `[image]`의 표 꼴은 예제가 쓰지 않으므로 `ecu_a` 아래 글머리로 적었다(`hbs_bench.md` 3절, 16.2, 16.3, 16.5절, `hbs_files.md` 22절). 판정 줄에 `"value":{"value":"BOOT OK","as":"text"}`(s1_boot 기준 기록과 같은 자리)와 그 설명(`hbs_record.md` 4.5절, ADR 0028 D). `step:1` 문장은 과거형으로.
12. 설계 14장, `ecu_a`·`ecu_b`(S2-C 결정 9절 행 b의 5): 고침. `ecu_a`의 `alive_id = 0x123`, `ecu_b`의 자기 `[var]`, 그 까닭의 글.
13. 설계 14장의 줄과 `hbstudio.toml`(S2-C 결정 23절, d1 1): 고침. `desk3`의 `can1`과 `bus` 배선과 그 까닭(O5, `hbs_bench.md` 20절).
14. 설계 14장의 모델(S2-C 결정 23절, e1 9): 고침. 모델 블록을 파일의 주석 두 줄 뒤 전체(판 필드와 규칙 여덟)로 바꾸고 글을 맞췄다.
15. `hbs_bench` 시험(S2-C 결정 24절 계약 문제 2): 고침. 아래 "시험의 기대를 바꾼 곳".

부수 일관성: 14장과 6.9절을 고쳐 거짓이 된 계약 문서와 README의 문장을 맞췄다. `hbs_bench.md` 5.3절(모델이 설계와 같은 범위, 시험의 문장), 27.1절(머리 글과 표의 머리 칸), 27.3절. `hbs_plan.md` 4.13.3절(`(12행)` 문장). `hbs_script.md` 27.4절(6.9절을 맞췄다), 1절 표의 "임의 깊이"와 17.10절. `fixtures/README.md`의 오류 말뭉치 행. 이 문서 행들은 r2의 항목과 다른 문장이다(`hbs_bench.md` 5.3절의 `twin_forms` 문장은 r2의 몫이라 그대로 두었다).

접점 등록부(`interfaces.md`, S2-C 결정 7절, S2-CG 결정 18절):

16. 3.3절과 3.5절의 참고서 시기 문장: 고침(과거형, 참고서 12~17절과 18절, 15절).
17. 4.3절의 계약 28 보장: 고침. 4장 머리 문장에 "계약 28(키트 몫)은 4.3을", 4.3절 끝에 "계약 28(키트 몫)이 넓힌 보장"(`hbs_ui.md` 28.2~28.12: 세대, 낡은 표시와 편집 뒤의 옮김, 비용, 색만이 아닌 신호, 메뉴의 포커스와 고르기, `line_move`, 다시 누름, 가정하면 안 되는 것).
18. `requirements.md` 대응표: 하지 않음(주도 세션의 몫, 지시).

`ux.md`의 Zed와 다른 점(S2-CG 결정 18절):

19. 2단계 키 표 여섯의 가져오지 않는 Zed 키: 고침. 7.1절 끝에 표 "2단계 키 표에서 가져오지 않는 Zed의 키"(§12.6 편집 예측 키, §13.7 `ctrl-shift-m`, §14.5 `ctrl-shift-o`·`ctrl-shift-b`, §15.5 `ctrl-shift-e`와 나머지, §16.6 `ctrl-e`, §17.4 `ctrl-o`·`ctrl-k ctrl-o`·`ctrl-r`·`ctrl-enter`·`ctrl-q`). 이미 다른 절에 적힌 차이는 그 절을 가리킨다. 7.1절의 글머리와 2.1절의 글머리에 그 표를 가리키는 문장.
20. 모달 outline: 고침. 4.8절 outline의 "Zed와 다른 점"에 한 줄(참고서 §14.1, §14.5).
21. 프로젝트 패널의 기본 자리: 고침. 2.1.3절 "Zed와 다른 점" 표에 한 줄: 참고서 §15.1(문서 사이트의 설정 참조)과 §2.8(고정 커밋의 `default.json`)이 둘 다 `right`, 240, `starts_open` true. 탐색은 왼쪽 영역이다.

**시험의 기대를 바꾼 곳과 근거**

- `hbs_bench/tests/example`: `every_toml_file_is_design_14_with_exactly_the_listed_lines` → `every_toml_file_is_its_block_of_design_14_byte_for_byte`. 근거: 설계 14장이 파일과 같아져(위 11~13) 더한 줄을 견줄 일이 없고, 프로젝트 파일이 블록 0이 되어 블록 번호가 하나씩 밀렸다. 프로젝트 파일의 글을 박아 둔 리터럴은 설계 블록과의 비교로 바꿨다. 잡는 변이: 설계의 `ecu_b` 블록에서 `[var]`를 빼면 실패한다(확인함).
- `hbs_bench/tests/ecu_a_model`: `the_first_rule_is_the_rule_of_design_14_byte_for_byte` → `after_its_two_comment_lines_the_file_is_the_model_of_design_14_byte_for_byte`. 근거: 위 14. 파일의 주석 두 줄 뒤 전체가 블록 4와 같다. 잡는 변이: 설계 모델의 `after = "400 ms"`를 바꾸면 실패한다(확인함). 모듈 머리 주석의 낡은 문장("1단계의 복호기는 `emit`과 `put`을 아직 읽지 않는다")도 고쳤다.
- `hbs_plan/tests/checks`: `boot_messages_are_the_ten_lines_of_design_6_9_at_the_findings_of_the_corpus`에서 `dut-value-missing`의 `(12행)` → `(6행)` 바꿈을 지웠다(설계가 `(6행)`이라 바꿈이 아무 일도 하지 않는 호환 갈래가 되었다). 잡는 변이: 설계에 `(12행)`을 되돌리면 실패한다(확인함. 전에는 통과했다).

**계획과 달라진 곳과 이유**

- 설계 밖의 말뭉치 줄 넷을 6.9절의 목록이 아니라 그 아래 글로 적었다(위 7). 목록에 넣으면 `boot.messages`에 없는 글을 지어야 하고, 목록의 열 줄을 견주는 `hbs_plan`의 시험의 기대도 바뀐다.
- "새 종류 이름"은 전체 목록의 자리를 가리키는 문장으로 읽었다(위 6).
- 프로젝트 패널의 자리는 문서 사이트를 이 행이 다시 열어 보지 않았다. `ux.md`의 규칙대로 Zed의 사실은 참고서의 것만 썼고, 참고서 §15.1이 문서 사이트(`D:reference/all-settings`)에서, §2.8이 고정 커밋의 `default.json`에서 같은 값을 읽었다는 것을 적었다.
- 결정의 범위 밖이지만 바꾼 설계 글을 참으로 두려고 3장의 표와 14장의 글에서 몇 군데(14장의 "안전 순서 `ign → main`, 그다음 목록이 빠뜨린 역할", 끝 상태표에 `probe`가 들지 않음, 7장 끝 상태표 문장)를 같은 결정(OD-64, OD-65)으로 맞췄다.

**주도 세션에 넘길 요청**

1. 2단계 설계 맞춤의 결정 기록: S2-C 결정 7절은 "ADR 0027이 1단계에 한 것처럼" 한 번의 문서 손질로 맞춘다고 적었다. 1단계는 ADR 0027이 그 손질을 기록했다. 이 손질도 기록이 필요한지 정해 주십시오(`docs/adr/`은 이 꾸러미의 범위 밖이다). ADR 0028의 "결과" 위험 줄("14장의 판정 줄에는 아직 `value`와 `as`가 없다. 계약 29가 병합되면 14장의 예를 다시 맞춘다")은 이 커밋으로 이루어졌다.
2. `interfaces.md` 3.3절의 상태 칸이 낡았다: 50 "계획", 27 행 b "계획", 28 뷰 몫 2부 "계획", 29d~f "계획(S2-C3)", 49 2부 "계획". 2절대로 상태는 주도 세션이 바꾸므로 고치지 않았다.
3. 설계 4장 "스트림은 credit 안에서만 온다. 원격 측정이 safe를 싣는 연결을 넘치게 하지 못한다"는 `hbs_wire.md` B8이 이 판의 보장이 아니고 3단계 안전 관문의 항목이라고 적는다(S2-C 결정 39절의 5). inventory의 설계 항목에 없어 고치지 않았다.
4. (선택) `hbs_plan/tests/checks`의 6.9절 목록 시험은 글과 종류만 본다. 목록이 이제 말뭉치의 위치를 적으므로 `파일:줄:칸`도 `boot.messages`와 견주면 위치의 어긋남도 잡는다. 지시가 그 시험의 기대를 바꾸라고 하지 않아 더하지 않았다.

### r2 계약 설명 문서

- **커밋.** `ee9a1cf022e01b422e1b77aa485a7354c1d98bc7`(가지 `pkg/S2-D3`, 부모는 행 r1의 `d5d5be0`). 고친 경로 열: `docs/interfaces/`의 `demo-pack.md`, `hbs_bench.md`, `hbs_catalog.md`, `hbs_cli.md`, `hbs_files.md`, `hbs_plan.md`, `hbs_record.md`, `hbs_script.md`, `hbs_sim.md`와 `fixtures/README.md`. 글만 바꿨다. 코드, 시험, fixture 파일, 결정 기록, G 문서(`hbs_workspace.md`, `hbs_view_source.md`)는 고치지 않았다.

**한 일 (inventory.md 1절의 "계약 설명 문서", 항목마다 출처의 결정 절)**

1. `hbs_script.md` 12~15절의 기록 문장(`Unsupported`, 계약 15의 `not-supported-yet`. S2-C 결정 19절, S2-N4b 보고가 든 "남은 곳"): 고침. 12.1절의 진단 말뭉치 앞에 문단 하나: 계약 15의 `parse`가 내야 했던 진단의 기록이고 지금의 `parse`의 답이 아니다(16.2절), 얼린 1단계 기준으로 남고 `tests/diag/`가 데이터로 본다(27.5절), 표의 `not-supported-yet`과 "부분집합 밖"은 계약 15의 말이다(16.3절), 계약 22의 말뭉치는 27.3절. 12.2절의 `DIAG_CASES` 행에 "얼린 기준", 빌더 문장의 `Unsupported`는 계약 15에서의 일로. 13절 머리에 "S1-4 때의 기록이고 지금의 시험은 29절(`tests/reference/`는 계약 22의 말뭉치)", 아래의 `Unsupported`는 계약 15의 갈래. 15절 머리에 3, 4, 12, 19번은 계약 15 표지의 읽기이고 기록으로만 남는다는 문장. 기록인 표의 행 글은 그대로 두었다.
2. `hbs_script.md` 20절, 읽기 95를 옮겨 적음(S2-C 결정 43절): 고침. 20절 첫 문단 뒤에 `window-not-attached`의 윗줄 머리 규칙(`hbs_plan.md` 15절 95의 글: `ROLE.VERB`, `ROLE.VENDOR.VERB`, `call 이름`, `start ROLE.STREAM`, 인자·핸들·주석 없음, `boot.messages`의 한 줄 밖에서 계약이 아님).
3. `hbs_files.md` 21절 규칙 (c)(S2-C 결정 32절의 4): 고침. "그 줄과 그 앞의 줄바꿈 하나를 지운다. 그 앞 줄이 빈 줄이면 결과는 줄바꿈으로 끝난다(31절의 17)". 31절 17의 오른쪽 칸(그때 21절이 말한 것)은 기록이라 그대로다.
4. `hbs_catalog.md` 16.1절의 `Reading::default_field`(S2-C 결정 33절의 3): 고침. 뜻 칸: 스크립트 조건이 사건의 필드를 적지 않을 때 읽는 필드(엔진 E4, std 팩에서는 `can`과 `debugger`의 사건). 모델 조건은 쓰지 않고 읽기와 같은 이름의 필드를 읽는다(`hbs_sim.md` 4.3절, 16절의 43).
5. `hbs_bench.md` 5.3절의 `twin_forms` 문장(S2-C 결정 33절의 4): 고침. `twin_forms`는 이 모델과 std 타입 다섯의 세계가 지어진다(S2-N10 뒤, 계약 행의 판에서는 단계 골격의 답), `premises_s2`는 기준 표가 기대는 모델의 사실.
6. `hbs_catalog.md` 18절의 `hbs_sim` 행과 22절 행 20(S2-C 결정 33절의 4): 고침. 18절 행은 "행 e1의 판"과 "S2-N10 뒤"(새 꼴로 세계를 짓고 4.6절의 확인, `twin: None`은 그대로 `NoTwin`, 골격 갈래 없음, `hbs_simhost`는 `NoTwin`의 글)로 나눴다. 22절 행 20에 "계약 24 때의 답이고 채우는 꾸러미가 바꿨다".
7. `hbs_record.md` 11절(S2-C3 행 j1 첫 실행의 요청 8, S2-C 결정 34절의 12): 고침. 11.2절의 "행 j1이 쓴다"를 "썼다: 파일, 줄 수, 머리, 이름은 16.5절", 행 j3의 `a_<id>`와 `runs.txt`는 16.6절.
8. `hbs_cli.md` 8.4절 끝의 `Fold(NotInThisStage)` 글머리(옮김: S2-N16b): 하지 않음. S2-N16b가 닫았다(8.4절 끝 "단계 골격의 행은 남지 않았다 … 이 크레이트에 `NotInThisStage`는 없다"). 확인만 했다.
9. `hbs_workspace.md` 27.18의 6: 하지 않음(S2-GD의 몫, 지시).

**한 일 (brief.md 목표 2의 문서 항목)**

10. `hbs_cli.md` 1544줄(S2-C 결정 52절): 고침. 오른쪽 칸의 "S2-CX가 지운다"를 "그때의 덧붙임 5"의 글로 두고 "S2-CX는 지우지 않았다: 다른 크레이트의 시험이 아직 읽어 얼린 1단계 기준으로 남는다(결정 52절)"를 더했다. 같은 행의 "S2-CX까지 1단계 바이트, 그 뒤 2단계 바이트다"와 "전환은 바꾸지 않는다"를 과거로.
11. `fixtures/README.md` 덧붙임 5와 얼린 사본 행(S2-C 결정 52절, S2-CX 검토의 계약 문제): 고침. 덧붙임 5의 이름은 "물러난 1단계 기준과 얼린 기준", 표 뒤 문단에 결정 52절(얼린 1단계 기준으로 남고 지우는 꾸러미가 없다, 그 까닭). 1단계 표의 얼린 사본 행의 "읽는 크레이트": `hbs_sim`을 빼고(파일을 읽지 않고 손으로 만든 `supply_v1()`만 쓴다고 적음) `hbs_record`(그 다이제스트 `digest_supply_v1()`)를 더했다. 읽는 곳은 `git grep`으로 셌다: 파일의 바이트(`TEXT_SUPPLY_V1`이나 경로)는 `hbs_catalog`, `hbs_files`, `hbs_simhost`, 다이제스트 fixture는 `hbs_record`(`src/fixtures/scenarios.rs`, `tests/files`).
12. `demo-pack.md` 5절의 검색 경로(S2-C 결정 52절, S2-CX 검토가 든 132·137·141줄): 고침. 규칙의 자리는 `packs/`(S2-CX 전에는 `fixtures/s2/packs/std/`도 들었고 그 자리는 이제 없다), 검색 명령은 지금의 경로(`crates/*/src packs`), 행 g와 S2-C4의 커밋에서는 그때의 자리도 넣어 돌렸다는 문장, 141줄의 `fixtures/s2/packs/std/`에 "(그때의 std 팩 자리)".
13. `hbs_cli.md` 171줄과 1540줄(S2-C 결정 52절): 고침. 171은 `product_place()`의 자리가 저장소의 `packs/`(S2-CX 전에는 `fixtures/s2/packs/`). 1540은 "물러난 1단계 대화록"을 "2단계가 거짓으로 만든 1단계 대화록(다른 크레이트에는 얼린 1단계 기준, 결정 52절)"으로, "덧붙임 5가 물러나는 기준으로 드는 1단계 바이트"를 "그때의 1단계 바이트, S2-CX가 그 자리에 2단계 파일을 옮겼다"로.
14. `hbs_record.md` 603줄의 해시 명령(S2-CX 검토 F2): 고침. 명령의 타입 파일을 얼린 사본 `fixtures/s1/types/supply.type.toml`로 바꾸고, 계약 단위는 그때의 자리 `packs/std/types/supply.type.toml`을 해시했으며 옛 경로를 지금 해시하면 2단계 값(`std.txt`)이 나온다고 적었다. 바꾼 명령을 worktree에서 Git Bash의 `sha256sum`으로 돌려 23개 값이 `fixtures/s1/digests/*.txt`의 23개 값과 모두 같은 것을 보았다(`D:\hbstudio-wt\n3\target\r2_sums.txt`, `r2_listed.txt`).
15. `hbs_plan.md` 6.3절의 "이 판의 `hbs run`은 사전 점검을 아직 부르지 않는다"(S2-N16b 보고의 요청 4, `S2-N16b/fix.md`의 C14): 고침. `hbs run`은 계획이 돌 수 있으면 사전 점검을 부르고, 거절이 하나라도 있으면 테스트를 돌리지 않고 이 꼴의 `refused` 줄을 쓰고 종료 2다(`hbs_cli.md` 20.7절의 8, S2-N16b).

**부수 일관성(같은 결정으로 거짓이 된 문장)**

- `hbs_script.md` 27.5절의 "지우는 일은 전환 꾸러미 S2-CX가 한다"(결정 52절과 같은 종류. 결정은 이 자리를 이름으로 적지 않았다): 제목을 "물러난 기준"으로, S2-CX는 지우지 않았고 얼린 1단계 기준으로 남는다(결정 52절, README 덧붙임 5).
- `hbs_plan.md` 4.13.4절(597줄)과 12.2절(806줄): 1단계 계획 fixture 다섯이 "읽는 시험이 없어진 뒤 단계 끝에 물러난다"를 "그 정리였고, 2단계 끝에도 엔진의 1단계 시험이 읽어 얼린 1단계 기준으로 남는다(결정 52절)"로. 결정 52절이 이 fixture를 아직 읽히는 파일로 든다. 엔진 시험 여섯 모듈이 지금도 그 이름을 부르는 것을 `git grep`으로 보았다.
- `hbs_record.md` 16.5절의 "행 j3이 `runs.txt`에 싣는다"를 "실었다(16.6절)"로. 16.6절 끝의 "물러나는 기준 표"는 README의 제목이 바뀌어 "덧붙임 5: 얼린 1단계 기준"으로.
- `fixtures/README.md` 1단계 표의 `fixtures/s1/script/diag/*` 행의 비교 방법: "계약 15의 `parse`에서 같았다. 지금은 얼린 기준이고 `tests/diag`가 데이터로 본다(덧붙임 5)". 2단계 절 머리의 이력 문장에 이 손질을 더했다.
- `hbs_catalog.md` 18절 표 아래 글머리 하나: `hbs_plan`과 `hbs_engine` 행의 "지금의 답"도 계약 24 때의 것이고, S2-N9a(`hbs_plan/tests/safe_forms`)와 S2-N14(`hbs_engine/tests/fitting`의 `a_safe_state_or_an_effect_chosen_by_the_role_fits_by_its_position`)가 바꿨다. 두 시험의 머리와 본문을 읽고 적었다.
- `hbs_sim.md` 16절: 머리의 "35부터는 … 주도 세션의 확인을 기다린다"를 "받아들였다(결정 33절)"로, 37과 43의 "주도 세션에 묻는다"에 답(결정 33절의 2와 3)을 적었다. 4번(`default_field`)이 그 43을 가리키므로 함께 맞췄다.
- `demo-pack.md` 5절 끝의 "기계적인 검사(gate의 검색)는 계획의 후속 L-7이다": "S2-T가 gate에 넣었다(결정 53절, `tools/README.md`의 "Proof pack"): 모든 실행에서, 대소문자를 가려, 시험 코드는 모듈 경로로". 이 가지의 base(`1b1b651`)에는 S2-T의 `tools/` 변경이 없다. 그 문장은 main에 병합된 S2-T(`7c15a8c`, `df7c2fc`)의 `tools/README.md`를 읽고 적었다. gate는 낱말을 `tools/policy/names.json`에서 읽고 이 문서를 읽지 않는다(main의 `tools/gate.ps1`).

**시험의 기대를 바꾼 곳**: 없다(이 행은 글만 바꿨다).

**계획과 달라진 곳과 이유**

- 얼린 사본 행의 "읽는 크레이트" 칸: S2-CX 검토는 "칸의 뜻(파일을 읽는 크레이트인가, fixture를 쓰는 크레이트인가)을 단계 끝 손질에서 정하면 된다"고 적었다. 칸의 뜻을 정하는 것은 새 규칙이라 정하지 않고, 지시대로 `hbs_sim`을 빼고 `hbs_record`를 더하며 각각이 무엇을 쓰는지(다이제스트만, 손으로 만든 값만)를 그 행에 사실로 적었다.
- 결정 52절과 33절이 이름으로 적지 않은 같은 종류의 낡은 글(위 "부수 일관성")도 고쳤다. 고치지 않으면 이 행이 고친 문장과 어긋나거나(README 제목, `default_field`와 `hbs_sim.md` 16절의 43), 같은 결정이 정한 사실과 반대로 읽힌다(27.5절, 4.13.4절).
- `demo-pack.md`의 L-7 문장은 지시의 목록 밖이지만 결정 53절이 정한 사실이라 맞췄다. 병합 전 이 가지에서는 `tools/README.md`에 그 절이 없다.

**주도 세션에 넘길 요청**

1. 코드 행의 몫으로 보이는 같은 종류의 낡은 시험 주석 하나: `crates/hbs_script/tests/reference/mod.rs` 5~7줄("The module `diag` keeps it as data until the cutover removes it"). 결정 52절의 목록에는 `tests/diag`의 머리만 있다. 이 행의 범위(문서)가 아니라 고치지 않았다.
2. `fixtures/README.md` 1단계 표의 다른 행에도 "읽는 크레이트" 칸의 같은 물음이 있다. 예: `fixtures/s1/digests/*.txt` 행은 `hbs_files`만 들지만 `hbs_record`가 `runs.txt`를 `include_str!`로 읽는다(`TEXT_DIGESTS_RUNS`, 덧붙임 5의 표). 칸의 뜻을 정하면 1단계 표 전체를 다시 볼 일이다. 이 행은 지시가 든 얼린 사본 행만 고쳤다.
3. `hbs_catalog.md` 22절 머리의 "주도 세션의 확인을 기다린다"는 결정 기록에서 그 확인을 찾지 못해 그대로 두었다.

### r3 코드와 시험의 정리

- **커밋.** `a72d5b9aa2d7c9749f1b44d9e79313bf5d84cac3`(가지 `pkg/S2-D3`, 부모는 행 r2의 `ee9a1cf`). 고친 경로 서른하나: N 차선 크레이트 열하나(`hbs_text`, `hbs_rpc`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_files`, `hbs_plan`, `hbs_record`, `hbs_wire`, `hbs_simhost`, `hbs_cli`)의 주석, 시험 이름, 시험 코드와, 그 시험을 적은 설명 문서 넷(`hbs_rpc.md`, `hbs_plan.md`, `hbs_record.md`, `hbs_script.md`). 제품 코드의 동작은 바꾸지 않았다(`src/`에서 바뀐 것은 주석과 `#[cfg(test)]` 모듈뿐이다). G 크레이트, fixture 파일, `tools/`는 고치지 않았다.

**한 일 (inventory.md 1절의 "코드와 시험의 정리", N 차선)**

1. `hbs_text/tests/line_move/mod.rs` 276~278의 doc 주석(S2-C 결정 17절): 고침. S2-N3의 수정 회차가 4.8절 8번 (a)에 CRLF 줄의 내용(`a\r\r\n`의 `a\r`)을 둘째 자리로 넣고 이 시험을 그 예의 시험으로 적었으므로, "where number 8 names no case"를 "8 (a)가 드는 둘째 자리와 그 예"로 고쳤다.
2. S2-N2 검토의 경미 셋(S2-C 결정 18절):
   - F1(받는 쪽 프로세스 시험이 둘째 답 뒤의 앞지름을 못 봄): 글로 고침. 시험의 동작은 그대로다. 까닭: 자식(`serve_notes`)은 둘째 답 뒤의 알림을 멈추지 않고 쓰므로, 맞는 구현에서도 그 알림이 둘째 답이 준비된 때 이미 `Events`에 있을 수 있다. 그때 그 알림이 있다는 것은 앞지름의 증거가 아니어서, 프로세스 시험으로 앞지름을 틀림없이 가르는 꼴이 없다(자식이 그 사이에 멈추면 쓰는 쪽에 앞지를 자리가 없어진다). 쓰는 차례는 단위 시험 `server::tests::notifications_and_answers_are_written_in_call_order_and_refused_after_close_output`이 본다. 시험 `served.rs`의 주석에 그것을 적고, `hbs_rpc.md` 417줄의 "장벽이 열리면 알림, 둘째 답, 알림이 오고"를 시험이 실제로 보는 것(둘째 답이 준비된 때 두 답 사이의 알림이 `Events`에 있음, 마지막 알림은 끝에 받음)과 앞지름을 보는 단위 시험으로 바꿨다.
   - F2(`server.rs`의 시험 대역 `Recorded`/`Broken`이 `rpc.rs`의 것과 중복): 고침. `server.rs`의 둘을 지우고, `rpc.rs` 시험 모듈의 둘을 `pub(crate)`로 열어 함께 쓴다. `server`가 쓰던 `Broken`(쓰기 실패, 닫기 성공)은 `rpc`의 `Broken { writes: false }`와 같은 동작이다. 두 `Recorded`는 글자까지 같았다.
   - F3(`Flow` 송신 칸이 찬 때의 `request_in(Lane::Flow)` 거절 차례 시험 없음): 시험을 더함. `rpc::tests::a_flow_request_meets_the_refusals_of_request_before_its_full_send_slots`: `Flow` 송신 칸을 알림으로 채운 코어에서, 칸만 찬 때 `QueueFull`, 긴 프레임을 더하면 `LineLimit`, id 끝을 더하면 `IdExhausted`, 대기 한도를 더하면 `PendingLimit`, 끝난 전송을 더하면 `Closed`이고, 어느 거절 뒤에도 등록부(다음 id, 대기 수, 칸 수)와 칸이 그대로다. 잡는 변이(둘 다 확인하고 되돌림): M1 `Flow` 송신 칸 검사를 대기 한도 앞으로(→ `LineLimit` 행이 `QueueFull`), M2 프레임 만들기를 대기 한도 앞으로(→ `IdExhausted` 행이 `LineLimit`). 둘 다 전의 `Flow` 시험 셋은 통과했다. 앞 시험의 주석 "before their send slots"는 이 시험을 가리키게 고쳤고, `hbs_rpc.md` 417줄 아래에 이 시험을 적은 글머리 하나를 더했다.
3. `hbs_record/src/fixtures/results_b.rs` 1~5의 모듈 주석(S2-C 결정 41절의 4, 목표 3의 한 자리): 고침. S2-N11이 `fold(&events_<id>()) == Ok(result_<id>())`를 닫았고 `tests/stage_two_runs`가 모든 기준 기록에서 종료 코드와 함께 본다(`every_stage_two_record_folds_to_its_result_and_exit`). 단계 골격의 낱말은 쓰지 않았다.
4. 1단계 시험 `weightless_lines_give_no_verdict_and_no_check`의 이름(S2-C 결정 41절의 4): 고침. `weightless_lines_give_the_first_not_evaluated_verdict_and_no_check`(몸은 그대로, 기대는 첫 미평가 줄의 판정과 `checks` 0). 그 이름을 적은 `hbs_record.md` 6.3절의 "넘김"(419줄)과 14절 행 52(664줄)에 지금 이름을 더했다.
5. 1단계 계획 fixture와 그 `runnable_…`(S2-C 결정 42절의 4): 거두지 않음. 읽는 시험이 아직 있다(`hbs_engine`의 `tests/context`, `fitting`, `inputs`, `lost`, `scenarios`, `hbs_plan`의 `tests/selection`, `git grep`). 결정 52절이 얼린 1단계 기준으로 남겼고, 행 r2가 `hbs_plan.md` 4.13.4절과 12.2절을 그렇게 맞췄다.
6. `hbs_view_explorer/tests/support`의 `allow(dead_code)`: 하지 않음(S2-GD의 몫, 지시).

**한 일 (brief.md 목표 2의 코드와 시험 항목)**

7. `hbs_cli/src/link.rs` 855(S2-C 결정 52절): 고침. "S2-CX deletes them"을 "이 크레이트의 시험에서 물러났고, 다른 크레이트가 아직 읽어 얼린 1단계 기준으로 제자리에 남는다(결정 52절)"로. 같은 문단의 "change their bytes at the cutover S2-CX"(전환을 앞날로 적은 글)는 "바이트가 바뀔 수 있다(S2-CX가 `types/supply.type.toml`의 바이트를 바꿨다)"로.
8. `hbs_cli/tests/scenarios/mod.rs` 12: 고침. "(S2-CX retires them)" → 얼린 1단계 기준으로 남고 S2-CX는 하나도 지우지 않았다(덧붙임 5, 결정 52절).
9. `hbs_script/tests/diag` 머리: 고침. "until the cutover package removes both" → 파일과 이 데이터 검사가 얼린 1단계 기준으로 남고, S2-CX가 지우지 않았으며 지우는 꾸러미가 없다. 같은 종류인 `tests/reference/mod.rs` 5~7(r2의 요청 1)도 같은 사실로 고쳤다.
10. `hbs_simhost`·`hbs_wire` 시험 주석의 전환을 앞날로 적은 글(S2-C 결정 52절, S2-CX 검토 F2): 고침. `hbs_simhost/tests/reissues` 머리("moves", "points", "changes" → 과거), `tests/stage_two_premises` 머리, `tests/support/mod.rs` 220("the staged std pack"), `hbs_wire/tests/reissues` 210~211.
11. "staged"가 남은 글(S2-CX 검토 F2): 고침. `hbs_cli/src/intake.rs` 509, `hbs_cli/tests/check/mod.rs` 8, `hbs_plan/src/fixtures/completion.rs` 4, `src/fixtures/stage2.rs` 4, `tests/completion_table/mod.rs` 4("the staged std pack" → "the stage-2 std pack"). 같은 종류를 `git grep -i 'staged\|cutover\|S2-CX'`로 N 차선 크레이트에서 다시 찾아 둘을 더 고쳤다: `hbs_cli/tests/run_digests/mod.rs` 64("so that S2-CX moving the pack changes nothing here"), `hbs_cli/tests/support/mod.rs` 79~80("staged until the cutover S2-CX"). 남은 맞는 줄은 모두 과거형이거나 지금도 참이다(`hbs_catalog/src/fixtures/mod.rs` 6, `hbs_cli/src/peer.rs` 53, `hbs_files/tests/product_place` 2 등).
12. `hbs_catalog/tests/properties`의 "staged" 시험 이름 셋(S2-C 결정 52절): 고침. `every_edit_of_a_stage_2_std_tree_keeps_the_properties`, `the_stage_2_std_trees_keep_the_properties`, `removing_or_retyping_any_one_place_of_a_stage_2_std_tree_keeps_the_properties`. 문서에 그 이름을 적은 곳은 없다(`git grep`).
13. `product_place()`의 문서 주석(S2-CX 검토 F3): 고침. "the cutover changed this function and no test of another crate" → 이 함수와, 다른 크레이트의 시험에서는 경로 이름표뿐(`hbs_catalog`의 `tests/std_files`와 `tests/type_file`이 견주는 `std.txt`, `types.txt`의 경로, 덧붙임 1, 결정 24절의 3과 52절). `git diff f4f5eae 9b89951`과 S2-CX 검토의 "시험 기대"를 대조해 적었다.
14. `hbs_files/tests/load_cases`의 `TYPE_FILE` 주석(S2-C 결정 50절의 5): 고침. "decodes without a finding" → `build`가 이 파일에 진단을 내고 그 가운데 `key-missing`(레벨 읽기에 `poll_period`가 없다)과 `origin-unknown`(`readback`은 제품의 출처가 아니다)이 있으며, 여기 시험은 바이트, 나무, 다이제스트, `build`가 짓는 팩만 보고 복호한 타입은 보지 않는다. 두 진단은 S2-N16a 보고(요청 4)와 `hbs_catalog/src/members.rs`(레벨의 `poll_period`는 `required`, 출처는 `Origin::parse`)와 `hbs_schema/src/label.rs`의 철자 표를 읽고 적었다. 복호를 돌려 보지는 않아서 "그 가운데"라고 적었다.
15. `hbs_schema/tests/tolerance`의 `the_ends_are_ordered_around_the_centre_in_its_unit`(S2-C 결정 45절): 시험을 바꿈. 아래 "시험의 기대를 바꾼 곳".

**한 일 (brief.md 목표 3, `NotInThisStage` 낱말 넷)**

16. `crates/hbs_plan/tests/skeleton/mod.rs` 469: 시험 `the_stage_stub_stands_in_no_source_file`를 지웠다. 근거: 단계 끝 gate(`-Mode full -StageEnd`)가 `legacy/` 밖의 모든 `.rs` 파일에서 그 표지를 찾는다(`tools/README.md`의 "Stage-stub marker"). 이 시험은 `src/`의 파일 스물여덟을 손으로 나열한 그 검사의 좁은 사본이고(새 모듈은 목록 수 28을 고쳐야 잡혔다), 낱말을 글로 적어 그 gate에 걸린다. 표지가 없다는 것은 단계 끝의 성질이라, 다음 단계의 골격이 이 크레이트에 표지를 두면 이 시험이 단계 중간에 실패한다. 모듈 머리 주석, `hbs_plan.md` 11절의 "시험 `tests/skeleton/`이 … 본다", 13.2절의 `tests/skeleton/` 줄을 그 사실로 고쳤다.
17. `crates/hbs_record/src/fixtures/results_b.rs` 5: 위 3.
18. `crates/hbs_script/tests/s2_surface/mod.rs` 175·178: 시험 `the_stage_stub_is_gone_from_the_crate`를 지웠다. 근거는 16과 같다(파일 열일곱을 손으로 나열했다). 모듈 머리 주석을 고치고, `hbs_script.md` 29절 표 아래에 문단 하나를 더했다(S2-N4b 행의 "골격이 없음" 시험을 지운 것과 그 까닭).
19. (지시의 목록 밖, S2-C 결정 53절) 같은 파일 231줄의 `NotSupportedYet`: 시험 `the_markers_of_the_subset_are_gone`의 목록에서 그 낱말을 뺐다. `Unsupported`(16.3절의 표지 셋 `NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`)와 종류 `not-supported-yet`은 그대로 본다. 넷째 표지 `ScriptKind`의 갈래 이름은 gate의 부분집합 표지와 같아 단계 끝 gate가 `hbs_plan`, `hbs_cli` 밖에서 거부하므로 그 gate가 찾는다고 doc 주석에 적었다. 잡는 변이(doc 주석의 "Catches"): 세 `Unsupported` 표지 가운데 하나나 종류 `not-supported-yet`이 모듈에 돌아옴. 이 가지의 base(`1b1b651`)의 `tools/`에는 부분집합 표지 검사가 없다. 그 규칙은 main에 병합된 S2-T의 `tools/gate.ps1`과 `tools/policy/names.json`(`subsetMarker`, `stageEndCrates` = `hbs_plan`, `hbs_cli`)을 읽고 적었다.
20. 확인: `git grep NotInThisStage -- crates`는 `crates/hbstudio/tests/start/mod.rs:21` 한 줄이다(G 차선, S2-GD가 main에서 고쳤다). `git grep NotSupportedYet -- crates ':!crates/hbs_plan' ':!crates/hbs_cli'`는 없다. gate의 scans도 `stage-stub marker NotInThisStage found 1 time(s)`다(아래).

**시험의 기대를 바꾼 곳과 근거**

- `hbs_schema/tests/tolerance`의 `the_ends_are_ordered_around_the_centre_in_its_unit`: `prop_assert_ne!(low.compare(&center), Ok(Ordering::Greater))`와 `center.compare(&high)`를 `prop_assert_ne!(low.value.cmp_value(&center.value), Ordering::Greater)`와 `center.value.cmp_value(&high.value)`로. 근거: 결정 45절(S2-N1f의 관찰). 앞 줄들이 두 끝의 단위가 중심의 단위임을 보므로 차례는 그 단위의 수로 본다. 거기서는 차례가 언제나 있고, 전의 꼴은 기준 단위의 `compare`가 오류를 내면 `Err`이 `!= Ok(Greater)`를 통과했다. 잡는 변이: `bounds`가 두 끝을 뒤바꿔 주는 것. 전에도 잡혔고, 이제 기준 단위의 비교가 오류를 내는 입력에서도 잡힌다. 제품 코드(`hbs_schema/src/tolerance.rs`)에 변이를 넣어 돌려 보지는 않았다.
- 지운 시험 둘(위 16, 18), 목록에서 낱말 하나를 뺀 시험 하나(위 19). 근거는 그 항목에 있다.
- 더한 시험 하나(위 2의 F3). 다른 시험의 기대는 바꾸지 않았다. 이름만 바꾼 시험 넷(위 4, 12).

**계획과 달라진 곳과 이유**

- 지시의 "계약과 접점"은 바꾸는 것을 글과 tolerance 시험 하나로 적었다. 이 행은 그 밖에 시험 코드도 바꿨다: F2의 시험 대역 합치기, F3의 시험 하나, 목표 3의 시험 둘 지우기와 하나 줄이기. 앞의 둘은 inventory.md 1절의 "코드와 시험의 정리"가 든 S2-N2 검토의 경미라 목표 1에 들고, `scope.txt`가 `crates/hbs_rpc/src/*.rs`를 준다. 뒤의 것은 목표 3이 허락한 꼴이다. 제품 코드의 동작과 기존 시험의 기대는 바꾸지 않았다(tolerance 빼고).
- F1은 시험이 아니라 글을 고쳤다(위 2의 까닭). 시험을 바꾸려면 받는 쪽 자식의 동작(멈추는 자리)을 바꿔야 하고, 그래도 앞지름을 가를 수 없다.
- 목표 3을 지우는 꼴로 했다. 낱말을 글로 적지 않는 꼴(낱말을 조각으로 잇기)은 gate의 낱말 찾기를 비켜 가는 글이 되고, 단계 끝 gate가 같은 일을 모든 `.rs` 파일에서 하며, 다음 단계의 골격이 표지를 두는 동안 그 시험이 걸리기 때문이다.
- 위 19는 지시의 목표 3에 없다. 결정 53절이 "the stage-end tidy takes it with the NotInThisStage lines of the same file"이라 적었고, 남기면 main의 `-Mode full -StageEnd`가 실패한다.
- 목록 밖의 같은 종류 낡은 글(위 9의 `tests/reference`, 위 11의 둘)과, 시험 이름이나 시험을 바꿔 거짓이 된 문서 문장(위 2, 4, 16, 18의 `hbs_rpc.md`, `hbs_record.md`, `hbs_plan.md`, `hbs_script.md`)도 고쳤다.

**주도 세션에 넘길 요청**

1. `hbs_rpc`는 프로토콜 크레이트다. 이 행의 `hbs_rpc` 변경은 `#[cfg(test)]` 모듈과 주석과 시험 하나뿐이지만, ADR 0026의 "안전·프로토콜 크레이트만 별도 검토"에 드는지 정해 주십시오.
2. 위 19(`NotSupportedYet`)는 결정 53절을 따른 것이고 지시의 목록에 없다. 받아들일지 정해 주십시오.
3. 단계 끝 gate: 이 가지의 base에는 S2-T의 `tools/` 변경이 없어 이 행의 핵심 gate는 부분집합 표지를 보지 않았다. main에 병합한 뒤의 `-Mode full -StageEnd`가 `hbs_script`의 부분집합 표지 0과 `NotInThisStage` 0을 보일 것이다(G 한 자리는 main에서 S2-GD가 고쳤다).
4. (선택) `hbs_catalog/tests/properties`의 `the_stage_2_std_trees_keep_the_properties`는 doc 주석이 "Every stage-2 std tree"라 하지만 `trees()`의 첫 나무(1단계 `tree_supply_v1()`)도 돈다. 넓은 쪽이라 해가 없어 이름만 고쳤다.
5. **발견: `hbs_text`의 속성 시험이 드문 입력에서 실패한다(이 행이 만든 것이 아니다).** 이 행의 첫 핵심 gate가 `tests`에서 `hbs_text`의 `edit::several_patches_are_single_patches_from_the_back`로 실패했다(`D:\hbstudio-wt\n3\target\s2d3_r3_gate_run1.out`). 이 행이 `hbs_text`에서 바꾼 것은 `tests/line_move`의 doc 주석 하나다. 줄인 입력은 원문 `"\u{feff}\n전원\r"`(줄 A `\u{feff}\n`, 줄 B `전원\r`)과 패치 둘 `0..3 → "\u{feff}\n전원"`, `3..10 → ""`이다(시험의 `points`와 `range_in`으로 셈했다). 한 호출로 부르면 결과의 바이트가 원문과 같아 4.2절 5번대로 아무것도 바뀌지 않고 id가 A, B다. 뒤쪽부터 따로 부르면 `3..10`을 지운 뒤 B가 없어졌다가 다시 생겨 id가 A, 새 id다. 그래서 시험이 `kept`에서 `[Old(0), Old(1)]`과 `[Old(0), New]`를 받는다. 4.3절 8번은 따로 부른 결과와 다른 경우를 하나(같은 글로 바꾸는 패치)만 적고, "패치 여럿의 결과 바이트가 원문과 같은 호출"은 적지 않는다. 계약(4.2절 5번과 4.3절 8번 사이)을 정하는 일이라 고치지 않았다. 두 번째 gate는 같은 트리 그대로 다시 돌렸다(속성 시험의 입력은 실행마다 다르다, `failure_persistence: None`).

## 수용 기준별 근거

- (r1) 목표 1 가운데 이 행의 몫(설계 문서, 접점 등록부, `ux.md`의 Zed와 다른 점 셋)은 위 "r1 설계와 등록부"의 1~21이 항목마다 한 일(고침, 또는 하지 않은 까닭)이다. 목표 2, 3과 목표 1의 계약 설명 문서, 코드와 시험 정리는 뒤의 행이다.
- (r1) 핵심 gate: PASS(아래).
- (r2) 목표 1의 계약 설명 문서(G 문서 둘 빼고)와 목표 2의 문서 항목은 위 "r2 계약 설명 문서"의 1~15가 항목마다 한 일(고침, 또는 하지 않은 까닭)이다. 목표 2의 코드와 시험 주석, 목표 3, 목표 1의 코드와 시험 정리는 뒤의 행이다.
- (r2) 핵심 gate: PASS(아래).
- (r3) 목표 1의 N 차선 코드와 시험 정리, 목표 2의 코드와 시험 항목, 목표 3은 위 "r3 코드와 시험의 정리"의 1~20이 항목마다 한 일(고침, 또는 하지 않은 까닭)이다. 세 행을 합쳐 수용 기준 1이 닫힌다.
- (r3) 수용 기준 2: `git grep NotInThisStage -- crates`가 `crates/hbstudio/tests/start/mod.rs` 한 자리뿐이다(위 20).
- (r3) 핵심 gate: PASS(아래).

## 설계 결정과 이유

- (r1) 위 "계획과 달라진 곳과 이유".
- (r2) 위 "r2 계약 설명 문서"의 "계획과 달라진 곳과 이유".
- (r3) 위 "r3 코드와 시험의 정리"의 "계획과 달라진 곳과 이유". F3의 시험은 행마다 앞 행의 상태에 더 이른 거절 하나를 더하는 표로 썼다: 두 검사의 차례가 바뀌거나 한 검사가 송신 칸 뒤로 가면 어느 행이 다른 종류를 받는다. F2는 대역을 `rpc`의 시험 모듈에 두고 열었다: 두 벌 가운데 쓰는 곳이 많은 쪽이고, 새 모듈을 더하지 않는다.

## gate 출력

### r1

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-D3\scope.txt base=1b1b651476855814a31bc20d4e252f6344329e30; 16 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 16 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 334 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 652 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1504 files outside legacy/ (1502 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 5 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_plan]; crate entries []; readers of changed files [hbs_bench (docs/design/14-example.md), hbs_catalog (docs/design/06-script-format.md), hbs_plan (docs/design/06-script-format.md), hbs_script (docs/design/06-script-format.md, docs/design/14-example.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/design/06-script-format.md, docs/interfaces/hbs_script.md, docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1711 file(s) from 43 dep-info file(s); none under legacy/, every .rs file scanned; 344 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- `test result: ok` 36개, `FAILED` 0개, stderr는 비어 있었다. 전체 기록: `D:\hbstudio-wt\n3\target\s2d3_gate2.out`, `.err`.

### r2

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-D3\scope.txt base=1b1b651476855814a31bc20d4e252f6344329e30; 22 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 22 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 334 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 652 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1504 files outside legacy/ (1502 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 5 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_plan]; crate entries []; readers of changed files [hbs_bench (docs/design/14-example.md), hbs_catalog (docs/design/06-script-format.md, docs/interfaces/hbs_catalog.md), hbs_plan (docs/design/06-script-format.md), hbs_script (docs/design/06-script-format.md, docs/design/14-example.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/design/06-script-format.md, docs/interfaces/hbs_script.md, docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1711 file(s) from 43 dep-info file(s); none under legacy/, every .rs file scanned; 344 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 직전의 작업 트리에서 돌렸고 커밋은 그 트리 그대로다(커밋 뒤 `git status`는 비어 있다). `test result: ok` 36개, `test result: FAILED`와 ` FAILED`(대소문자 가림) 0개, stderr는 비어 있었다. 전체 기록: `D:\hbstudio-wt\n3\target\s2d3_r2_gate.out`, `.err`. 바뀐 문서를 읽는 시험(`hbs_catalog/tests/keywords`는 `hbs_catalog.md` 25절, `hbs_view_source/tests/fixture/part2.rs`는 `hbs_script.md` 24절과 26.1절)이 보는 절은 고치지 않았다.

### r3

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-D3\scope.txt base=1b1b651476855814a31bc20d4e252f6344329e30; 50 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 50 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 334 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1504 files outside legacy/ (1502 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 1 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_schema, hbs_script, hbs_simhost, hbs_text, hbs_wire]; crate entries []; readers of changed files [hbs_bench (docs/design/14-example.md), hbs_catalog (docs/design/06-script-format.md, docs/interfaces/hbs_catalog.md), hbs_plan (docs/design/06-script-format.md), hbs_script (docs/design/06-script-format.md, docs/design/14-example.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/design/06-script-format.md, docs/interfaces/hbs_script.md, docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2293 file(s) from 71 dep-info file(s); none under legacy/, every .rs file scanned; 502 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 직전의 작업 트리에서 돌렸고 커밋 `a72d5b9`는 그 트리 그대로다(커밋 뒤 `git status`는 비어 있다). `test result: ok` 62개, `test result: FAILED`와 ` FAILED`(대소문자 가림) 0개, stderr는 비어 있었다. 전체 기록: `D:\hbstudio-wt\n3\target\s2d3_r3_gate.out`, `.err`. `stage-stub marker NotInThisStage found 1 time(s)`는 G 차선의 한 자리(`hbstudio/tests/start/mod.rs`)다. `Compile-time reads`가 652에서 607로 준 것은 지운 시험 둘의 `include_str!` 45개(28과 17)다.
- 같은 트리의 첫 핵심 gate는 `tests`에서 실패했다: `[gate] FAIL [tests]: cargo test failed (exit 101)`, `hbs_text`의 속성 시험 `edit::several_patches_are_single_patches_from_the_back`(줄인 입력과 까닭은 위 "r3"의 요청 5, 기록 `D:\hbstudio-wt\n3\target\s2d3_r3_gate_run1.out`). 그 앞의 시험 바이너리 26개는 통과했고, cargo는 실패한 시험 바이너리에서 멈췄다. 트리를 바꾸지 않고 다시 돌린 것이 위의 PASS다. 그보다 앞서, doc 주석 줄 하나가 100자를 넘은 것을 보고 돌던 gate를 `scans` 단계에서 멈추고 고친 뒤 처음부터 다시 돌렸다.
- 이 행의 변이 확인(F3의 M1, M2)은 `cargo test -p hbs_rpc --lib`로 돌리고 `D:\hbstudio-wt\n3\target\s2d3_r3\rpc.rs.bak`에서 되돌렸다. 커밋의 `rpc.rs`에 변이는 없다.

## 계약과 다른 점, 남은 것

- (r1) 없음. 남은 것은 위 "주도 세션에 넘길 요청" 1~4.
- (r2) 계약의 규칙은 바꾸지 않았다. 글을 결정에 맞췄을 뿐이다. 남은 것은 위 "r2 계약 설명 문서"의 "주도 세션에 넘길 요청" 1~3.
- (r3) 계약의 규칙과 제품 동작은 바꾸지 않았다. F1은 글로만 닫았다(프로세스 시험이 앞지름을 가리지 못한다는 것을 문서에 적었다). 남은 것은 위 "r3 코드와 시험의 정리"의 "주도 세션에 넘길 요청" 1~5.

## 의존성과 lock 변경

- (r1) 없음.
- (r2) 없음.
- (r3) 없음.

## 리드에게 요청

- (r1) 위 "r1 설계와 등록부"의 "주도 세션에 넘길 요청" 1~4.
- (r2) 위 "r2 계약 설명 문서"의 "주도 세션에 넘길 요청" 1~3.
- (r3) 위 "r3 코드와 시험의 정리"의 "주도 세션에 넘길 요청" 1~5.
