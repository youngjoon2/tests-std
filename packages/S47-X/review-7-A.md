# S47-X 검토
- reviewed_commit: 499ca9d4d84fb9c24916591a08711396f6484f89 | base: d793800fff2bdeccba120ab2bcb9df92dc0ce0ef | verdict: 수정 필요

렌즈 A(CSV 형식). 범위 2(`d793800f...499ca9d4`)의 CSV 몫이다: fe4ae532(S7-C-CSV), 39178f05(S7-N-CSV), c5536398(S7-G-CSV)와 그 뒤 커밋이 같은 파일에 더한 것. 범위 1(S7-N1, S7-L, S7-GP)에는 이 렌즈의 파일이 없다.

## 수행한 검증

- 읽은 것: `brief.md`, `scope.txt`, `plan-7.md`, `report-7.md`, `review-brief-7.md`, 판정 85·87~90절, main의 ADR 0038, main `requirements.md`의 UI-16·ACC-7.7, 설계 6.5·6.6·6.7절.
- 끝까지 읽은 차이: `docs/interfaces/scenario-csv.md`, `hbs_catalog.md`·`hbs_files.md`·`hbs_plan.md`·`ux.md`의 CSV 몫, `crates/hbs_plan/src/scenario_csv/{mod,cells,forward,reverse,values}.rs`, `crates/hbs_catalog/src/{csv,build,registry,lib,parts}.rs`, `crates/hbs_files/src/{load,save,kind,product}.rs`, `crates/hbs_workspace/src/{scenario_file,documents,errors}.rs`, `crates/hbs_view_source/src/test_format.rs`, `crates/hbstudio/src/{assembly_test_file,assembly_tabs}.rs`, 시험 `hbs_plan/tests/scenario_csv`, `hbs_files/tests/{load_cases,product_check}`, `hbs_files/src/save.rs`의 경쟁 시험, `hbstudio/tests/test_formats`, `fixtures/s7/csv/*`, `packs/std/{pack,csv-map}.toml`, `tools/policy/names.json`(main과 같은 두 항목만 빠짐).
- `pre-pivot` 대조: CSV·Params 인계 편과 슬롯·시간 인계 편, 그리고 같은 태그의 `docs/contracts/assumed-contract.md` 244~257행(셀 경계, 컬럼 식별, `-`, 번호, Params, 유효 동작 시간, 5 ms, Wait 합성, 명령 이름 공백), `docs/interfaces/hbs_doc.md` 75·81행, `docs/interfaces/hbs_plan.md` 188·233행, `docs/interfaces/hbs_script.md` 156행, `crates/hbs_doc/src/{csv,lib,model}.rs`의 머리·`-`·`Timeout` 처리.
- 판정 의미 대조: 엔진의 창 구간(`hbs_engine/src/walk.rs` 4033~4065 `open_windows`), 표본 판정(`judge.rs` 474~545의 `inside`·`straddles`), 사건 전달(`walk.rs` 4815~4907 `judge_message`), 범위 끝 해제(`hbs_engine.md` H2, 설계 6.7 "자원").
- 손 계산: `packs/std/csv-map.toml`, `packs/std/pack.toml`의 sha256과 `pack_digest` 규칙(정렬한 `file <경로> <다이제스트>\n` 줄)으로 std 0.5.0 팩 지문을 다시 계산했다. `fixtures/s7/csv/std.digests`의 세 값과 같다.
- 이름 훑기: CSV 몫의 문서·코드·fixture에 옛 도구 이름과 인계 문서 인용 꼴이 없다.
- cargo와 gate는 돌리지 않았다(지시대로).

## 수용 기준 대조

