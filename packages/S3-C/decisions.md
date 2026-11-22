# S3-C, S3-CG: 3단계 계약 계획의 판정 (주도 세션)

계획은 `S3-C\plan.md`(N, 부록 `part-engine.md`, `part-proto.md`, `part-adapter.md`)와 `S3-CG\plan.md`(G, 부록 `part-views.md`)다. 두 계획은 비판 셋(정직성, 안전과 계층, 나눔) 뒤 고쳤다(각 12절). 이 파일은 두 차선의 판정을 함께 적는다.

## 1. 수락 (2026-11-22)

1. 두 계획을 받아들인다. 열린 결정은 아래 2절이 따로 정한 것 말고 **모두 계획의 권고대로**다(N OD-1~90, G OD-1~44). 계획의 본문은 권고를 전제로 썼으므로 그대로 따른다.
2. ADR이 필요하다고 적힌 결정(N 11절 L-1: OD-7, 8, 9, 10, 11, 12, 13, 14, 15, 27, 41, 69, 70, 71. G 11절 8: OD-1, 2, 18, 26, 38, 39)은 ADR 0032 하나에 모은다(2단계 ADR 0028 전례). 초안은 문서 꾸러미 S3-D0이 쓰고 주도 세션이 승인한다.

## 2. 따로 정한 것

1. **비계(N OD-2, G OD-1).** 새 크레이트 열다섯(N 일곱, G 여덟)을 **한 행**으로 들인다: 꾸러미 **S3-C0**, gpui worktree(`g1`)에서, 전체 gate로 닫는다. 뿌리 `Cargo.toml`, `Cargo.lock`, `tools\policy\layers.json`을 고치는 꾸러미는 단계 첫머리에 이것 하나다. 별도 검토를 붙인다(새 안전·프로토콜 크레이트의 매니페스트와 계층 줄). 홀로 병합하는 비계가 1단계 전례(계약 행 안의 0부)와 다르다는 것을 ADR 0032에 적는다. N 계획 7.3절의 "S3-C0 → S3-C0g" 두 걸음은 이 한 걸음이 된다.
2. **탐침의 장비 길(N OD-8).** 잠정으로 (b): COM 열기와 제어선 보고, 드라이버 실행 파일로 하는 신원 질의는 3단계에 만들고 S3-ON이 연다. TRACE32 몫은 5단계 `hbs_driver_t32`와 함께, 그 드라이버의 첫 실장비 쓰임 전에 온다. 이것은 소유자가 승인한 ADR 0030 결정 6의 차례를 TRACE32 몫에서 바꾸므로 **소유자에게 묻는다**. 답이 (a)면 TRACE32를 적재할 실행 파일의 자리를 따로 정한다(S3-N5a와 S3-N6 앞까지). 둘째 물음(제어선 보고를 나를 33b의 멤버 하나)은 권고대로 받는다.
3. **사용자 팩 자리(N OD-12).** 권고 (a), 프로젝트가 고정한 팩만 읽는다. 소유자에게 알린다(앱의 레지스트리도 고정한 사용자 팩만 보인다).
4. **std 팩의 판과 라이선스(N OD-37).** 판은 0.3.0. 라이선스의 실제 값은 소유자에게 묻는다(2단계 끝에 물었다). 답이 오기 전에는 자리표시 `LicenseRef-hbstudio` 그대로이고, S3-CS가 판만 올린다.
5. **S3-ON 없이 3단계를 닫지 않는다(N OD-87).** 권고 (a). 주도 세션의 단계 끝 점검 목록에 "S3-ON 병합"을 둔다. 병합되지 못하면 소유자에게 알리고 범위를 묻는다.
6. **연습 세션(N OD-7, OD-86).** 권고 (a). 연습 세션을 짓는 표면은 개발 전용 기능 뒤에 있고, 전송 주소나 벤치 파일의 주소를 받는 생성자가 없다. 시험 빌드의 `hbs.exe`에 그 표면이 들어가는지는 Step 0이 확인하고, 들어가면 제품 코드가 부르지 않음을 `api` 규칙이나 훑기로 본다(주도 세션의 정책 조정). 별도 검토가 이 둘을 확인한다.
7. **계약 번호(N OD-1, G OD-2).** N 51~54, G 55~58. 등록부 3.4에 S3-D0이 적는다.

## 3. 차례 (두 차선을 한 표로)

| 걸음 | N(`n1`~`n3`) | G(`g1`, `g2`) |
|---|---|---|
| 0 | Step 0 확인(읽기만), 문서 꾸러미 S3-D0(설계·요구·등록부·규칙 문서, ADR 0032 초안) | S3-Z1(Zed 참고서의 3단계 절) |
| 1 | S3-CB(곁에), S3-N8(계약이 필요 없음) | S3-C0 비계(`g1`, 두 차선), 그 뒤 S3-CS(`g2`, N의 계약 변경이지만 G 파일을 고치므로 gpui worktree) |
| 2 이후 | N 계획 7.3절의 걸음 2~5 | G 계획 7.3절의 걸음 2~11 |

- S3-CS는 G 행 a1, b2, S3-GW1, S3-G5a보다 먼저 병합한다.
- Step 0과 S3-D0과 S3-Z1은 서로 범위가 겹치지 않아 함께 돈다. 계약 꾸러미는 S3-D0이 병합된 main을 base로 한다(설계와 등록부가 계약 번호와 나눔을 적은 뒤).

## 4. Step 0의 답 (`step0.md` 5절, 2026-11-22)

