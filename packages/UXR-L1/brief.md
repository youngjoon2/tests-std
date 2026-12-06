# UXR-L1 화면 밖 N 크레이트의 글을 두 언어로 (Opus, g2)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`와 `D:\hbstudio-wt\coord\packages\UXR-W\judgment.md`(UXR-C1 판정)를 끝까지 읽는다.
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/UXR-L1`, base main `d5500822c351abf0dd7a5a67cd6fed6061b1c156`(계약 UXR-C1이 든 판). G 차선인 까닭: 바꾼 글이 화면 크레이트의 시험에 닿는지 그 시험까지 돌려 보기 위해서다. 고치는 것은 범위 파일의 N 크레이트뿐이다.
- **같은 물결.** UXR-VIS(g1)가 화면 크레이트를 고치고 있다. 범위는 겹치지 않는다.

## 문제

계약 UXR-C1(ADR 0070, `docs/spec/ux.md` 13절, 용어집 7장, `docs/interfaces/hbs_schema.md`의 「UXR-C1」)이 정했다: 제품 코드가 지은 사람용 글은 영어·한국어 짝이고, 밖에서 온 글만 원문 표지와 함께 그대로 보인다. 한 글 문은 원문 전용 `LocalizedText::raw` 하나다.

화면 밖 N 크레이트가 이 규칙을 아직 따르지 않는다(리뷰 `packages/UXR/D-language.md` 3·5절).

- I1: 드라이버 기술 파일과 템플릿의 진단(`hbs_bench` 기술 파일·템플릿 모듈, `hbs_files` 드라이버 기술 파일, 약 120개)이 `translation: None`인 영어 한 벌이다.
- I2: 팩 설치와 팩 명령의 거부(`hbs_cli` packs, `hbs_files` executable_pack)가 `LocalizedText::same`과 `From<String>`으로 영어 한 벌이다.
- I3: PC 저장소(`hbs_machine_store`)의 오류 글이 영어 한 벌이다.
- I6: 이미지와 디버거 배치의 글(`hbs_files` image, debugger_layout)이 한국어 문장 속 영어 절이다.
- I11: `hbs pack test --lang ko`의 `passed`.
- 제품 드라이버(`hbs_driver_std` 약 240개, `hbs_driver_gdb`, `hbs_driver_t32`), `hbs_simhost`, `hbs_cmd_calc`의 사람용 산문이 영어 한 벌이다(판정의 2).
- N 크레이트의 남은 한 글 문: `hbs_catalog`, `hbs_plan`, `hbs_cli`의 `same`·`from`·`translation: None` 자리(UXR-C1 보고의 표).
- 원문 표지가 여러 꼴이다(`파서 원문` / `parser message`, `TOML 해석기 원문`, `운영체제 원문` / `OS message` 등). 계약은 한 꼴 `원문` / `raw text`다.
- N 크레이트의 글에 금지 이형(용어집 7.2·7.3절), 영어 `1 <복수형>`, 한국어 합쇼체와 `이(가)`·`(으)로`가 있으면 그것도 규칙 밖이다.

## 목표

1. 범위의 N 크레이트가 지은 사람용 글은 모두 철자(있으면)와 영어·한국어 짝이다. 명령줄 `hbs --lang ko`의 출력도 같다.
2. 범위의 크레이트에서 한 글 문(`same`, `From<String>`, `From<&str>`, 진단의 `translation: None`)을 쓰는 자리가 0이다. 원문 전용 문이 아직 없으면 계약대로 만든다. 그 문은 밖에서 온 글(OS, 장비, 사용자·팩, 제3자 해석기, AI 에이전트)과 이름 붙은 한계의 글만 받는다.
3. 한 글 문 자체는 다른 크레이트(화면 쪽, 이름 붙은 한계의 크레이트)가 아직 쓰므로 남는다. 계약이 정한 대로 마지막 자리가 없어질 때 없앤다. 진단의 새 모양을 정하면 `hbs_schema.md` 2절과 9.2절에 적는다. 화면 쪽 자리가 새 모양을 따라야 하면 바꾸지 말고 「리드에게 요청」에 적는다.
4. 범위의 원문 표지는 한 꼴이다.
5. 범위의 글이 용어집 7장의 금지 이형, `ux.md` 13.3절의 문법·문체(해요체는 물음과 요청에만, 판정의 7)를 따른다.

## 필독

- main의 `docs/adr/0070-ui-review-owner-answers-and-language-rule.md`, `docs/spec/ux.md` 3절과 13절, `docs/spec/glossary.md` 7장, `docs/interfaces/hbs_schema.md`의 「화면과 명령줄의 언어」와 「UXR-C1」, `docs/spec/requirements.md`의 UI-21, ACC-7.23~ACC-7.28
- 조율 가지의 `packages/UXR/D-language.md` 전부, `packages/UXR-C1/report.md`의 「계약과 다른 점, 남은 것」과 「문서에 고칠 것」
- 범위 크레이트의 계약 문서(`docs/interfaces/<크레이트>.md`)

## 범위 밖

- 이름 붙은 한계의 크레이트: `hbs_engine`, `hbs_wire`, `hbs_rpc`, `hbs_link`, `hbs_adapter`, `hbs_record`, `hbs_run_store`(판정의 1). 3단계 꾸러미와 겹친다. 그 크레이트의 글이 범위 크레이트의 시험에 나오면 그대로 둔다.
- 모델과 화면 크레이트(`hbs_runs`, `hbs_workspace`, `hbs_station`, `hbs_assist`, `hbs_ui`, `hbs_shell`, `hbs_view_*`, `hbstudio`): 다음 화면 쪽 언어 꾸러미다. 그 시험이 범위 크레이트의 글을 글자 그대로 견주어 실패하면, 그 시험을 고치지 말고 실패하는 시험과 새 글을 「리드에게 요청」에 적는다. 주도 세션이 정한다. 
- 고정 어휘 표(`ux.md` 3절, `StatusWord`)의 변경, 원문 표지를 고정 어휘에 넣는 일(판정의 4): 화면 쪽 언어 꾸러미다.
- 설명서, 기능 사양서, 코드 지도: 「문서에 고칠 것」에 적는다.

## 수용 기준

1. ACC-7.23의 N 쪽: `hbs --lang ko`의 명령마다 거부 경로 하나씩의 출력에 제품이 지은 영어 문장이 없음을 보는 시험이 있다. 범위 크레이트가 짓는 진단과 오류(기술 파일·템플릿 진단, 팩 설치·명령 거부, PC 저장소 오류, 이미지·디버거 배치 글, 드라이버의 사람용 글)의 한국어에 그 영어가 없음을 보는 시험이 있다. 밖에서 온 글은 원문 표지와 함께 그대로임을 보는 시험이 있다.
2. ACC-7.24의 N 쪽: 제품 코드에서 한 글 문을 쓰는 자리를 세는 시험이 있고, 그 수가 손으로 적은 목록(크레이트와 자리)과 같다. 범위 크레이트의 자리는 0이다. 자리를 하나 되살리면 그 시험이 실패한다(변이로 확인한다).
3. ACC-7.26·7.27의 N 쪽: 범위 크레이트의 글에 금지 이형, `1 <복수형>`, 합쇼체, 값 바로 뒤의 받침 조사와 `이(가)`·`(으)로`가 없음을 보는 시험이 있다. 각 시험이 잡을 변이 하나를 보고에 이름 붙인다.
4. 바꾼 글마다 지금의 시험이 새 글로 통과한다. 화면 크레이트의 시험이 실패하면 범위 밖 규칙대로 보고한다.
5. 핵심 gate PASS. 범위 파일의 `crate` 줄이 화면 쪽의 하류 시험도 돌린다.

## 추측 금지

- 영어 글의 뜻이 코드만으로 분명하지 않으면 지어 옮기지 않는다. 그 글과 자리를 보고에 적고, 한국어는 영어 글이 말하는 것만 옮긴다.
- 밖에서 온 글인지 제품이 지은 글인지 가리지 못하는 자리는 보고에 적는다.

## 보고

`common.md`의 「보고」대로다(쓰는 곳 `D:\hbstudio-wt\g2\target\uxr\report.md`). 마지막 줄은 `REPORT UXR-L1 <커밋> gate=PASS|FAIL`.
