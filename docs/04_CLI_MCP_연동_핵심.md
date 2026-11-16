# CLI/MCP 연동 핵심

Windows 기본 설치본: %LOCALAPPDATA%\hilbench\bin\hilbench.exe
선택 실행파일·CWD·버전을 고정하고 소스 내부 모듈 대신 공개 인터페이스를 쓴다.

## 1. 조회 예시

~~~powershell
$hilbenchExe = Join-Path $env:LOCALAPPDATA 'hilbench\bin\hilbench.exe'
& $hilbenchExe capabilities --json
& $hilbenchExe catalog --json
& $hilbenchExe kb status --json
& $hilbenchExe kb search 'CAN 수신 확인' --kind command --top-k 5 --json
& $hilbenchExe kb get 'cmd:ExpectCanRx' --json
& $hilbenchExe mcp serve --workspace 'C:\tc'
~~~

capabilities로 schema/features를 확인하고 버전만으로 지원을 추측하지 않는다.
catalog는 schema/tool/commands를 담으며 완전한 Params 타입 schema가 아니다.
MCP는 stdio 프로토콜이며 stdout에 일반 로그를 섞지 않는다.

## 2. JSON 구분

| 입력/출력 | 전달과 구조 |
|---|---|
| catalog --json | stdout, schema/tool/commands |
| KB --json | stdout, schema_version/ok/data 또는 error |
| MCP 도구 | 응답 envelope, schema_version/ok/data 또는 error |
| bench --json <path> | 최종 상태 파일, exit_code/status 등 |
| --progress-json <path> | 진행 파일, phase/current_tc/current_sequence 등 |

bench --json을 stdout JSON 옵션으로 해석하지 않는다.
필수 schema 오류/빈 stdout을 정상 기본값으로 채우지 않는다.

## 3. MCP 도구 흐름

1. hilbench_capabilities / hilbench_command_catalog 조회.
2. hilbench_kb_search → hilbench_kb_get으로 본문 확인.
3. hilbench_inspect_script에 {"path":"C:/tc/routing.csv"} 전달.
4. 입력 확정 후 hilbench_start_run 또는 hilbench_start_batch.
5. job_id 보관 → hilbench_get_job 조회 → terminal 확인.
6. hilbench_result_summary와 artifact/log 도구로 결과 확인.

inspect는 제한된 정적 검사이며 필수값·build·HW 준비를 보장하지 않는다.
Batch inspect는 모든 참조 script/include를 따라 검사하지 않는다.

## 4. 실행 요청 예시

~~~json
{
  "script": "C:/tc/routing.csv",
  "mode": "hardware",
  "bench_config": "C:/bench/config/bench_default.yaml",
  "elf_path": "C:/firmware/dut.elf",
  "report": "csv"
}
~~~

경로/이미지/준비는 실제 운영 입력이며 예시 자체가 실행 승인은 아니다.
Flash는 명시적 flash/bin_path 입력으로 구분하고 no_prereq와 함께 쓰지 않는다.
MCP mock은 물리 backend를 격리하며 지원 core/CAN 범위만 실행한다.
장비 명령의 mock 지원을 추측하지 않는다.

## 5. 응답과 작업 수명

~~~json
{"schema_version":1,"ok":true,"data":{"job_id":"<id>","status":"queued"}}
~~~

~~~json
{"schema_version":1,"ok":false,"error":{"code":"busy","message":"<사유>"}}
~~~

ok는 요청 성공이지 TC PASS가 아니다.
active: queued/running/cancelling, terminal: passed/failed/error/cancelled.
연결이 끊겨도 worker는 계속될 수 있어 동일 workspace/state-dir로 조회한다.
cancel_job은 취소 요청이며 강제 종료/부분 결과를 별도 처리한다.
응답 유실 후 무조건 start를 재전송해 중복 실행하지 않는다.
progress=100/reporting은 완료가 아니며 terminal·종료 코드·결과를 확인한다.
진행 JSON의 sequence는 기록 순번, current_sequence는 TC 슬롯 위치다.

## 6. 파일·충돌·오류

CLI 직접 실행은 shell 문자열 대신 argv, HILBENCH_BUSY_POLICY=fail을 쓴다.
MCP도 busy fail 정책을 사용하며 기존 실행을 자동 종료하지 않는다.
busy(4)는 상태 파일이 없을 수 있어 exit code/stderr를 함께 확인한다.
로그/아티팩트는 페이지와 next_offset/잘림을 처리한다.
외부 result_dir는 allowed root를 따르고 job_id와 동시에 전달하지 않는다.
invalid_request/not_found/unknown_job/access_denied 등의 원인을 표시한다.
연결 오류와 취소, 도구 오류와 TC 실패를 구분한다.

## 7. 검증 항목

- [ ] capabilities/catalog/KB/상태/진행 JSON을 구분한다.
- [ ] 한글·공백 경로를 argv로 전달한다.
- [ ] 검사 결과 revision과 잘림/문자열 오류를 처리한다.
- [ ] 재연결·취소·busy·중복 요청을 fixture로 검증한다.
- [ ] 결과 누락/미지원 schema를 PASS로 처리하지 않는다.

지원 도구와 인자는 대상 MCP 목록/KB 카드에서 확인한다.
