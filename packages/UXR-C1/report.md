# UXR-C1 보고
- rev: 24 | package: UXR-C1 | status: done
- branch: pkg/UXR-C1 | commit: e6150315ab82424a6d1f41a6cfaca6a1299603ca | gate: PASS

## 변경 요약

문서만 고쳤다. 제품 코드, 시험, gate 정책은 건드리지 않았다. 고친 파일은 범위 파일의 여덟 가운데 일곱이다(`docs/design/10-ui.md`는 그대로 뒀다. 까닭은 아래 「설계 결정과 이유」 9).

맡은 id마다 한 일이다. 근거 칸의 리뷰는 조율 가지의 `packages/UXR/D-language.md`와 `review.md`다. 확인은 문서 읽기와 gate이고, 그림이나 새 시험은 없다(문서 꾸러미).

| id | 한 일 | 근거 | 확인 |
|---|---|---|---|
| 소유자의 답 1~4 | ADR 0070을 썼다. 답 넷을 `common.md`의 줄 그대로(「」 안) 옮기고 날짜와 소유자의 말("모두 권장대로 진행해줘")을 적었다. 답 3은 ADR 0039 결정 2를 대체한다고 적고 색인의 0039 상태 칸에 반영했다 | `common.md`, 보드 | 색인과 설계 목차의 링크가 gate의 links 단계를 지남 |
| 답 3(OS 알림) | ADR 0070 A.3. `ux.md` 8.1절의 알림 행을 "없다, 소유자가 미뤘다"에서 작업 표시줄 깜박임(구현은 물결 3, 그때까지 없음)으로 고쳤다 | 지시서 목표 1 | 문서 |
| 답 4(처음 화면) | `ux.md` 1절 [출발점]을 고쳤다: 왼쪽의 프로젝트만 열림, 오른쪽·아래 닫힘, 상태 표시줄 항목은 그대로, 실행을 시작하면 아래가 열림, 저장한 배치는 그대로. 처음 크기 셋은 "처음 열 때의 크기"로 남겼다 | 지시서 목표 7 | `hbstudio` 시험이 1절에서 읽는 세 문장이 그대로임을 확인 |
| G1(제품 산문의 범위) | `ux.md` 13.1절, 요구 UI-21, ADR 0070 B.1·B.2·B.4. 판정 91절의 4를 닫는다고 적었다. 판정의 원문을 찾았다(`packages/S3-C/decisions.md` 91절) | 리뷰 D 4절 G1 | 문서 |
| G2(한 글 문) | `hbs_schema.md`의 새 절 「UXR-C1」: 원문 전용 문 `LocalizedText::raw`의 뜻(받는 것, 받지 않는 것, 한계 동안 받는 것), 없어지는 문 넷, 진단의 규칙, 언제까지 남는지. 앞 절 「화면과 명령줄의 언어」 두 문단에 가리킴을 붙였다 | 리뷰 D 4절 G2 | 문서 |
| G3 | `ux.md` 13.2절 한 줄(창과 설정을 읽기 전의 실패 글은 영어) | G3 | 문서 |
| G4 | `ux.md` 13.2절. vendor에서 확인했다: `vendor/gpui_windows-0.1.0/src/platform.rs`의 `file_open_dialog`가 `prompt`를 `SetOkButtonLabel`에 넘긴다(확인 단추의 라벨이고 제목이 아니다). 저장 창 `file_save_dialog`는 글을 받지 않고 파일 종류 이름을 `All files`로 고정한다 | G4, 지시서 「추측 금지」 | vendor 소스 읽기 |
| G5 | `ux.md` 13.2절: 시각 `YYYY-MM-DD hh:mm:ss UTC`, 수(소수점 `.`, 자릿수 구분 없음), 크기(한국어 `{n}바이트`, 영어 `{n} bytes`, 1은 `1 byte`, `B`와 배율 단위 없음) | G5 | 코드의 지금 꼴을 훑음(배율 단위를 쓰는 제품 글 없음) |
| G6 | `ux.md` 13.2절과 11절의 새 [요구] 줄(`English`, `한국어`) | G6 | 문서 |
| G7 | `ux.md` 13.2절과 2.1.2절의 새 줄(두 언어의 제목, 구현은 물결 2) | G7 | 문서 |
| G8 | `ux.md` 13.2절(`Debug` 꼴 금지, 예외 하나) | G8 | 문서 |
| 고정 어휘(리뷰 5절) | `ux.md` 3절 규칙에 "선언에서 읽는다" 줄을 더했다. 낱말 표 둘은 한 글자도 바꾸지 않았다 | 판정 86절의 12, 91절의 5 | `hbs_schema`의 표 대조 시험이 읽는 자리를 다시 확인(규칙과 「라벨의 아이콘」 사이에 표 줄 0). gate의 시험 |
| 용어(리뷰 5절) | 용어집 새 7장: 7.1 낱말(짝, 철자, 원문 둘, 원문 표지, 한 글 문, 금지 이형), 7.2 금지 이형 한국어 일곱 줄, 7.3 영어 아홉 줄. 줄마다 남길 꼴과 이유 | 지시서 목표 5 | 쓰인 수를 main `c95f9812`에서 세어 봄 |
| 문법과 문체(리뷰 5절) | `ux.md` 13.3절. 1절 "알림의 글"의 세 글을 규칙대로 고쳤다 | 지시서 목표 6 | 문서 |
| P2의 U11(알림 목록) | `ux.md` 1절 메시지 항목 아래 [출발점] 한 줄 | 지시서 목표 8 | 문서 |
| 수용 체크리스트 | ACC-7.5의 한계 줄을 고치고 ACC-7.23~ACC-7.29를 더했다(모두 `미확인`). 요구 UI-21, 0절의 "UXR" 표기, 끝의 대응 표 한 줄 | 지시서 목표 9 | 문서 |

