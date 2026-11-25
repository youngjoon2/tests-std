# FX-UI1 작성 화면

## 문제

전체 검토 FR(판정 95, 96)에서 작성 화면(흐름 1~3)의 차단 결함과 주요 결함이 나왔다.

- 안전 키가 한글 조합 중에 먹힌다.
- 무장 중에 안전 항목을 고칠 수 있다.
- 다른 폴더의 선택이 남는다.
- 화면의 문서와 공유 선택이 따로 논다.
- 키보드만으로 하는 작성이 끊긴다.
- 닫기와 예제 만들기가 디스크 상태와 어긋난다.

## 목표

아래 지적의 실패 방식이 더는 나오지 않는다. 판단 D-13, D-14, D-15대로 계약이 바뀐다.

## 필독

- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙, 꼭 먼저. 3절의 `hbstudio` 시험 묶음 규칙)
- `D:\hbstudio-wt\coord\packages\FR\judgment.md` 1·2·4절
- 아래 지적 전체:
  - `FR-C\review-UXA.md`
  - `FR-X\review.md`(FR-ALL-03, 19)
  - `FR-C\review-FNB.md`(FR-FNB-26)
- 설계 10장, `docs/spec/ux.md`(1, 2.1, 2.2, 3, 4, 5, 5.1, 6, 7.1절), `docs/spec/zed-reference.md`의 해당 절
- 계약: `docs/interfaces/`의 `hbs_ui.md`, `hbs_shell.md`, `hbs_workspace.md`, `hbs_view_source.md`, `hbs_view_steps.md`, `hbs_view_command.md`, `hbs_view_dut.md`, `hbs_view_bench.md`(설정 항목 보기 절), `hbs_view_problems.md`, `hbstudio.md`
- 설명서 `docs/manual/README.md`의 흐름 1~3 장

## 지적

| 지적 | 심각도 | 한 줄 |
|---|---|---|
| FR-UXA-1 | 차단 | 한글 조합 중 Ctrl+Shift+F12(안전 상태로)와 Ctrl+S가 듣지 않는다 |
| FR-ALL-03 | 차단 | 창 닫기 확인 뒤 UI 상태를 쓰는 동안 친 편집이 사라진다(판정 2절: 먼저 재현) |
| FR-UXA-2 | 주요 | 무장 중에도 DUT 프로필과 벤치 파일을 [원문]과 Ctrl+S로 고쳐 저장할 수 있다 |
| FR-UXA-3 | 주요 | 다른 폴더를 열어도 앞 폴더의 DUT·벤치·대상 선택이 남아 검사와 실행이 그 프로필로 돈다 |
| FR-UXA-4 | 주요 | 처음 연 문서와 탭 바꾸기가 공유 선택을 정하지 않아 개요와 명령 패널이 화면의 문서를 따르지 않는다 |
| FR-UXA-5 | 주요 | 단계 보기가 편집 한 번 뒤 고른 줄을 잃는다(판단 D-13) |
| FR-UXA-6 | 주요 | 구조 편집 대화 상자의 목록 화면에서 Tab과 Shift+Tab이 먹힌다 |
| FR-UXA-7 | 주요 | 목록 칸에 돌아오면 앞서 고른 값이 아니라 첫 항목이 강조되고, 오류 복귀가 첫 칸으로 간다 |
| FR-UXA-8 | 주요 | 구조 편집 대화 상자를 닫은 뒤 포커스가 연 자리로 돌아가지 않는다 |
| FR-UXA-9 | 주요 | 명령 패널에서 값을 적용하면 칸 입력이 다시 만들어져 Tab으로 다음 칸에 갈 수 없다 |
| FR-UXA-10 | 주요 | 명령 패널의 진단 문장과 거부·대화 상자 오류가 화면 언어를 따르지 않는다 |
| FR-UXA-11 | 주요 | 인자 폼이 범위를 DUT 한계로 좁히지 않고 한계 밖 값을 그대로 쓴다(판단 D-14) |
| FR-UXA-12 | 주요 | TOML 문법 오류의 위치가 화면 어디에도 보이지 않는다 |
| FR-UXA-13 | 주요 | `.csv` 탭을 디스크에서 다시 읽을 길이 없고, 미리 보기가 낡았다고 보이지 않는다 |
| FR-UXA-15 | 주요 | UI 상태의 배치가 거절되면 그 실행 내내 환영 탭과 팩 관리자 탭이 오류 글에 가려진다(판단 D-15) |
| FR-ALL-19, FR-UXA-38 | 주요 | 예제 만들기가 중간에 실패하면 반쯤 만든 폴더가 남아 다시 할 수 없다. 거부될 때 알림과 디스크가 맞지 않는다 |
| FR-UXA-33 | 경미 | 열 때의 한도(2 MiB, 줄 64 KiB)를 넘긴 문서가 경고 없이 저장되고 다시 열리지 않는다 |
| FR-UXA-37 | 경미 | 저장한 적 없는 새 문서를 「저장 안 함」으로 닫으면 다음 시작에 「열지 못함」이 뜬다 |
| FR-FNB-26 | 경미 | 프로젝트를 만들 때 `.hbstudio\runs\`를 git에서 빼는 줄을 넣지 않는다(설계 7장 기록) |

## 계약과 접점

- 판단 D-13(단계 보기의 강조), D-14(인자 폼의 범위), D-15(배치 복원 오류).
- FR-UXA-2의 무장 상태는 `hbs_station`의 공개 표면으로 읽는다. `hbs_station`은 FX-UI2의 범위라 고치지 않는다.
- 벤치 설정 항목 보기는 `crates/hbs_view_bench/src/editor.rs`만 이 꾸러미의 범위다. 같은 크레이트의 다른 파일은 FX-UI2가 고친다.
- `hbstudio`에서 이 꾸러미가 고치는 파일은 `scope.txt`에 적었다. `assembly_run.rs`, `assembly_bench.rs`, `assembly_assist*.rs`, `assembly_stage5.rs`, `assembly_live_line.rs`, `assembly_nav_line.rs`는 FX-UI2의 몫이다.

## 범위 밖

물결 2의 FX-UI1b가 하는 작성 화면의 경미한 것들(판정 3절)과 물결 3의 기능.

## 수용 기준

공통 규칙 4절. 키보드와 포커스의 지적(FR-UXA-6, 7, 8, 9)은 창 없는 gpui 시험에서 키 사건을 보내 포커스가 간 곳과 그린 글을 읽어 확인한다. FR-UXA-1은 조합 문맥이 걸린 칸에서 안전 키가 디스패치되는지를 같은 방식으로 본다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-UI1\report.md`
