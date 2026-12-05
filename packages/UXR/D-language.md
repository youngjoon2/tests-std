# hbstudio 화면 언어(영어/한국어) 정적 조사 결과

읽기 전용 조사다. 고친 파일은 없고 cargo, gate, 앱을 띄우지 않았다. 따로 "추정"이라 적지 않은 것은 코드에서 확인했다.

## 1. 요약

1. **화면의 뼈대는 빠짐없이 두 언어다.** 화면 크레이트 23개에서 짝 없는 영어 글을 어휘 스캔으로 찾았더니, 남은 것은 문서가 그대로 두기로 한 것뿐이었다(`.hbt` 키워드, CSV 머리 이름, 고유명사, 키 이름). 주 화면에 늘 보이는 누락(높음)은 0건이다.
2. **빠진 곳은 화면 밖 계층이 지은 영어 산문이 "세부·원문" 자리로 들어오는 길이다.** 드라이버 기술 파일 진단, 팩 설치 거부, PC 저장소 오류, 엔진의 기록 세부, 프로세스 실패 글이 한국어 설정에서 영어로 보인다.
3. **설정은 즉시 반영된다.** 다만 팩 관리자의 일회성 메시지처럼 사건 때 지어 둔 글 일부는 다음 사건까지 예전 언어로 남는다.
4. **품질 문제가 누락보다 많다.** 고정 어휘를 다시 치면서 달라진 영어, 같은 뜻의 한국어 이형, 영어 단수·복수, 문체 혼용이 있다.
5. **시험은 한 방향만 본다.** 화면 크레이트의 "한국어 전용 글"은 기계가 잡지만, 반대 방향(영어 전용)과 화면 밖 크레이트, 화면 전수 훑기, 용어 일관성은 검사가 없다.

## 2. 언어 구조

**정해지는 곳**
- 설정 10 `language`(`en`/`ko`)이고, 비었거나 잘못된 값이면 영어다: `D:\hbstudio\crates\hbs_workspace\src\settings.rs:451-455`, `:1257-1259`.
- 기본값은 `Language::English`다: `D:\hbstudio\crates\hbs_schema\src\language.rs:4-8`. OS 언어를 감지하는 코드는 없다.
- 설정 창 "모양"의 첫 항목이다: `D:\hbstudio\crates\hbs_view_settings\src\items.rs:93-101`.

**퍼지는 길(앱)**
- 설정 사건이 오면 조립이 두 창의 `UiAppearance`에 언어를 넣고, 알림·상태 표시줄·설정 창 제목을 다시 짓는다: `D:\hbstudio\crates\hbstudio\src\assembly_window.rs:403-441`.
- 위젯은 그릴 때 언어를 고르고, 뷰는 `cx.observe(&look)`로 다시 짓는다.
- 모델(workspace, station, runs, assist)은 값과 `LocalizedText`를 들고, 글은 뷰가 `message_in(lang)`으로 만든다.

**글의 원천은 한 곳이 아니다.** 열쇠 표가 없고 부르는 자리마다 짝을 적는다.

| 방식 | 제품 코드에서 센 수 |
|---|---|
| `.label(en, ko)` | 약 1,780 |
| `ui_format!` | 629 |
| `human_format!` | 280 |
| `human_text!` / `LocalizedText` | 548 / 453 |
| `Phrase::new` / `UiPhrase::new` | 603 / 402 |
| `console_format!` 계열 | 216 |
| 고정 어휘 `StatusWord` | 214 낱말 |
| `message_in` / `text_in` 구현 | 48 |

- 고정 어휘만 한 표에 있다: `D:\hbstudio\crates\hbs_schema\src\language.rs:99-375`.
- 언어 타입이 둘이다(`hbs_schema::language::Language`, `hbs_ui::UiLanguage`). 진단은 `Diagnostic { message, translation: Option<(Language, …)> }` 꼴이라 `translation`이 없으면 한 글이 두 언어에 나온다: `D:\hbstudio\crates\hbs_schema\src\diagnostic.rs:78-98`.

