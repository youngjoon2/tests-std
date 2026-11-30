# FU3-DOC 보고
- rev: 21 | package: FU3-DOC | status: done
- branch: pkg/FU3-DOC | commit: b81cb876189ac13bf95d11d4a0e63dac57dfe7fd | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고의 요지다. 원문의 항목별 내용(D1의 원천 보고마다 한 일, D2~D6)은 아래와 같다.

커밋 둘: `cbc5a4e5`(본문), `b81cb876`(설명서 한 줄: `third-party\` 폴더가 없을 때 나오는 build-app 글). base `7edf2ef9`. 코드는 고치지 않았다.

고친 파일 18개는 모두 범위 안이다.
- 뿌리: `README.md`, `README.ko.md`
- 문서: `docs/manual/README.md`, `docs/spec/functional-spec.md`, `docs/architecture/runtime.md`, `docs/architecture/code-map/{README,pure,io,app}.md`
- 계약: `docs/interfaces/{hbs_cli,hbs_files,hbs_station,scenario-csv}.md`
- 보호 경로: `docs/design/README.md`, `docs/process/{handover,setup,workflow,lead}.md`

## 변경 요약

### D1 꾸러미 보고의 문서 몫
- **FU3-TOOL T1~T9.** 고침: runtime 6.3의 `notices\`·차례·어긋남 확인, 설명서 「처음 띄우면」, README 둘, setup 6절, workflow `layers`, handover 3.4, code-map app.md(SVG 48개, `assets/fonts/`). 고치지 않음: T6 dependencies.md(FU3-LIC가 고쳤다), T9 `NOTICE.md`(FU3-KIT가 고쳤다).
- **FU3-UI U1~U6.** 고침: 설명서 문제 패널 행 글 표(`rows.rs` 기준), 팩 관리자의 이유 줄, handover 3.4 세 줄 닫힘(`0a89496`), app.md `uix_scenes` 168장, `hbs_cli.md`의 「뒤에 바뀜」. 사진은 바꾸지 않고 어긋남을 handover 3.4에 열린 줄로 두었다.
- **FU3-PLAN P1~P5.** 고침: 설명서의 창 글(`hbs_plan::words::window`), CSV 「대응 없음」, 영어 표; 기능 사양서 FS-EDT-14·6·8; 코드 지도 pure/app/README; handover 3.4의 J47·J67·review-2 F10 닫힘(`fd9a222`, `06c6379`); `scenario-csv.md` 「뒤에 바뀜」.
- **FU3-ENG.** 수정 회차 판: `hbs_files.md` 1180행, 설명서 「hbs engine」의 예(` · {받은 줄}`). 첫 회차 판(`7c326327`): 설명서의 끝 코드 0/2/4와 「쥔 것」(J73·J75·J76), FS-ENG-13, handover 3.4의 넷 닫힘(`5c76336`)과 보드 ⑦·⑩, `hbs_station.md`, code-map io.md(`said.rs`, `words.rs`, `Fault`, `Ending`, `holds`), runtime 1.3.
- **FU3-KIT K1~K5.** 고침: app.md(`display_words.rs`, `label_text.rs` 1.4 em, `metrics.rs`, `list.rs`, `tree.rs` `TreeRowHeight`, 다이어그램의 낱말, `DEVICE_LINE` 거둠), pure.md `words.rs`, 기능 사양서 FS-EDT-6·FS-AST-3·FS-UI-10, 설명서 4115행(통신 실패의 글. 코드에 없는 옛 글 둘도 `peer.rs`의 글로 바꿈), handover 3.4 닫힘(`06c6379`).
- **FU3-LIC L1~L8.** 고침: runtime 6.3(`third-party\`), 설명서, README 둘, setup 6절, workflow `layers`와 1절(J79), `lead.md` 4절(J79), handover 3.4 닫힘(`7edf2ef`), code-map README(`third-party/`, `tools/third-party.ps1`, 4.10의 절차).
- **BB2-FIX-FN, BB2-FIX-UI.** aic_p의 15 s 대기 둘을 handover 3.4의 「gpui 시험 스케줄러의 멈춤 한도 15 s」에 넣었다. `hbstudio.md`의 `Path::is_file`은 FU3-UI가 고쳤다(보드 ⑧ 닫힘 `0a89496`).

### D2 handover
- 머리를 `7edf2ef`(전체 해시)로, 4.1의 명령을 `7edf2ef9..main`으로.
- 2.1 표: FU-DOC 행, TGL-SOFT, 커밋 메시지 지침(Rev 21), UIX·UIX-B와 소유자 리뷰 회차(`6217106`), MAN-SHOT(`66de98e`), BB2(`9965fd4`, `b93b2d4`), FU3(커밋 여섯).
- 2.2: requirements.md 4장을 다시 세어 90 = 자동 75, 소유자 확인 1, 소유자 확인 필요 9, 실장비 미검증 1, 그 밖 4(앞과 같음). 화면 줄에 장면 창 찍기(ADR 0051 결정 3).
- 3.1: 설명서 사진 다시 찍기를 뺐다. 새 소유자 확인(FU3-UI 셋, FU3-KIT J80의 다섯 곳과 +4 Rows).
- 3.4: 닫힌 줄들, `TAB_UNKNOWN`(지금 67), 새 표 둘(「화면 다듬기와 두 번째 블랙박스 검토 뒤」, 「남은 후속의 정리(FU3)가 남긴 것」의 일곱 줄: J75의 200 ms 시험, J78의 적합성 기한, gpui 15 s 한도, J80의 Timeline 이름 크기와 Table 셀 1 em, 남은 `Debug` 꼴, 사진과 FU3 뒤 화면).

### D3 지도 문서
- runtime, 기능 사양서, 코드 지도 넷의 머리에 `7edf2ef`까지 맞춘 사실.
- app.md의 낡은 이름: `finding_row` → `FindingRow`·`layer_icon`; `LEFT_COLUMN_REM` → `LEFT_COLUMN_WIDTH` 220, Tab 값; `HISTORY_LINE_CHARS`, `DETAIL_MAX`, `DETAIL_LINES_MAX`, `interval_text`, `limit_sample`, `TRACK_REM` 없음; 빠진 파일 여섯.
- 기능 사양서 FS-PCK-5(「실패 글은 영어뿐」은 FU-ENG 뒤 틀린 글. L-CONF-PARSER의 글), FS-CHK-5, FS-PCK-4, FS-QLT-1·2.

### D4 설명서
창 표기(J74), `대응 없음`, 엔진 끝 코드(J73), 문제 패널 행 글, 팩 관리자의 이유 줄, 전송 글의 예, `notices\`, 적합성의 「지금의 한계」 줄.

### D5 설계 목차 D3
끊긴 문장을 고치고 구현한 쪽을 사실대로(UIX·UIX-B·BB2-FIX는 소유자 지시의 Codex 세션, FU3는 주도 세션의 Opus 에이전트). 결정 내용은 그대로.

### D6
README 둘, setup 6절, workflow `layers`, 이력 줄 넷(`hbs_files.md`, `hbs_cli.md`, `scenario-csv.md`, `hbs_station.md`), J79 절차(`lead.md` 4절, `workflow.md` 1절, 코드 지도 4.10). `docs/README*.md`는 새 문서가 없어 그대로.

## 수용 기준별 근거
1. D1 항목마다 원천과 한 일이 위에 있다.
2. handover의 기준 커밋, 2.1, 3.1, 3.4가 위 D2대로다. 시험 이름은 `git grep -l -w <이름> -- crates`로 확인했다.
3. 코드 이름: 더한 줄의 백틱 안 이름 405개를 `git grep -q -w -F`로 찾았다. 없는 13개는 모두 없어졌다고 적은 이름이다. handover·runtime·기능 사양서 전체 이름 490개도 같다(없는 8개는 없어진 이름). 코드 지도 셋은 `crates/*/src`의 `.rs` 파일마다 적혀 있는지 견줬다.
4. 핵심 gate PASS(`links` 포함, 링크 3,116건): 아래.

## gate 출력
```
[gate] Paths: 18 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Links: 55 of 146 Markdown file(s): every link of the 18 changed, and the links to a changed path in 37 other(s); 3116 relative link(s) checked, 1988 with an anchor; 16 external link(s) not followed (no network)
[gate] Selection: owners of changed files []; crate entries []; readers of changed files [hbs_cli (docs/manual/README.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1423 file(s) from 24 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 548 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 설명서 사진 아홉은 main `6217106`의 화면이다. FU3-UI·FU3-KIT의 변경(펼침표, 행 아이콘, 벤치 여백, 이력 행의 빈 칸, 라벨 줄 상자)과 어긋난다. 글 설명과 부딪치는 곳은 찾지 못했다. handover 3.4에 열린 줄로 두었다.
- 고치지 않은 것: `ux.md` 3절과 조율 가지 파일(아래 요청).

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/spec/ux.md` 3절(517행 「문제 패널의 현재 층은 신선도 낱말과 아이콘을 둘 다 생략한다」)과 `crates/hbs_view_problems/src/project_rows.rs`가 다르다. 프로젝트 범위의 층 요약 행이 `layer_text`로 `· 현재`를 보인다.
- 조율 가지: `packages/FR/owner-checks.md`에 FU3의 새 소유자 확인이 없다. 3절의 설명서 사진 줄과 J15의 다시 찍기 줄은 낡았다. `BOARD.md`의 설명서 사진 줄과 「한글 글꼴(묶어 싣는 글꼴 없음)」도 낡았다.

## 리드에게 요청
1. 위 ux.md와 project_rows.rs의 차이를 판정해 주세요.
2. handover 3.4의 「닫힘(꾸러미 FU3-DOC)」 두 줄(보드 ⑤의 설명서 몫)에 병합 커밋을 적어 주세요.
3. 위 조율 가지 파일의 낡은 줄을 고쳐 주세요.
4. 보고 본문은 이 메시지다.

REPORT FU3-DOC b81cb876189ac13bf95d11d4a0e63dac57dfe7fd gate=PASS