고친 곳을 파일별로 적는다.

1. **`docs/adr/0070-ui-review-owner-answers-and-language-rule.md`(새 파일).** 맥락, 결정 A(답 넷)·B(언어 규칙 여덟)·C(자리), 근거, 결과, 대체하는 기록.
2. **`docs/adr/README.md`.** 0070 행. 0037의 상태 칸(A.5의 「원문」의 읽기는 0070), 0039의 상태 칸(결정 2는 0070이 대체).
3. **`docs/spec/ux.md`.**
   - 0절: 언어 줄에 13절을 가리키는 두 문장.
   - 1절: 처음 화면 [출발점], View의 「원문」의 영어(`Source text`, `View: Source text`), 알림 목록 [출발점], "알림의 글"의 세 글(`{새 경로}(으)로 옮김` → `옮긴 자리 {새 경로}`, `가려는 자리가 글에 없습니다` → `…없음`, `문서가 열려 있지 않습니다` → `…않음`), 그 아래 줄 셋(운영체제의 오류 코드가 없을 때의 시스템의 글, 원문 표지, 고친 세 글과 코드의 차이).
   - 2.1.2절: 두 언어의 제목.
   - 3절: "선언에서 읽는다".
   - 7절: 답 단추 `[아니오]` → `[아니요]`.
   - 8.1절: 알림 행.
   - 10절: [미정] 두 줄(물음과 요청의 문체, 줄 번호의 꼴).
   - 11절: 언어 후보의 이름, 키 편집기 열의 영어 `Source` → `Origin`.
   - 12절: 검사 표에 "화면 언어" 행.
   - 새 13절: 13.1 짝과 원문, 13.2 화면 밖과 꼴, 13.3 문법과 문체, 13.4 뒤 꾸러미.
4. **`docs/spec/glossary.md`.** 새 7장. 파일 끝에 없던 줄바꿈이 붙었다.
5. **`docs/spec/requirements.md`.** 0절, UI-14(가리킴 한 문장), UI-21(새 행), ACC-7.5, ACC-7.23~ACC-7.29, 대응 표.
6. **`docs/interfaces/hbs_schema.md`.** 새 절 「UXR-C1」, 앞 절의 가리킴 둘.
7. **`docs/design/README.md`.** 「확정된 소유자 결정」 아래 새 묶음, 2026-11-25 묶음의 "OS 알림은 미룬다" 뒤에 "뒤에 바뀜".

## 수용 기준별 근거