**엔진에서 오는 글**
- 앱은 `hbs.exe engine`을 `--lang` 없이 띄운다: `D:\hbstudio\crates\hbs_engine_client\src\lib.rs:106`.
- 엔진의 거부 글은 전송에 `{en, ko}` 두 벌로 실려 오고 화면이 창의 언어를 고른다: `D:\hbstudio\crates\hbs_wire\src\control\shapes.rs:230-236`, `D:\hbstudio\crates\hbs_runs\src\lib.rs:442-460`.
- 기록은 언어를 담지 않는다. 철자(`kind`)와 원문(`Detail.text`)만 있다.

**명령줄**
- `hbs [--lang en|ko] <command>`이고 기본은 영어다. 환경 변수와 설정을 읽지 않는다.
- 프로세스 전체에 한 번 정하는 `OnceLock`이다: `D:\hbstudio\crates\hbs_link\src\text.rs:6-19`, `D:\hbstudio\crates\hbs_cli\src\main.rs:257-270`.

**팩·드라이버·AI**
- 제품 팩(`packs\std`, `packs\calc`)에는 사람용 글이 없고 식별자뿐이다.
- 키워드 도움말은 제품 글이고 두 언어다: `D:\hbstudio\crates\hbs_catalog\src\keyword.rs:24-33`.
- AI 조작 서버의 고정 글은 영어로 정해져 있다(AST-17).

**사진 9장(한국어 화면).** 영어로 남은 것은 `test`·`step`·`expect`(키워드, `ux.md` 실행 패널 절이 정함), `.hbt`·`CSV`(형식 이름), 테스트 제목·파일 이름·값·타입 id(데이터)뿐이다. 글이 빠진 자리는 보이지 않는다.

## 3. 빠진 곳

높음(주 화면에서 늘 보임)은 없다. 아래는 모두 **한국어 설정에서 영어가 보이는** 자리다.

