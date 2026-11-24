# S47-X 7단계 보고

- rev: 15 | package: S47-X | status: 진행 중
- branch: pkg/S47-X | commit: 382716689b62e01854bcc95dc101fd75de7974bd | gate: PASS

## 변경 요약

판정 84절의 언어와 구조 작성 행을 포함한 plan-7.md를 작성했다. 6단계 지식 서버의 정적 계산 판정은 report-6.md에 있다.

S7-CX에서 내보내기 판과 JUnit·CSV 기준을 커밋했다. 판정 85.4에 따라 6단계 병합에 포함되고 7단계 검토에서 본다.

S7-N1. completed_simulation_without_judging_lines_is_skipped_and_preserves_zero_checks와 every_bench_verdict_keeps_source_checks_reason_and_reported_capability가 여덟 판정, JUnit·CSV 바이트와 검증 수준을 손 기준과 대조했다. record_failures_are_run_level_and_raw_values_are_never_sanitized_into_another_title은 미완·제어 상실, XML 제어 문자와 줄바꿈 보존을 검증했다.

S7-L. 로컬 pre-pivot의 세 크레이트, 현재 위치와 이력을 확인했다. 옛 문서 19개와 작업공간 제외 줄을 제거했다. 작업 트리에 legacy 경로가 없으며 원격 태그와 tools 정책의 병합 정리는 주도 세션 몫이다.

S7-GP. 1만 줄 153896바이트, 1280×800·1120×720, 창 없는 디버그 빌드. R1 p95 원문 12.870 ms, 단계 카드 17.735 ms, 다이어그램 15.579 ms(각 24). R2 키 28.415 ms, 한글 조합 30.340 ms(각 24). R3 현재 계획 303.275 ms(24). R4 첫 프레임 42.158 ms·첫 계획 209.099 ms(각 1). R5 크기 변경 33.353 ms(72). release·GPU·실물 IME는 별도 확인 대상이다.

## 수용 기준별 근거

- ACC-7.1. 옛 세 크레이트는 현재 제품 작업공간에 있다. 나머지 파일 제거와 병합 쪽 정책 정리가 남았다.
- ACC-7.2. 내보내기, 성능 예제, 최종 문서와 release 측정이 열려 있다.
- ACC-7.3. 소유자 확인 필요(장비 없음).
- ACC-7.4. 가린 탐침 보고와 소유자 확인 뒤 공개 안정 선언.
- ACC-7.5. 기본 영어, 설정 키, 영·한 상태 쌍의 계약과 두 창의 설정 전파는 6단계 커밋이 검증했다. 기존 화면과 CLI 검증을 이 단계에서 잇는다.
- ACC-7.6. 빈 프로젝트에서 키보드로 작성한 원문, 저장, 취소, 삭제·복제·이동과 되돌리기는 6단계 시험이 통과했다. 같은 원문의 시뮬레이션 연결이 남았다.

## 설계 결정과 이유

열린 결정 OD-7.1~7.13의 근거는 plan-7.md에 있다. 내보내기는 기존 기록을 fold한 결과를 사용하는 명령줄 진입점이다. 장비나 실제 AI를 실행하지 않는다.

## gate 출력

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)

## 계약과 다른 점, 남은 것

소유자 확인표에는 주 창·설정 창·대화·검토·기록의 즉시 언어 전환, IME 조합, 두 언어에서 작성·저장·실행하는 흐름이 있다. 실장비 능력과 R6의 실물 프레임은 소유자 확인 필요다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

지식 서버의 정적 계산 의존 경로는 6단계 보고에 적었다. 병합 때 tools의 legacy 경로 예외와 소유자 확인표, 사용자 설명서와 보호된 설계·ADR 링크, 등록부와 수용 상태 칸을 정리해야 한다.