1. **ADR 0070이 있고 색인과 설계 목차에 이어져 있다. 답 넷을 날짜와 말 그대로의 인용과 함께 적는다.** `docs/adr/0070-…md`의 맥락(요청 두 문장과 답 한 문장, 2026-12-06)과 결정 A(공통 문서의 네 줄 그대로). 색인 `docs/adr/README.md`의 0070 행, 설계 목차 `docs/design/README.md`의 새 묶음. 링크는 gate의 links 단계가 확인했다.
2. **목표 2~9가 계약 문서에 들어 있고 같은 규칙을 두 문서가 다르게 적지 않는다.**
   - 목표 2: `ux.md` 13.1절, `hbs_schema.md` 「UXR-C1」, 용어집 7.1절, 요구 UI-21.
   - 목표 3: `ux.md` 13.2절(G3~G8), 2.1.2절(G7), 11절(G6).
   - 목표 4: `ux.md` 3절 규칙.
   - 목표 5: 용어집 7.2절과 7.3절.
   - 목표 6: `ux.md` 13.3절과 1절 "알림의 글".
   - 목표 7과 8: `ux.md` 1절.
   - 목표 9: 요구 문서 4절.
   - 여러 문서가 함께 적는 규칙은 넷이다: 원문의 다섯 갈래(운영체제, 장비, 사용자와 팩, 제3자 해석기, AI 에이전트), 표지 `원문` / `raw text`, 이름 붙은 한계(엔진과 전송·rpc·링크), 뒤 꾸러미의 나눔. 일곱 문서(ADR, 색인, 설계 목차, `ux.md`, 용어집, 요구, `hbs_schema.md`)가 같은 낱말로 적는지 다시 읽어 맞췄다.
   - 금지 이형 표가 정한 꼴과 `ux.md`의 글자 그대로의 글이 어긋나던 세 곳(`View: Source`, 키 편집기의 `Source` 열, `[아니오]`)을 함께 고쳤다.
3. **용어집의 금지 이형 표가 있고 줄마다 남길 꼴과 이유가 있다.** 용어집 7.2절(일곱 줄)과 7.3절(아홉 줄).
4. **핵심 gate PASS(링크 단계 포함).** 아래 「gate 출력」.

## 설계 결정과 이유