| id | 심각도 | 위치 | 보이는 글(예) | 무엇이어야 하는가 |
|---|---|---|---|---|
| I1 | 중간 | 진단 생성 `D:\hbstudio\crates\hbs_bench\src\descriptor.rs:247-256`, `D:\hbstudio\crates\hbs_files\src\driver_descriptors.rs:185-187`(둘 다 `translation: None`). 글은 `D:\hbstudio\crates\hbs_bench\src\descriptor\decode.rs:121-361`, `descriptor\decode\basic.rs:33-375`, `descriptor\rsp.rs:268-853`, `template\parser.rs:36-304`(약 120개). 화면은 `D:\hbstudio\crates\hbs_view_packs\src\problems.rs:17-27` | `unknown key: foo`, `line framing needs terminator` | 다른 진단(`D:\hbstudio\crates\hbs_bench\src\read.rs:36-70`)처럼 두 언어 짝 |
| I2 | 중간 | `D:\hbstudio\crates\hbs_cli\src\packs\management.rs:666`(`LocalizedText::same`), `packs\command.rs:74,164,187,227`(`map_err(LocalizedText::from)`), `D:\hbstudio\crates\hbs_files\src\executable_pack\archive.rs:1087`. 글은 `executable_pack\install.rs:21-24,66,72`, `executable_pack.rs:35-238` | `conflicts with an installed version of the pack`, `file is not listed by this pack: …` | 두 언어 짝. `hbs --lang ko pack …`에서는 확인, 앱의 팩 관리자에 닿는 길은 추정 |
| I3 | 중간 | `D:\hbstudio\crates\hbs_machine_store\src\read.rs:111-114`(`{파일} · {detail}`). 글은 `codec.rs:51-664`, `write.rs:95-398`, `storage.rs:54-142` | `… · pack admission changed`, `another file transaction holds the write lock` | 두 언어 짝. 코드 주석은 ADR 0037 A.5를 대지만 A.5에 "저장소가 지은 글"은 없다 |
| I4 | 중간(이름 붙은 한계) | `D:\hbstudio\crates\hbs_engine\src\arming.rs:81-657`, `command.rs:145-777`, `control.rs:146-440`(영어 약 330개, 한글 0). 화면은 `D:\hbstudio\crates\hbs_view_results\src\words.rs:190-194`(`kind · text`), `D:\hbstudio\crates\hbs_runs\src\lib.rs:436-440` | `watchdog armed state was not confirmed`, `stop requested during arming` | 판정 91.4대로: 철자가 있으면 두 언어 글, 산문은 원문임을 드러낸다. 실행 끝 글에는 `엔진 세부 원문` 표지가 있고 결과 행의 `detail()`에는 없다 |
| I5 | 낮음 | `D:\hbstudio\crates\hbs_rpc\src\said.rs:19-44`(`{operation} · {detail}`, 주석 "same in every language"). 글은 `process.rs:103-203`, `protocol.rs:29-161`, `D:\hbstudio\crates\hbs_link\src\host.rs:37-826`, `D:\hbstudio\crates\hbs_cli\src\engine_control.rs:205,709-756,1445-1559` | `validate executable · an .exe path is required` | 제품이 지은 조작 이름과 까닭은 두 언어, OS 글만 원문 |
| I6 | 낮음 | `D:\hbstudio\crates\hbs_files\src\image.rs:152-470`, `debugger_layout.rs:76-235`. 틀은 `D:\hbstudio\crates\hbs_cli\src\load_text.rs:321-329` | `ELF 형식이 아니다(바이트 52): the program header table lies outside the file` | 한국어 문장 속 영어 절을 짝으로 |
| I7 | 낮음 | `D:\hbstudio\crates\hbs_view_bench\src\setup.rs:780-789`, `D:\hbstudio\crates\hbs_ui\src\combobox.rs:72-81` | `이름 목록을 보일 수 없음 · 후보 3 · display text must be a single line` | 두 언어 짝. 같은 상황을 모니터는 `{:?}`(`Multiline`)로 달리 보인다: `D:\hbstudio\crates\hbs_view_monitor\src\form.rs:776-786` |
| I8 | 낮음 | `D:\hbstudio\crates\hbs_ui\src\input_keymap.rs:72-90`, `D:\hbstudio\crates\hbstudio\src\assembly_keys.rs:254,259,439`, `D:\hbstudio\crates\hbs_shell\src\keymap.rs:356`. 틀은 `D:\hbstudio\crates\hbstudio\src\assembly.rs:112-118` | `키를 등록하지 못함: Passing key not understood (…)` | 코드 주석은 "창 앞이라 기본 언어"다. 실행 중 키 파일 적용에서도 이 글이 나오는지는 추정 |
| I9 | 낮음 | `D:\hbstudio\crates\hbs_view_packs\src\manager.rs:807,838,1113,1134`(메시지를 한 언어로 저장). 관찰자 `D:\hbstudio\crates\hbs_view_packs\src\lib.rs:346-378`은 허용 기록 줄만 다시 짓는다 | 언어를 바꾼 뒤 `응답 대기 중` 같은 줄이 예전 언어로 남음(반대 방향도 같다) | 값을 들고 그릴 때 글을 짓거나 전환 때 다시 짓기. 다른 뷰는 관찰자가 있으나 전수 확인은 못 했다 |
| I10 | 낮음 | `D:\hbstudio\crates\hbs_view_packs\src\problems.rs:35-37,50` | TOML 파서의 영어 글이 표지 없이 `{파일} · {detail}` | `D:\hbstudio\crates\hbs_files\src\codec.rs:377-385`처럼 `파서 원문` 표지 |
| I11 | 낮음 | `D:\hbstudio\crates\hbs_cli\src\packs\command_test.rs:118-121` | `--lang ko` 줄 `… passed · 메모리 적합성 …`(같은 줄 끝은 `통과`) | `passed`가 기계 낱말이면 문서에 적고, 아니면 번역 |

**문서 불일치(결함은 아님).** 기능 사양서 FS-UI-8은 "팩 관리자의 허용 기록 문제 줄은 다음 레지스트리 사건까지 예전 언어"라 적는다(`D:\hbstudio\docs\spec\functional-spec.md:1392`, `:1628`). 요구 ACC-7.5는 닫힘(main `a124294`)이라 하고, 코드도 그 줄은 고친다(`D:\hbstudio\crates\hbs_view_packs\src\lib.rs:369-375`). 남은 것은 I9다.

