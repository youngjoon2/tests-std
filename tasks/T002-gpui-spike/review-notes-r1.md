# T002 r1 리뷰 요청 메모 (매니저)

2026-11-16 21:36에 세션 간 메시지로 보낸 내용을 파일로 남긴다. 메시지와 내용이 같다.

- reviewed target: 37f71b7d670bcbb2b4addcbaf7dd8793e9758b60 (branch task/T002-gpui-spike)
- brief: D:\hbstudio-wt\coord\tasks\T002-gpui-spike\brief.md
- report: D:\hbstudio-wt\coord\tasks\T002-gpui-spike\report-r1.md
- out: D:\hbstudio-wt\coord\tasks\T002-gpui-spike\review-r1.md

## 보통 리뷰와 다른 점

병합하지 않는 스파이크다.

- 시험 병합과 `merge_tree`는 리뷰 파일에 "해당 없음: 병합하지 않는 스파이크"라고 적는다. gate도 대상이 아니다. 검증은 지시서 "보고" 절의 명령과 수용 기준 1~4다.
- 볼 것: review worktree에서 그 커밋을 detached로 받아 `spikes\gpui`의 dev·release `cargo build --locked`가 실제로 되는지. 변경이 `spikes/gpui/**` 안인지. 보고서의 주장(고정 커밋 e8bc16ac…, patch 0건, rustflags 0건, 실제 Windows 그래프의 git 출처가 Zed 하나)이 `Cargo.toml`, `Cargo.lock`, `evidence`와 맞는지. 제약 위반(GPL Zed 크레이트, 제3자 gpui 패키지, gpui 소스 수정)이 없는지.
- 창을 직접 띄우는 확인은 필수가 아니다. 띄운다면 짧게 하고 띄운 프로세스만 PID로 끝낸다. 사용자가 PC를 쓰고 있다. 캡처는 `tasks\T002-gpui-spike\window-r1.png`에 있다.

## 같은 커밋에서 하는 측정 (로드맵 M0)

- S4 → `tasks\T002-gpui-spike\s4-build.md`: 전체 빌드와 한 줄 수정 후 빌드 시간(dev, release), release exe 크기, 서로 다른 target 폴더 세 개로 동시에 빌드했을 때의 시간(개발자 둘과 리뷰어가 동시에 빌드하는 상황의 근사). 다른 세션이 일하고 있어 수치에 잡음이 있을 수 있으니 측정 조건을 같이 적는다. 통과 기준은 없고 기록이 목적이다.
- S5 → `tasks\T002-gpui-spike\s5-licenses.md`: `spikes\gpui`의 의존 그래프에 대한 라이선스·출처 조사. Windows 대상 normal/build 그래프와 `Cargo.lock` 전체를 구분해, 라이선스별 패키지 수, 허용 목록(Apache-2.0, MIT, BSD, ISC, Zlib, Unicode) 밖의 라이선스와 해당 패키지, GPL 계열 유무, git 출처 목록을 적는다. 정책 파일은 아직 main에 없으니 T001 커밋(2ead586)의 `deny.toml`을 참고로 써도 된다. 허용 목록 밖 항목을 "실패"로 끝내지 말고 목록으로 남긴다(사용자에게 여쭐 재료다).

판정은 VERDICT 형식으로, S4·S5는 파일 경로만 알린다.
