# UXR-W3O 수정 회차 1 보고 (주도 세션이 마지막 메시지를 줄여 옮김)
- rev: 25 | package: UXR-W3O | status: done
- branch: pkg/UXR-W3O | commit: 9a643da57ec7c6b87404a6d5b6c056e12e6c247c | gate: PASS

## 변경 요약
- F1 고침: 상세의 조작은 목록에서 고른 팩을 쓴다. 칸의 폴더는 설치 창의 검사와 설치에만 쓴다.
- F2 고침: 드라이버 자리의 재생 상대가 받은 `device.open`이 모두 `tunnel:conformance`인지 보는 시험.
- F3 고침: 준 인터프리터가 허용 기록과 다르면 두 경로와 함께 거부.
- F4 고침: 이름 든 변이 다섯마다 실패하는 시험.
- L1 사실이었고 고침: 엔진이 시험 스레드를 기다리지 않는다. 검토한 커밋의 `interactive.rs`로 되돌리면 새 시험이 실제 엔진에서 실패. 드라이버와 시뮬레이터 자리의 상대는 스스로 끝난다. 한계: 표준 입력의 끝을 무시하는 팩 프로그램은 남는다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
[test-gate] PASS (700 passed, 0 failed)
```
`0758410b5`의 첫 gate는 `엔진 세션이 열려 있음`으로 시험 둘이 실패(GATE-FIX가 고친 둘. 이 가지의 base에는 없음), 그 뒤 두 번 통과.

## 남은 것
- F5 보류(UXR-TAIL). 끊긴 시험의 작업 폴더 `conformance-work\<번호>`가 PC 저장소 아래에 남을 수 있다. 제품 `hbs-sim.exe`가 도는 중에 끊는 경우는 돌려 보지 않음. 소유자 확인: 고른 팩과 설치 창의 실물.

REPORT UXR-W3O 9a643da57ec7c6b87404a6d5b6c056e12e6c247c gate=PASS