## 4. 회색 지대와 권장

- **G1 제품이 지은 산문의 범위.** ADR 0037 A.5가 그대로 두는 것은 "사용자와 팩이 쓴 글, 장비·OS가 낸 원문"이다. 엔진, 제품 드라이버(`hbs_driver_std` 영어 241개), 어댑터, 전송, rpc, 저장소가 지은 글은 어디에도 정해져 있지 않다. 판정 91.4는 "공개 안정 선언 전에 정한다"로 남겼고, 그때는 한국어 산문이었는데 지금은 영어다. 권장: "제품 코드가 지은 글은 철자와 두 언어 짝, 프로세스 밖에서 온 바이트만 원문"으로 정하고, 원문 자리에는 `원문` 표지를 고정한다.
- **G2 한 글을 두 언어로 통과시키는 문.** `From<String>`/`From<&str>`/`same`이 `LocalizedText`에 있다(`D:\hbstudio\crates\hbs_schema\src\language.rs:408,437-446`). `Diagnostic.translation: None`도 같은 문이다. 권장: 원문 전용 생성자 하나로 좁히고 나머지는 금지 API로 둔다.
- **G3 시작 전 실패 글의 영어 고정.** `D:\hbstudio\crates\hbstudio\src\main.rs:22-40` 등은 코드 주석에만 근거가 있다. 권장: `ux.md`나 FS-UI-8에 한 줄.
- **G4 시스템 경로 창.** 창의 글은 OS 언어를 따른다. `prompt`를 주는 곳(`D:\hbstudio\crates\hbstudio\src\assembly_test_file.rs:147-152`, `assembly_welcome.rs:40-59`)과 안 주는 곳(`assembly_commands.rs:627`, `assembly_run.rs:269`, `D:\hbstudio\crates\hbs_view_packs\src\manager.rs:1071`)이 섞여 있다. `prompt`가 단추 라벨이면 `새 예제 프로젝트를 만들 폴더 선택` 같은 문장은 잘린다(추정, `vendor`는 보지 않았다).
- **G5 형식.** 시각은 `YYYY-MM-DD hh:mm:ss UTC`, 수는 소수점 `.`에 자릿수 구분 없음으로 언어와 무관한 한 꼴이다(`D:\hbstudio\crates\hbs_view_bench\src\approval.rs:224`). 문서에 그 규칙이 없다. 크기 단위는 `B`와 `바이트/bytes`가 섞인다(`D:\hbstudio\crates\hbs_view_results\src\view\remove.rs:117,196`).
- **G6 언어 고르기의 이름.** 후보가 코드 `en`/`ko`와 창 언어의 이름이다(`D:\hbstudio\crates\hbs_view_settings\src\view.rs:241-248,285-292`). 한국어 창에서는 `en 영어`로 보인다. 권장: 자기 언어 이름(`English`, `한국어`)을 고정한다.
- **G7 검색.** 팔레트는 창 언어의 제목만 댄다(추정, `D:\hbstudio\crates\hbs_shell\src\shell_palette.rs:289-313`). 다른 언어 이름으로는 못 찾는다.
- **G8 엔진 산문 속 Rust `Debug` 꼴.** `accepted protection {quantity:?}, maximum {:?}`(`D:\hbstudio\crates\hbs_engine\src\arming.rs:628,640,567,577`)는 두 언어 모두에서 사람 글이 아니다. `이 버전이 모르는 값 {값}`의 Debug 꼴은 문서가 정했으므로 결함이 아니다.
- **G9 설명서.** 사진은 모두 한국어 화면이다. 도움말 메뉴는 키 목록과 정보뿐이고 설명서 링크가 없다(`D:\hbstudio\crates\hbstudio\src\assembly_menu_help.rs:59-76`).
- **정해져 있어 결함으로 치지 않은 것.** `.hbt` 키워드, CSV 격자 머리(`Sequence`, `Command`, `Params`), 키 문맥 이름(`Shell`, `Editor`), 테마·에이전트 이름, `Step Over/In/Out`, 기록 철자, AI에게 보내는 고정 영어 글.

