# T105 r1 보고
- Instruction-Rev: 13
- task: T105-slot-edit | round: 1 | status: blocked
- branch: task/T105-slot-edit | commit: 44e67bba4f001b418edcc4eb0c51982a45095cce | gate: FAIL
- gate의 FAIL 표기는 통과 증빙 없음이다. gate를 실행해 실패한 것이 아니라, 아래 범위 충돌 때문에 구현·검증 전에 멈췄다.

## 변경 요약

지정 기준 a47b6246d6064db648707e5b38d158a45d8a7e11에서 task/T105-slot-edit를 만들었다. 기존 T103 브랜치와 커밋은 변경하지 않았다. 제품 소스·문서·매니페스트·lock 변경은 없다. 위 커밋은 AGENTS.md 7절의 막힘 시 중간 커밋 규칙에 따른 빈 커밋이며, 기준 커밋과 트리가 같다. 작업 트리는 깨끗하다.

필독과 공개 표면을 대조하다가 B1을 확인했다. 지시서의 매니저 결정 1 및 승인된 의존성 변경 제한에 따라 범위를 확대하지 않고 멈췄다.

## 수용 기준별 근거

- 1: git diff 기준 변경 0개. hbstudio, 매니페스트, lock, 기존 시험 변경 없음.
- 1-1~17: 구현·시험하지 않았다. 완료로 주장하지 않는다.
- 18: 아래에 후속 사용자 점검표를 남긴다. 실행 파일을 띄우거나 실제 화면·창 상태를 읽거나 입력을 합성하지 않았다.
- 19: 막힘 근거와 필요한 접점을 보고한다. 신규 시험 0개, 시험 시간·gate 시간은 해당 없음(미실행).

## 설계 결정과 이유

### B1: 형식 원천의 개별 편집 오류 문구 요구를 현재 허용 접점으로 구현할 수 없음

지시서 결정 7의 요구는 다음과 같다.

> `SlotError`의 모든 갈래(형식 원천 넷 포함)와 그 안의 편집 오류마다 한국어 문구. 문구 표는 이 뷰의 상수이고 근거를 주석에 둔다(ST-3)

현재 코드의 사실:

1. `crates/hbs_project/src/slots.rs:159`의 `SlotError::AuthoringEdit` payload는 `hbs_script::EditError`다.
2. `crates/hbs_view_slot/Cargo.toml:8`의 일반 의존은 gpui, hbs_ui, hbs_project, hbs_doc, hbs_plan, hbs_catalog뿐이다. hbs_script 직접 의존은 없다. hbs_project의 전이 의존만으로 소비자 crate에서 `hbs_script::EditError`의 variant 경로를 사용할 수 없다.
3. hbs_project의 공개 모듈에 그 오류 타입을 재공개한 경로가 없다. 따라서 뷰는 `SlotError::AuthoringEdit(error)` 자체를 구분하고 payload를 보존할 수 있지만, payload의 각 variant를 타입으로 match할 수 없다.
4. `crates/hbs_script/src/edit.rs:115`에는 InvalidRange, MissingLine, UnavailableField, UnavailableWindow, InvalidLine, CellLineBreak, EmptyCommand, InvalidComment, InvalidRaw, InvalidSeparator, BoundaryCollision, IdentityExhausted, RevisionExhausted가 있다. 종류 조회나 한국어 문구 메서드는 없다. 같은 파일 138줄의 Display는 `source edit rejected: {self:?}`다.
5. 지시서는 의존성 변경을 승인하지 않고 매니페스트와 lock 변경을 금지한다. hbs_project 변경도 service.rs의 catalog 읽기 하나와 그 시험으로 한정한다. 오류 타입 재공개를 추가하는 slots.rs 변경은 허용 경로 밖이다.

따라서 "형식 원천 편집 오류: 영문 Debug"라는 한 문구로 모든 내부 오류를 표시하면 "편집 오류마다 한국어 문구"를 충족하지 못한다. Debug 문자열을 분석해서 오류 종류를 구분하는 방식은 quality-rules.md ER-1의 문자열 비교 분기 금지에 어긋난다. 의존 소스를 include하거나 오류 enum을 복제하는 우회도 사용하지 않았다.

