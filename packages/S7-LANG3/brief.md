# S7-LANG3: 나머지 화면 크레이트의 한국어 전용 글

## 문제

수용 ACC-7.5: "언어를 바꾸면 모든 화면의 글과 상태 낱말이 그 언어로 바뀌고, 기본은 영어다." S7-LANG2(main `eb0c404`)가 셸·키트·설정·원문·실행·벤치·모니터·환영·조립의 글을 두 언어로 바꾸고, 한국어로만 된 화면 글을 찾는 장치(`crates/hbstudio/tests/surface/one_language.rs`, `SCANNED`의 크레이트 아홉)를 두었다. 같은 규칙을 범위 밖 크레이트에 돌리면 아래가 들린다(S7-LANG2 보고. 일부는 파일에 쓰는 글이거나 거짓 양성일 수 있다):

- `hbs_workspace`: `form.rs` 11, `setup_write.rs` 10(벤치 설정 마법사의 저장 상태 여섯 포함), `project.rs` 2, `analysis.rs` 2, `registry.rs` 1, `example.rs` 1
- `hbs_station`: `lib.rs` 9, `monitor.rs` 6, `bench.rs` 4
- `hbs_view_diagram`: `timeline.rs` 12, `view.rs` 1, `drawing.rs` 1
- `hbs_view_problems`: `labels.rs` 7, `view.rs` 4
- `hbs_view_command` 2, `hbs_view_steps` 1, `hbs_view_review` 1, `hbs_view_results` 1, `hbs_runs` 1

또 설명서 대조에서 개요 패널의 상태 줄이 영어 화면에서도 한국어라고 나왔다.

## 목표

- 화면에 닿는 글을 만드는 모든 크레이트가 장치의 `SCANNED`에 들고, 장치가 0건이다. 파일·전송·기록에 쓰는 글(언어와 무관해야 하는 철자)은 번역하지 않는다. 그 구분은 장치의 규칙이 드러내야 한다(예외 표시가 필요하면 그 까닭이 보이는 꼴로).
- 위의 자리마다 영어와 한국어가 그 화면 언어로 그려진다.

## 필독

- `AGENTS.md`, 이 폴더의 `scope.txt`
- `D:\hbstudio-wt\coord\packages\S7-LANG2\brief.md`와 `report.md`(장치와 쓴 방식)
- `docs/adr/0037-ui-language-and-typing-free-authoring.md`, `docs/spec/ux.md` 3절, `docs/spec/requirements.md`의 UI-14와 ACC-7.5
- 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 84절의 5, 86절의 12, 91절의 4·5

## 범위 밖

- ux 3절 두 표의 낱말을 바꾸는 것(바꿀 것이 있으면 "리드에게 요청").
- 전송·기록·파일의 철자, CLI의 기계 출력.

## 수용 기준

1. 장치의 `SCANNED`가 화면에 닿는 글을 만드는 모든 크레이트를 덮고 0건이다. 새로 넣은 크레이트마다, 그 크레이트의 한 자리를 한국어 전용으로 되살리면 장치가 찾아내는 변이 시험이 있다.
2. 위 목록의 화면 글(벤치 설정 마법사의 저장 상태, 개요 패널의 상태 줄, 다이어그램 타임라인, 문제 패널의 라벨 포함)을 창 없는 시험이 실제로 그린 글로 두 언어에서 읽는다. 조립을 지나지 못하는 자리는 그 까닭과 대신 확인한 방법을 보고에 적는다.
3. 번역하지 않는 철자(파일에 쓰는 글 등)가 언어를 바꿔도 바이트가 같다는 시험이 그런 자리마다 있다.
4. 핵심 gate가 통과한다.

## 추측 금지

- 영어 낱말이 ux 3절·7.1절이나 계약 문서에 있으면 그것을 쓴다. 새 낱말은 네가 정하고 "리드에게 요청"에 두 언어로 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\S7-LANG3\report.md`(AGENTS.md 8절의 꼴). 조율 폴더에 쓰지 못하면 마지막 메시지에 보고 본문 전체를 둔다.

## 함께 할 것 (판정 93의 3)

디버그 띠의 Stop(계약 54의 표, `hbs_debug`)은 두 번째 정지가 받아들여진 뒤에도 켜져 있고, 누르면 「쓸 수 없음(정지가 이미 요청됨)」 알림이 뜬다(S7-STOP2·S7-STOP3 보고). 주도 세션의 판정: 두 번째 정지가 받아들여진 뒤(`RunView::stops`가 `SkippingCleanup`)에는 디버그 띠의 Stop도 이유 「정지가 이미 요청됨」과 함께 꺼진다(ux 3절의 "기능으로 가는 길이 없으면 숨기지 않고 이유와 함께 꺼 둔다"). 계약 54의 표와 `hbs_debug.md`를 함께 고친다. 수용: 창 없는 시험이 두 언어에서 그 꺼진 단추와 이유를 본다. 켜 두는 쪽으로 되돌리면 실패한다.