1. `crates/hbs_cli/src/text.rs`: S3-CS(걸음 1), S3-C2a r1(걸음 2), S3-C1b e(걸음 3)는 걸음이 달라 곁에 돌지 않는다. 셋의 범위에 그 파일을 정확한 경로로 적고, 병합은 그 차례다.
2. `docs/interfaces/hbs_sim.md:1028`: S3-C1 d(24·44 넓힘)가 고친다.
3. OD-11의 I1 규칙: 규칙은 팩 자리에서 타입을 받아들이는 레지스트리의 검사에 둔다(복호기가 아니다). 그래서 얼린 1단계 기준(`fixtures/s1/types/supply.type.toml`)은 그대로 얼린 채 남는다(S2-C 결정 52). 레지스트리를 거치는 손 타입을 쓰는 `hbs_simhost`, `hbs_catalog`, `hbs_cli`의 파일(2.7절의 목록)은 S3-CS의 범위에 정확한 경로로 넣는다.
4. OD-34의 `[image]` 키: S3-CB(`hbs_bench`의 주인)가 갖는다.
5. OD-84: 권고대로(1절의 1). 2.2절 (다)의 G 파일은 S3-CS의 범위에 정확한 경로로 넣는다. S3-CS는 gpui worktree(`g2`)에서 돈다.
6. S3-CS의 문서 범위에 2.1절의 같은 값을 적은 문서(`hbs_record.md`, `demo-pack.md`, `hbs_wire.md`, `hbs_cli.md`, `fixtures/README.md`)를 넣는다.
7. relay8 기술 파일의 철자 넷, `desk3` relay1 settings의 설계 14장 고침 후보, `[safe]` 템플릿 하나와 relay@1 안전 위치 둘의 뜻: 계약 35의 행(S3-C3a d)이 정하고, 설계 14장을 고쳐야 하면 그 행이 보고하고 주도 세션이 고친다.
8. `tools/policy/names.json:40`의 증명 훑기 `places`에 `templates/**`, `conformance/**`를 더하는 것은 주도 세션의 정책 조정이고, 첫 파일을 넣는 S3-C3b(행 e, f)의 base 앞에 한다.
9. 쓰지 않는 간선이 단계 끝에 남는지(3.2절)와 3.5절 틈 (b)는 주도 세션의 단계 끝 점검 목록과 S3-R의 렌즈에 둔다. 도구는 지금 넓히지 않는다.
10. T-1(관문 전에 꺼진 것)의 거부는 `hbs fmt`에 걸지 않는다. `fmt`는 장비와 벤치에 닿지 않는다. `tests/fmt/args.rs:76`은 그대로다.
11. S3-C2a r1의 범위에 `crates/hbs_engine/src/run.rs`를 정확한 경로로 넣는다(R12나 R4가 기존 구조체를 바꾸면 쓴다. 안 바꾸면 고치지 않는다).
12. CS-b가 사용자 팩 자리를 `AppPlaces` 필드로 더하면 `crates/hbs_workspace/src/folders.rs`를 CS-b의 범위에 정확한 경로로 넣는다.
13. 차이 다섯은 받아들인다. 계획 문서는 고치지 않고 지시서가 바로 적는다: F-8은 1.1절대로 읽는다(FFI는 `@pure`, `@spawn`, `hbs_transport`에 허용, 장비 API와 `std::net`은 `hbs_transport`와 `hbs_testkit`뿐). `AppPlaces.product_packs`는 있고 사용자 팩 자리와 `Product`를 내는 적재기는 없다. `RunStore`의 `folder()`, `run()` 접근자. V-i의 N 파일 다섯. S3-C1b e의 범위에 `crates/hbs_cli/src/text.rs`.
14. 기계 의존(이 PC의 `%LOCALAPPDATA%\hbstudio\` 아래 자리): 조사 때 없었다. 단계 끝에 다시 본다.
15. 계약 51의 경계: 지키지 못하면 G OD-41 (b)(행 d1과 S3-GW2에 별도 검토)로 간다.

## 5. 0걸음의 수락 (2026-11-22)

1. **S3-D0**(`4f67076`, gate PASS, 문서만)을 받아들인다. ADR 0032를 승인했다(D의 TRACE32 몫은 잠정이고 소유자의 답을 기다린다. S의 라이선스도). 요청의 답:
   - (1) AGENTS.md 5절 규칙 6을 고쳤다(Instruction-Rev 15). (2) lead.md 11절의 C 행과 글머리 하나, (7) 4절의 비계 문장을 고쳤다. (4) `overview.md`의 DR-6을 고쳤다.
   - (3) 제어 메시지 "안전 상태로"는 3단계에 두지 않는다(G OD-39 (a)). 4단계 벤치 화면이 쓸 때 자라는 규칙으로 더한다. 써 보지 않은 메시지를 얼리지 않는다. ADR 0032 I의 4, 등록부 5절, 16장의 소비자 표와 3.9 #36을 고쳤다.
   - (5) `hbs_sim.md` 머리의 같은 뜻 고침은 S3-C1 행 d의 지시서에 넣는다.
   - (6) S3-CB는 계약 16과 23(`hbs_bench`)의 계약 변경이다. 새 번호는 없다.
2. **S3-Z1**(`9cfb6bf`, gate PASS)을 받아들인다. 요청의 답:
   - (1) 13.7절과 12.6절의 "확인하지 못함"(`f8`, `shift-f8`, `ctrl-i`)과 17.4절의 `ctrl-r`: 지금 고치지 않는다. 키는 같고 근거의 이름표만 다르다. 계약 행 a0(셸 3단계)의 지시서가 그 표와 계약 28 시험의 대조를 함께 맞출지 본다.
   - (3) 새 19~24절의 "Windows 기본 키" 표는 `ux.md` 12절 "키" 행의 "참고서의 표"에 든다(근거는 고정 커밋의 키맵). 행 a0이 `ux.md` 12절에 그 줄을 적는다.
   - (2) `ux.md` 12절 "참고서" 행의 "디버거 패널 배치는 4단계 전"과 설계 10장의 같은 문장, (4) 참고서 1.1절의 옛 문장: 3단계 끝 문서 꾸러미(S3-D)의 몫.

## 6. 걸음 1 지시서의 물음 (2026-11-22)

지시서 초안(S3-C0, S3-CS, S3-CB, S3-N8)의 작성자가 넘긴 물음의 답이다. 각 지시서 끝의 "주도 세션의 결정" 절이 이것을 싣고 앞의 글보다 앞선다.

1. **차례.** S3-C0(`g1`)과 S3-CB(N)와 S3-N8(N)이 곁에 돈다. S3-CS(`g2`)는 S3-C0과 S3-CB가 병합된 뒤에 시작한다(I8의 `[image]` 선언 키를 S3-CS가 읽는다). 걸음 2의 S3-C1 b·d, S3-C2a, S3-C2f, S3-C1b의 base에는 S3-CS가 있다(같은 `hbs_cli`·`hbs_simhost`·`hbs_record`·`hbs_wire`·`hbs_engine` 파일의 다른 자리를 고친다).
2. **S3-C0.**
   - `tools/README.md`(금지 API 절의 `api` 규칙 목록)를 `protected`로, `docs/architecture/dependencies.md`(1장의 사용처 줄)를 `path`로 범위에 더한다. 같은 병합에서 맞춘다.
   - 부록(`part-*.md` 2절)이 든 dev 간선도 넣는다. 이 꾸러미 뒤로 매니페스트를 고칠 행이 없기 때문이다(T-13). 간선마다 쓸 행을 보고서에 적는다.
   - `hbs_machine_store`는 `windows`를 쓰지 않는다(저장은 프로세스와 OS 잠금을 다루지 않는다, V-b. 살아 있음은 호스트가 값으로 준다).
   - 수용 7(V-8의 첫째)을 범위 밖 파일의 임시 변경으로 보이지 않는다(AGENTS 7절). 범위 안에서 보일 수 없으면 "확인 못 함"으로 보고하고, 주도 세션이 규칙을 좁힐 때 직접 본다.
   - `testBins`의 `hbs_adapter` 자기 항목은 OD-44 (a)대로 둔다. 문제가 나면 보고한다.
3. **S3-CS.**
   - `Product`의 화면 낱말은 `제품 자리(확인됨)`이다(main `b1900cc`의 `ux.md` 3절). `pack list`와 원문 뷰의 진단 띠(`제품 자리(미검증)`이 보이던 자리)에 같은 꼴로 보이고 완성 항목에는 붙지 않는다. 그래서 Step 0 2.2절 (다)의 G 파일이 범위에 든다.
   - S3-CB가 더한 `[image]`의 형식 선언을 `hbs_files::image_segments`의 읽기 규칙(I8, OD-34 (a))과 `hbs_cli` 적재기(지금 `image.base`만 넘기는 자리, A9)에 잇는 것은 S3-CS의 몫이다.
   - 링크한 팩 폴더의 시험은 junction으로 만든다(관리자 권한이 필요 없다). 시험 코드가 worktree의 `target\` 아래에 Win32로 만든다. 만들 수 없으면 그 시험은 실패하고 보고한다(말없이 통과하지 않는다). 심볼릭 링크 사례는 만들 수 있을 때만이 아니라 아예 두지 않는다.
   - S3-GW2 전까지 앱은 사용자 팩 자리를 읽지 않는다. 앱이 그 사실을 보이는 길(지금의 `PlaceNotRead { User }`)은 앱의 길로 남긴다. 명령줄(`hbs_cli`)만 사용자 자리를 읽는다. 둘이 같은 갈래를 나눠 쓸 수 없으면 멈추고 보고한다.
   - I3 규칙이 다른 크레이트의 손 타입을 깨면 멈추고 보고한다(초안대로).
   - 더한 범위(`engine.rs`, `hbs_cli` 파일, `widened/mod.rs`, G 문서 둘, `crate hbstudio`)를 받는다.
4. **S3-CB.**
   - `settings`·`target`을 드라이버의 매개변수 스키마에 대는 검사는 S3-CB에서 뺀다. `hbs_bench`는 `hbs_catalog`의 타입 낱말 문법에 닿지 못하고(같은 층), 문법을 옮겨 쓰면 중복이다. 그 검사는 두 크레이트를 다 보는 `hbs_plan`의 몫으로 S3-C4 p(계약 25 넓힘)가 정한다. 규칙: 스키마의 `default`가 빠진 설정을 채우고, `default`가 없는 키는 꼭 있어야 하며, 주소의 전송이 드라이버의 `transports`에 없으면 거부한다.
   - S3-CB가 남기는 것: 주소의 꼴과 정규화, 장비 신원 상태, `min_from`, `[image]` 형식 선언 키(판정 4절의 4).
   - 장비 신원의 비교는 fail-closed다. 선언된 `expect`의 키가 모두 보고에 있고 글이 바이트로 같을 때만 확인이다(대소문자, 공백을 고르지 않는다). 키가 빠지면 불일치. `expect`가 선언되지 않으면 "확인하지 않음"이고 확인이 아니다. 드라이버가 `identify = "none"`이면 "확인할 수 없음". 그 상태가 무장을 막는지는 계약 32a(S3-C1b e)가 정한다. S3-CB는 상태만 낸다.
   - `min_from`: 묶음의 하한과 정격의 하한이 같으면 정격을 이름 짓는다. 묶음의 하한이 더 커서 이겨도 정격의 하한은 호출자가 볼 수 있어야 한다(정격 하한 아래 값의 거부, OD-35 (a)).
   - TCP 주소는 3단계에 IP 숫자 꼴만 받는다. 호스트 이름(`localhost` 포함)은 거부한다. 한 장비의 두 철자가 다른 잠금 열쇠가 되지 않게 하려는 것이다. 호스트 이름은 4단계의 물음으로 이름 붙인 한계에 적는다.

## 7. 걸음 1의 수락

1. **S3-N8**(`a04a32c`, gate PASS)을 받아들인다. `kind.rs`의 `unreachable!`은 타입 길(`PlainKind`, `diagnostic(PlainKind, _)`)로 닫혔다: 문장 없는 `window-not-attached`를 청할 값이 없다. `ScriptKind`와 공개 표면(계약 22)은 그대로다. 변이 셋이 잡힌다. 16장 3.5절의 그 행과 계획 9절 17행은 S3-D(3단계 끝 문서)가 닫힘으로 적는다.
   - 보고가 찾은 같은 꼴(제품 코드에서 모르는 갈래에 `unreachable!`): `crates/hbs_cli/src/output.rs` 44, 52, 62행(판정 이유 열거의 모르는 갈래), `crates/hbs_view_settings/src/prepare.rs:68`, `crates/hbs_workspace/src/settings.rs:939`(테마 모드 낱말). 모르는 값은 원문과 함께 보인다(정직성 규칙 2, `이 버전이 모르는 값 {Debug}`). 고치는 곳: `hbs_cli`는 S3-N6(그 파일을 가진다), 두 G 자리는 S3-G5a(조립 3부, `hbs_view_settings`의 넓힘을 가진다)와 S3-GW1(`hbs_workspace` 4부). 각 지시서에 적는다.

## 8. 걸음 2 지시서의 물음 (2026-11-22)

1. **N 차례.** 겹치는 경로(`crates/hbs_cli/src/link.rs`, `text.rs`, `hbs_simhost`의 파일)는 차례로 푼다.
   - S3-C1 1부(b, c, d): base에 S3-C0, S3-CS.
   - S3-C2a(a2, r1, a3): base에 S3-C1 1부. a2가 `Method`, `SafeChannel`, `Initialized`, `WireError`, `StoreError`를 넓혀 깨지는 하류 자리(`hbs_simhost`, `hbs_cli`의 `link.rs` 시험 모듈, `why.rs`, `text.rs`)는 S3-C2a의 범위다.
   - S3-CX: base에 S3-C2a와 S3-C4p. `crates/hbs_cli/src/text.rs`를 정확한 경로로 범위에 둔다(S3-C2a 뒤이므로 겹치지 않는다).
   - S3-C1 2부(g): base에 S3-CX(저장 함수의 이름을 이름으로 가리킨다), S3-CGa와 S3-CGa1(둘이 `ux.md`를 먼저 고친다).
   - S3-C4(행 t, d): base에 S3-C0. 곁에 돈다(겹침 없음).
   - **S3-C4p**(행 p를 따로 자른 꾸러미): base에 S3-C0, S3-CB, S3-CS. 범위에 `hbs_catalog`의 타입 낱말 문법을 공개하는 몫(`crates/hbs_catalog/src/lib.rs`, `src/forms.rs`, `tests/**`, `hbs_catalog.md`의 한 절)을 넣는다. 문법을 옮겨 쓰지 않는다(AGENTS 10절). settings·target 검사의 본문은 S3-N9p이고, 부르는 쪽은 벤치 길의 사전 점검(S3-N6, S3-ON)이다. `resolve_wiring`의 `TargetInvalid`는 배선 수준의 target 오류로 남고, 스키마에 대는 검사는 새 검사가 낸다. S3-CGa1이 쓸 손 값(`벤더 고유`가 참인 폼 값, 길이를 모르는 동작, 풀리지 않은 명령, 반복 회차, 범위와 그 출처)을 `hbs_plan::fixtures`가 공개 표면으로 지닌다.
2. **G 차례.** S3-CGa는 행 a0만(base S3-C0, S3-Z1). 행 a1은 **S3-CGa1**로 따로 자르고 base에 a0, S3-CS, S3-C4p를 둔다. a0이 `ux.md` 7.1절과 10절의 줄(새 고정 키 넷, §13.7 줄, 세션 밖 `F5`·`F6`·`F11`의 [미정], 10절의 닫힌 두 칸)을 쓰는 것을 받는다(셸 시험이 그 줄을 요구한다). 13.7·12.6절의 이름표 차이는 S3-D(3단계 끝 문서)의 몫이다. S3-CGa1이 `ux.md` 3절에 없는 문구를 만나면 그 행이 더한다(G OD-30 (a), 첫 계약 행).
3. **S3-C0에 더할 매니페스트 몫**(같은 가지의 둘째 행, S3-C0이 돌아온 뒤): `hbs_files` → `hbs_plan`의 간선(S3-CX의 import 매핑이 `hbs_plan::ImportSource`를 부른다, `@pure_data`), `hbs_workspace`의 `fixtures` 기능이 `hbs_plan/fixtures`를 켜는 줄(S3-CGa1이 S3-C4p의 손 값을 쓴다). 이 둘 말고 걸음 2의 지시서가 든 매니페스트 몫은 없다.
4. **S3-C1.** 별도 검토는 부마다 하나(`review-1.md`, `review-2.md`). `report.md`는 2부에서 1부 소절을 남기고 다시 쓴다. 행 d는 33b의 철자를 뜻으로만 가리킨다(초안대로). G 크레이트는 병합 뒤 전체 gate가 본다.
5. **S3-C2a.** 시작 요청의 이미지 대체는 3단계에 들이지 않는다(T-9, ADR 0032 I의 1). `hbs_cli.md` 8.3·8.4절의 새 오류 갈래의 글은 S3-C2b b2(명령줄 계약)가 적는다. 진행 credit을 누가 돌려주는지는 작성자가 OD-49·OD-50에 맞춰 고르고 보고한다. 빈 골격 크레이트의 `crate` 줄은 남긴다.
6. **S3-C4.** 줄 비교 한도의 글은 `쓸 수 없음(비교 한도를 넘음)` 하나다(N OD-81, G D-15를 이것으로 맞춘다). `hbs_debug`의 실행 중 조작 표는 그 크레이트 자기 어휘로 적는다(엔진의 안전 순서는 S3-N2, 제어 메시지 "안전 상태로"와 무관하다). 끝난 세션의 Stop은 말없이 무시되지 않고 "이미 끝남"의 답이다.
7. **S3-CX.** `fixtures/README.md` 3단계 절에 S3-CX의 손 기준 파일 줄 하나를 더한다(받는다). `quality-rules.md` ER-6과 설계 11장 `hbs_files` 행의 글은 S3-CX 병합 뒤 주도 세션이 고친다(보고서가 문장을 준다). 기록 폴더 `P`를 고르는 규칙은 작성자가 N OD-51과 G OD-21 (a)에 맞춰 함수 안에 두고 문서에 적는다.

## 9. S3-CB의 요청 (2026-11-22)

S3-CB(`128e5ba`, gate PASS, 별도 검토 중). 요청의 답:

- R1: `expect`가 없고 드라이버가 `identify = "none"`이면 `NotDeclared`가 먼저다(선언이 없다는 사실이 더 앞의 사실이다). 받는다.
- R2: 보고에 같은 키가 둘이거나 보고를 읽지 못하면 불일치다(fail-closed). 받는다.
- R3: IPv4 조각의 앞의 0(`192.0.2.010`)은 거부한다(8진 읽기와 헷갈리는 철자를 받지 않는다). 받는다.
- R4: 호스트 이름과 IPv6는 4단계의 이름 붙은 한계로 적는다(인벤토리와 S3-END). 장비의 `unit`이 잠금 열쇠에 드는지는 계약 51(S3-C1 g)이 정한다. 그 지시서가 이 줄을 읽는다.
- R5: S3-C4p가 `TargetInvalid`를 스키마에 대는 검사의 거부로 쓰거나, 쓰지 않으면 없앤다(쓰지 않는 갈래를 남기지 않는다, AGENTS 10절).
- R6: `desk3`의 장비 넷은 3단계 주소 규칙으로 열리지 않는다(설계 14장 예제는 열지 않는다). 관문 벤치(S3-C1b h)의 파일은 `hbs_bench.md` 31.2절의 받는 꼴로 쓴다. S3-C1b의 지시서에 적는다.
- R7: 거부 이유를 화면에 보이는 꾸러미가 그 문구를 `ux.md`에 더한다.
- R8: 열기 답의 `identity`를 `ReportedIdentity`로 짓는 꼴은 계약 32a(S3-C1b e)가 정한다.
- COM 번호 상한 4096은 Windows SDK 10.0.22621.0 `um/msports.h:101`의 `COMDB_MAX_PORTS_ARBITRATED`다(주도 세션이 확인했다). `hbs_bench.md` 31절이 그 출처를 적는지는 검토가 본다.

## 10. S3-CB 검토의 판정 (2026-11-22)

S3-CB의 별도 검토(`S3-CB\review.md`)는 PASS, 경미 넷, 계약의 문제 여덟. 병합한다(ADR 0026: 경미는 막지 않는다).

- **F1~F4(경미)** 는 다음에 `hbs_bench`를 가지는 S3-C3a 행 d(계약 35)가 고친다: `ImageFormat` 두 벌의 관계(F1, K7: `hbs_files`의 것과 하나로 정리하거나 관계를 적는다. S3-CS는 둘을 잇기만 한다), 31.6절 5의 보장(F2), COM 상한의 출처 `um/msports.h:101`(SDK 10.0.22621.0)을 31.9절 2와 `address.rs`에(F3), `octet`과 `plain_number`의 중복(F4). S3-C3a의 지시서에 적는다.
- **K1**(읽지 못한 신원의 값)과 **K5**(R1의 차례가 무장에 닿음): 계약 32a(S3-C1b e)와 53(S3-C2a r1)의 지시서가 읽는다.
- **K2**(안전): 지금 가드는 정격만 하한을 정했을 때 그 아래 값을 주석 없이 `Within`으로 둔다. OD-35 (a)는 정격 하한 아래 값을 거부한다. S3-N2(엔진 가드)의 수용에 넣는다. 31.9절 14의 근거 글(가드가 정격을 갖고 있지 않다)은 틀렸고 S3-C3a d가 고친다.
- **K3**(안전): `127.0.0.0/8`과 이 PC 주소의 별칭이 서로 다른 잠금 열쇠가 된다. 3단계의 TCP는 시험 상대의 루프백뿐이라 같은 장비의 별칭이 생기지 않는다. 계약 51(S3-C1 g)이 이것을 잠금의 이름 붙은 한계로 적고, LAN의 실장비가 오는 4단계가 다시 본다(R4의 호스트 이름과 함께).
- **K4**: S3-CB가 `resolve_wiring`이 `TargetInvalid`를 내지 않게 했으므로 8절 1의 "`TargetInvalid`는 배선 수준의 오류로 남는다"는 지난 글이다. 9절 R5가 앞선다: S3-C4p가 그 갈래를 스키마 검사의 거부로 쓰거나 없앤다.
- **K6**: 시험 주소 `127.0.0.2`와 `[::1]`은 거부 사례의 입력이라 받는다(문서용 주소 규칙 FX-5는 실제 주소를 쓰지 않게 하는 것이고 루프백은 허용된다).
- **K8**: "정격 하한 미만"의 낱말은 그 문구를 화면에 보이는 꾸러미가 `ux.md`와 함께 정한다(R7).

## 11. S3-C0 검토의 판정 (2026-11-22)

S3-C0의 별도 검토(`S3-C0\review.md`, 두 행 `21108c1`, `c0d17f2`)는 PASS, 경미 다섯, 계약의 문제 K1~K6.

- **K1, K2, F1:** 켠 `windows` 기능이 3단계에 계획된 부름(절전 알림 등록은 `Win32_UI_WindowsAndMessaging`, `CreateFileW`는 `Win32_Security` 같은 것)을 열지 못한다. g1의 gate는 gpui 쪽 기능 통일 때문에 이 틈을 보지 못한다. 뒤의 행은 매니페스트를 고칠 수 없으므로(T-13) **병합 전에 셋째 행**이 windows-0.62.2 원본의 cfg로 확인해 채운다(`S3-C0\fix.md`).
- **F2~F6, K4, K6:** 같은 셋째 행이 고친다(문서와 주석의 글, `testBins.about`).
- **K3:** 기능 통일 때문에 gate가 gpui 프로세스의 DLL 적재와 `block_on`을 막지 못한다. gate의 한계로 단계 끝 점검과 S3-R의 렌즈에 둔다(판정 4절의 9와 함께).
- **K5:** 앞 행의 탐침이 toolchain `1.98.1-x86_64-pc-windows-gnu`를 자동 설치했다(AGENTS 6절 위반). 지울지는 소유자에게 물었다. 사본을 `-Tree`로 검사하는 탐침은 다시 쓰지 않는다(지시서에 적는다).

## 12. S3-C0 셋째 행의 수락 (2026-11-22)

셋째 행(`e90cd7a`, 핵심·전체 gate PASS)이 windows-0.62.2 원본의 cfg로 기능 다섯을 채웠다(`hbs_transport`: `Win32_Security`, `Win32_System_IO`. `hbs_cli`: `Win32_Foundation`, `Win32_System_Threading`, `Win32_UI_WindowsAndMessaging`). 경미를 고쳤다. 병합한다. 요청의 답:

- (10) `REASON_CONTEXT`의 `Version` 값 `0`의 상수 이름은 `Win32_System_SystemServices`에 있다. 기능을 더하지 않는다. S3-N4e가 그 길을 고르면 값 `0`을 쓰고 출처(`System/SystemServices/mod.rs`의 `POWER_REQUEST_CONTEXT_VERSION`, Windows SDK `minwinbase.h`)를 주석에 적는다.
- (11, 안전) `Win32_UI_WindowsAndMessaging`이 `hbs.exe`에서 창을 앞으로 가져오거나 입력을 합성하는 API도 연다. AGENTS 4절(데스크톱 입력 합성, 창 활성화와 닫기 금지)과 설계 11장(창 없는 실행 파일)에 어긋날 길이다. 주도 세션의 정책 조정으로 `hbs_cli`(과 같은 기능을 켠 크레이트)에서 그 이름들을 막는 `api` 규칙을 둔다(S3-C0 병합 뒤). 절전 알림을 받으려고 보이지 않는 메시지 창을 만드는 길(S3-N4e가 고르면)은 막지 않는다. 막는 이름: `SetForegroundWindow`, `SetActiveWindow`, `BringWindowToTop`, `SwitchToThisWindow`, `ShowWindow`, `ShowWindowAsync`, `SendInput`, `keybd_event`, `mouse_event`, `FindWindowA`, `FindWindowW`, `FindWindowExA`, `FindWindowExW`, `PostMessageA`, `PostMessageW`, `SendMessageA`, `SendMessageW`.
- (12) 크레이트 홀로의 빌드에서 빠진 기능을 gate가 보지 못한다(K3). S3-N5a, S3-N4e, S3-N5b의 병합과 S3-R에서 주도 세션이 `.\tools\cargo.ps1 check -p hbs_transport --locked`, `-p hbs_cli`, `-p hbs_adapter`를 따로 돌린다(인수 점검 목록에 둔다).
- (8) `hbs_files`의 `fixtures`가 `hbs_plan/fixtures`를 켜는 줄은 넣지 않는다. 필요해지면 그 행이 멈추고 보고하고 주도 세션이 정한다(이 꾸러미 뒤로 매니페스트 행이 없는 것의 대가).
- (9) base의 매니페스트 셋(`hbs_ui`, `hbs_shell`, `hbs_view_source`)의 `[features]` 주석 이름은 그대로 둔다(뜻은 바르고 절 이름만 옛것).
- 받아들이는 길: S3-C0은 `tools/policy/layers.json`을 고치므로, main의 정책으로 이 꾸러미의 트리를 보는 핵심 gate는 새 계층 줄(`hbs_workspace` → `hbs_machine_store`)을 몰라 실패한다(S2-GD의 거꾸로 꼴). 병합한 뒤의 전체 gate를 받아들임으로 삼는다(S2-CG 결정 33의 뒤 문단과 같은 길).

## 13. S3-CGa(행 a0)의 수락 (2026-11-22)

S3-CGa 행 a0(`0c31199`, gate PASS, 계약 55)을 받아들인다. 고정 키 넷(`f4` 실행 시작, `shift-f5` 정지, `ctrl-shift-f5` 다시 실행, `ctrl-shift-m` 문제 보이기)이 동작하고 키맵은 16줄이다. 하위 보기, 대화 상자 층, `activate_panel`은 골격(`NotInThisStage`)이고 S3-GS가 본문을 쓴다. 탐침 V-3, V-4, V-6이 섰다. 변이 넷이 잡힌다. 요청의 답:

1. `tests/palette/mod.rs`의 `ShellAction` 짜 맞춤 고침을 받는다(계약 48 때와 같은 꼴).
2. 범위 밖의 낡은 글: `interfaces.md` 185행("열두 줄")은 주도 세션이 고친다. `ux.md` 2.1.1절 128행, 설계 10장의 "참고서의 표" 글머리, 참고서 §1.1의 "인용하는 곳이 없다"는 S3-D(3단계 끝 문서)의 몫이다.
3. 3단계 키 표에서 가져오지 않는 Zed의 키는 `ux.md` 7.1절 끝의 표(2단계 S2-D3가 둔 자리)에 S3-GS가 적는다.
4. 읽기 넷을 받는다: 층이 떠 있으면 `set_subview`는 `OverlayOpen`, 활성이 아닌 탭의 `set_subview`는 그 탭을 먼저 활성으로 한다, `activate_panel`은 `UnknownPanel`을 먼저 본다, 대화 상자가 떠 있는 동안 네 키도 아무 일도 하지 않는다.
5. 보고서의 [출발점]은 소유자 화면 확인표 2차(3단계 끝, ACC-3.14)의 목록에 올린다(S3-END 목록에 적는다).
6. S3-GS는 `src/subview.rs`의 `#[expect(dead_code)]`를 지우고 표지 자리(`command.rs`, `document_tab.rs`, `shell_tabs.rs`, `shell_subview.rs`, `shell_dialog.rs`, `shell_panel.rs`와 시험 셋)를 채운다. 그 지시서에 적는다.

## 14. S3-CS 행 CS-a의 물음 (2026-11-22)

CS-a(`34ef86b`)는 커밋했지만 gate가 지나지 않는다. 새 규칙이 개정 전 std `debugger@1`을 거부하기 때문이고(`safe-verb-invalid`), std는 CS-b가 개정한다. 그래서 CS-b와 CS-c를 한 행으로 이어 그 행의 끝에서 gate를 통과시킨다. 계약 변경 꾸러미 안에서 행 하나가 홀로 gate를 지나지 못하는 것은 받아들인다(꾸러미의 마지막 커밋이 gate를 지나고 그것을 병합한다).

- R1(막힘): 받는다 (a). `crates/hbs_engine/tests/stage_two/guard.rs`의 두 시험(`a_destructive_release_reads_the_identity_first`, `an_identity_mismatch_before_a_release_stops_the_run`)을 S3-CS 범위에 넣어 "destructive 안전 동작을 단 타입은 `Engine::new`가 거부한다"로 바꾼다. 이제 닿지 않는 갈래(`hbs_plan::needs_identity`의 destructive 안전 동작 갈래, `hbs_engine`의 맞춤과 가드의 같은 몫, `hbs_engine.md` 16.11절 7단계의 그 문장)는 S3-N2(엔진)가 없앤다(`hbs_plan`의 갈래도 S3-N2의 범위에 정확한 경로로). S3-N2의 지시서에 적는다.
- R3: 놓는 동작의 철자는 `released_by`로 확정한다. 설계 3장의 "가칭"을 지우고 `write8..64` 행에 쓰기 너비 `span`(바이트)을 적는 것은 주도 세션이 S3-CS 병합 뒤에 한다.
- R4: 너비 선언이 없는 `destructive` 동작은 레지스트리가 받는다(타입은 적재된다). 그 동작의 부름은 가드가 거부한다(fail-closed, OD-33 (a)). 26.7절 8의 읽기를 받는다. 가드의 몫은 S3-N2다.
- R5: CS-a의 읽기가 맞다. 이미지의 사전 점검은 `hbs run`의 것이다(`hbs_cli.md` 20.5절의 2). 지시서 수용 4의 "`hbs check`가 이미지 거절을 보인다"는 틀린 글이었다.
- R6: 놓는 동작의 "매개변수 없음", 쪽에 따른 등급, `NotTaken`(26.7절 4~6)의 읽기를 받는다.

## 15. 물결 1 지시서의 물음 (2026-11-22)

1. **물결 꾸러미와 자기 크레이트의 설명 문서(일반 규칙).** 2단계 S2-C 결정 17절의 전례를 따른다. 물결 꾸러미는 자기 크레이트의 설명 문서(`docs/interfaces/<크레이트>.md`)를 범위에 가지고, 고칠 수 있는 것은 셋뿐이다: 본문을 채워 거짓이 된 표지·단계 상태의 문장, 계약이 자리를 남긴 곳에서 그 꾸러미가 정한 읽기(그 문서의 "계획의 글자보다 더 정한 것" 꼴로), 시험 목록. 계약의 규칙을 바꾸지 않는다(바꿔야 하면 멈추고 보고한다). 계획 7.4절과 G 7.2절의 "docs\ 없음"은 이것으로 읽는다.
2. **S3-GS.** `ux.md` 7.1절 끝의 표(3단계 키 표에서 가져오지 않는 Zed 키)는 S3-D(3단계 끝 문서)로 옮긴다. 지금은 대부분의 화면 계약이 병합되지 않아 표가 거의 빈다. 그래서 S3-GS의 범위에는 `ux.md`가 없고 `hbs_shell.md`가 있다(위 1).
3. **S3-N1.** base에 S3-C1 1부. 감싼 Job이 breakaway를 허용할 때의 길이 감독기 아래에서 닿지 않으면 "자동 시험이 닿지 않음"으로 보고한다(시험 스위치를 두지 않는다). 계획의 가칭과 S3-C1이 고른 이름이 다르면 띄울 때 주도 세션이 지시서를 맞춘다. S3-C1 2부를 띄울 때 그 범위는 행 g의 경로로 좁힌다(1부의 `hbs_rpc` 줄을 닫는다).
4. **S3-N8t.** base에 S3-C4(행 t와 d가 함께 병합된다). G 행 c2의 시험이 줄 비교 골격의 답(`NotInThisStage`)에 기대지 않게 c2의 지시서에 적는다.
5. **S3-N7.** 회차가 큰 손 계획은 S3-C4p가 `hbs_plan::fixtures`에 하나 더한다(RS-9의 "회차 수에 비례하지 않음"을 볼 수 있게). S3-N7의 base에 S3-C4p를 둔다. 노드가 없는 줄의 `LineId`는 `hbs_text::fixtures`의 문서 함수로 짓는지 본다. 막히면 보고한다.
6. **S3-N9p.** S3-C4p가 `TargetInvalid`를 쓰지 않고 지우기로 하면, 그 갈래를 지우는 것은 다음에 `hbs_bench`를 가지는 S3-C3a 행 d다(S3-N9p는 `hbs_bench`를 고치지 않는다). S3-C4p는 `hbs_catalog`에 표지를 남기지 않는다(공개한 문법은 본문이다). `src` 아래 하위 폴더가 생기면 띄울 때 범위를 넓힌다.
7. **보고 자리.** S3-C4p와 S3-CGa1의 지시서가 원래 꾸러미의 보고 자리를 옮겨 적었다. 각자의 폴더(`S3-C4p\report.md`, `S3-CGa1\report.md`)로 고쳤다.
8. **S3-G1.** 두 뷰 크레이트의 설명 문서를 범위에 둔다(위 1). 속성 시험은 요구하지 않는다(그 크레이트들에 `proptest` 간선이 없다). 편집 국소성은 사례마다 바이트로 견준다.

## 16. S3-C4(행 t, d)의 수락 (2026-11-22)

S3-C4(행 t `a6bb342`, 행 d `feb776f`, 각 핵심 gate PASS)를 받아들인다. 별도 검토 없음(계획 표). 보고서는 주도 세션이 두 행의 마지막 글에서 저장했다.

**행 t(계약 13 넓힘, 줄 비교).**
- (1) 같은 길이의 공통 부분열 가운데 같음이 가장 많은 것을 고르는 기준(10.10절 5의 (나))을 받는다. T13, T14가 그대로 선다.
- (2) FB-8의 읽기를 받는다: "첫 번째 일치 선택" 금지는 줄 하나를 찾는 일의 것이고, 줄 비교는 계획이 요구한 결정적 고름이다.
- (3) S3-N8t의 수용 3은 10.6절의 7대로 읽는다(그 내용이 다른 글에 남지 않을 때만 선다, T9, T10). S3-N8t의 지시서에 적는다.
- (4) G 쪽 맞춤: 한도 글은 `쓸 수 없음(비교 한도를 넘음)` 하나다(G 계획 D-15와 4.7절을 이것으로 읽는다). 한도를 넘은 비교에는 줄마다의 답이 없어 결과 행이 모두 그 글이고 링크가 없다. G 행 c2의 지시서에 적는다.

**행 d(계약 54, 디버그 모델).** 요청의 답:
- (1) 열린 중단점 줄: `repeat`·`for each` 줄은 안의 첫 자리 노드로 옮긴다(`Moved`, 옮긴 까닭이 보인다). `watch` 줄과 자리 노드가 없는 블록 머리는 걸 수 없음이고 새 이유 철자를 둔다. 인자 줄과 `in` 줄은 지금 글대로 `not-in-plan`이다(옮기려면 부르는 쪽의 새 입력이 든다: 5단계 디버그 화면 계약). 새 이유 철자와 옮김의 규칙은 `hbs_debug.md`의 넓힘이고 S3-N7이 쓴다(3단계에 부르는 쪽이 없는 순수 크레이트라 하류가 없다. 문서의 "계획의 글자보다 더 정한 것"에 적는다).
- (2) `setup`·`teardown` 머리는 지금대로 부르는 쪽이 `BlockHead`로 알린다(가).
- (3) 큰 반복 fixture: S3-C4p가 `hbs_plan::fixtures`에 더한다(15절의 5).
- (4) 비교 한도를 넘은 다시 읽기의 중단점 표시, (5) `at-failure`의 step이 엔진에서 가는 곳: 5단계 디버그 화면·엔진 디버그 계약의 몫(S3-END 목록).
- (6) 11절의 작은 읽기 1~21을 받는다.
- (7) S3-N7 지시서에 넣는다: 시험의 줄 id는 계획의 `SourceMap`이나 같은 글로 지은 `hbs_text::fixtures::document_lf`에서 얻고 `hbs_script::fixtures`에는 닿지 않는다. `tests/document/`는 본문 뒤에도 남고, 본문이 표를 바꾸면 문서와 함께 바꾸는 계약 넓힘이다.
- 보고서의 `rev: 14`는 base(`099050f`)의 Instruction-Rev 15와 다르다(행 t의 적음 실수). 받는다.

## 17. S3-N8t의 수락 (2026-11-22)

S3-N8t(`e627832`, gate PASS)를 받아들인다. `hbs_text`의 줄 비교 본문, 사례 표 T1~T31과 I1·I2, 독립 읽기와 견주는 속성 시험이 있고 `hbs_text`에 표지가 없다. 요청의 답:
- (1) `hbs_text.md`의 고침(판정 15절의 1의 셋)을 받는다.
- (2) 설계 16장 3.9 #29의 근거 "`hbs_text.md` 7절"을 "10.9절"로 고치는 것은 S3-D(3단계 끝 문서)의 몫이다.
- (3) 내용 번호에 표준 `HashMap`(OS 난수 씨앗)을 쓰는 것을 받는다. 답이 해시의 차례에 기대지 않는다(구현의 결정 1, 같은 입력은 같은 답). `hbs_script`도 같은 꼴이다. 순수 계층의 규칙은 관찰되는 비결정성을 막는 것이다. 이 판단은 S3-R의 렌즈(순수 크레이트에서 답이 해시 차례에 기대지 않는가)에 둔다.

## 18. S3-GS의 수락 (2026-11-22)

S3-GS(`0fb08e4`, gate PASS)를 받아들인다. `hbs_shell`의 3단계 본문(하위 보기, 대화 상자 층, `activate_panel`, 그린 기록)이고 `hbs_shell`에 표지가 없다. 요청의 답:
- (1) 읽기 6: 가운데 패널이 활성 문서 탭을 가리면 그 탭의 보기나 띠 단추에 있던 포커스를 가운데 영역으로 옮긴다. 55.6의 3("포커스 그대로")보다 46.4·55.4의 7("그리지 않는 보기에 포커스를 남기지 않는다")이 앞선다. 받는다.
- (2) `hbs_shell.md` 55.13의 읽기 1~5, 7~10을 받는다.
- (3) `tests/surface/contract55.rs` 8~10행과 103~104행의 낡은 주석은 S3-D(3단계 끝 문서)가 고친다.
- (4) [출발점](하위 보기의 띠, 실행 설정 화면의 대화 상자, 대화 상자가 떠 있을 때의 네 키)은 소유자 화면 확인표 2차의 "하위 보기", "실행 설정 화면", "키" 칸에 올린다(S3-END 목록).

## 19. S3-CS의 물음 (2026-11-22, 별도 검토 중)

S3-CS(CS-a `34ef86b`, CS-b·c `3752af1`, 마지막 커밋에서 핵심 gate PASS). 요청의 답:
1. **링크한 팩 폴더의 실제 시험(수용 9).** 범위 안에 junction을 만드는 수단이 없다: `hbs_files`에 `windows`의 그 기능이 없고, FFI는 정책이 막고, `std::os::windows::fs::junction_point`는 1.98.1에서 불안정하다. 매니페스트는 S3-C0 뒤로 고칠 수 없다(T-13). 그래서 지금은 항목 종류 규칙의 단위 시험만 있고, 실제 junction 사례는 이름 붙은 틈이다. `hbs_testkit`(FFI와 프로세스가 허용된 개발 전용 크레이트)이 지금의 매니페스트로 `target\` 아래에 junction을 만드는 도우미를 줄 수 있으면 S3-F1이 그것을 더하고(계약 47 넓힘의 글은 S3-C1 c), 그 뒤의 `hbs_files` 꾸러미가 실제 사례를 `tests/discovery`에 더한다. 줄 수 없으면 S3-END의 틈으로 남는다. 말없이 통과하는 시험은 없다(보고).
2. `PlaceNotRead { User }`를 앱의 길로 남기고, 명령줄 글을 `쓸 수 없음(읽지 않음)`으로 바꾼 것을 받는다(판정 6절 3).
3. 사용자 팩 자리를 알 수 없으면(known-folder 실패) `hbs.exe`가 읽기 전에 종료 2와 `hbs: 사용자 팩 자리를 알 수 없다: …`(`hbs_cli.md` 8.5)를 낸다. 받는다. 폴더가 없는 것은 문제가 아니다.
4. 새 글(`Linked`, `NotPinned`, `PackPinAmbiguous`의 줄, `PlaceNotRead`의 새 글, 8.5의 줄)은 [출발점]이고 3단계 끝의 화면 확인표 2차와 S3-R이 본다.
5. **소유자에게 알릴 것(ADR 0032 H):** 명령줄이 이제 사용자 팩 자리(`%LOCALAPPDATA%\hbstudio\packs`)를 읽는다. 그 자리에 무엇이 있는 PC에서는 프로세스 시험이 돌기 전에 그 자리를 이름 대고 실패한다(PC의 경로는 찍지 않는다). 이 PC는 Step 0 때 비어 있었다. 기계 의존 (2)로 단계 끝 점검에 둔다.
6. 범위 밖의 낡은 글: `crates/hbs_workspace/src/analysis.rs:305`와 `src/completion.rs:53`의 문서 주석("neither Product nor Enabled")은 S3-GW1(`hbs_workspace` 4부)이 고친다. 그 지시서에 적는다.

## 20. S3-CS 검토의 판정 (2026-11-22)

S3-CS의 별도 검토(`S3-CS\review.md`)는 수정 필요, 주요 1(F1), 경미 8(F2~F9), 계약의 문제 C1~C4. 결함을 모두 받아들이고 수정 회차 한 번(`S3-CS\fix.md`)으로 고친다. 재검토는 없다.
- F1·C1(안전): 제품 자리의 팩은 기대 표와 id·다이제스트가 바이트로 맞을 때만 `Product`이고, 맞지 않으면 허용 기록과 상관없이 `ProductUnverified`다. 제품 팩에는 허용 기록이 적용되지 않는다(fail-closed).
- C2: `제품 자리(확인됨)`은 진단 띠에서 경고 모양이 아니다(범위에 `hbs_view_source/src/language.rs`를 더했다).
- C3: 받아들인다(계약대로).
- C4: 고정에 맞는 판 가운데 매니페스트가 깨진 것이 있으면 그 고정은 아무것도 고르지 않고 문제 줄이 이름 댄다(fail-closed).

## 21. S3-CS 수정 회차의 수락 (2026-11-22)

수정 회차(`38c3ff7`, 핵심 gate PASS)를 받아들인다. 재검토는 없고 주도 세션이 차이를 읽었다(ADR 0026).
- **F1(안전).** `crates/hbs_files/src/load.rs`의 `pack_part`: 제품 자리의 상태는 `product_state`(기대 표와 id·판·다이제스트)의 답뿐이고 `states`는 사용자와 프로젝트 자리에만 쓰인다. 고쳐졌다.
- 요청의 답: (1) 새 표면(`discover_packs`의 `pinned`, `DiscoveryProblem::{NotPinned, NotPinnedTooMany}`, `Discovery::user_unknown`, `PlaceProblem::{NotPinnedTooMany, PinFitUnknown}`, `PartProblem::Linked`, `StripKind::VerifiedPack`)을 받는다. 새 글은 [출발점]이다. (2) C4의 넓힘(판을 알 수 없는 고정한 폴더 전부)과 그것을 장소 문제 `PinFitUnknown`으로 둔 것을 받는다. (3) 고정하지 않은 판 폴더를 들여다보지 않는 것과 고정한 id 폴더를 이름으로 찾고 `fs::canonicalize`의 마지막 이름으로 철자를 견주는 것을 받는다. (4) 띠의 확인된 팩 모양(`Info`)은 화면 확인표 2차에 올린다. (5) 소유자에게 알렸다(2026-11-22).
- **S3-R의 렌즈에 둔다.** (가) 신뢰 기록의 `states`가 사용자·프로젝트 자리의 팩에 `Product`를 줄 수 있는가(상태 값의 출처가 제품 확인이 아닌데 `Product`가 보이면 정직성 위반). (나) `load.rs:85`의 새 `unreachable!`(발견이 고정하지 않은 사용자 팩을 주지 않는다는 불변식)은 크레이트의 기존 꼴(`codec.rs:366`, `digests.rs:27`, `load.rs:484`)과 같다. 단계 끝에 `hbs_files`의 `unreachable!`을 타입 길로 바꿀지 본다. (다) `passes_link`는 `symlink_metadata`를 읽지 못한 마디에서 멈추고 링크가 아니라고 본다(그 뒤 읽기가 실패해 문제가 된다).
- 실제 junction 사례는 판정 19절의 1의 틈 그대로다.
- 주도 세션의 일: 설계 3장의 "가칭 `released_by`"와 `write8..64`의 `span`(판정 14절 R3).

## 22. 걸음 2의 다음 띄우기 (2026-11-22)

S3-CS가 병합됐다(main `9f8b5dc`, 전체 gate PASS). base `9f8b5dc`에서 함께 띄운다: S3-C1 1부(`n1`, 행 b → c → d, 별도 검토 `review-1.md`), S3-C4p(`n2`, 행 p, 별도 검토 없음). S3-C1의 범위에서 행 g의 경로를 뺐다. S3-CGa1이 `ux.md`를 고치므로 같은 물결에 겹치지 않게 한다. 행 g(2부)는 S3-CX와 S3-CGa1 뒤에 주도 세션이 따로 띄우고, 그때 범위를 행 g의 경로로 좁힌다(15절의 3). 같은 가지에 이어 쓸 수 없으면 새 id로 자른다.