| 기준 | 대조 |
|---|---|
| ACC-7.7 두 방향이 손 짝과 같음 | 충족(대기만). 파일 짝 `wait.csv`/`wait.hbt`는 std 대기뿐이다. 동작·기대 짝은 시험 안의 한 슬롯 글뿐이다(F6). |
| ACC-7.7 계획기의 같은 시간선 | 부분. `timing.csv`→계획 투영→손 `timing.txt` 대조는 대기에 대해 실효가 있다. 짝의 두 시간선 비교는 바이트가 같은 두 글을 견준다(F6). 기대 슬롯은 창 구조만 본다. 수준 기대와 반복 사건 기대는 같은 뜻이 아니다(F2, F3). |
| ACC-7.7 옮길 수 없는 것의 거부와 이유 | 충족(setup·teardown·충돌·미해결·매개변수). 범위 끝 해제에 기대는 `.hbt`는 거부하지 않는다(F4). 줄 끝 주석 일부를 말없이 버린다(F7). |
| ACC-7.7 대응 없는 옛 명령은 원문과 `풀리지 않음` | 충족(원문과 `Reason::Unresolved`). 화면 낱말 `풀리지 않음`/`Unresolved`를 단언하는 시험은 없다(F6). |
| ACC-7.7 토글·가져오기(덮어쓰지 않음)·내보내기의 창 없는 시험 | 충족. `formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`, `destination_created_after_the_initial_comparison_survives_publication`. |
| UI-16 / ADR 0038 결정 1 문법 | 부분. 인계 편에 없는 옛 도구 동작을 정해 적었다(F1). 팩 작성자가 쓸 대응표 형식이 계약에 다 있지 않다(F5). |
| ADR 결정 2 자리·읽기 전용·토글 | 충족. CSV 탭은 원문(읽기 전용 목록)과 변환 `.hbt`, `.hbt` 탭은 편집기와 변환 CSV. 편집·저장은 `ReadOnlyCsv`로 거부된다. Ctrl+Alt+V와 팔레트 명령. 변환은 백그라운드 작업이다. |
| ADR 결정 3 같은 뜻일 때만 | 미충족(F1~F4). |
| ADR 결정 4 줄마다 이유, 그 방향의 파일 없음 | 충족(오류가 하나라도 있으면 `Err`). 예외는 F4·F7. |
| ADR 결정 5 팩 대응표 | 충족: 데이터만, 선택된 팩의 `files`에 든 것만, 대소문자 무시, 겹치면 `Conflict`(양방향 시험). std는 `Wait`·`WaitTime`→`wait`만 싣는다. 계약의 형식 설명은 F5. |
| ADR 결정 6 가져오기·내보내기 | 충족. 가져오기는 언제나 새 `.hbt`(`.hbt`는 바이트 그대로), 대상이 있으면 거부, 검사 뒤 생긴 대상도 보존(핸들의 교체 없는 이름 바꾸기), 실행 요청 없음. |
| ADR 결정 8·9 | 충족. `names.json`은 두 항목만 빠졌다. ux 3절에 `변환할 수 없음`/`Cannot convert`. 새 낱말 목록은 F8. |

## 결함

