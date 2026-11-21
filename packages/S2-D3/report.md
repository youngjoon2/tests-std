# S2-D3 보고
- rev: 14 | package: S2-D3 | status: done
- branch: pkg/S2-D3 | commit: d5d5be07dabad5f6dbb06db0c49069fe26f060ea | gate: PASS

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

## 수용 기준별 근거

- (r1) 목표 1 가운데 이 행의 몫(설계 문서, 접점 등록부, `ux.md`의 Zed와 다른 점 셋)은 위 "r1 설계와 등록부"의 1~21이 항목마다 한 일(고침, 또는 하지 않은 까닭)이다. 목표 2, 3과 목표 1의 계약 설명 문서, 코드와 시험 정리는 뒤의 행이다.
- (r1) 핵심 gate: PASS(아래).

## 설계 결정과 이유

- (r1) 위 "계획과 달라진 곳과 이유".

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

## 계약과 다른 점, 남은 것

- (r1) 없음. 남은 것은 위 "주도 세션에 넘길 요청" 1~4.

## 의존성과 lock 변경

- (r1) 없음.

## 리드에게 요청

- (r1) 위 "r1 설계와 등록부"의 "주도 세션에 넘길 요청" 1~4.