1. **원문 전용 문의 이름은 `LocalizedText::raw(text: String)`이다.** 표지의 영어 낱말(`raw text`)과 같은 낱말이라 원문 자리를 코드와 화면에서 같은 말로 찾는다. `same`은 "두 언어에 같은 글"만 말하고 무엇을 받는지 말하지 않아 문이 넓어졌다.
2. **진단의 필드 모양은 정하지 않았다.** 계약은 규칙만 적는다: 제품이 지은 지적은 늘 두 언어, 한 글만 지닌 지적은 원문뿐, 그 구분은 타입이 지닌다, `message_in`·같음·전송은 그대로. `Diagnostic`을 짓는 자리가 여러 크레이트와 fixture에 걸쳐 있어 모양은 그 자리를 실제로 고치는 꾸러미가 정하는 것이 맞다고 봤다. 그 꾸러미가 `hbs_schema.md` 2절과 9.2절에 적는다.
3. **없어지는 문의 때는 "마지막 자리가 없어질 때"로 적었다.** `hbs_link`에 `same`이 두 곳 있고 그 크레이트는 3단계 엔진 꾸러미와 겹치는 쪽이다. 물결 1에서 문을 지운다고 못 박으면 물결 1이 그 크레이트를 고쳐야 한다. 그래서 물결 1의 두 꾸러미는 자기 범위의 자리를 없애고, 남은 자리와 문의 삭제는 3단계 엔진 꾸러미 뒤의 언어 꾸러미(남은 자리가 없으면 물결 1)로 적었다. 그 사이 새 자리는 쓰지 않는다(ACC-7.24가 수를 센다).
4. **`raw`는 한계 동안 엔진 쪽의 산문도 받는다.** 지시서대로 그 글은 한계가 닫힐 때까지 원문 표지와 함께 보인다. 물결 1이 화면 쪽의 `same`을 없애면 그 글이 지날 문이 `raw`뿐이라서 "한계 동안 받는 것"으로 따로 적고, 그 자리를 `hbs_schema.md`에 크레이트와 자리로 적게 했다(이름 붙은 한계가 이름을 갖게).
5. **표지의 영어는 `raw text`, 꼴은 `{낸 쪽} 원문` / `{Producer} raw text`다.** 지금 코드의 영어가 `detail`, `text`, `message`, `Raw`, `Original`로 흩어져 있다. `Source`는 원천의 낱말이라 못 쓴다. 이어진 한 꼴(`raw text`)이어야 시험이 글에서 찾는다. 낸 쪽의 이름 여섯은 [출발점]으로 뒀다.
6. **표지는 "산문"에만 붙는다고 적었다.** 지시서의 "원문 자리에 표지"를 글자대로 읽으면 테스트 제목, 파일 이름, 콘솔 줄, 대화의 글에도 표지가 붙는다. 이름 붙은 자리의 값은 그 자리의 라벨이 무엇인지 말하므로 표지를 따로 달지 않는다고 갈랐다.
7. **원문의 갈래에 "AI 에이전트가 보낸 글"을 더했다.** 지시서의 목록은 넷이다(운영체제, 장비, 사용자와 팩, 제3자 해석기). 대화의 글은 그 넷에 들지 않지만 제품 밖에서 온 바이트다. 빠지면 대화 패널이 규칙 위반이 된다. 원칙의 글도 "제품 프로세스 밖에서 온 바이트" 대신 "제품 코드가 짓지 않고 밖에서 온 글"로 적었다: TOML 해석기의 글은 제품 프로세스 안에서 제3자 코드가 짓기 때문이다.
8. **`Source`의 세 뜻은 이렇게 갈랐다.** 원천 `Source`(기록의 철자 `source`, 가장 많이 쓰임), 출처 `Origin`(기록의 철자 `origin`. 키 편집기의 열도 `Origin`), 문서의 원문 `Source text`(보기와 메뉴, `View: Source text`), 밖에서 온 글의 표지 `Raw text`. 한국어 「원문」은 두 뜻에 그대로 쓰고 용어집 7.1절에 두 줄로 갈라 적었다. 보기의 이름을 바꾸는 쪽을 고른 까닭은 원천의 `Source`가 폭이 좁은 표의 열 머리라서 낱말을 늘리기 어렵기 때문이다.
9. **`docs/design/10-ui.md`는 고치지 않았다.** 그 장에는 언어 규칙과 어긋나는 문장이 없다(설정 행이 "화면 언어"를 고른다고 적을 뿐이다). 팩 허용 대화상자 행의 "해시"는 화면의 글자 그대로의 글이 아니라 설명이어서 용어집 7.2절의 적용 밖으로 뒀다.
10. **`ux.md`의 다른 합쇼체 글은 고치지 않고 13.3절에 "이 문서에 남은 글"로 적었다.** 지시서가 든 것은 "알림 글"이다. 나머지(닫기 확인의 덧붙임, 잘린 목록의 줄, 4.7절의 물음, 11절의 배너와 설명, 키 편집기의 글)는 글자 그대로의 원문이 계약 문서와 코드에 있고, 일부는 시험이 `ux.md`와 견준다(`hbs_shell`의 `the_confirmation_is_the_one_of_ux_2_1_1`, `hbstudio`의 4.7절 표 대조, `hbs_view_settings`의 11절 대조). 이 문서만 고치면 gate가 실패한다.
11. **물음과 요청의 문체는 [미정]으로 뒀다.** `…저장할까요?`, `키를 누르세요`는 해요체이고 지시서의 두 꼴(명사형, 평서체)에 들지 않는다. 합쇼체만 금지로 적고 `ux.md` 10절에 올렸다.
12. **금지 이형 표의 적용 범위를 적었다.** 화면과 명령줄의 글, 그 글을 글자 그대로 싣는 계약 문서다. 문서의 설명 문장은 새로 쓰거나 고칠 때 맞춘다. 범위를 적지 않으면 "아니오"(문서에 약 160곳, 대부분 표의 예/아니오 칸)나 "해시"(설명 문장)까지 이 꾸러미가 고쳐야 한다.
13. **지시서에 없는 줄 다섯을 표에 더했다.** 해석기/파서(표지의 낸 쪽 이름에 필요), `location`/`place`(고정 어휘가 정함), `Safety plan`/`Safe plan`, `PC store`/`machine store`, 원문 표지의 영어. 리뷰 D 5절에 있는 것들이다. `{n}줄`/`줄 {n}`은 `ux.md`에 두 꼴이 다 있어 정하지 않고 [미정]에 올렸다. `고름`/`선택됨`, `저장 실패`/`저장하지 못함`은 쓰이는 문맥을 다 보지 못해 넣지 않았다.
14. **`ux.md` 1절의 한 줄을 코드에 맞게 바로잡았다.** "시스템의 글 … 코드도 없으면 오류 종류의 철자다"는 지금 코드(`hbs_workspace::document_words::io_text_in`, 판정 J85)와 달랐다: 코드는 `시스템의 글 없음`을 보인다. 13.1절이 같은 자리를 말하므로 한 문서 안에서 어긋나지 않게 고쳤다.
15. **요구는 UI-14를 넓히지 않고 UI-21을 새로 뒀다.** UI-14는 "두 언어와 전환", UI-21은 "무엇이 짝이고 무엇이 원문인가, 꼴, 용어"다. 새 수용 항목이 가리킬 요구가 따로 있어야 대응이 읽힌다.

