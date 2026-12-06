# UXR-L3 언어의 남은 것: 원문 지적의 타입, 운영체제 표지, hbs_assist, 기준 파일의 조사, 낱말 (Opus, g1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`와 `D:\hbstudio-wt\coord\packages\UXR-W\judgment.md`(UXR-L1·UXR-L2 판정)를 끝까지 읽는다.
- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/UXR-L3`, base는 범위 파일의 `base`.
- **종류.** 기준 파일을 다시 쓰는 계약 변경을 포함한다(`docs/process/lead.md` 4절). 범위 파일이 정확히 적은 보호 경로만 고친다.
- **같은 때.** UXR-C2(n2)가 `docs/spec/ux.md`, 용어집, 요구 문서, 설계 10장, `hbs_keymap.md`를 고친다. 그 문서들은 이 꾸러미의 범위가 아니다. 바꿀 글이 그 문서에 있으면 「문서에 고칠 것」에 적는다.

## 문제

UXR-L1과 UXR-L2가 남긴 것이다(조율 가지의 `packages/UXR-L1/report.md`, `packages/UXR-L2/report.md`의 「계약과 다른 점, 남은 것」과 「리드에게 요청」, 판정 파일).

1. **원문 지적이 타입으로 드러나지 않는다.** `Diagnostic`의 원문은 아직 `translation: None` 꼴이다. `hbs_plan`, `hbs_catalog`, `hbs_bench`, `hbs_script`의 제품 코드와 fixture가 `message:`, `translation:` 필드를 직접 쓴다(L2 요청 1, ADR 0070 B.3, `hbs_schema.md` 9.2절의 「모양의 결정」).
2. **운영체제 표지가 빠진 자리.** `hbs_workspace::document_words::io_text_in`과 그 무리(`hbs_view_explorer` `strings.rs`, `hbstudio` `assembly_operate_paths.rs`)의 시스템의 글에 원문 표지가 없다(L2 요청 2). `ux.md` 1절 표와 `hbstudio.md` 49.14에 걸친다.
3. **`hbs_assist`.** `통신 원문`/`Transport message`(옛 표지), `{n} B` 셋(→ `hbs_schema::byte_size`), `review_state.rs`의 `Impact.subject` `.into()`. 그 뒤 언어 시험 손 목록의 면제 줄을 지운다(L2 요청 4).
4. **기준 파일의 조사.** `fixtures/s2/errors/boot.messages`의 값 뒤 받침 조사 다섯(`hbs_script` `kind.rs`, `hbs_plan` `message.rs`), 그 근거인 설계 6.9절, `hbs_knowledge_mcp` 시험이 견주는 `hbs_plan` `head.rs`의 글(L1 요청 3). L1 시험의 `PINNED`에 묶여 있다.
5. **범위 밖이었던 크레이트의 남은 것.** `hbs_machine_store`의 `unknown pack place`, `hbs_plan`의 `자리표시자`, 드라이버·simhost·transport·calc·record·plan의 글자로 친 표지(L2 「남은 것」 5). 이름 붙은 한계의 크레이트(`hbs_engine`, `hbs_wire`, `hbs_rpc`, `hbs_link`, `hbs_adapter`, `hbs_record`, `hbs_run_store`)는 그대로 둔다. `hbs_record`의 글자로 친 표지는 기록 바이트에 닿으면 그대로 두고 까닭을 적는다.
6. **낱말.** 환영의 `다음 걸음`/`NEXT STEPS` → `다음 단계`/`Next steps`(판정 L2의 3). `고름`/`선택됨`: 한 꼴을 정해 화면의 글을 맞춘다(용어집의 행은 「문서에 고칠 것」).
7. **한 글 문의 API 규칙.** 위가 끝난 뒤 한 글 문을 쓰는 제품 코드가 `hbs_link`뿐이면, gate 정책(`tools/policy`)의 API 규칙으로 그 문을 막고 `hbs_link`만 이름 붙은 한계로 허락한다(판정 L1의 7, L2의 6).

## 목표

1~7을 고친다. 원문 지적의 모양은 네가 정하고 `hbs_schema.md` 2·9.2절에 적는다. 규칙은 ADR 0070과 `ux.md` 13절이다.

## 필독

- main의 `docs/adr/0070-*.md`, `docs/spec/ux.md` 1·3·13절, `docs/spec/glossary.md` 7장, `docs/interfaces/hbs_schema.md`의 「UXR-C1」·「UXR-L1」·「UXR-L2」, `docs/design/06-script-format.md` 6.9절
- 조율 가지의 `packages/UXR-L1/report.md`, `packages/UXR-L2/report.md`
- `crates/hbs_cli/tests/language_sources/`(언어 원본 시험과 손 목록), `crates/hbstudio/tests/lang/`
- `tools/README.md`의 API 규칙과 범위 파일, `tools/policy/layers.json`의 api 규칙

## 수용 기준

1. 원문 지적이 타입으로 드러나고, 제품이 지은 지적이 원문 꼴로 지어지면 컴파일이나 시험이 실패한다.
2. 목표 2~6의 자리마다 그것을 보는 시험이 있다(언어 원본 시험의 손 목록에서 면제 줄이 빠지고, 되살리면 실패한다).
3. `boot.messages`가 새 글로 다시 쓰였고 판 필드가 있으면 올렸다. 설계 6.9절이 같은 글이다.
4. 목표 7: 한 글 문을 `hbs_link` 밖에서 쓰면 gate의 `layers` 단계(api 규칙)가 실패한다. 변이로 확인하고 자체 시험(`tools\test-gate.ps1`)에 사례가 있다.
5. 핵심 gate PASS, `tools\test-gate.ps1` PASS.

## 추측 금지

- 밖의 글인지 제품이 지은 글인지 가리지 못하는 자리는 보고에 적는다.

## 보고

`common.md`의 「보고」대로다(쓰는 곳 `D:\hbstudio-wt\g1\target\uxr\report.md`. 쓰지 못하면 마지막 메시지에 본문을 낸다). 마지막 줄은 `REPORT UXR-L3 <커밋> gate=PASS|FAIL`.

## 덧붙임 (UXR-L2F에서)

- `hbs_assist/src/display.rs`의 `Caption::new("Transport message", "통신 원문")`과 그 시험(목표 3에 든다).
- `hbs_driver_std` `load.rs`의 `syntax()`가 표지 `Parser raw text`/`해석기 원문`을 템플릿에 글자로 친다: 선언(`RawSource::Parser`)에서 읽고, `hbs_cli` 언어 원본 시험의 `reads_markers`에 이 크레이트를 넣는다. 범위 파일에 `crates/hbs_driver_std/**`가 있다.