## 5. 품질 문제

**영어: 고정 어휘를 다시 치며 달라짐**(판정 86.12 "선언된 짝에서 읽는다"에 어긋남). 다시 친 짝 162개 가운데 뜻이 갈리는 것:
- `D:\hbstudio\crates\hbs_workspace\src\bench_document.rs:33-40`: `Product place (verified)`, `Not enabled`, `Explicitly enabled`. 선언은 `Product location (verified)`, `Not permitted`, `Explicitly permitted`다. 같은 상태가 벤치 편집기와 팩 관리자에서 다른 영어로 보인다.
- `D:\hbstudio\crates\hbs_view_packs\src\manager.rs:807` `Starting session`(선언 `Opening session`).
- `D:\hbstudio\crates\hbs_view_command\src\rows.rs:694` `Not set`(선언 `Unset`).
- `D:\hbstudio\crates\hbs_view_results\src\words.rs:714` `Pack place`(다른 곳 `Pack location`).
- `D:\hbstudio\crates\hbs_engine_client\src\types.rs:176` `Safety plan not stored` 대 `D:\hbstudio\crates\hbs_cli\src\output.rs:147` `Safe plan not stored`.

**영어: 용어 충돌과 변이**
- `Endpoint`가 `접속점`에 쓰인다(`D:\hbstudio\crates\hbs_view_bench\src\evidence.rs:82`, `rows.rs:459`). 용어집은 접속점을 connection point, 끝점을 endpoint로 가른다.
- `Source`가 원문·원천·출처 셋에 쓰인다.
- 같은 한국어에 영어가 여럿이다: `문서가 닫힘`이 네 꼴, `파일 찾기`가 `File finder`(메뉴 `D:\hbstudio\crates\hbstudio\src\assembly_menu.rs:142`)와 `Find file`(`assembly_register.rs:66`).

**영어: 단수·복수.** `1 file`, `1 change`, `1 more line`은 처리했으나 아래는 `1 types`, `1 files` 꼴이 된다:
- `D:\hbstudio\crates\hbs_view_packs\src\lib.rs:684`(types, drivers, commands, twins)
- `D:\hbstudio\crates\hbs_view_problems\src\project_labels.rs:26`
- `D:\hbstudio\crates\hbs_view_bench\src\lib.rs:704`
- `D:\hbstudio\crates\hbs_view_results\src\view\remove.rs:117,378`
- `D:\hbstudio\crates\hbs_view_run\src\breakpoints.rs:444`, `settings.rs:1924`
- `D:\hbstudio\crates\hbs_view_steps\src\view.rs:2129`

**한국어: 같은 뜻에 다른 낱말**
- 다이제스트(40곳, 용어집의 낱말) 대 해시(약 15곳: `D:\hbstudio\crates\hbs_view_packs\src\manager.rs:346,358`, `D:\hbstudio\crates\hbs_runs\src\lib.rs:428`).
- 메뉴 `실행 취소`·`다시 실행`(`D:\hbstudio\crates\hbstudio\src\assembly_menu.rs:95,99`) 대 벤치 편집기 `되돌리기`·`다시 하기`(`D:\hbstudio\crates\hbs_view_bench\src\editor.rs:921-922`).
- `아니오`(`D:\hbstudio\crates\hbs_runs\src\words.rs:98`) 대 `아니요`(`D:\hbstudio\crates\hbs_station\src\monitor\words.rs:64`).
- `좌측/중앙/우측/하단`(`D:\hbstudio\crates\hbs_shell\src\state.rs:34-37`) 대 `왼쪽/가운데/오른쪽/아래`(같은 파일 `:155-159`).
- `{n}줄` 대 `줄 {n}`(`D:\hbstudio\crates\hbs_view_steps\src\rows.rs:765`, `D:\hbstudio\crates\hbs_view_command\src\display.rs:141`).
- `고름`/`선택됨`, `무인 허가`/`무인 실행 허가`, `저장 실패`/`저장하지 못함`.

