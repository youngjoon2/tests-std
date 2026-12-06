# UXR-L2 화면 쪽 글: 남은 한 글 문, 원문 표지, 전환 뒤 남는 글, 고정 어휘, 용어, 문법, 화면 전수 시험 (Opus, g1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`와 `D:\hbstudio-wt\coord\packages\UXR-W\judgment.md`를 끝까지 읽는다. 이 꾸러미는 `common.md`의 「GUI 실물 확인」을 허락받았다(이 PC에서 장면 도구가 1400×860 창을 얻지 못하면 그 사실을 적고 창 없는 시험으로 닫는다).
- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/UXR-L2`, base는 범위 파일의 `base`(UXR-L1까지 든 main).
- **앞 꾸러미.** UXR-L1이 화면 밖 N 크레이트를 짝으로 바꾸고 `LocalizedText::raw`, `Diagnostic::paired`, `Diagnostic::raw`를 더했다. 보고는 조율 가지의 `packages/UXR-L1/report.md`다. UXR-VIS와 UXR-FLOW가 화면을 바꿨다(`packages/UXR-VIS/report.md`, `packages/UXR-FLOW/report.md`).

## 문제

계약 UXR-C1(ADR 0070, `docs/spec/ux.md` 3·13절, 용어집 7장, `hbs_schema.md`의 「UXR-C1」)이 정한 규칙을 화면 쪽(모델과 뷰, 조립)이 아직 다 따르지 않는다. 원천은 리뷰 `packages/UXR/D-language.md`, `packages/UXR-C1/report.md`의 「계약과 다른 점, 남은 것」 표, L1 보고의 「리드에게 요청」 1·4·5, FLOW 보고의 「리드에게 요청」 4, 판정 파일의 UXR-C1 요청 4·7·10이다.

- **한 글 문(Q1, ACC-7.24).** L1의 시험 `hbs_cli` `tests/language_sources/`의 손 목록 `DOORS`에 남은 화면 쪽 자리: `hbs_runs` `load.rs`, `reviewed_input.rs`, `hbs_view_run` `panel.rs`, `person.rs`, `hbs_workspace` `example.rs`, `new_project.rs`, 그리고 `hbs_workspace` `example.rs`의 암묵 `?`. 원문 지적이 아직 `translation: None` 꼴이다(L1 요청 1). `hbs_workspace` `run_inputs.rs`의 `ImportTarget::Unreadable` 세부(L1 요청 5).
- **원문 표지.** 옛 꼴 `OS message`(`hbs_files` `input.rs`), `Engine detail`/`엔진 세부 원문`(`hbs_engine_client` `types.rs`), `읽기 원문`/`Reader message`, `신원 원문`/`Raw identity` 등이 남았다. 결과 행의 엔진 세부(I4)와 팩 관리자의 TOML 해석기 글(I10)에는 표지가 없다. 판정 4: 표지를 고정 어휘에 넣는다.
- **화면 밖에서 오는 한 글(I7, I8).** 콤보 상자의 오류, 키 등록 실패 글, 모니터의 `{:?}`(`Multiline`).
- **전환 뒤 남는 글(Q2, I9).** 팩 관리자의 일회성 메시지, FLOW의 무장 유휴 한계 알림이 사건 때의 언어로 남는다. 다른 패널의 같은 무리도 찾는다.
- **고정 어휘 다시 치기(Q3).** 리뷰 D 5절의 목록(`Product place`/`Not enabled`, `Starting session`, `Not set`, `Pack place`, `Safety plan not stored` 대 `Safe plan` 등).
- **용어(Q4).** 용어집 7.2·7.3절의 금지 이형이 화면 쪽에 남았다(UXR-C1 보고 표: 해시, 실행 취소·다시 실행 대 되돌리기·다시 하기, 좌측·중앙·우측·하단, 무인 허가, 장비 저장 폴더, `Endpoint`, `File finder`, 보기 `Source`, 키 편집기의 `Source` 열, 답 단추 `아니오`).
- **문법·문체(Q5).** 영어 `1 <복수형>`(리뷰 D 5절의 일곱 곳), 값 뒤 조사와 `이(가)`·`(으)로`, 합쇼체(FLOW가 짚은 환영 쪽 문장 포함), 판정 7의 해요체(물음과 요청), 줄 번호 `{n}줄`.
- **꼴(G4~G6, G8).** 시스템 열기 창의 `prompt: None` 셋과 환영의 긴 글(ADR 0070 B.5: 창 언어의 짧은 확인 단추 글), 언어 후보 `English`/`한국어`, 크기 `{n}바이트`/`{n} bytes`, 사람 글의 `Debug` 꼴.
- **새 글.** UXR-FLOW가 지은 글(FLOW 보고 요청 4)과 UXR-VIS의 「폴더 열기…」를 규칙에 맞춰 본다.
- **문서의 고정 글.** `ux.md` 1절 "알림의 글"의 바뀐 셋, 보기 이름 `Source text`, 키 편집기 열 `Origin`, 답 단추 `아니요`는 계약이 먼저 바뀌었다. 코드가 따라가야 한다.

## 목표

1. 화면 쪽 제품 코드의 한 글 문 자리가 0이다. 남는 것은 이름 붙은 한계의 크레이트(`hbs_link` 등, 판정 1)뿐이다. 원문 지적은 타입으로 원문임이 드러난다(모양은 네가 정하고 `hbs_schema.md` 2·9.2절에 적는다). L1의 `DOORS` 목록을 새 수로 고친다.
2. 원문 표지가 화면과 명령줄 어디서나 한 꼴이고, 고정 어휘(`ux.md` 3절의 표와 `hbs_schema::language`의 선언)에 들어 있다. 결과 행의 엔진 세부와 TOML 해석기 글에도 붙는다. L1 시험의 `BANNED_PINNED`에서 옛 표지 줄을 지운다.
3. 언어를 바꾸면 메시지가 떠 있는 패널마다 앞 언어의 글이 남지 않는다. 사건 때 지은 글은 값으로 들고 그릴 때 짓거나 전환 때 다시 짓는다.
4. 고정 어휘의 상태는 선언에서 읽는다. 금지 이형, 영어 `1 <복수형>`, 값 뒤 받침 조사와 `이(가)`·`(으)로`, 합쇼체가 화면 쪽 글에 없다. 물음과 요청은 해요체, 줄 번호는 `{n}줄`이다.
5. ADR 0070 B.5의 꼴: 시스템 열기 창마다 창 언어의 짧은 글, 언어 후보의 자기 이름, 크기의 꼴, `Debug` 꼴 없음.
6. 계약 문서가 코드와 같다: `ux.md`의 글자 그대로의 글(바뀐 것과 판정 7·10의 줄, 3절 벤치 요청 행의 안내문은 코드와 대조해 고치거나 낡았다고 보고), 크레이트 계약 문서, 용어집(L1 요청 6의 낱말 `체크섬`, `타깃 배치`, `준비 폴더`, `허용 키`, `통전 의도`, `자리표시`를 용어집에 두거나 금지 이형으로 정한다).

## 필독

- main의 `docs/adr/0070-*.md`, `docs/spec/ux.md` 1·3·10·11·13절, `docs/spec/glossary.md` 7장, `docs/interfaces/hbs_schema.md`의 「UXR-C1」·「UXR-L1」, `docs/spec/requirements.md`의 ACC-7.24~ACC-7.28
- 조율 가지의 `packages/UXR/D-language.md`, `packages/UXR-C1/report.md`, `packages/UXR-L1/report.md`, `packages/UXR-FLOW/report.md`
- 있는 언어 시험: `crates/hbstudio/tests/surface/one_language.rs`, `crates/hbstudio/tests/lang/`, `crates/hbs_schema/tests/language/`, `crates/hbs_cli/tests/language_sources/`

## 범위 밖

- `hbs_assist`: 같은 때 도는 LOAD-11의 범위다. `review_state.rs`의 `Impact.subject` `.into()`(L1 요청 5)는 이번에 하지 않는다. L1 시험의 `DOORS`에 그 자리가 없으면 그대로 둔다.

- 이름 붙은 한계의 크레이트(`hbs_engine`, `hbs_wire`, `hbs_rpc`, `hbs_link`, `hbs_adapter`, `hbs_record`, `hbs_run_store`)와 전송이 두 언어를 나르는 일(판정의 L1 요청 2).
- 기준 파일 `fixtures/s2/errors/boot.messages`, 설계 6.9절, `hbs_knowledge_mcp` 시험의 글(물결 2의 UXR-C2).
- 팔레트의 두 언어 찾기(물결 2).
- 설명서, 기능 사양서, 코드 지도: 「문서에 고칠 것」에 적는다.

## 수용 기준

1. ACC-7.24: L1의 한 글 문 세기 시험이 화면 쪽 자리 0으로 통과하고, 화면 쪽에 자리 하나를 되살리면 실패한다(변이로 확인).
2. ACC-7.25: 화면 전수 시험이 있다. 장면마다 모든 패널과 대화상자를 두 언어로 그려 읽고, 한국어 창에는 허용 목록(키워드, 형식과 고유 이름, 철자, 키 이름, 원문 표지가 붙은 글, fixture의 데이터) 밖의 영어 낱말이 둘 이상 이어지지 않고, 영어 창에는 같은 허용 목록 밖의 한글이 없다. 허용 목록은 시험 안에 이유와 함께 있다. 메시지가 떠 있는 패널(팩 관리자, 알림, 유휴 한계 알림 포함)에서 언어를 바꾸면 앞 언어의 글이 남지 않는 시험이 있다. 어떤 장면과 대화상자를 돌았는지 보고에 목록으로 적는다.
3. ACC-7.26: 선언 밖의 제품 코드에 고정 어휘와 한쪽이 같고 다른 쪽이 선언과 다른 짝이 없음을 보는 시험, 금지 이형이 제품의 글에 없음을 보는 시험이 있다(화면 쪽까지 포함).
4. ACC-7.27: 화면 쪽 글의 틀에 1을 넣어 `1 <복수형>`이 없음, 한국어 틀의 값 바로 뒤 받침 조사·두 꼴 조사·합쇼체가 없음을 보는 시험이 있다.
5. ACC-7.28의 앞 셋(언어 후보의 이름, 크기의 꼴, 열기 창의 글)을 보는 시험이 있다.
6. 원문 표지가 고정 어휘 표와 선언에 있고, `hbs_schema`의 표 대조 시험이 통과한다. 결과 행의 엔진 세부와 TOML 해석기 글에 표지가 붙는 시험이 있다.
7. 새 시험마다 잡을 변이 하나를 보고에 이름 붙인다.
8. 핵심 gate PASS.

## 추측 금지

- 영어 글의 뜻이 코드만으로 분명하지 않으면 말 그대로 옮기고 보고에 적는다.
- 밖에서 온 글인지 제품이 지은 글인지 가리지 못하는 자리는 보고에 적는다.

## 너무 클 때

맥락이 모자라면 목표 1·2·3과 수용 기준 1·2를 먼저 끝내고, 하던 것을 커밋하고, `status: blocked`에 남은 목표 번호를 적어 끝낸다.

## 보고

`common.md`의 「보고」대로다(쓰는 곳 `D:\hbstudio-wt\g1\target\uxr\report.md`. 쓰지 못하면 마지막 메시지에 본문을 낸다). 마지막 줄은 `REPORT UXR-L2 <커밋> gate=PASS|FAIL`.