F1 [주요] `docs/interfaces/scenario-csv.md` "입력과 원문"·"슬롯과 관측 시간" 절, `crates/hbs_plan/src/scenario_csv/cells.rs` 107~118·139~174·196~222행, `reverse.rs` 182~208행. ADR 0038 결정 1·3(문법은 인계 편 두 편에서 옮긴다, 같은 뜻일 때만 변환), AGENTS 2절의 1·2, 지시 "열린 결정의 규칙" 3·4(외부 도구의 동작을 근거 없이 쓰지 않고, 정한 것은 "주도 세션 판정 대기"로 적는다).
   인계 편은 아래를 말하지 않고, `pre-pivot`의 가정 표(`assumed-contract.md` 244·245·247·248·257행)와 그때의 계약(`hbs_doc.md` 81행, `hbs_plan.md` 188·233행, `hbs_script.md` 156행)은 이것들을 옛 도구의 미정으로 남겼다. 계약과 코드는 이것을 사실로 정했고 `plan-7.md`에 열린 결정으로 적지 않았다.
   - 옛 `Timeout` 머리의 시간 뜻: 계약은 "이전 철자"로 받고 코드는 그 열을 `WindowTime`과 같게 읽는다. `pre-pivot`은 이 뜻을 미확정으로 두고 그 머리의 모든 슬롯 관측을 미확정으로 냈다.
   - 둘레 공백: `Command`, 번호, 시간 셀, Params의 키와 값을 잘라 읽는다. `pre-pivot`은 공백 붙은 명령 이름을 "읽지 못함"으로 두었다.
   - 인용 안의 줄바꿈: 셀의 내용으로 읽고, 역방향은 주석 여러 줄을 LF가 든 인용 `Description` 셀로 쓴다.
   - `TC#`·`Sequence`의 0과 앞자리 0, 공백만 있는 줄.
   실패 방식: (a) 머리가 `TC#,Sequence,Command,Params,Timeout,Description`이고 행이 `1,1,Wait,,100,`인 CSV를 가져오면 `wait 100 ms`가 든 `.hbt`가 생긴다. 기대: 옛 도구의 뜻을 모르는 시간은 원문과 함께 변환할 수 없음(이유)이고 파일이 생기지 않거나, 주도 세션이 정한 규칙이 계약에 있다. (b) `1,1,Wait ,waitTime=5,0,`은 `wait 5 ms`로 바뀐다(기대: 같음). (c) `# a`와 `# b` 두 줄 아래 `wait 5 ms`인 `.hbt`를 CSV로 내보내면 `"a⏎b"` 셀이 든 행이 나온다. 옛 도구가 여러 줄 셀을 한 행으로 읽는지는 근거가 없다(기대: 같음). `old_time_header_is_accepted_alone_and_invalid_rows_keep_their_source_numbers`는 (a)를 받아들이는 쪽으로 고정한다.

F2 [주요] `crates/hbs_plan/src/scenario_csv/forward.rs` 103~108행(정방향의 수준 기대), `reverse.rs` 291~301행(역방향). ADR 0038 결정 3, UI-16, ACC-7.7(같은 뜻일 때만), AGENTS 2절의 8.
   수준 읽기의 끝 기대(`observe = "level-end"`)는 `within W ms .. W ms full`이 되고, W가 0이면 `within 0 ms full`이 된다. 설계 6.5절과 엔진(`walk.rs` 4057~4064)에서 이 창의 판정 구간은 길이 0인 [d+W, d+W]다. 폴링 표본은 첫 요청을 d+W에 보낸다. 표본이 통과하려면 요청 시각과 응답 시각이 모두 그 한 점 안에 있어야 한다(`judge.rs` 487행 `inside`).
   실패 방식: 시험의 `1,1,ReadExample,v=5rpm,40,`(값이 맞는 장비)를 변환한 `.hbt`를 응답 지연이 0보다 큰 읽기(벤치의 읽기)로 돌리면, 판정은 언제나 `판정 불가`(가장자리에 걸침)이거나 표본 없음이다. 값이 5 rpm이든 아니든 같다. CSV의 뜻은 창 끝 무렵에 얻은 값으로 통과·실패를 가르는 것이다. 기대: 같은 판정을 내는 `.hbt`이거나, 그 줄이 변환할 수 없음(이유)이다. `a_typed_action_uses_only_its_declared_role_verb_and_parameter_keys`의 `assert_window`는 계획의 지연·길이·관측자 수만 보고 판정은 보지 않는다. `docs/spec/scenario-and-export.md` 45행도 이 대응을 사용자에게 같은 뜻으로 설명한다.