**한국어: 오역.** `no usable machine store folder`가 `사용 가능한 장비 저장 폴더가 없음`이다(`D:\hbstudio\crates\hbstudio\src\assembly_register.rs:1094-1095`). 용어집은 `PC 저장소`이고, 이 제품에서 "장비"는 계측 장비다.

**두 벌의 뜻이 다름.** `No selection` 대 `작성할 선언을 고르세요`(`D:\hbstudio\crates\hbs_workspace\src\form\author.rs:432`). Codex 설명의 한국어에만 "다른 경로로 대신하지 않는다"가 있다(`D:\hbstudio\crates\hbs_view_settings\src\items.rs:81-82`).

**한국어: 문체 혼용.** 설정 창 한 화면에서 모양 항목은 "~입니다"(`items.rs:100-136`), 에이전트 항목은 "~없다/~않는다"(`:82,87,145,181`)다. 전체로는 명사형 약 1,010, 평서 약 760, 합쇼체 약 80이다.

**한국어: 조사.** 값 뒤에 조사를 고정하거나 `이(가)`·`(으)로`를 쓴다: `이름 {}과 다르다`(`D:\hbstudio\crates\hbs_bench\src\local.rs:179`), `'{title}'이(가)`(`D:\hbstudio\crates\hbstudio\src\text.rs:60`), `{}(으)로 옮김`(`:292`).

**잘림.** 정적으로는 판정하지 못했다(소유자 확인 필요). 볼 자리: 실행 패널의 같은 폭 키 칸(`Running`, `DUT profiles`), 비율 폭 열(모니터, 키 편집기, 결과), G4의 경로 창 단추.

## 6. 시험의 빈자리와 권장 검사

**있는 것**
- 화면 크레이트 23개의 한국어 전용 글, 한국어 고정 선택, 짝의 반쪽 읽기와 `{e}` Display를 잡는 어휘 탐지기와 변이 시험: `D:\hbstudio\crates\hbstudio\tests\surface\one_language.rs`.
- 조립한 창에서 고른 자리의 두 언어 그림과 전환: `D:\hbstudio\crates\hbstudio\tests\lang\`.
- `ux.md` 3절 표와 `StatusWord`의 대조: `D:\hbstudio\crates\hbs_schema\tests\language\mod.rs`.
- `Phrase::new`의 컴파일 때 인자 일치 검사.
- 명령줄 파일 10개의 한국어 전용 글 검사: `D:\hbstudio\crates\hbs_cli\tests\fx_cli2\sources.rs`.

**없는 것과 권장 검사**

1. **반대 방향 탐지.** 그려지는 자리의 한글 짝 없는 영어 산문 리터럴. 허용 목록은 키워드, 고유명사, 철자로 둔다.
2. **화면 밖 크레이트.** `Diagnostic { translation: None }`, `LocalizedText::same`/`From<String>`, `detail: String`에 들어가는 영어 리터럴을 pure·IO 크레이트와 `hbs_cli` 전체에서 센다(I1~I6의 뿌리).
3. **화면 전수 훑기.** 장면마다 모든 패널과 대화상자를 두 언어로 그려 `text_selector`로 읽고, 한국어 창에는 허용 목록 밖의 ASCII 낱말 둘 이상 연속이 없고 영어 창에는 한글이 없음을 본다(픽스처 데이터 제외).
4. **고정 어휘 다시 치기 금지.** `language.rs` 밖에서 `StatusWord`의 반쪽과 같은 리터럴을 찾고, 다른 반쪽이 선언과 다르면 실패한다.
5. **용어 일관성.** 짧은 라벨에서 한 영어에 한국어 하나, 한 한국어에 영어 하나를 보고, 용어집의 금지 이형 목록(해시, 실행 취소, 아니오 등)을 둔다.
6. **전환 뒤 남는 글.** 메시지가 떠 있는 패널마다 언어를 바꾸고 다른 언어 글자가 남지 않음을 본다(I9).
7. **영어 수.** 수를 받는 틀에 1을 넣어 `1 <복수형>`이 없음을 본다.
8. **`--lang ko` 출력.** 명령마다 거부 경로 하나씩에서 영어 산문이 없음을 본다(I2, I6, I11).