## gate 출력

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\UXR-C1\scope.txt base=c95f981204cef87bee47e9c84d3ac346727d95c2; 7 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 7 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START links
[gate] Links: 57 of 162 Markdown file(s): every link of the 7 changed, and the links to a changed path in 50 other(s); 643 relative link(s) checked, 135 with an anchor; 2 external link(s) not followed (no network)
[gate] START vendor
[gate] Vendored sources: vendor/ holds the 636 external package(s) of Cargo.lock (598 from crates.io, 38 from 6 git source(s)): 309 with their sources (what a build of the workspace compiles for x86_64-pc-windows-msvc: normal, build and dev dependencies, all features), 327 with their manifest and 1249 empty stand-in(s) for their targets' sources; 13473 file(s), 269.5 MB, each with the SHA-256 its .cargo-checksum.json lists; .cargo/config.toml takes every source from there, offline
[gate] START layers
[gate] Layers: 54 workspace crate(s) checked against the policy; API rules applied to 54 crate(s); fixture paths checked in 940 file(s) outside tests/ and src/fixtures/
[gate] App folder: ops/build-app.ps1 and ops/build-app.cmd lay out [hbstudio.exe, hbs.exe, hbs-sim.exe, hbs-driver-std.exe, hbs_knowledge_mcp.exe, hbs_control_mcp.exe, packs\, templates\] as the code forms them, and notices\ with the 10 license and notice file(s) of the policy entry appFolder.notices; product packs [std]; programs of product packs [packs\calc\bin\hbs-cmd-calc.exe]; 5 executable name(s) formed with with_file_name under crates/*/src/, each in the layout; 201 compile-time read(s) under crates/*/src/: 150 of files in the repository's own places, the others of 51 third-party file(s), each with its notices
[gate] Third-party licenses: third-party/ lists the 263 external package(s) that a build of [hbs_cli, hbs_cmd_calc, hbs_control_mcp, hbs_driver_std, hbs_knowledge_mcp, hbs_simhost, hbstudio] links (Cargo.lock; x86_64-pc-windows-msvc, normal dependencies, the features of that build): 249 from crates.io, 14 from https://github.com/zed-industries/zed at e8bc16acee5ae1937600d571d441c4b5d7b0d288; 161 license text(s), each the bytes of a file of a package source, 162 file(s) compared; 14 package(s) without a license file carry the texts the policy declares
[gate] Compile-time reads: 1918 include_str!/include_bytes! call(s) in 47 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 4016 files (4000 text, 16 binary and not read, 0 unreadable); 14 banned terms; 215 wire field names and 295 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 25 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 962 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 54 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2453 file(s) from 73 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 470 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

이 꾸러미는 문서만 고쳤다. 그래서 병합 직후 계약 문서가 앞서고 코드가 뒤따르는 곳이 있다. `ux.md` 13.4절의 꾸러미가 닫는다.