F3 [주요] `forward.rs` 103~123행(한 슬롯의 기대 여러 줄을 한 `within` 아래 독립 `expect`로), 계약의 "기대 행도 증거를 소비하는 원래 순서를 보존한다". ADR 0038 결정 3, ACC-7.7.
   슬롯·시간 인계 편은 같은 사건의 기대를 되풀이하면 프레임 소비 순서가 달라진다고 적는다. 계약도 그 소비를 옮겨 적었다. `.hbt`의 창은 사건 하나를 그 흐름의 모든 기대 줄에 준다(`walk.rs` 4823~4831, 4899~4907). 소비가 없다.
   실패 방식: `received_events_share_the_maximum_window_and_preserve_evidence_order`의 CSV(`Receive,text=second,8`과 `Receive,,11`)를 변환한 `.hbt`는, 창 안에 `second` 사건이 하나만 와도 두 기대가 모두 통과한다. CSV의 뜻으로는 둘째 기대에 다른 사건이 하나 더 있어야 한다. 기대: 소비 관계를 보전하거나 변환할 수 없음(이유)이다. 그 시험은 바이트와 관측자 수(2)만 단언한다. 이름이 말하는 증거 순서의 보전은 잡지 못한다.

F4 [주요] `forward.rs` 11~38행(TC마다 `test` 하나), `reverse.rs` 47~104행. ADR 0038 결정 3·4("teardown이 빠진 CSV처럼 장비를 켠 채 두는 파일이 생기지 않는다"), 설계 6.7절 "자원", `hbs_engine.md` H2.
   `.hbt`에서는 테스트가 끝날 때 남아 있는 상태 쌍(on/off, close/open)을 엔진이 안전 동작으로 놓는다(`left-held` 경고, `engine_released` 기록). 슬롯·시간 인계 편은 지속 자원이 TC 경계를 넘어 남을 수 있다고 적는다. 이 규칙은 계약에 옮겨지지 않았다. 변환기는 계획을 짓지 않고 이 차이를 보지 않는다.
   실패 방식: (역방향) 팩이 `on` 동사의 대응을 선언했고, `.hbt` 테스트가 `main.on`을 쓰고 끄지 않으면(엔진이 해제), 내보낸 CSV는 그 행만 담는다. 그 CSV는 TC와 파일 끝 뒤에도 장비를 켜 둔다. 이것은 결정 4가 막으려는 파일이다. 기대: 그 줄과 이유가 변환할 수 없음(이유)이고 파일이 생기지 않는다. (정방향) TC 1이 켜고 TC 2가 켠 상태를 재는 CSV를 변환하면, TC 2에 해당하는 테스트는 엔진이 끈 장비에서 돈다. 기대: 같은 상태 시간선이거나 거부다. 이 경우의 시험이 없다.

F5 [주요] `docs/interfaces/scenario-csv.md` "팩 대응과 변환" 절, `docs/interfaces/hbs_catalog.md` 1744~1747행. ADR 0038 결과("계약 행에서 `hbs_catalog`의 팩 선언 계약 ... 함께 고친다"), 판정 88.3(팩의 대응표와 그 종류를 계약에 적는다), 결정 5(표는 팩 작성자가 채운다).
   코드가 요구하는 것 가운데 계약에 없는 것: 기대의 관측 방식 키 `observe`와 그 값 `event`·`level-end`(`hbs_catalog/src/csv.rs` 92~97행, `kind = "expect"`만 쓰면 거부), 대기 대응은 `member = "wait"`와 `duration_ms`로 가는 키 하나뿐이라는 것(135~139행), 뿌리 키는 `version`과 `command`뿐이고 모르는 키는 거부라는 것, Params 값은 `.hbt` 값 철자로 읽고 쓴다는 것(`values.rs` 89~143행: `5 V` 같은 단위, `hex"…"`의 안쪽, 따옴표와 이스케이프). 계약은 기대값을 "등호 오른쪽 값"이라 하지만 물리량은 `in v .. v`로 쓰고 역방향은 물리량의 `==`를 거부한다(`forward.rs` 212~219, `reverse.rs` 277~283). `hbs_catalog.md`는 공개 표면(`CsvCommand`, `CsvCommands`, `CsvKind`, `CsvRole`, `CsvLookup`, `decode_csv_map`, `Registry::csv_commands`)을 적지 않는다. `scenario-and-export.md` 45행은 "팩 선언과 시간의 예는 계약에 있다"고 하지만 계약에 예가 없다.
   실패 방식: 팩 작성자가 계약대로 `kind = "expect"`, `type`, `member`, `role`, `params`만 둔 대응을 쓰면, 레지스트리의 CSV 대응이 오류가 된다(`csv-map.toml: command N: kind / observe`). 그 뒤 모든 변환이 `팩 선언 오류`로 거부된다(`mod.rs` 98~104행). 기대: 계약만 보고 받아들여지는 대응표를 쓸 수 있다.