지시서 결정 10은 형식 문서가 이번 뷰의 대상이 아니라고 하면서도 결정 7의 형식 원천 오류 문구는 명시적으로 요구한다. 그 문구 요구를 임의로 제외하지 않았다.

아직 편집 키 배치·미리보기 자리·문구 표·닫기 조회를 구현하지 않았으므로 그 설계를 확정한 것처럼 보고하지 않는다.

## gate 출력

없음. 범위 충돌로 구현 전 중단했으며 gate는 실행하지 않았다. 시험이나 gate가 통과했다고 주장하지 않는다.

## 접점

변경한 접점은 없다.

재개에 필요한 최소 접점 제안: hbs_project의 슬롯 오류 공개 경로에서 hbs_script::EditError를 공개 별칭으로 재공개하여 뷰가 각 variant를 타입으로 구분할 수 있게 한다. 예를 들어 `hbs_project::slots::AuthoringEditError`다. UI 문구 표는 요구대로 hbs_view_slot 안에 둔다. 이는 `crates/hbs_project/src/slots.rs`와 해당 접점 설명·시험의 허용이 필요하다. 현재 지시서에서는 구현하지 않았다.

대안은 hbs_view_slot의 hbs_script 직접 의존 추가를 승인하고 Cargo.toml 및 필요한 Cargo.lock 변경을 허용하는 것이다. 이 역시 현재 범위 밖이다.

## 지시서와 다른 점, 남은 것

구현 전체가 남았다. 유일하게 완료한 것은 기준 브랜치 준비와 공개 표면·제약 대조다. 기존 API로 구현할 수 있는 catalog 읽기 등도 범위 충돌 발견 뒤에는 진행하지 않았다.

닫기 확인 연결은 지시서 결정 9대로 후속 조립 작업이다. 이번 작업이 완료되어도 후속 조립이 조회를 연결하기 전에는 슬롯 뷰의 확정 전 입력이 닫기 대화에 들지 않는다.

### 사용자 확인 필요 점검표 (구현·병합 뒤, 약 10분)

준비: T103과 이 작업이 병합된 main 실행 파일에서, 설정 1번에 개발 대역 `hbs_hilbench_double-classified.exe`를 사용하고 대역의 `fixtures/classified.csv`를 시험 폴더에 복사해 연다. 이번 회차에서는 실행하지 않았다.

- 명령 칸에서 이름·alias 후보 순서와 한글·BMP 밖 문자의 강조를 확인한다.
- WindowTime과 Params 쌍의 값·키·삽입·삭제를 편집하고 미리보기의 원문과 해제 값을 확인한다.
- 대표 시간 쓰기에서 실제 바뀌는 행만 목록에 나오며 계획 출처와 다섯 영향이 보이는지 확인한다.
- 반영 후 한 번의 되돌리기로 돌아오는지 확인한다.
- legacy Timeout 파일에서 시간 칸·대표 시간 쓰기의 거절 원인이 표시되는지 확인한다.
- 키보드만으로 편집 열기·확정·취소·반영·되돌리기·다시 하기·저장을 확인한다.
- 한글 조합 중 Enter가 미리보기를 요청하지 않는지 확인한다.
- 대역과 연동 미검증 표시가 유지되는지 확인한다.
- 닫기 확인은 후속 조립 작업의 점검표로 넘긴다. 연결 전에는 슬롯 뷰의 확정 전 입력이 닫기 대화에 포함되지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 의존성과 lock을 변경하지 않았고 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

추가한 가정 없음. hilbench·장비·실제 AI 에이전트를 실행하지 않았다.

## 매니저에게 요청

B1을 해소하는 수정 지시가 필요하다. 권고는 슬롯 오류 payload의 공개 별칭을 hbs_project에서 더할 수 있도록 접점·경로를 허용하는 것이다. 또는 hbs_script 직접 의존 추가를 승인해 달라. 형식 원천 내부 오류는 이번 회차에서 공통 한국어 문구와 원인 원문만 표시해도 된다는 의도였다면 결정 7의 범위를 그에 맞게 명시해 달라.

## 사용자 지시

> [dev-b] T105 r1: D:\hbstudio-wt\coord\tasks\T105-slot-edit\brief.md를 읽고 수행