| 계약(이 꾸러미 뒤) | 지금 코드(main `c95f9812`) | 닫는 꾸러미 |
|---|---|---|
| `LocalizedText::raw`만 한 글 문 | `raw` 없음. `LocalizedText::same` 13곳, `LocalizedText::from` 4곳, `translation: None` 17곳(`crates/*/src`). 크레이트: `hbs_bench`, `hbs_catalog`, `hbs_cli`, `hbs_files`, `hbs_link`, `hbs_plan`, `hbs_runs`, `hbs_simhost`, `hbs_view_run`, `hbs_workspace` | 물결 1의 두 언어 꾸러미. `hbs_link`는 3단계 엔진 꾸러미 뒤 |
| 원문 표지 한 꼴 | `엔진 세부 원문` / `Engine detail`, `엔진 원문` / `Engine text`(`hbs_runs/src/lib.rs`), `파서 원문` / `parser message`(`hbs_files/src/codec.rs`), `TOML 해석기 원문`(`hbs_files/src/load.rs`), `운영체제 원문` / `OS message`(`hbs_files/src/input.rs`), `읽기 원문` / `Reader message`(`hbs_workspace/src/run_inputs.rs`), `통신 원문` / `Transport message`(`hbs_assist/src/display.rs`), `신원 원문` / `Raw identity`(`hbs_view_bench/src/evidence.rs`). 결과 행의 엔진 세부와 팩 관리자의 TOML 해석기 글에는 표지가 없다 | 물결 1(화면 쪽, N 쪽) |
| 알림의 글 셋(`옮긴 자리 {새 경로}`, `…글에 없음`, `…열려 있지 않음`) | `{}(으)로 옮김`(`hbstudio/src/text.rs`), `…없습니다`, `…않습니다`(`hbs_view_source/src/notice.rs`) | 물결 1(화면 쪽) |
| 보기 `Source text`, `View: Source text` | `Source`, `View: Source`(`hbstudio/src/assembly_menu.rs`, `assembly_register.rs`, `commands_part3.rs`) | 물결 1(화면 쪽) |
| 키 편집기의 열 `Origin` | `Source`(`hbs_view_settings/src/view/keyboard.rs`) | 물결 1(화면 쪽) |
| 답 단추 `아니요` | `아니오`(`hbs_runs/src/words.rs`) | 물결 1(화면 쪽) |
| 언어 후보 `English`, `한국어` | 값과 창 언어의 이름(`hbs_view_settings/src/view.rs`) | 물결 1(화면 쪽) |
| 크기 `{n}바이트` / `{n} bytes` | `{n} B`(`hbs_view_results/src/view.rs`, `view/remove.rs`, `hbs_assist/src/peer.rs`, `hbs_workspace/src/form/author.rs`) | 물결 1(화면 쪽) |
| 금지 이형 | 해시(약 20곳), `실행 취소`·`다시 실행`(`hbstudio/src/assembly_menu.rs`, `hbs_ui/src/editor/key_actions.rs`), 좌측·중앙·우측·하단(`hbs_shell/src/state.rs`), `무인 허가`(`hbstudio/src/assembly_menu.rs`, `hbs_cli`), `장비 저장 폴더`(`hbstudio/src/assembly_register.rs`), `파서`, `Endpoint`/접속점(`hbs_view_bench/src/evidence.rs`, `rows.rs`), `File finder`, `place`, `Safe plan`, `machine store` | 물결 1의 두 언어 꾸러미 |
| 고정 어휘를 선언에서 읽기 | 다시 친 짝(리뷰 D 5절의 목록) | 물결 1(화면 쪽) |
| 영어의 수, 한국어의 조사와 문체 | 리뷰 D 5절의 목록(영어 일곱 곳, 합쇼체 약 80곳, `이(가)`·`(으)로`) | 물결 1의 두 언어 꾸러미 |
| 시스템 열기 창마다 창 언어의 짧은 글 | `prompt: None` 세 곳(`hbstudio/src/assembly_commands.rs`, `assembly_run.rs`, `hbs_view_packs/src/manager.rs`), 환영의 긴 글 | 물결 1(화면 쪽) |
| 처음 화면은 왼쪽만 | 왼쪽·오른쪽·아래가 열림 | 물결 1(UXR-VIS가 하는 중) |
| 알림 목록 | 없음 | 물결 1 |
| 팔레트의 두 언어 찾기 | 창 언어의 제목만 | 물결 2 |
| 작업 표시줄 깜박임 | 없음 | 물결 3 |
| 엔진 쪽 산문의 짝 | 영어 한 벌 | 3단계 엔진 꾸러미 뒤의 언어 꾸러미 |

그 밖에 남은 것.

- **판정 91.4.** 원문을 찾았고 ADR 0070이 그 글을 인용한다(ACC-7.5의 글에만 기대지 않았다).
- **`ux.md` 3절의 벤치 요청 행.** 근거 칸의 안내문 `안전 상태로 요청을 보냈습니다. 엔진 응답을 기다립니다.`를 코드에서 찾지 못했다(`crates/*/src`에 그 글이 없다). 낱말 표는 바꾸지 않기로 해서 그대로 뒀다. 그 칸이 낡았는지는 확인하지 못했다.
- **ACC-7.5의 상태.** "자동 시험으로 확인"을 그대로 뒀다. 리뷰가 찾은 빠진 곳은 새 항목 ACC-7.23~ACC-7.28에 실었다. ACC-7.5를 다시 열지는 주도 세션의 판단이다.
- **Windows와 VS Code 한국어판의 낱말**(`아니요`, `실행 취소`)은 쓴 쪽의 지식이고 원문을 확인하지 않았다. 용어집 7.2절에 그렇게 적었다.