F6 [경미] `crates/hbs_plan/tests/scenario_csv/mod.rs` 136~139행 외. AGENTS 9절(시험마다 잡는 변이), ACC-7.7.
   실패 방식: 139행 `timeline(HBT) == timeline(&converted)`는 138행이 `converted == HBT`(바이트)를 단언한 뒤라 같은 바이트의 두 계획을 견준다. 이 줄만 실패하는 변이가 없다. 파일 손 짝은 std 대기 하나뿐이다. 동작·기대의 두 방향 짝은 한 슬롯짜리 시험 글이고, 두 형식의 계획 시간선을 여러 슬롯에서 견주지 않는다. Params의 생략·빈 글·0·false는 셀 해석에서만 구분을 단언하고, 변환 결과(인자 없음, `""`, `0`, `false`)에서는 단언하지 않는다. `Reason::Unresolved`가 화면에서 `풀리지 않음`/`Unresolved`로 보이는지를 단언하는 시험이 없다(GUI 시험은 `Cannot convert`/`변환할 수 없음`만 본다). 그래서 그 대응을 다른 낱말로 바꿔도 통과한다.

F7 [경미] `reverse.rs` 29~35행(주석 줄 수집), 51~65행(`uses`), 146~176행(`within`), 50행(`hbt 1`). ADR 0038 결정 4(깎지 않는다).
   `Node::range`는 줄 끝 주석을 뺀다. 역방향은 따로 선 주석 줄 가운데 행에 붙지 않는 것을 이유와 함께 거부하고, 행 줄의 끝 주석은 `Description`으로 옮긴다. 하지만 `uses`·`within`·`hbt` 줄의 끝 주석은 어디에도 옮기지 않고 거부하지도 않는다.
   실패 방식: `uses example.pulse input  # 수신기`가 든 `.hbt`를 CSV로 내보내면 그 주석이 이유 없이 사라진 파일이 써진다. 같은 글을 그 줄 위의 따로 선 주석으로 쓰면 거부된다. 기대: 두 경우가 같게 처리된다.

F8 [경미] `cells.rs` 49·53·54·62·137·148~162·196~227행, `forward.rs` 98행, `hbs_catalog/src/csv.rs` 43~138행, `hbs_files/src/load.rs` 394행, `Refusal::label`(`mod.rs` 66~89행). ACC-7.5(한 줄에 한 언어), 판정 90.2(화면에 `{:?}` 없음), 판정 88.3(그 밖의 새 낱말은 두 언어로 리드에게 요청).
   실패 방식: 한국어 화면에서 거부 목록 줄이 `4 · 변환할 수 없음(매개변수 오류: missing equals) · 1,3,Wait,waitTime,2,missing equals`, `… (관측 시각 불일치: slot 1 / 1 · 5 ms) …`처럼 두 언어가 섞인다. 대응표 TOML을 읽지 못하면 `csv-map.toml: {err:?}`의 Rust `Debug` 글이 화면에 간다. 새 낱말(형식 오류/Invalid syntax, 매개변수 오류, 대응 충돌, 표현할 수 없는 구조, 관측 시각 불일치, 문서 한도, 팩 선언 오류, 읽기 전용/Read-only, 형식을 고르세요/Choose a format, 문서 또는 레지스트리가 바뀜, 대상 파일이 이미 있음, 파일 한도)은 `report-7.md`의 "리드에게 요청"에 없다. 거기에는 명령 제목 셋만 있다. 렌즈 C와 겹친다.