## 의존성과 lock 변경

없음.

## 문서에 고칠 것

범위 밖 문서다. 이 꾸러미가 바꾼 사실이 닿는 줄을 적는다. 글자 그대로의 글은 코드와 시험에 묶여 있어 대부분 물결 1의 언어 꾸러미가 코드와 함께 고쳐야 한다.

| 파일 | 절 | 새 사실 |
|---|---|---|
| `docs/interfaces/hbs_view_source.md` | 4절 | 알림 둘의 한국어가 `가려는 자리가 글에 없음`, `문서가 열려 있지 않음`(코드 `NOTICE_TARGET_GONE`, `ERROR_UNKNOWN_DOCUMENT`와 fixture도 함께) |
| `docs/interfaces/hbstudio.md` | 49.14(문구 표), 49.31(보기 명령) | `{새 경로}(으)로 옮김` → `옮긴 자리 {새 경로}`. 시스템의 글에 원문 표지. 보기의 영어 `Source text`, `View: Source text`. 메뉴의 `Find file`, `되돌리기`·`다시 하기`, `무인 실행 허가`. 알림 목록이 생기면 49.8 |
| `docs/interfaces/hbs_shell.md` | 「처음 켤 때와 복원(J26)」, 46.8, 48절 | 저장한 배치가 없으면 왼쪽만 열림. 영역 이름 `왼쪽`·`가운데`·`오른쪽`·`아래`. 한 줄 글 `OneLine::new`가 한 글 문이라는 것과 그 원문 전용의 뜻. 팔레트의 두 언어 찾기(물결 2). 닫기 확인의 덧붙임 문체 |
| `docs/interfaces/hbs_view_settings.md` | 49.4, 49.5, 「꾸러미 KEY-G2」 | 언어 후보의 이름 `English`, `한국어`. 키 편집기의 열 `Origin`. 모양 항목의 설명, 배너, 키 편집기 글의 문체 |
| `docs/interfaces/hbs_view_run.md`, `hbs_runs.md` | 사람의 줄, 끝난 까닭의 글 | 답 단추 `아니요`. `엔진 세부 원문`·`엔진 원문` → `엔진 원문` / `Engine raw text` |
| `docs/interfaces/hbs_view_results.md` | 기록 지우기, 결과 행 | 크기의 꼴(`{n} B` → `{n}바이트` / `{n} bytes`). 결과 행의 엔진 세부에 원문 표지. `Pack place` → `Pack location` |
| `docs/interfaces/hbs_files.md`, `hbs_cli.md` | 읽기 오류의 글, 팩 명령, 「꾸러미 PKX」 | `파서 원문` / `parser message` → `해석기 원문` / `Parser raw text`. `운영체제 원문` / `OS message` → `OS raw text`. 팩 설치와 팩 명령의 거부가 짝. `해시` → `다이제스트`. `Safe plan` → `Safety plan`. `hbs pack test --lang ko`의 `passed` |
| `docs/interfaces/hbs_view_packs.md` | 상세, 문제 줄 | `해시 범위` → `다이제스트 범위`. TOML 해석기 글의 표지. 전환 뒤 남는 메시지(리뷰 I9) |
| `docs/interfaces/hbs_view_bench.md` | 근거 행 | 접속점의 영어 `Connection point`. `신원 원문` / `Raw identity`의 표지 꼴. `무인 실행 허가` |
| `docs/interfaces/hbs_assist.md`, `hbs_view_conversation.md` | 통신 오류의 글 | `통신 원문` / `Transport message`의 표지 꼴 |
| `docs/interfaces/hbs_bench.md`, `hbs_machine_store.md` | 기술 파일과 템플릿의 진단, 저장소 오류 | 진단과 오류의 글이 짝(리뷰 I1, I3) |
| `docs/interfaces/hbs_catalog.md` | 키워드 도움말 | `ask`의 도움말 "아니오이면" → "아니요이면" |
| `docs/interfaces/hbs_ui.md` | 46.3, 편집기의 거절 글 | 키트의 합쇼체 글, 콤보 상자의 한 글 오류(리뷰 I7) |
| `docs/spec/functional-spec.md` | FS-UI-8, FS-UI-4, 배치의 절 | 언어 규칙(UI-21, 원문 표지, 이름 붙은 한계의 새 글). 리뷰 D가 적은 FS-UI-8의 낡은 문장(팩 관리자의 허용 기록 문제 줄). 처음 화면. OS 알림 |
| `docs/spec/zed-reference.md` | 설정 표의 알림·소리 행, 에이전트 패널 대조 표의 알림 행 | OS 알림은 작업 표시줄 깜박임이다(ADR 0070). "Zed와 같은 동작"이 아니다 |
| `docs/manual/README.md` | 처음 화면(「저장한 배치가 없으면 …」), 메뉴와 팔레트의 이름, 답 단추, 글의 표 | 저장한 배치가 없으면 왼쪽만 열림. 바뀌는 글(구현 꾸러미가 코드와 함께) |
| `docs/architecture/quality-rules.md` | ER-2 곁 | 언어 규칙의 규칙 ID가 없다(원문 표지, 한 글 문). 둘지는 주도 세션 |
| `docs/process/handover.md` | 열린 일 | ACC-7.5의 한계가 ADR 0070으로 바뀜. UXR의 뒤 꾸러미 |
| `docs/design/10-ui.md` | 실행·디버그 행의 키, 팩 허용 대화상자 행 | F5의 뜻(물결 2의 계약 꾸러미). "해시"(설명 문장) |