F9 [경미] `docs/interfaces/hbs_files.md` 865·870행, `fixtures/s4/transport/std.digests`. 지시 "설계와 계약"(뒤 커밋은 거짓이 된 문장을 고친다), AGENTS 10절(쓰지 않는 파일을 남기지 않는다).
   실패 방식: 계약은 아직 제품이 `std 0.4.0`, 지문 `sha256:ac5f…`, 손 파일 일곱을 싣고 그 근거가 `fixtures/s4/transport/std.digests`라고 말한다. 코드와 시험은 0.5.0, `sha256:1fd7…`, 여덟 파일, `fixtures/s7/csv/std.digests`다. s4의 그 파일은 이제 어떤 시험도 읽지 않는다.

## 계약의 문제

1. **`.hbt`에 없는 두 뜻(F2, F3).** `.hbt`에는 "창 끝 무렵에 얻은 한 값"의 판정과 기대 줄 사이의 증거 소비가 없다. 그런데 계약은 둘을 보전한다고 적는다("상태는 그 끝에서", "증거를 소비하는 원래 순서를 보존한다"). 그런 슬롯을 거부할지, 다른 꼴로 같은 뜻을 낼 수 있는지는 주도 세션이 정할 일이다. `scenario-and-export.md` 45행의 사용자 설명도 그 결정을 따른다.
2. **TC 경계와 범위 끝 해제(F4).** 인계 편의 "지속 자원은 TC 경계를 넘어 남을 수 있다"와 "context는 TC 경계에서 초기화되지 않는다"가 계약에 옮겨지지 않았다. TC마다 `test` 하나인 대응은 엔진의 범위 끝 해제(H2)와 뜻이 다르다. 대응 규칙이나 거부 조건은 주도 세션의 판정이 필요하다.
3. **혼합 슬롯.** 계약은 "정확한 … 보전할 수 없는 혼합 슬롯은 거부한다"고 해서, 보전할 수 있는 혼합 슬롯이 있다는 뜻으로 읽힌다. 코드는 동작이나 대기가 기대와 함께 있는 슬롯을 모두 거부한다(`forward.rs` 92행). 그래서 계약의 5 ms 규칙은 거부 글의 숫자에만 나온다. 문장과 동작 가운데 어느 쪽이 의도인지 정해야 한다.
4. **생략한 매개변수의 값.** CSV에서 생략한 키는 `.hbt`에서도 생략되어 팩 타입의 기본값을 받는다. 옛 도구의 생략 값이 그 기본값과 같다는 근거는 없다. 계약은 생략이 다른 값이라고만 하고, 변환이 기본값을 같은 뜻으로 보는지는 말하지 않는다.
5. **인용 안의 줄바꿈과 옛 머리(F1).** 인계 편에 근거가 없는 옛 도구의 동작이다. 정하려면 주도 세션의 판정이 필요하다(지시의 열린 결정 규칙 3·4).

## 확인하지 못한 것

- cargo, gate, 시험 실행(지시대로 돌리지 않음). 보고의 PASS를 믿었다.
- F2를 시뮬레이션에서 확인하지 않았다. 쌍둥이의 읽기가 가상 시계에서 0 시간이면 시뮬레이션은 통과하고 벤치에서만 판정 불가가 된다(정직성의 문제가 커진다). 읽기의 응답 시각을 정하는 쌍둥이 코드는 끝까지 따라가지 않았다.
- 옛 도구의 실제 동작(`Timeout`의 뜻, 공백, 여러 줄 셀, 소비 규칙의 세부, TC 경계). 근거는 `pre-pivot`의 글뿐이다.
- 실제 Windows 파일 대화(덮어쓰기 확인 뒤의 거부 문구), 화면의 띠·목록 표시, 긴 원문 줄. 소유자 확인 필요.
- 범위 1의 커밋과 다른 렌즈의 몫(기록 내보내기, 언어, 디버그, 단계 끝)은 이 렌즈의 파일과 겹치는 곳만 보았다.

REVIEW S47-X 499ca9d4d84fb9c24916591a08711396f6484f89 verdict=수정 필요