## 리드에게 요청

1. **「전송」이 어느 크레이트인가.** 지시서의 "전송·rpc·링크"에서 전송이 `hbs_wire`인지 `hbs_transport`인지 정하지 못해, 계약 문서에는 크레이트 이름을 `hbs_engine`만 적고 나머지는 "전송·rpc·링크의 크레이트"로 적었다. 한계의 범위를 크레이트 이름으로 못 박아 달라.
2. **제품 드라이버와 어댑터의 산문.** 규칙은 짝을 요구하는데 지시서의 뒤 꾸러미 두 묶음 어디에도 `hbs_driver_*`, `hbs_adapter`가 없다. ADR 0070 결과에 "정하지 않았다"로 적었다.
3. **답 3의 "사람의 답을 기다림".** 지시서가 든 둘(실행의 `ask`·`operator`, 조작 카드의 `허용 기다림`)만 적었다. AI 조작의 `무장 확인 기다림`·`벤치 실행 확인 기다림`·`실행 전 확인 기다림`·`마법사 기다림`, 에이전트의 권한 카드도 사람을 기다린다. 물결 3의 계약 전에 정해 달라.
4. **원문 표지를 고정 어휘 표에 넣을지.** 표지는 13.1절에만 있고 3절의 표와 `StatusWord`에는 없다(표와 선언은 시험이 대조해서 문서만으로는 못 넣는다). 넣는다면 물결 1의 화면 쪽 꾸러미가 표와 선언을 함께 고쳐야 한다.
5. **영어 낱말의 확인.** 이 꾸러미가 정한 화면의 영어다: `Raw text`(표지), `Source text`(문서의 원문과 보기), `Origin`(키 편집기의 열), `Find file`, `Safety plan`, `Connection point`. 소유자가 보는 글이라 주도 세션의 수락이 필요하다.
6. **지시서에 없던 읽기 둘.** 원문의 갈래에 더한 "AI 에이전트가 보낸 글"(설계 결정 7)과 "표지는 산문에만"(설계 결정 6)을 받아들일지 정해 달라.
7. **[미정] 둘.** 물음과 요청의 문체(`…저장할까요?`, `키를 누르세요`), 줄 번호의 꼴(`{n}줄` 대 `줄 {n}`). 물결 1의 화면 쪽 언어 꾸러미를 자르기 전에 필요하다.
8. **알림 목록과 [요구] 문장.** 목록을 메시지 항목의 누르기로 열게 되면 1절의 [요구] "누르면 … 다음 알림이 보인다"가 바뀐다. 그 꾸러미가 함께 고친다고 [출발점]에 적어 두었다. 그 권한을 주는지 확인해 달라.
9. **gate 정책.** 한 글 문을 금지 API로 막는 것(`tools/policy`)은 이 꾸러미의 범위 밖이다. ACC-7.24는 시험으로 세는 것까지만 적었다.
10. **`ux.md` 1절의 바로잡은 줄**(설계 결정 14)과 **3절 벤치 요청 행의 안내문**(남은 것)을 봐 달라.

REPORT UXR-C1 e6150315ab82424a6d1f41a6cfaca6a1299603ca gate=PASS
