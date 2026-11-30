# BB2-FN 검토

- reviewed_commit: 66de98ec3643a2cb5a395f34b236bf008c437ae1 | base: a603a55fd4df162b2ea5e4a10bb3bb412704f61c | verdict: 수정 필요
- branch: pkg/BB2-FN | Instruction-Rev: 21 | 제품 변경·커밋 없음

**차단 2건, 주요 4건.** AI 팩 목록의 프로젝트 밖 경로 공개(F1)와 생성 실패 정리 중 다른 파일 삭제 가능성(F2)은 코드에서 확인했다. 큰 기록의 페이지가 같은 위치를 반복하는 문제(F3)와 이미지 바꿔치기 설명의 예외(F5)는 실행으로 확인했다. 앱 전경에서 일어나는 대량 처리(F4), 간헐 실패 시험의 시작 타이밍 의존(F6)도 남는다.

## A. 블랙박스 검증

요구·기능 사양, 설명서, 설계 6·7·8·16장, 준비 문서와 관련 계약에서 먼저 기대를 적고, 제품 소스와 기존 시험을 열기 전에 다음 관찰을 마쳤다. 표의 경로는 검증 폴더 기준이다. 같은 행에서 고른 파일과 프로필은 argv의 별개 인자다. 예비 입력이 의도한 분기에 도달하지 않았던 경우에는 실제로 도달한 후속 행을 따로 적었다. [사전 기대와 인자](../../../g2/target/bb2/before.jsonl) · [개별 관찰](../../../g2/target/bb2/results.jsonl) · [설정 11의 독립 시험](../../../g2/target/bb2/settings/tests/read.rs)

| # | 근거(문서와 절) | 기대 | 한 것(입력, 명령) | 관찰 | 판정(맞음 · 어긋남 · 확인 못함) |
|---|---|---|---|---|---|
| 1 | 준비 §4·6 | Rust 1.98.1 / x86_64-pc-windows-msvc | PowerShell ops/env.ps1 | 두 값 일치 | 맞음 |
| 2 | 준비 §11 | 같은 툴체인과 호스트 | cmd.exe /d /c ops\env.cmd | env OK, 두 값 일치 | 맞음 |
| 3 | 준비 §11 | 인자 없는 확인은 준비 항목을 점검하고 READY면 0 | cmd.exe /d /c ops\setup.cmd | [setup] READY: everything above is in place | 맞음 |
| 4 | 준비 §6 | 토큰을 거쳐 CLI·조작 서버 생성 | tools/cargo.ps1 build --offline --locked -p hbs_cli -p hbs_control_mcp | 종료 0. 이 debug 바이너리로 A의 CLI·MCP 확인 | 맞음 |
| 5 | 준비 §11 | 같은 토큰 규칙으로 시뮬레이터 생성 | tools/cargo.cmd build --offline --locked -p hbs_simhost | 종료 0. CLI와 같은 설치 자리에서 모의 실행 | 맞음 |
| 6 | 준비 §6, 실행 구조 §6.3 | release 제품 exe 여섯과 packs·templates 배치 | ops/build-app.ps1 | 종료 0, [build-app] OK. 파일별 SHA-256 기록 | 맞음 |
| 7 | 준비 §11, 실행 구조 §6.3 | CMD도 같은 release 배치를 생성 | ops/build-app.cmd | 종료 0, [build-app] OK. 파일별 SHA-256 기록 | 맞음 |
| 8 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | stdout 12줄과 문서가 명시한 글 일치, stderr 비어 있음 | hbs --lang en help | 종료 0, stderr 비어 있음. stdout 12줄 전체가 설명서 영어 블록과 일치. | 맞음 |
| 9 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | stdout 12줄과 문서가 명시한 글 일치, stderr 비어 있음 | hbs --lang en --help | 종료 0, stderr 비어 있음. stdout 12줄 전체가 설명서 영어 블록과 일치. | 맞음 |
| 10 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 명령 생략 오류 문구와 run 사용법, 2 | hbs --lang en | 종료 2. hbs: missing command. Available commands: run, fmt, check, plan, export, engine, pack, probe, safe, permit, help / Usage… | 맞음 |
| 11 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 오류 2, 문서의 첫 줄 hbs: argument specified twice: --dut | hbs --lang en plan 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --dut 한글 예제\board.dut.toml | 종료 2. hbs: argument specified twice: --dut / Usage: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id or title>]... [--tag… | 맞음 |
| 12 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 오류 2, 문서의 첫 줄 hbs: invalid value for --format: lines | hbs --lang en export 한글 예제 --format lines | 종료 2. hbs: invalid value for --format: lines / Usage: hbs export <run-folder> --format junit\|csv\|csv-lines | 맞음 |
| 13 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 오류 2, 문서의 첫 줄 hbs: two test files supplied. plan accepts one test file | hbs --lang en plan 한글 예제\welcome.hbt 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: two test files supplied. plan accepts one test file / Usage: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id… | 맞음 |
| 14 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 오류 2, 문서의 첫 줄 hbs: conflicting arguments: --simulated, --arm | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\n --arm sample | 종료 2. hbs: conflicting arguments: --simulated, --arm / Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated \|… | 맞음 |
| 15 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 없는 장비 명령은 장비를 열기 전에 사용법 오류 2 | hbs --lang en probe | 종료 2. hbs: missing argument: --bench / Usage: hbs probe --bench <file> [--redacted] | 맞음 |
| 16 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 없는 장비 명령은 장비를 열기 전에 사용법 오류 2 | hbs --lang en safe | 종료 2. hbs: missing argument: --bench / Usage: hbs safe --bench <file> | 맞음 |
| 17 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 유효 입력 0, 진단과 stdout 비어 있음 | hbs --lang en check 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml | 종료 0. 두 출력 모두 비어 있음 | 맞음 |
| 18 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 계획 글 hbs-plan 1, 종료 0 | hbs --lang en plan 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml | 종료 0. stdout 첫 줄 hbs-plan 1. | 맞음 |
| 19 | 설명서 「hbs run」「종료 코드」 | 첫 줄 DUT board, Welcome banner 통과, 기록 경로와 종료 0 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\quick-en | 종료 0. [Simulation run] DUT profile: board / [Simulation run] Passed: Welcome banner | 맞음 |
| 20 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 0·빈 테스트 | hbs --lang en check 한글 예제\empty.hbt --dut 한글 예제\board.dut.toml | 종료 0. [Static check] No tests checked | 맞음 |
| 21 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 0·빈 테스트 | hbs --lang en plan 한글 예제\empty.hbt --dut 한글 예제\board.dut.toml | 종료 0. hbs-plan 1 / file 0 sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 / profile board / scope 0 | 맞음 |
| 22 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 1·unresolved 위치 | hbs --lang en check 한글 예제\unknown.hbt --dut 한글 예제\board.dut.toml | 종료 1. 한글 예제\unknown.hbt:4:8 unresolved Unresolved. The registry or type does not declare this name. Execution is unavailable. | 맞음 |
| 23 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 1·unresolved 위치 | hbs --lang en plan 한글 예제\unknown.hbt --dut 한글 예제\board.dut.toml | 종료 1. 한글 예제\unknown.hbt:4:8 unresolved Unresolved. The registry or type does not declare this name. Execution is unavailable. | 맞음 |
| 24 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang en check 한글 예제\welcome.hbt --dut 한글 예제\bad.dut.toml | 종료 2. hbs: 한글 예제\bad.dut.toml:2:1: invalid TOML: invalid array / expected `]` /   2 \|  | 맞음 |
| 25 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang en plan 한글 예제\welcome.hbt --dut 한글 예제\bad.dut.toml | 종료 2. hbs: 한글 예제\bad.dut.toml:2:1: invalid TOML: invalid array / expected `]` /   2 \|  | 맞음 |
| 26 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang en check 한글 예제\welcome.hbt --dut 한글 예제\missing.dut.toml | 종료 2. hbs: 한글 예제\missing.dut.toml: could not read file: 지정된 파일을 찾을 수 없습니다. (os error 2) | 맞음 |
| 27 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang en plan 한글 예제\welcome.hbt --dut 한글 예제\missing.dut.toml | 종료 2. hbs: 한글 예제\missing.dut.toml: could not read file: 지정된 파일을 찾을 수 없습니다. (os error 2) | 맞음 |
| 28 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 1 | hbs --lang en check no-pack\welcome.hbt --dut no-pack\board.dut.toml | 종료 1. hbs: pack absent: no version matches pin =0.1.0 | 맞음 |
| 29 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 1 | hbs --lang en plan no-pack\welcome.hbt --dut no-pack\board.dut.toml | 종료 1. hbs: pack absent: no version matches pin =0.1.0 | 맞음 |
| 30 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 0·명시 경로 적재 | hbs --lang en check 한글 예제\upper.HBT --dut 한글 예제\board.dut.toml | 종료 0. 두 출력 모두 비어 있음 | 맞음 |
| 31 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 0·명시 경로 적재 | hbs --lang en plan 한글 예제\upper.HBT --dut 한글 예제\board.dut.toml | 종료 0. hbs-plan 1 / file 0 sha256:cdd44a2b9ed56843e3dbcfa32e24c0b13e930dcf3e2bf65856f0d5983b359089 / profile board / role uart… | 맞음 |
| 32 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang en check 한글 예제\invalid.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\invalid.hbt:2:3: invalid UTF-8: \xFF | 맞음 |
| 33 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang en plan 한글 예제\invalid.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\invalid.hbt:2:3: invalid UTF-8: \xFF | 맞음 |
| 34 | 설명서 「hbs run」「종료 코드」 | 종료 3 및 hbs: no tests. Simulator was not started | hbs --lang en run 한글 예제\empty.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\emptyen | 종료 3. hbs: no tests. Simulator was not started | 맞음 |
| 35 | 설명서 「hbs run」「종료 코드」 | 종료 3 및 hbs: no tests matched the selection (--test, --tag) | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\selectionen --tag absent | 종료 3. hbs: no tests matched the selection (--test, --tag) | 맞음 |
| 36 | 설명서 「hbs run」「종료 코드」 | 종료 2 및 [Preflight] | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\verifieden --require verified | 종료 2. hbs: [Preflight] verification-unavailable: --require verified (no driver of this run is verified on real equipment: this… | 맞음 |
| 37 | 설명서 「hbs run」「종료 코드」 | 종료 2 및 the profile declares no image x | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\unknownimageen --image x=한글 예제\replacement.bin | 종료 2. hbs: --image: Unavailable (the profile declares no image x) | 맞음 |
| 38 | 설명서 「hbs run」「종료 코드」 | 선언한 app의 바꿔치기 인자를 받아 예제가 실행됨 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\image.dut.toml --simulated --out runs\imageen --image app=한글 예제\replacement.bin | 종료 0. [Simulation run] DUT profile: image / [Simulation run] Passed: Welcome banner / Record: runs\imageen\20261130T043757Z-00… | 맞음 |
| 39 | 설명서 「hbs run」「종료 코드」 | 종료 1 및 No verdict: Nothing judged | hbs --lang en run family\tests\negatives.hbt --dut family\duts\nova_a.dut.toml --simulated --out runs\negativeen | Deliberate current failure와 Line that never comes 실패, Nothing judged 판정 없음. 종료 1. | 맞음 |
| 40 | 설명서 「hbs run」「종료 코드」 | 종료 1 및 No operator | hbs --lang en run 한글 예제\person.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\personen | 두 테스트 모두 Indeterminate (No operator)로 종료 1. | 맞음 |
| 41 | 설명서 「hbs run」「종료 코드」 | 종료 0 및 Welcome banner | hbs --lang en run 한글 예제\upper.HBT --dut 한글 예제\board.dut.toml --simulated --out runs\capsen | 종료 0. [Simulation run] DUT profile: board / [Simulation run] Passed: Welcome banner / Record: runs\capsen\20261130T043758Z-000… | 맞음 |
| 42 | 설명서 「hbs run」「종료 코드」 | 종료 2 및 unresolved | hbs --lang en run 한글 예제\unknown.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\unresolveden | 종료 2. 한글 예제\unknown.hbt:4:8 unresolved Unresolved. The registry or type does not declare this name. Execution is unavailable.… | 맞음 |
| 43 | 설명서 「hbs run」「종료 코드」 | 기록 폴더를 만들 수 없어 4 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out 한글 예제\output-file | 종료 4. hbs: 한글 예제\output-file: could not create: 파일이 이미 있으므로 만들 수 없습니다. (os error 183) | 맞음 |
| 44 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 0 | hbs --lang en run family\tests\listed.hbt --dut family\duts\nova_a.dut.toml --dut family\duts\orion.dut.toml --test family --simulated --out runs\multien | nova_a 0, orion 3. 각 프로필의 요약 뒤 전체 0. | 맞음 |
| 45 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 2 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\missing.dut.toml --dut 한글 예제\board.dut.toml --simulated --out runs\mixeden | 없는 프로필이 있어도 board를 실행하고 최종 2. | 맞음 |
| 46 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 0 | hbs --lang en run family\tests\all_boards.hbt family\tests\negatives.hbt --dut family\duts\nova_a.dut.toml --test boot_idle --test Nothing judged --tag smoke --tag negative --simulated --out runs\filesen | Boot and idle current와 Nothing judged만 실행, 종료 0. | 맞음 |
| 47 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 0 | hbs --lang en check family\tests\listed.hbt --dut family\duts\nova_a.dut.toml --dut family\duts\orion.dut.toml --test family | 종료 0. hbs: DUT profile 1/2: family\duts\nova_a.dut.toml / hbs: DUT profile 2/2: family\duts\orion.dut.toml | 맞음 |
| 48 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 2 | hbs --lang en check 한글 예제\welcome.hbt --dut 한글 예제\missing.dut.toml --dut 한글 예제\board.dut.toml | 없는 프로필의 적재 오류 뒤에 다음 프로필을 검사, 최종 2. | 맞음 |
| 49 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 0 | hbs --lang en check family\tests\all_boards.hbt family\tests\negatives.hbt --dut family\duts\nova_a.dut.toml --test boot_idle --test Nothing judged --tag smoke --tag negative | 종료 0. 두 출력 모두 비어 있음 | 맞음 |
| 50 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 장비 없는 벤치 정적 검사 종료 0 | hbs --lang en check --bench 한글 예제\desk.bench.toml | 종료 0. [Static check] No DUT profiles checked | 맞음 |
| 51 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 장비 없는 벤치 정적 검사 종료 1 | hbs --lang en check --bench 한글 예제\other.bench.toml | 종료 1. 한글 예제\other.bench.toml:2:8 error[name-mismatch] name: The name differs from the file or folder name. | 맞음 |
| 52 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 장비 없는 벤치 정적 검사 종료 2 | hbs --lang en check --bench 한글 예제\absent.bench.toml | 종료 2. hbs: 한글 예제\absent.bench.toml: could not read file: 지정된 파일을 찾을 수 없습니다. (os error 2) | 맞음 |
| 53 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang en fmt 한글 예제\big.hbt --check | 종료 2. hbs: 한글 예제\big.hbt: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes | 맞음 |
| 54 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang en check 한글 예제\big.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\big.hbt: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes | 맞음 |
| 55 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang en plan 한글 예제\big.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\big.hbt: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes | 맞음 |
| 56 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang en run 한글 예제\big.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\biglim | 종료 2. hbs: 한글 예제\big.hbt: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes | 맞음 |
| 57 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang en fmt 한글 예제\line.hbt --check | 종료 2. hbs: 한글 예제\line.hbt: could not read file: Unavailable (input limit): line 1 is 65537 bytes, limit 65536 bytes | 맞음 |
| 58 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang en check 한글 예제\line.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\line.hbt: could not read file: Unavailable (input limit): line 1 is 65537 bytes, limit 65536 bytes | 맞음 |
| 59 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang en plan 한글 예제\line.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\line.hbt: could not read file: Unavailable (input limit): line 1 is 65537 bytes, limit 65536 bytes | 맞음 |
| 60 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang en run 한글 예제\line.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\linelim | 종료 2. hbs: 한글 예제\line.hbt: could not read file: Unavailable (input limit): line 1 is 65537 bytes, limit 65536 bytes | 맞음 |
| 61 | hbs_cli §19, 설명서 「종료 코드」 | 쓰기 전 거절 2 | hbs --lang en fmt 한글 예제\upper.HBT --check | 종료 2. hbs: expected an .hbt file: 한글 예제\upper.HBT / Usage: hbs fmt <file.hbt>... [--check] | 맞음 |
| 62 | hbs_cli §19, 설명서 「종료 코드」 | 쓰기 전 거절 2 | hbs --lang en fmt 한글 예제\invalid.hbt --check | 종료 2. hbs: 한글 예제\invalid.hbt:2:3: invalid UTF-8: \xFF | 맞음 |
| 63 | hbs_cli §19, 설명서 「종료 코드」 | 종료 1 및 BOM·혼합 줄끝·내용 바이트 비교 | hbs --lang en fmt 한글 예제\mixed-en.hbt --check | 원문 꼬리 공백만 주어 0, 원래 바이트 유지. 이 입력은 서식 변경 조건을 만들지 못함. spacing 손 기준으로 다시 확인. | 확인 못함 |
| 64 | hbs_cli §19, 설명서 「종료 코드」 | 종료 0 및 BOM·혼합 줄끝·내용 바이트 비교 | hbs --lang en fmt 한글 예제\mixed-en.hbt | 원문 꼬리 공백만 주어 0, 원래 바이트 유지. 이 입력은 서식 변경 조건을 만들지 못함. spacing 손 기준으로 다시 확인. | 확인 못함 |
| 65 | hbs_cli §19, 설명서 「종료 코드」 | 종료 0 및 BOM·혼합 줄끝·내용 바이트 비교 | hbs --lang en fmt 한글 예제\mixed-en.hbt --check | 원문 꼬리 공백만 주어 0, 원래 바이트 유지. 이 입력은 서식 변경 조건을 만들지 못함. spacing 손 기준으로 다시 확인. | 확인 못함 |
| 66 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 0·목록 또는 오류·확인 취소 | hbs --lang en pack list family | 종료 0. stdout 2줄, stderr 0줄 | 맞음 |
| 67 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 0·목록 또는 오류·확인 취소 | hbs --lang en permit list --format csv | 종료 0. stdout 1줄, stderr 0줄 | 맞음 |
| 68 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 2·목록 또는 오류·확인 취소 | hbs --lang en permit list --format other | 종료 2. stdout 0줄, stderr 2줄 | 맞음 |
| 69 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 2·목록 또는 오류·확인 취소 | hbs --lang en pack test 한글 예제\unknown | 종료 2. hbs: Pack 한글 예제\unknown: Unavailable (지정된 파일을 찾을 수 없습니다. (os error 2)) | 맞음 |
| 70 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 2·목록 또는 오류·확인 취소 | hbs --lang en pack enable 한글 예제\unknown | 종료 2. hbs: Pack 한글 예제\unknown: Unavailable (지정된 파일을 찾을 수 없습니다. (os error 2)) | 맞음 |
| 71 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 1·목록 또는 오류·확인 취소 | hbs --lang en pack enable family\.hbstudio\packs\lab | 인터프리터 선언이 있는 lab 팩에서 경로 미지정으로 먼저 2. 프로젝트 위치의 기술 파일 팩으로 EOF를 다시 확인. | 확인 못함 |
| 72 | 설명서 「hbs engine」, 계약 hbs_wire §25 | 제어 EOF 0 | hbs --lang en engine | 종료 0. 두 출력 모두 비어 있음 | 맞음 |
| 73 | 설명서 「hbs engine」, 계약 hbs_wire §25 | 잘못된 제어 줄 2 및 현지화된 엔진 진단 | hbs --lang en engine | 종료 2. hbs: Engine control: Unavailable (Transport message: decode JSON-RPC · expected ident at line 1 column 2) | 맞음 |
| 74 | 설명서 「hbs engine」, 계약 hbs_wire §25 | 지원 밖 초기화 판 거절 2 | hbs --lang en engine | 지원하지 않는 판 99로 초기화하면 엔진 종료 2. | 맞음 |
| 75 | 설명서 「hbs export」, FS-EXE-4 | 정상 기록을 junit로 출력, 종료 0 | hbs --lang en export runs\quick-en\20261130T043755Z-00000001 --format junit | 정상 기록의 XML을 stdout에 반환, 종료 0. 두 언어의 바이트 대조는 exportbytes 행. | 맞음 |
| 76 | 설명서 「hbs export」, FS-EXE-4 | 꼬리 없는 기록은 내보내기 0 및 표준 오류에 미완 경고 | hbs --lang en export truncateden --format junit | 종료 0, 읽을 수 있는 온전한 줄을 출력하고 stderr에 꼬리 누락 경고. | 맞음 |
| 77 | 설명서 「hbs export」, FS-EXE-4 | 유효한 머리가 없는 기록 2 | hbs --lang en export truncateden --format junit | 온전한 JSON 머리가 없는 기록, 종료 2. | 맞음 |
| 78 | 설명서 「hbs export」, FS-EXE-4 | 정상 기록을 csv로 출력, 종료 0 | hbs --lang en export runs\quick-en\20261130T043755Z-00000001 --format csv | 정상 기록을 CSV로 반환, 종료 0. 열·바이트 대조는 exportbytes 행. | 맞음 |
| 79 | 설명서 「hbs export」, FS-EXE-4 | 꼬리 없는 기록은 내보내기 0 및 표준 오류에 미완 경고 | hbs --lang en export truncateden --format csv | 종료 0, 읽을 수 있는 온전한 줄을 출력하고 stderr에 꼬리 누락 경고. | 맞음 |
| 80 | 설명서 「hbs export」, FS-EXE-4 | 유효한 머리가 없는 기록 2 | hbs --lang en export truncateden --format csv | 온전한 JSON 머리가 없는 기록, 종료 2. | 맞음 |
| 81 | 설명서 「hbs export」, FS-EXE-4 | 정상 기록을 csv-lines로 출력, 종료 0 | hbs --lang en export runs\quick-en\20261130T043755Z-00000001 --format csv-lines | 정상 기록을 CSV로 반환, 종료 0. 열·바이트 대조는 exportbytes 행. | 맞음 |
| 82 | 설명서 「hbs export」, FS-EXE-4 | 꼬리 없는 기록은 내보내기 0 및 표준 오류에 미완 경고 | hbs --lang en export truncateden --format csv-lines | 종료 0, 읽을 수 있는 온전한 줄을 출력하고 stderr에 꼬리 누락 경고. | 맞음 |
| 83 | 설명서 「hbs export」, FS-EXE-4 | 유효한 머리가 없는 기록 2 | hbs --lang en export truncateden --format csv-lines | 온전한 JSON 머리가 없는 기록, 종료 2. | 맞음 |
| 84 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | stdout 12줄과 문서가 명시한 글 일치, stderr 비어 있음 | hbs --lang ko help | 종료 0, stderr 비어 있음. 12줄 중 설명서가 전문을 제시한 첫 두 줄과 export 줄이 글자 단위로 일치. | 맞음 |
| 85 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | stdout 12줄과 문서가 명시한 글 일치, stderr 비어 있음 | hbs --lang ko --help | 종료 0, stderr 비어 있음. 12줄 중 설명서가 전문을 제시한 첫 두 줄과 export 줄이 글자 단위로 일치. | 맞음 |
| 86 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 명령 생략 오류 문구와 run 사용법, 2 | hbs --lang ko | 종료 2. hbs: 명령이 없다. 명령은 run, fmt, check, plan, export, engine, pack, probe, safe, permit, help이다 / 사용법: hbs run <test.hbt>... (… | 맞음 |
| 87 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 오류 2, 문서의 첫 줄 hbs: 두 번 쓴 인자: --dut | hbs --lang ko plan 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --dut 한글 예제\board.dut.toml | 종료 2. hbs: 두 번 쓴 인자: --dut / 사용법: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태그>]... | 맞음 |
| 88 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 오류 2, 문서의 첫 줄 hbs: --format의 값이 올바르지 않다: lines | hbs --lang ko export 한글 예제 --format lines | 종료 2. hbs: --format의 값이 올바르지 않다: lines / 사용법: hbs export <실행 폴더> --format junit\|csv\|csv-lines | 맞음 |
| 89 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 오류 2, 문서의 첫 줄 hbs: 테스트 파일이 둘이다. plan은 테스트 파일 하나를 받는다 | hbs --lang ko plan 한글 예제\welcome.hbt 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 테스트 파일이 둘이다. plan은 테스트 파일 하나를 받는다 / 사용법: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태… | 맞음 |
| 90 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 오류 2, 문서의 첫 줄 hbs: 함께 쓸 수 없는 인자: --simulated, --arm | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\n --arm sample | 종료 2. hbs: 함께 쓸 수 없는 인자: --simulated, --arm / 사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated \| --bench <파일… | 맞음 |
| 91 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 없는 장비 명령은 장비를 열기 전에 사용법 오류 2 | hbs --lang ko probe | 종료 2. hbs: 빠진 인자: --bench / 사용법: hbs probe --bench <파일> [--redacted] | 맞음 |
| 92 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 인자 없는 장비 명령은 장비를 열기 전에 사용법 오류 2 | hbs --lang ko safe | 종료 2. hbs: 빠진 인자: --bench / 사용법: hbs safe --bench <파일> | 맞음 |
| 93 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 유효 입력 0, 진단과 stdout 비어 있음 | hbs --lang ko check 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml | 종료 0. 두 출력 모두 비어 있음 | 맞음 |
| 94 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 계획 글 hbs-plan 1, 종료 0 | hbs --lang ko plan 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml | 종료 0. stdout 첫 줄 hbs-plan 1. | 맞음 |
| 95 | 설명서 「hbs run」「종료 코드」 | 첫 줄 DUT board, Welcome banner 통과, 기록 경로와 종료 0 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\quick-ko | 종료 0. [시뮬레이션 실행] DUT 프로필: board / [시뮬레이션 실행] 통과: Welcome banner | 맞음 |
| 96 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 0·빈 테스트 | hbs --lang ko check 한글 예제\empty.hbt --dut 한글 예제\board.dut.toml | 종료 0. [정적 검사] 검사한 테스트 없음 | 맞음 |
| 97 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 0·빈 테스트 | hbs --lang ko plan 한글 예제\empty.hbt --dut 한글 예제\board.dut.toml | 종료 0. hbs-plan 1 / file 0 sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 / profile board / scope 0 | 맞음 |
| 98 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 1·unresolved 위치 | hbs --lang ko check 한글 예제\unknown.hbt --dut 한글 예제\board.dut.toml | 종료 1. 한글 예제\unknown.hbt:4:8 unresolved 풀리지 않음: 레지스트리나 타입에 이 이름이 없다. 줄은 그대로 두고 실행은 거부한다 | 맞음 |
| 99 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 1·unresolved 위치 | hbs --lang ko plan 한글 예제\unknown.hbt --dut 한글 예제\board.dut.toml | 종료 1. 한글 예제\unknown.hbt:4:8 unresolved 풀리지 않음: 레지스트리나 타입에 이 이름이 없다. 줄은 그대로 두고 실행은 거부한다 | 맞음 |
| 100 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang ko check 한글 예제\welcome.hbt --dut 한글 예제\bad.dut.toml | 종료 2. hbs: 한글 예제\bad.dut.toml:2:1: TOML이 아니다: invalid array / expected `]` /   2 \|  | 맞음 |
| 101 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang ko plan 한글 예제\welcome.hbt --dut 한글 예제\bad.dut.toml | 종료 2. hbs: 한글 예제\bad.dut.toml:2:1: TOML이 아니다: invalid array / expected `]` /   2 \|  | 맞음 |
| 102 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang ko check 한글 예제\welcome.hbt --dut 한글 예제\missing.dut.toml | 종료 2. hbs: 한글 예제\missing.dut.toml: 파일을 읽지 못했다: 지정된 파일을 찾을 수 없습니다. (os error 2) | 맞음 |
| 103 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang ko plan 한글 예제\welcome.hbt --dut 한글 예제\missing.dut.toml | 종료 2. hbs: 한글 예제\missing.dut.toml: 파일을 읽지 못했다: 지정된 파일을 찾을 수 없습니다. (os error 2) | 맞음 |
| 104 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 1 | hbs --lang ko check no-pack\welcome.hbt --dut no-pack\board.dut.toml | 종료 1. hbs: 팩 absent: 고정 =0.1.0에 맞는 팩이 없다 | 맞음 |
| 105 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 1 | hbs --lang ko plan no-pack\welcome.hbt --dut no-pack\board.dut.toml | 종료 1. hbs: 팩 absent: 고정 =0.1.0에 맞는 팩이 없다 | 맞음 |
| 106 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 0·명시 경로 적재 | hbs --lang ko check 한글 예제\upper.HBT --dut 한글 예제\board.dut.toml | 종료 0. 두 출력 모두 비어 있음 | 맞음 |
| 107 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 0·명시 경로 적재 | hbs --lang ko plan 한글 예제\upper.HBT --dut 한글 예제\board.dut.toml | 종료 0. hbs-plan 1 / file 0 sha256:cdd44a2b9ed56843e3dbcfa32e24c0b13e930dcf3e2bf65856f0d5983b359089 / profile board / role uart… | 맞음 |
| 108 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang ko check 한글 예제\invalid.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\invalid.hbt:2:3: UTF-8이 아니다: \xFF | 맞음 |
| 109 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 종료 2 | hbs --lang ko plan 한글 예제\invalid.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\invalid.hbt:2:3: UTF-8이 아니다: \xFF | 맞음 |
| 110 | 설명서 「hbs run」「종료 코드」 | 종료 3 및 hbs: 테스트가 없다. 시뮬레이터를 띄우지 않았다 | hbs --lang ko run 한글 예제\empty.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\emptyko | 종료 3. hbs: 테스트가 없다. 시뮬레이터를 띄우지 않았다 | 맞음 |
| 111 | 설명서 「hbs run」「종료 코드」 | 종료 3 및 hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\selectionko --tag absent | 종료 3. hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다 | 맞음 |
| 112 | 설명서 「hbs run」「종료 코드」 | 종료 2 및 [사전 점검] | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\verifiedko --require verified | 종료 2. hbs: [사전 점검] verification-unavailable: --require verified (이 실행의 드라이버 가운데 실장비에서 검증된 것이 없다. 이 판이 기록하는 수준은 선언됨과 자기 시뮬레이션과… | 맞음 |
| 113 | 설명서 「hbs run」「종료 코드」 | 종료 2 및 프로필에 없는 이미지: x | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\unknownimageko --image x=한글 예제\replacement.bin | 종료 2. hbs: --image: 쓸 수 없음(프로필에 없는 이미지: x) | 맞음 |
| 114 | 설명서 「hbs run」「종료 코드」 | 선언한 app의 바꿔치기 인자를 받아 예제가 실행됨 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\image.dut.toml --simulated --out runs\imageko --image app=한글 예제\replacement.bin | 종료 0. [시뮬레이션 실행] DUT 프로필: image / [시뮬레이션 실행] 통과: Welcome banner / 기록: runs\imageko\20261130T043804Z-00000001 | 맞음 |
| 115 | 설명서 「hbs run」「종료 코드」 | 종료 1 및 판정 없음: Nothing judged | hbs --lang ko run family\tests\negatives.hbt --dut family\duts\nova_a.dut.toml --simulated --out runs\negativeko | Deliberate current failure와 Line that never comes 실패, Nothing judged 판정 없음. 종료 1. | 맞음 |
| 116 | 설명서 「hbs run」「종료 코드」 | 종료 1 및 운영자 없음 | hbs --lang ko run 한글 예제\person.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\personko | 두 테스트 모두 판정 불가(운영자 없음)로 종료 1. | 맞음 |
| 117 | 설명서 「hbs run」「종료 코드」 | 종료 0 및 Welcome banner | hbs --lang ko run 한글 예제\upper.HBT --dut 한글 예제\board.dut.toml --simulated --out runs\capsko | 종료 0. [시뮬레이션 실행] DUT 프로필: board / [시뮬레이션 실행] 통과: Welcome banner / 기록: runs\capsko\20261130T043805Z-00000001 | 맞음 |
| 118 | 설명서 「hbs run」「종료 코드」 | 종료 2 및 unresolved | hbs --lang ko run 한글 예제\unknown.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\unresolvedko | 종료 2. 한글 예제\unknown.hbt:4:8 unresolved 풀리지 않음: 레지스트리나 타입에 이 이름이 없다. 줄은 그대로 두고 실행은 거부한다 / hbs: 정적 검사가 계획을 거부했다(진단 1개). 테스트를 돌리지 않았다 | 맞음 |
| 119 | 설명서 「hbs run」「종료 코드」 | 기록 폴더를 만들 수 없어 4 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\board.dut.toml --simulated --out 한글 예제\output-file | 종료 4. hbs: 한글 예제\output-file: 만들지 못했다: 파일이 이미 있으므로 만들 수 없습니다. (os error 183) | 맞음 |
| 120 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 0 | hbs --lang ko run family\tests\listed.hbt --dut family\duts\nova_a.dut.toml --dut family\duts\orion.dut.toml --test family --simulated --out runs\multiko | nova_a 0, orion 3. 각 프로필의 요약 뒤 전체 0. | 맞음 |
| 121 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 2 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\missing.dut.toml --dut 한글 예제\board.dut.toml --simulated --out runs\mixedko | 없는 프로필이 있어도 board를 실행하고 최종 2. | 맞음 |
| 122 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 0 | hbs --lang ko run family\tests\all_boards.hbt family\tests\negatives.hbt --dut family\duts\nova_a.dut.toml --test boot_idle --test Nothing judged --tag smoke --tag negative --simulated --out runs\filesko | Boot and idle current와 Nothing judged만 실행, 종료 0. | 맞음 |
| 123 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 0 | hbs --lang ko check family\tests\listed.hbt --dut family\duts\nova_a.dut.toml --dut family\duts\orion.dut.toml --test family | 종료 0. hbs: DUT 프로필 1/2: family\duts\nova_a.dut.toml / hbs: DUT 프로필 2/2: family\duts\orion.dut.toml | 맞음 |
| 124 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 2 | hbs --lang ko check 한글 예제\welcome.hbt --dut 한글 예제\missing.dut.toml --dut 한글 예제\board.dut.toml | 없는 프로필의 적재 오류 뒤에 다음 프로필을 검사, 최종 2. | 맞음 |
| 125 | 설명서 「멀티 프로필로 보드 계열 짜기」 | 프로필별 판정 또는 복수 파일 선택, 종합 종료 0 | hbs --lang ko check family\tests\all_boards.hbt family\tests\negatives.hbt --dut family\duts\nova_a.dut.toml --test boot_idle --test Nothing judged --tag smoke --tag negative | 종료 0. 두 출력 모두 비어 있음 | 맞음 |
| 126 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 장비 없는 벤치 정적 검사 종료 0 | hbs --lang ko check --bench 한글 예제\desk.bench.toml | 종료 0. [정적 검사] 검사한 DUT 프로필 없음 | 맞음 |
| 127 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 장비 없는 벤치 정적 검사 종료 1 | hbs --lang ko check --bench 한글 예제\other.bench.toml | 종료 1. 한글 예제\other.bench.toml:2:8 error[name-mismatch] name: 이름이 파일이나 폴더의 이름과 다르다 | 맞음 |
| 128 | 설명서 「hbs check와 hbs plan」「종료 코드」 | 장비 없는 벤치 정적 검사 종료 2 | hbs --lang ko check --bench 한글 예제\absent.bench.toml | 종료 2. hbs: 한글 예제\absent.bench.toml: 파일을 읽지 못했다: 지정된 파일을 찾을 수 없습니다. (os error 2) | 맞음 |
| 129 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang ko fmt 한글 예제\big.hbt --check | 종료 2. hbs: 한글 예제\big.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트 | 맞음 |
| 130 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang ko check 한글 예제\big.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\big.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트 | 맞음 |
| 131 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang ko plan 한글 예제\big.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\big.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트 | 맞음 |
| 132 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang ko run 한글 예제\big.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\biglim | 종료 2. hbs: 한글 예제\big.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트 | 맞음 |
| 133 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang ko fmt 한글 예제\line.hbt --check | 종료 2. hbs: 한글 예제\line.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트 | 맞음 |
| 134 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang ko check 한글 예제\line.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\line.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트 | 맞음 |
| 135 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang ko plan 한글 예제\line.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\line.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트 | 맞음 |
| 136 | hbs_files §35, hbs_cli §8.2 (FU-LIM) | 입력 한도 2, 실제 크기·한도 및 해당 언어 글 | hbs --lang ko run 한글 예제\line.hbt --dut 한글 예제\board.dut.toml --simulated --out runs\linelim | 종료 2. hbs: 한글 예제\line.hbt: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트 | 맞음 |
| 137 | hbs_cli §19, 설명서 「종료 코드」 | 쓰기 전 거절 2 | hbs --lang ko fmt 한글 예제\upper.HBT --check | 종료 2. hbs: .hbt 파일이 아니다: 한글 예제\upper.HBT / 사용법: hbs fmt <file.hbt>... [--check] | 맞음 |
| 138 | hbs_cli §19, 설명서 「종료 코드」 | 쓰기 전 거절 2 | hbs --lang ko fmt 한글 예제\invalid.hbt --check | 종료 2. hbs: 한글 예제\invalid.hbt:2:3: UTF-8이 아니다: \xFF | 맞음 |
| 139 | hbs_cli §19, 설명서 「종료 코드」 | 종료 1 및 BOM·혼합 줄끝·내용 바이트 비교 | hbs --lang ko fmt 한글 예제\mixed-ko.hbt --check | 원문 꼬리 공백만 주어 0, 원래 바이트 유지. 이 입력은 서식 변경 조건을 만들지 못함. spacing 손 기준으로 다시 확인. | 확인 못함 |
| 140 | hbs_cli §19, 설명서 「종료 코드」 | 종료 0 및 BOM·혼합 줄끝·내용 바이트 비교 | hbs --lang ko fmt 한글 예제\mixed-ko.hbt | 원문 꼬리 공백만 주어 0, 원래 바이트 유지. 이 입력은 서식 변경 조건을 만들지 못함. spacing 손 기준으로 다시 확인. | 확인 못함 |
| 141 | hbs_cli §19, 설명서 「종료 코드」 | 종료 0 및 BOM·혼합 줄끝·내용 바이트 비교 | hbs --lang ko fmt 한글 예제\mixed-ko.hbt --check | 원문 꼬리 공백만 주어 0, 원래 바이트 유지. 이 입력은 서식 변경 조건을 만들지 못함. spacing 손 기준으로 다시 확인. | 확인 못함 |
| 142 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 0·목록 또는 오류·확인 취소 | hbs --lang ko pack list family | 종료 0. stdout 2줄, stderr 0줄 | 맞음 |
| 143 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 0·목록 또는 오류·확인 취소 | hbs --lang ko permit list --format csv | 종료 0. stdout 1줄, stderr 0줄 | 맞음 |
| 144 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 2·목록 또는 오류·확인 취소 | hbs --lang ko permit list --format other | 종료 2. stdout 0줄, stderr 2줄 | 맞음 |
| 145 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 2·목록 또는 오류·확인 취소 | hbs --lang ko pack test 한글 예제\unknown | 종료 2. hbs: 팩 한글 예제\unknown: 쓸 수 없음(지정된 파일을 찾을 수 없습니다. (os error 2)) | 맞음 |
| 146 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 2·목록 또는 오류·확인 취소 | hbs --lang ko pack enable 한글 예제\unknown | 종료 2. hbs: 팩 한글 예제\unknown: 쓸 수 없음(지정된 파일을 찾을 수 없습니다. (os error 2)) | 맞음 |
| 147 | 설명서 「프로젝트 팩」「종료 코드」 | 종료 1·목록 또는 오류·확인 취소 | hbs --lang ko pack enable family\.hbstudio\packs\lab | 인터프리터 선언이 있는 lab 팩에서 경로 미지정으로 먼저 2. 프로젝트 위치의 기술 파일 팩으로 EOF를 다시 확인. | 확인 못함 |
| 148 | 설명서 「hbs engine」, 계약 hbs_wire §25 | 제어 EOF 0 | hbs --lang ko engine | 종료 0. 두 출력 모두 비어 있음 | 맞음 |
| 149 | 설명서 「hbs engine」, 계약 hbs_wire §25 | 잘못된 제어 줄 2 및 현지화된 엔진 진단 | hbs --lang ko engine | 종료 2. hbs: 엔진 제어: 쓸 수 없음(통신 원문: decode JSON-RPC · expected ident at line 1 column 2) | 맞음 |
| 150 | 설명서 「hbs engine」, 계약 hbs_wire §25 | 지원 밖 초기화 판 거절 2 | hbs --lang ko engine | 지원하지 않는 판 99로 초기화하면 엔진 종료 2. | 맞음 |
| 151 | 설명서 「hbs export」, FS-EXE-4 | 정상 기록을 junit로 출력, 종료 0 | hbs --lang ko export runs\quick-en\20261130T043755Z-00000001 --format junit | 정상 기록의 XML을 stdout에 반환, 종료 0. 두 언어의 바이트 대조는 exportbytes 행. | 맞음 |
| 152 | 설명서 「hbs export」, FS-EXE-4 | 꼬리 없는 기록은 내보내기 0 및 표준 오류에 미완 경고 | hbs --lang ko export truncatedko --format junit | 종료 0, 읽을 수 있는 온전한 줄을 출력하고 stderr에 꼬리 누락 경고. | 맞음 |
| 153 | 설명서 「hbs export」, FS-EXE-4 | 유효한 머리가 없는 기록 2 | hbs --lang ko export truncatedko --format junit | 온전한 JSON 머리가 없는 기록, 종료 2. | 맞음 |
| 154 | 설명서 「hbs export」, FS-EXE-4 | 정상 기록을 csv로 출력, 종료 0 | hbs --lang ko export runs\quick-en\20261130T043755Z-00000001 --format csv | 정상 기록을 CSV로 반환, 종료 0. 열·바이트 대조는 exportbytes 행. | 맞음 |
| 155 | 설명서 「hbs export」, FS-EXE-4 | 꼬리 없는 기록은 내보내기 0 및 표준 오류에 미완 경고 | hbs --lang ko export truncatedko --format csv | 종료 0, 읽을 수 있는 온전한 줄을 출력하고 stderr에 꼬리 누락 경고. | 맞음 |
| 156 | 설명서 「hbs export」, FS-EXE-4 | 유효한 머리가 없는 기록 2 | hbs --lang ko export truncatedko --format csv | 온전한 JSON 머리가 없는 기록, 종료 2. | 맞음 |
| 157 | 설명서 「hbs export」, FS-EXE-4 | 정상 기록을 csv-lines로 출력, 종료 0 | hbs --lang ko export runs\quick-en\20261130T043755Z-00000001 --format csv-lines | 정상 기록을 CSV로 반환, 종료 0. 열·바이트 대조는 exportbytes 행. | 맞음 |
| 158 | 설명서 「hbs export」, FS-EXE-4 | 꼬리 없는 기록은 내보내기 0 및 표준 오류에 미완 경고 | hbs --lang ko export truncatedko --format csv-lines | 종료 0, 읽을 수 있는 온전한 줄을 출력하고 stderr에 꼬리 누락 경고. | 맞음 |
| 159 | 설명서 「hbs export」, FS-EXE-4 | 유효한 머리가 없는 기록 2 | hbs --lang ko export truncatedko --format csv-lines | 온전한 JSON 머리가 없는 기록, 종료 2. | 맞음 |
| 160 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 언어 선택 오류는 영어 전역 사용법·2 | hbs help --lang ko | 종료 2. hbs: unknown argument: --lang / Usage: hbs [--lang en\|ko] <command> | 맞음 |
| 161 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 언어 선택 오류는 영어 전역 사용법·2 | hbs --lang ko --lang en help | 종료 2. hbs: argument specified twice: --lang / Usage: hbs [--lang en\|ko] <command> | 맞음 |
| 162 | 설명서 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 언어 선택 오류는 영어 전역 사용법·2 | hbs --lang fr help | 종료 2. hbs: invalid value for --lang: fr / Usage: hbs [--lang en\|ko] <command> | 맞음 |
| 163 | 계약 59 §6.1~6.3 | 표 없음·잘못된 표는 동작 전달 전에 거부 | hbs_control_mcp  | 종료 1. Error: Missing | 맞음 |
| 164 | 계약 59 §6.1~6.3 | 표 없음·잘못된 표는 동작 전달 전에 거부 | hbs_control_mcp --ticket relative.json | 종료 1. Error: NotAbsolute("relative.json") | 맞음 |
| 165 | 계약 59 §6.1~6.3 | 표 없음·잘못된 표는 동작 전달 전에 거부 | hbs_control_mcp --ticket 한글 예제\absent.json | MCP 요청 없이 stdin을 닫으면 0, 출력 없음. 계약의 거부는 initialize 응답으로 관찰해야 하므로 mcp 행에서 다시 확인. | 확인 못함 |
| 166 | 계약 59 §6.1~6.3 | 표 없음·잘못된 표는 동작 전달 전에 거부 | hbs_control_mcp --ticket 한글 예제\invalid-ticket.json | MCP 요청 없이 stdin을 닫으면 0, 출력 없음. 계약의 거부는 initialize 응답으로 관찰해야 하므로 mcp 행에서 다시 확인. | 확인 못함 |
| 167 | hbs_cli §19, 서식 손 기준 spacing | 종료 1, BOM과 혼합 개행을 포함한 손 기준 바이트 일치 | hbs --lang en fmt 한글 예제\fixture-en.hbt --check | 종료 1, 경로만 출력하고 원래 바이트 보존. | 맞음 |
| 168 | hbs_cli §19, 서식 손 기준 spacing | 종료 0, BOM과 혼합 개행을 포함한 손 기준 바이트 일치 | hbs --lang en fmt 한글 예제\fixture-en.hbt | 종료 0, BOM과 서로 다른 줄바꿈을 포함해 손 기준 전체 바이트와 일치. | 맞음 |
| 169 | hbs_cli §19, 서식 손 기준 spacing | 종료 0, BOM과 혼합 개행을 포함한 손 기준 바이트 일치 | hbs --lang en fmt 한글 예제\fixture-en.hbt --check | 종료 0, BOM과 서로 다른 줄바꿈을 포함해 손 기준 전체 바이트와 일치. | 맞음 |
| 170 | 설명서 「종료 코드」 | 인터프리터 선언 없는 팩, 허가 id 입력 없이 EOF, 저장하지 않고 1 | hbs --lang en pack enable templates\modbus_tcp_supply | 프로젝트 밖 템플릿은 허용 가능한 팩 위치가 아니어서 먼저 2. packeof의 입력이 확인 단계에 도달. | 확인 못함 |
| 171 | 설명서 「CSV 형식으로 보기와 변환」「명령과 도움말」 | 시나리오 CSV의 가져오기·변환 CLI 명령 없음, 사용법 오류 2 | hbs --lang en import example.csv | 종료 2. hbs: unknown argument: import / Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated \| --bench <file> --… | 맞음 |
| 172 | 설명서 「CSV 형식으로 보기와 변환」「명령과 도움말」 | 시나리오 CSV의 가져오기·변환 CLI 명령 없음, 사용법 오류 2 | hbs --lang en convert example.csv | 종료 2. hbs: unknown argument: convert / Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated \| --bench <file> -… | 맞음 |
| 173 | 설명서 「hbs export」「명령줄의 언어」 | 두 언어 바이트 동일, 구조 해석과 시뮬레이션 증거 확인 | junit 동일 기록 | 두 언어 바이트 동일. XML testcase 1 | 맞음 |
| 174 | 설명서 「hbs export」「명령줄의 언어」 | 두 언어 바이트 동일, 구조 해석과 시뮬레이션 증거 확인 | csv 동일 기록 | 두 언어 바이트 동일. 19열, 1행 | 맞음 |
| 175 | 설명서 「hbs export」「명령줄의 언어」 | 두 언어 바이트 동일, 구조 해석과 시뮬레이션 증거 확인 | csv-lines 동일 기록 | 두 언어 바이트 동일. 32열, 1행·READY / measured / virtual, 300000000 ns | 맞음 |
| 176 | 설명서 「hbs run」「hbs export」, hbs_wire §25.1.1 | binary 형식 대체 파일의 SHA-256이 기록 머리의 images에 남음 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\binary.dut.toml --simulated --out runs\expbinaryen --image app=한글 예제\replacement.bin | base를 TOML 문자열로 준 입력은 value-type으로 먼저 2. 정수 4096으로 수정한 binaryoverride 행에서 해시 대조. | 확인 못함 |
| 177 | 설명서 「hbs export」「명령줄의 언어」 | 마지막 LF 앞의 꼬리가 찢기면 0과 미완 경고 | hbs --lang en export tail-cuten --format csv-lines | 종료 0. hbs export · tail-cuten · tail-cuten\run.jsonl:12: incomplete record: the last line ends without its line feed ( | 맞음 |
| 178 | 설명서 「hbs engine」, BB-X-1 | 묻지 않은 응답에 종료 2, 진단 문구 일치 | hbs --lang en engine | 종료 2. 설명서의 영어 제어 오류 예문 전체와 stderr 한 줄 일치. | 맞음 |
| 179 | hbs_cli §19, 서식 손 기준 spacing | 종료 1, BOM과 혼합 개행을 포함한 손 기준 바이트 일치 | hbs --lang ko fmt 한글 예제\fixture-ko.hbt --check | 종료 1, 경로만 출력하고 원래 바이트 보존. | 맞음 |
| 180 | hbs_cli §19, 서식 손 기준 spacing | 종료 0, BOM과 혼합 개행을 포함한 손 기준 바이트 일치 | hbs --lang ko fmt 한글 예제\fixture-ko.hbt | 종료 0, BOM과 서로 다른 줄바꿈을 포함해 손 기준 전체 바이트와 일치. | 맞음 |
| 181 | hbs_cli §19, 서식 손 기준 spacing | 종료 0, BOM과 혼합 개행을 포함한 손 기준 바이트 일치 | hbs --lang ko fmt 한글 예제\fixture-ko.hbt --check | 종료 0, BOM과 서로 다른 줄바꿈을 포함해 손 기준 전체 바이트와 일치. | 맞음 |
| 182 | 설명서 「종료 코드」 | 인터프리터 선언 없는 팩, 허가 id 입력 없이 EOF, 저장하지 않고 1 | hbs --lang ko pack enable templates\modbus_tcp_supply | 프로젝트 밖 템플릿은 허용 가능한 팩 위치가 아니어서 먼저 2. packeof의 입력이 확인 단계에 도달. | 확인 못함 |
| 183 | 설명서 「CSV 형식으로 보기와 변환」「명령과 도움말」 | 시나리오 CSV의 가져오기·변환 CLI 명령 없음, 사용법 오류 2 | hbs --lang ko import example.csv | 종료 2. hbs: 알 수 없는 인자: import / 사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated \| --bench <파일> --arm <허가 id>… | 맞음 |
| 184 | 설명서 「CSV 형식으로 보기와 변환」「명령과 도움말」 | 시나리오 CSV의 가져오기·변환 CLI 명령 없음, 사용법 오류 2 | hbs --lang ko convert example.csv | 종료 2. hbs: 알 수 없는 인자: convert / 사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated \| --bench <파일> --arm <허가 id… | 맞음 |
| 185 | 설명서 「hbs run」「hbs export」, hbs_wire §25.1.1 | binary 형식 대체 파일의 SHA-256이 기록 머리의 images에 남음 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\binary.dut.toml --simulated --out runs\expbinaryko --image app=한글 예제\replacement.bin | base를 TOML 문자열로 준 입력은 value-type으로 먼저 2. 정수 4096으로 수정한 binaryoverride 행에서 해시 대조. | 확인 못함 |
| 186 | 설명서 「hbs export」「명령줄의 언어」 | 마지막 LF 앞의 꼬리가 찢기면 0과 미완 경고 | hbs --lang ko export tail-cutko --format csv-lines | 종료 0. hbs export · tail-cutko · tail-cutko\run.jsonl:12: 기록 미완: 마지막 줄이 줄바꿈 없이 끝났다(34바이트, 내보내지 않음). 그 앞의 온전한 줄까지 내보냈다 | 맞음 |
| 187 | 설명서 「hbs engine」, BB-X-1 | 묻지 않은 응답에 종료 2, 진단 문구 일치 | hbs --lang ko engine | 종료 2. 설명서의 한국어 제어 오류 예문 전체와 stderr 한 줄 일치. | 맞음 |
| 188 | 계약 59 §6.2~6.5, ticket-unavailable.operate | 없는/깨진 표로 MCP initialize 거절 -32020, 뒤의 tools/list는 -32010 | hbs_control_mcp --ticket 한글 예제\absent.json | initialize 오류 -32020, 뒤의 tools/list 오류 -32010, EOF 후 프로세스 종료 0. | 맞음 |
| 189 | 계약 59 §6.2~6.5, ticket-unavailable.operate | 없는/깨진 표로 MCP initialize 거절 -32020, 뒤의 tools/list는 -32010 | hbs_control_mcp --ticket 한글 예제\invalid-ticket.json | initialize 오류 -32020, 뒤의 tools/list 오류 -32010, EOF 후 프로세스 종료 0. | 맞음 |
| 190 | hbs_run_store §3·15 | 동시 실행마다 온전하고 고유한 기록, 사본 이름과 바이트 일치 | run 동일 --out ×5 | 종료 [0, 0, 0, 0, 0], 서로 다른 기록 5개, 사본 4개. 마지막 줄과 사본 SHA-256 대조. | 맞음 |
| 191 | 설명서 「hbs run」「hbs export」, hbs_wire §25.1.1 | 같은 입력에서 실제 속도는 가상 대기를 기다리고 기록 본문은 동일 | engine run.start real_time=false/true | 벽시간 0.141초 / 1.313초. 머리 다음의 기록 11줄이 바이트 단위로 일치. | 맞음 |
| 192 | ADR 0048 결정 1~5 | 저장소 이중 라이선스 원문, std 0.7.1, 템플릿 아홉 MIT | LICENSE-MIT LICENSE-APACHE 팩 선언 | 저장소 LICENSE 원문 2개, std 0.7.1의 이중 라이선스와 템플릿 9개의 MIT 선언 대조 | 맞음 |
| 193 | 설명서 「프로젝트 팩」「종료 코드」 | 프로젝트 팩 확인에서 빈 표준 입력 1 | hbs --lang en pack enable 한글 예제\.hbstudio\packs\example.modbus_tcp_supply | 종료 1. hbs: Pack example.modbus_tcp_supply: permission not recorded: the input ended before a line with the pack id | 맞음 |
| 194 | hbs_bench §16.5, hbs_wire §25.1.1 | 원시 이진과 정수 base를 선언한 대체 이미지 SHA-256이 머리와 일치 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\fixed.dut.toml --simulated --out runs\hashen --image app=한글 예제\replacement.bin | 종료 0. 실제 대체 파일 바이트의 SHA-256이 header.images[app]에 정확히 일치. | 맞음 |
| 195 | hbs_files §35, hbs_cli §8.2 | 프로필 사슬의 한도도 고른 언어에서 실제 바이트와 한도를 보임 | hbs --lang en check 한글 예제\welcome.hbt --dut 한글 예제\limited.dut.toml | 종료 2. hbs: 한글 예제\limited.dut.toml: could not read file: Unavailable (input limit): line 1 is 65537 bytes, limit 65536 bytes | 맞음 |
| 196 | 설명서 「hbs export」「명령줄의 언어」 | 완전 접두부 export 0, incomplete 표지가 문서 안에도 남음 | hbs --lang en export norecord-no-tailen --format csv | 종료 0, stderr에 미완 경고, 문서 자체에도 incomplete가 있음. | 맞음 |
| 197 | 설명서 「hbs export」「명령줄의 언어」 | 완전 접두부 export 0, incomplete 표지가 문서 안에도 남음 | hbs --lang en export norecord-no-tailen --format junit | 종료 0, stderr에 미완 경고, 문서 자체에도 incomplete가 있음. | 맞음 |
| 198 | 설명서 「hbs export」「명령줄의 언어」 | 완전 접두부 export 0, incomplete 표지가 문서 안에도 남음 | hbs --lang en export norecord-tornen --format csv | 종료 0, stderr에 미완 경고, 문서 자체에도 incomplete가 있음. | 맞음 |
| 199 | 설명서 「hbs export」「명령줄의 언어」 | 완전 접두부 export 0, incomplete 표지가 문서 안에도 남음 | hbs --lang en export norecord-tornen --format junit | 종료 0, stderr에 미완 경고, 문서 자체에도 incomplete가 있음. | 맞음 |
| 200 | 설명서 「hbs export」「명령줄의 언어」 | ask/operator 원인과 미평가를 내보냄 | hbs --lang en export runs\personen\20261130T043758Z-00000001 --format csv-lines | 종료 0. 줄 단위 CSV에서 no_operator와 not_evaluated 확인. | 맞음 |
| 201 | 설명서 「프로젝트 팩」「종료 코드」 | 프로젝트 팩 확인에서 빈 표준 입력 1 | hbs --lang ko pack enable 한글 예제\.hbstudio\packs\example.modbus_tcp_supply | 종료 1. hbs: 팩 example.modbus_tcp_supply: 허용을 기록하지 않았다: 팩 id의 줄 전에 입력이 끝났다 | 맞음 |
| 202 | hbs_bench §16.5, hbs_wire §25.1.1 | 원시 이진과 정수 base를 선언한 대체 이미지 SHA-256이 머리와 일치 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\fixed.dut.toml --simulated --out runs\hashko --image app=한글 예제\replacement.bin | 종료 0. 실제 대체 파일 바이트의 SHA-256이 header.images[app]에 정확히 일치. | 맞음 |
| 203 | hbs_files §35, hbs_cli §8.2 | 프로필 사슬의 한도도 고른 언어에서 실제 바이트와 한도를 보임 | hbs --lang ko check 한글 예제\welcome.hbt --dut 한글 예제\limited.dut.toml | 종료 2. hbs: 한글 예제\limited.dut.toml: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 1행 길이 65537바이트, 한도 65536바이트 | 맞음 |
| 204 | 설명서 「hbs export」「명령줄의 언어」 | 완전 접두부 export 0, incomplete 표지가 문서 안에도 남음 | hbs --lang ko export norecord-no-tailko --format csv | 종료 0, stderr에 미완 경고, 문서 자체에도 incomplete가 있음. | 맞음 |
| 205 | 설명서 「hbs export」「명령줄의 언어」 | 완전 접두부 export 0, incomplete 표지가 문서 안에도 남음 | hbs --lang ko export norecord-no-tailko --format junit | 종료 0, stderr에 미완 경고, 문서 자체에도 incomplete가 있음. | 맞음 |
| 206 | 설명서 「hbs export」「명령줄의 언어」 | 완전 접두부 export 0, incomplete 표지가 문서 안에도 남음 | hbs --lang ko export norecord-tornko --format csv | 종료 0, stderr에 미완 경고, 문서 자체에도 incomplete가 있음. | 맞음 |
| 207 | 설명서 「hbs export」「명령줄의 언어」 | 완전 접두부 export 0, incomplete 표지가 문서 안에도 남음 | hbs --lang ko export norecord-tornko --format junit | 종료 0, stderr에 미완 경고, 문서 자체에도 incomplete가 있음. | 맞음 |
| 208 | 설명서 「hbs export」「명령줄의 언어」 | ask/operator 원인과 미평가를 내보냄 | hbs --lang ko export runs\personen\20261130T043758Z-00000001 --format csv-lines | 종료 0. 줄 단위 CSV에서 no_operator와 not_evaluated 확인. | 맞음 |
| 209 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9, hbs_record §4.2 | 설명서의 선택 파일 해시 약속과 읽을 수 없는 이미지의 계약을 비교 | 기록 머리 짧은 [image] 경로 + 형식 미선언 원시 파일 | 형식 미선언 raw 파일의 대체 실행이 0이었고 기록 머리에 images가 없음. 형식·base가 유효한 대조 입력과 구분. F5. | 어긋남 |
| 210 | hbs_files §35 | 한도와 같은 65536바이트 물리 줄은 정적 검사 가능 | hbs --lang ko check 한글 예제\boundary.hbt --dut 한글 예제\board.dut.toml | 종료 0. [정적 검사] 검사한 테스트 없음 | 맞음 |
| 211 | hbs_files §35 | 한도와 같은 65536바이트 물리 줄은 정적 검사 가능 | hbs --lang en check 한글 예제\boundary.hbt --dut 한글 예제\board.dut.toml | 종료 0. [Static check] No tests checked | 맞음 |
| 212 | hbs_cli §19, hbs_files 원자적 저장, BB-X-3 | 쓰기/교체가 거절되면 fmt 종료 2, 옛 파일과 내용 보존 | hbs --lang en fmt 한글 예제\held-en.hbt | 종료 2, 저장 단계 Replace/바꾸기와 OS 오류 32. 기존 바이트 비교 일치. | 맞음 |
| 213 | hbs_cli §20 A9, 설명서 「이미지 바꿔치기」 | 이미지를 참조하지 않는 빠른 시작 계획의 진단과 결과를 기록 | hbs --lang en plan 한글 예제\welcome.hbt --dut 한글 예제\image.dut.toml | 종료 0. hbs-plan 1 / file 0 sha256:cdd44a2b9ed56843e3dbcfa32e24c0b13e930dcf3e2bf65856f0d5983b359089 / profile image / role uart… | 맞음 |
| 214 | hbs_cli §19, hbs_files 원자적 저장, BB-X-3 | 쓰기/교체가 거절되면 fmt 종료 2, 옛 파일과 내용 보존 | hbs --lang ko fmt 한글 예제\held-ko.hbt | 종료 2, 저장 단계 Replace/바꾸기와 OS 오류 32. 기존 바이트 비교 일치. | 맞음 |
| 215 | hbs_cli §20 A9, 설명서 「이미지 바꿔치기」 | 이미지를 참조하지 않는 빠른 시작 계획의 진단과 결과를 기록 | hbs --lang ko plan 한글 예제\welcome.hbt --dut 한글 예제\image.dut.toml | 종료 0. hbs-plan 1 / file 0 sha256:cdd44a2b9ed56843e3dbcfa32e24c0b13e930dcf3e2bf65856f0d5983b359089 / profile image / role uart… | 맞음 |
| 216 | hbs_files §35 | 테스트 바이트 한도와 경계 너머 종료 0·2 | hbs check 한글 예제\2097152.hbt --dut 한글 예제\board.dut.toml | 종료 0. [Static check] No tests checked | 맞음 |
| 217 | hbs_files §35 | 테스트 바이트 한도와 경계 너머 종료 0·2 | hbs check 한글 예제\2097153.hbt --dut 한글 예제\board.dut.toml | 종료 2. hbs: 한글 예제\2097153.hbt: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes | 맞음 |
| 218 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9 | 선언한 이미지의 고정 SHA가 다른/읽을 수 없는 대체 파일을 넘기면 사전 점검 또는 적재에서 원인 표시 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\pinned.dut.toml --simulated --out runs\pinpen --image app=한글 예제\replacement.bin | 입력의 SHA에 sha256: 접두가 빠져 프로필 해석에서 2. 고정값을 올바르게 쓴 뒤 별도로 대조. | 확인 못함 |
| 219 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9 | 선언한 이미지의 고정 SHA가 다른/읽을 수 없는 대체 파일을 넘기면 사전 점검 또는 적재에서 원인 표시 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\pinned.dut.toml --simulated --out runs\absentoverridepen --image app=한글 예제\absent.bin | 입력의 SHA에 sha256: 접두가 빠져 프로필 해석에서 2. 고정값을 올바르게 쓴 뒤 별도로 대조. | 확인 못함 |
| 220 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9 | 선언한 이미지의 고정 SHA가 다른/읽을 수 없는 대체 파일을 넘기면 사전 점검 또는 적재에서 원인 표시 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\pinned.dut.toml --simulated --out runs\pinpko --image app=한글 예제\replacement.bin | 입력의 SHA에 sha256: 접두가 빠져 프로필 해석에서 2. 고정값을 올바르게 쓴 뒤 별도로 대조. | 확인 못함 |
| 221 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9 | 선언한 이미지의 고정 SHA가 다른/읽을 수 없는 대체 파일을 넘기면 사전 점검 또는 적재에서 원인 표시 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\pinned.dut.toml --simulated --out runs\absentoverridepko --image app=한글 예제\absent.bin | 입력의 SHA에 sha256: 접두가 빠져 프로필 해석에서 2. 고정값을 올바르게 쓴 뒤 별도로 대조. | 확인 못함 |
| 222 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9 | 선언한 이미지의 고정 SHA가 다른/읽을 수 없는 대체 파일을 넘기면 사전 점검 또는 적재에서 원인 표시 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\pinned.dut.toml --simulated --out runs\pin-validpen --image app=한글 예제\replacement.bin | 고정 SHA-256을 선언한 뒤에도 이미지를 사용하지 않는 Welcome banner 통과, 종료 0. F5. | 어긋남 |
| 223 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9 | 선언한 이미지의 고정 SHA가 다른/읽을 수 없는 대체 파일을 넘기면 사전 점검 또는 적재에서 원인 표시 | hbs --lang en run 한글 예제\welcome.hbt --dut 한글 예제\pinned.dut.toml --simulated --out runs\absent-validpen --image app=한글 예제\absent.bin | 고정 SHA-256을 선언한 뒤에도 이미지를 사용하지 않는 Welcome banner 통과, 종료 0. F5. | 어긋남 |
| 224 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9 | 선언한 이미지의 고정 SHA가 다른/읽을 수 없는 대체 파일을 넘기면 사전 점검 또는 적재에서 원인 표시 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\pinned.dut.toml --simulated --out runs\pin-validpko --image app=한글 예제\replacement.bin | 고정 SHA-256을 선언한 뒤에도 이미지를 사용하지 않는 Welcome banner 통과, 종료 0. F5. | 어긋남 |
| 225 | 설명서 「이미지 바꿔치기」, hbs_cli §20 A9 | 선언한 이미지의 고정 SHA가 다른/읽을 수 없는 대체 파일을 넘기면 사전 점검 또는 적재에서 원인 표시 | hbs --lang ko run 한글 예제\welcome.hbt --dut 한글 예제\pinned.dut.toml --simulated --out runs\absent-validpko --image app=한글 예제\absent.bin | 고정 SHA-256을 선언한 뒤에도 이미지를 사용하지 않는 Welcome banner 통과, 종료 0. F5. | 어긋남 |
| 226 | hbs_plan 사전 점검, 설명서 「이미지 바꿔치기」 | 이미지를 쓰는 줄의 고정 해시 불일치는 사전 점검 2와 image-digest-mismatch | hbs --lang en run flash\use.hbt --dut flash\board.dut.toml --simulated --out runs\used-en --image app=한글 예제\replacement.bin | 이미지 사용 테스트는 [Preflight]/[사전 점검] image-digest-mismatch: app, 종료 2. | 맞음 |
| 227 | hbs_plan 사전 점검, 설명서 「이미지 바꿔치기」 | 이미지를 쓰는 줄의 고정 해시 불일치는 사전 점검 2와 image-digest-mismatch | hbs --lang ko run flash\use.hbt --dut flash\board.dut.toml --simulated --out runs\used-ko --image app=한글 예제\replacement.bin | 이미지 사용 테스트는 [Preflight]/[사전 점검] image-digest-mismatch: app, 종료 2. | 맞음 |
| 228 | setup §6·11, 실행 구조 §6.3, 설명서 「처음 띄우면」 | 두 release 배치가 같은 제품을 포함하며 그 엔진으로 예제 실행 가능 | ops/build-app.ps1 ops/build-app.cmd target/app/hbs.exe run | 두 배치 SHA-256 목록 동일(36파일), 저장소와 대조한 packs/templates 30파일, exe 6개. 배치한 hbs.exe의 welcome 종료 0 | 맞음 |
| 229 | 계약 59 §4.2, hbs_workspace §27.7 | 설정 11의 TOML 불리언 true에서만 승인 생략 | 공개 Settings::new와 임시 roaming/local, true | 창 없는 모델에서 실제 값 true | 맞음 |
| 230 | 계약 59 §4.2, hbs_workspace §27.7 | 설정 11의 TOML 불리언 true에서만 승인 생략 | 공개 Settings::new와 임시 roaming/local, false | 창 없는 모델에서 실제 값 false | 맞음 |
| 231 | 계약 59 §4.2, hbs_workspace §27.7 | 설정 11의 TOML 불리언 true에서만 승인 생략 | 공개 Settings::new와 임시 roaming/local, 키·파일 없음 | 창 없는 모델에서 실제 값 false | 맞음 |
| 232 | 계약 59 §4.2, hbs_workspace §27.7 | 설정 11의 TOML 불리언 true에서만 승인 생략 | 공개 Settings::new와 임시 roaming/local, 문자열 "true" | 창 없는 모델에서 실제 값 false | 맞음 |
| 233 | 계약 59 §4.2, hbs_workspace §27.7 | 설정 11의 TOML 불리언 true에서만 승인 생략 | 공개 Settings::new와 임시 roaming/local, 깨진 TOML | 창 없는 모델에서 실제 값 false | 맞음 |
| 234 | 설명서 「종료 코드」「CSV 형식으로 보기와 변환」, 계약 59 | 벡터 통과 0·불일치 1 | pack test | 정상 벡터 경로는 PC 적합성 저장소에 결과를 기록 | 확인 못함 |
| 235 | 설명서 「종료 코드」「CSV 형식으로 보기와 변환」, 계약 59 | 허용 성공 0 | pack enable | 실제 사용자 허용 기록을 씀. EOF 1과 적재 오류 2는 위에서 확인 | 확인 못함 |
| 236 | 설명서 「종료 코드」「CSV 형식으로 보기와 변환」, 계약 59 | 정상 0·응답 누락 1 | probe | 실장비가 필요함. 인자 오류 2는 위에서 확인 | 확인 못함 |
| 237 | 설명서 「종료 코드」「CSV 형식으로 보기와 변환」, 계약 59 | 확인됨/대상 없음 0·미확인 4 | safe | 벤치 안전 조작은 회차 범위 밖. 인자 오류 2는 위에서 확인 | 확인 못함 |
| 238 | 설명서 「종료 코드」「CSV 형식으로 보기와 변환」, 계약 59 | 벤치 무장·실행·미확인 끝 상태 4 | run --bench … --arm … | 실장비 필요. 동일 CLI의 기록 저장 실패 4는 모의 대상에서 확인 | 확인 못함 |
| 239 | 설명서 「종료 코드」「CSV 형식으로 보기와 변환」, 계약 59 | 사용자 선택에 따라 시나리오 형식을 변환 | CSV 가져오기·형식 보기·테스트 문서 내보내기 | 창과 파일 선택기 필요. 실행 기록 CSV의 세 형식과 CLI 입구는 위에서 확인 | 확인 못함 |
| 240 | 설명서 「종료 코드」「CSV 형식으로 보기와 변환」, 계약 59 | 승인 및 사람 확인 뒤에 조작 수행 | MCP 정상 대화·도구 35개 연결 | 실제 앱과 실제 에이전트 연동. A는 MCP 거부와 설정 판독, B는 조립 코드 | 확인 못함 |

## 수행한 검증

A를 마친 뒤 기준 커밋과 대상 커밋 사이의 차이를 검토했다. 화면 크레이트를 제외한 `crates`, `ops`, `tools`, 루트 Cargo 파일의 diff는 394개 파일, 59,605줄이다. 이 수에는 조립 크레이트의 화면 연동 시험과 예제도 들어 있다. 전체 diff에서 hunk와 시험을 색인하고, 장비 호출·저장·경로 표시·대화 승인·기록·입력 제한·실행기 배치에 해당하는 구현과 호출부를 계약에 대조했다. 모든 hunk나 화면 시험에 대해 개별 동작을 실행한 수치는 아니다. [hunk 색인](../../../g2/target/bb2/B-hunks.json) · [추가·이동된 시험의 관찰 대상](../../../g2/target/bb2/B-tests.md)

- **계층과 장비 호출.** 51개 작업공간 크레이트의 일반·빌드·개발 및 대상별 의존성을 `tools/policy/layers.json`의 직접 의존 규칙과 도달 규칙 8개에 대조했다. 정상·빌드 간선은 245개였고 위반은 검출되지 않았다. `hbs_engine`의 가드 구현에는 두 판 사이 차이가 없다. `hbs_link/src/session.rs`의 장비 호출 입구는 `CheckedCall`을 소비한다. 검토한 경로에서 한계를 넘은 값을 깎아 보내는 변경은 발견하지 못했다. A에서 모의 대상의 `--require verified`는 사전 점검에서 거절됐다. 실제 하드웨어의 차단·끝 상태에 대한 판정은 별도다.
- **AI 조작.** 계약 59 §3~7과 ADR 0045에 따라 `operate/cards.rs`의 턴 부재 → 취소 → 진행 중 카드 거부 순서, 조립 `begin_check`와 `checked`의 가용성 재확인, 사람만 답하는 무장·벤치 실행 확인을 추적했다. 설정 11은 공개 모델에 임시 폴더를 주어 파일에서 실제로 읽었다. 외부 에이전트 없이 확인 가능한 MCP 초기화 거부도 A에 적었다. F1·F3·F4는 이 통로의 응답에서 찾았다.
- **기록·팩·호스트.** `hbs_cli`의 적재·사전 점검·시작 주체·미완 기록 경고와 `hbs_wire`, `hbs_record`, `hbs_runs`의 읽기·쓰기 경로를 대조했다. `hbs_link`의 적합성 진단 언어, `hbs_station`의 기록부 티켓과 검증 수준, `hbs_files`의 입력 한도·저장, `hbs_workspace`의 설정·생성, `hbs_agent`와 `hbs_assist`의 새 조작 통로를 확인했다. `hbs_testkit` 자체는 이 구간에 변경이 없으며 지정 시험의 journal 대기 구현은 별도로 읽었다. 검토한 추가 코드에서 제품 설정을 몰래 추가하거나 새 환경 변수를 읽는 사례는 발견하지 못했다. F1은 fixture에 private 상수를 넣은 문제가 아니고 런타임 출력 경로의 문제다.
- **시험의 변별력.** 새 파일 또는 같은 파일의 이전 판에 같은 이름이 없던 시험 301개를 찾았다. 이동·이름 변경도 포함되므로 순증 시험 수와 다르다. 대표적으로 구문 오류를 제어 정상 종료로 돌리는 변경, 누락된 꼬리의 경고를 없애는 변경, 응답의 `started_by`를 버리는 변경, 뒤늦은 통전 기록부 결과를 최신 결과에 덮는 변경을 각 시험이 어떤 값으로 검출하는지 대조했다. F2·F3의 경계는 그 회귀 시험들이 보지 않는다. 모든 시험에 변이를 주어 실행한 것은 아니다.
- **간헐 시험.** 지정된 시험 둘을 각각 `tools/cargo.ps1 test --offline --locked`와 `--all-features`로 실행했다. `hbs_runs`의 fx_ask3 (b) 1/1 통과, `hbs_cli --lib`의 무응답 시뮬레이터 시험 1/1 통과다. fx_ask3의 과거 경합은 ‘답을 모델에 큐잉함’과 ‘상대가 답을 읽음’ 사이에서 우선순위가 높은 heartbeat가 앞서는 것이었다. 현재 커밋에는 `2b559804`의 동기화가 있다. `fx_ask3.rs:457`에서 상대의 journal에 해당 답의 온전한 줄이 찍힌 뒤 가상 시계를 옮기고 heartbeat를 보낸다. CLI 시험의 현 상태는 F6에 적었다.

## 수용 기준 대조

기능 사양서의 132개 항목별로 실제 확인한 입구와 남은 범위를 기록했다. [기능별 대조표](../../../g2/target/bb2/functional-coverage.md)

| 요구 또는 이전 지적 | 이번 판에서 확인한 범위 |
|---|---|
| FS-PRD-1, FS-ENG-1·9·10·13, FS-SIM-1~4·6, FS-EXE-1~4 | 빠른 시작의 저장 입력, 엔진·시뮬레이터, 실제 속도·가상 기록 비교, 시뮬레이션 원천, 판정·측정·내보내기까지 연결했다. |
| FS-HBT-5~9, FS-CHK-1~4·6, FS-DUT-1·3·5 | BOM·혼합 줄끝·원자 저장 거부·UTF-8 처리, 선언되지 않은 동사, 사람 없는 ask/operator, 파일·태그·프로필 선택, 정적 벤치 검사를 확인했다. |
| FS-PCK-1~5·10, FS-TYP-3·9, FS-QLT-2, L1/L3 | 두 셸에서 배치한 6개 실행 파일과 30개 자료 파일을 바이트로 대조했다. 템플릿 9개와 제품 팩의 라이선스, 잘못된 팩과 허가 입력 종료를 확인했다. 적합성 결과와 허가를 실제 PC에 저장하는 성공 경로는 아래에 적었다. |
| FS-AST-8~14, FS-UI-7·8 | 표가 없거나 깨졌을 때 악수 거부와 뒤의 요청 거부, 설정 11의 다섯 입력, CLI의 고정 문구·두 언어에서 같은 기계 출력. 카드 승인, 모델과 조립의 연결은 B 코드 검토 수준이다. |
| BB-X-1·2 | 묻지 않은 엔진 응답은 두 언어 모두 진단 후 2. 꼬리 전체 누락과 잘린 꼬리는 내보내기 0과 stderr 경고. JUnit·테스트별 CSV에는 문서 안에도 incomplete가 있다. 줄 단위 CSV는 별도 실행 행이 없으므로 stderr가 미완을 알린다는 현 계약에 맞았다. |
| BB-X-3·4 | 파일을 잠근 채 fmt를 거절시켰을 때 옛 바이트가 보존됐다. 중단 경로는 `hbs_files/src/save.rs:328` 이후 옛 파일을 이름이 남는 위치에 옮기고 새 파일을 게시한 다음 삭제 표시하는 순서를 검토했다. 기록부는 `hbs_station/src/recovery.rs:249`에서 최근 읽기 티켓을 확인한다. 프로세스 강제 종료와 UI의 통전 표시는 직접 재현하지 않았다. |
| BB-X-5·9 | `Made::create`는 채우기에 실패한 파일도 회수 목록에 넣고, 실패 시 남은 파일·폴더와 원인을 모은다. 원래 자리에서 다른 파일을 지우던 경로는 바뀌었다. 옆 이름에서 같은 종류의 데이터 손실 가능성이 남는다(F2). |
| BB-X-6·7 | 변경 검토 상세 가상화와 선택 카드 제목을 그리는 비용은 BB2-UI의 화면 범위다. |
| BB-X-8·10 | unresolved 진단의 중복 종류 생략이 설명서와 맞았다. 대문자 .HBT 명시 인자를 fmt는 2로 거절하고 check·plan·run은 적재한다. run의 실제 통과·기록까지 양 언어에서 확인했다. |

## 결함

**F1 [차단] AI의 `list_packs` 응답에 프로젝트 밖 절대 경로가 실린다.** 사용자 팩 위치를 읽지 못한 경우 `hbs_files/src/discover.rs:309` 및 `:435`가 폴더 경로를 보관하고 `hbs_files/src/load.rs:248`이 이를 그대로 문자열로 바꾼다. 팩 관리자용 표시 함수 `hbs_view_packs/src/problems.rs:50`은 경로와 시스템 원인을 합친다. 조립 `hbstudio/src/assembly_operate_look.rs:263`은 두 언어의 그 글을 조작 결과에 쓰며 `hbs_wire/src/operate/facts.rs:1077`에서 그대로 직렬화한다. 로컬 팩 관리자에만 보여야 할 사용자별 상위 폴더가 에이전트의 팩 문제 목록에도 전달될 수 있다. 계약 59 §3·§7은 프로젝트 밖 절대 경로를 사실에 싣지 않도록 한다. 코드 경로로 확인했고 실제 사용자 경로나 에이전트를 사용하지 않았다.

**F2 [차단] 예제·새 프로젝트 생성의 롤백이 다른 작성자의 파일을 지울 수 있다.** `hbs_workspace/src/made.rs:103`은 생성자가 보유한 파일 핸들로 옆 이름에 옮긴다. 이어 `:111`에서 핸들을 닫고 `:112`에서 경로 이름으로 삭제한다. 그 사이에 같은 위치의 파일이 다른 작성자의 파일로 교체되면 삭제 대상은 새 파일이다. 이름이 계속 같은 파일을 가리킨다는 보장은 핸들을 닫을 때 끝난다. 예제와 새 프로젝트가 공통으로 쓰는 경로다. 계약 27 「예제 만들기」·「새 프로젝트 쓰기」와 BB-X-5는 해당 생성이 만든 파일만 회수하도록 한다. 기존 시험은 핸들을 쥐고 있는 동안의 교체 거부와 옆 이름이 이미 있는 경우를 확인한다. 파일 손실은 코드 검토로 판정했다.

**F3 [주요] `get_record`가 같은 빈 페이지를 계속 ‘다음 쪽’으로 돌려준다.** 보통 길이의 두 언어 측정 근거 3,000행을 가진 테스트 하나를 제품의 공개 `performed`에 전달했다. 첫 쪽의 결과는 `"tests":[], "total_tests":1, "next_offset":0`이었다. 요청한 offset도 0이므로 다음 쪽을 읽어도 그 테스트에 도달할 수 없다. `hbs_wire/src/operate/facts.rs:777`은 빈 결과가 한도 안이면 포함할 항목 수 0을 허용하고, `:995`는 offset에 그 0을 더한다. 계약 59 §3.1·§7의 결과 읽기와 다음 쪽, 조회할 수 없는 경우의 이유 표시를 충족하지 못한다. 실제 에이전트 없이 대상 버전의 코덱을 실행해 확인했다. [독립 확인 입력](../../../g2/target/bb2/page/src/main.rs)

**F4 [주요] AI가 큰 기록이나 테스트 목록을 조회하면 앱 전경에서 전체 자료를 다시 가공한다.** `hbstudio/src/assembly_operate_look.rs:317`은 기록 읽기를 기다린 뒤 전경 `cx.spawn`에서 `record_facts`를 직접 부른다. `:697`은 오프셋이 마지막을 지나도 전체 테스트의 증거 문구를 두 언어로 만든다. 그 뒤에야 `:709`에서 32개로 쪽을 제한한다. 각 테스트 id에 대해 `hbs_runs/src/export.rs:186`은 입력 문서의 id 표도 다시 계산한다. `list_tests`도 같은 조립 파일 `:95`에서 프로젝트 전체의 행과 제목·태그를 전경에서 복사하고, `assembly_operate.rs:496`에서 한도를 재기 위해 전체 결과를 인코딩한다. 큰 실행 기록의 끝 쪽이나 큰 프로젝트에서 조작 응답을 만드는 동안 창의 입력·그리기가 그 계산을 기다린다. AGENTS §11, FS-QLT의 반응성, 계약 59의 쪽 단위 조회에 근거한다. 전경 호출·처리량을 코드로 확인했고 화면 지연 시간은 측정하지 않았다.

**F5 [주요·문서] 이미지 바꿔치기의 해시 검사와 기록 조건이 설명서보다 좁다.** 설명서 「이미지 바꿔치기」 1672행은 선택 파일의 해시가 머리에 남고 고정값이 다르면 사전 점검이 거부한다고 설명한다. 유효한 binary 형식과 정수 base, 올바른 원본 SHA-256을 선언한 뒤 다른 바이트를 지정했다. 이미지에 닿지 않는 `Welcome banner`는 두 언어 모두 통과·0이었다. 없는 대체 파일을 지정해도 같은 테스트는 0이었고, 형식을 해석할 수 없는 원시 파일에는 머리의 `images`도 없었다. 반면 같은 해시 차이를 `probe.load image=$dut.image.app`가 있는 **시뮬레이션**에 주면 두 언어 모두 `image-digest-mismatch`·2였다. `hbs_plan/src/preflight.rs:894`와 `:929`가 계획의 참조를 따라 검사하며, `hbs_cli/src/loader.rs:1490`은 읽어 해석한 이미지의 사실을 만든다. 이 차이는 무관한 테스트의 통과로 선택 이미지의 검증까지 끝났다고 읽을 수 있게 한다. A의 종료 코드와 실제 기록 머리 및 계획 계약을 근거로 문서 결함으로 판정했다.

**F6 [주요·시험] 무응답 시뮬레이터 시험의 성패에 프로세스 시작 속도가 섞인다.** `hbs_cli/src/peer.rs:447`에서 준 실제 시간 500 ms는 답 기다림과 상대 프로세스 시작에 함께 쓰인다. `hbs_link/src/session.rs:365`의 시작이 그 안에 끝나지 않으면 시험은 응답 기한을 검증하기도 전에 실패한다. 시작 후에도 첫 stderr 바이트가 수신됐다는 동기화 없이 `peer.rs:459`에서 실제 전달량이 양수여야 한다. 뒤의 burst가 큐를 넘겼음을 입증해도 첫 stderr 수신 순서까지 보장되지는 않는다. AGENTS §12·FS-QLT-4의 사건 기반 시험과 대조했다. 이번 단독 실행은 통과했다. 과거 실패의 단언·원시 로그가 없어 당시 이 두 지점 중 어디였는지는 특정할 수 없다.

## 계약의 문제

- 계약 59 §7의 ‘빠진 첫 항목’을 `next_offset`으로 사용하는 규칙과 빈 목록 자체가 한도에 맞으면 줄인 결과를 허용하는 규칙을 함께 적용하면, 첫 항목 하나가 들어가지 않을 때 F3처럼 진행하지 못한다. §3.1의 쪽 조회가 그 상태를 표현하는 방법은 문서의 빈곳이다.
- 계약 59 §3.1은 팩 관리자에 보이는 문제 문구를 사용하라고 하고 §7은 프로젝트 밖 경로 공개를 금한다. 경로가 담긴 로컬 진단일 때 두 조건이 부딪힌다(F1). 이미지에 대해서는 설명서와 계획·기록 계약 사이에 F5의 조건 차이가 있다.
- 엔진의 EOF·heartbeat 만료 때 프로세스 코드 0은 설명서가 현재 동작으로 명시하고 장기 정책은 미정으로 둔다. 미완성 줄 단위 CSV에서 별도 상태 행이 없는 것은 D-11에 따라 stderr 경고로 확인한다.

## 확인하지 못한 것

- **화면.** BB2-UI 담당인 환영 화면·예제 열기·프로젝트 마법사, 전체 편집·탭·IME·키보드 포커스, CSV 시나리오의 가져오기·보기·문서 내보내기, 단계 카드·변경 검토·문제 위치 이동, 디버그·모니터·결과 패널, 언어 전환, 토글·경고·카드의 실제 표시를 포함한다. CLI가 제공하는 실행 기록의 CSV·CSV-lines와 시나리오 CSV는 표에서 구별했다.
- **실장비.** probe의 0·1, safe의 실제 0·4, 벤치 허가·연결·무장·실행·끝 상태, 실제 COM·HID·벤더 DLL은 확인하지 못했다. 잘못된 인자의 2와 장비를 열지 않는 벤치 정적 검사만 보았다.
- **PC 저장소와 실제 에이전트.** `pack test` 벡터의 0·1과 `pack enable`의 허용 성공 0은 이 PC의 신뢰 자료를 변경하므로 실행하지 않았다. `permit list`는 읽기와 형식 거절만 봤다. 실제 에이전트·실제 대화의 정상 파이프 연결, 사람의 승인과 무장 대화상자, 승인 철회와 실제 실행 중 제어 상실·heartbeat 만료는 종단 실행으로 확인하지 않았다.
- 전체 gate, 전체 Rust 시험군, 설정 설치·적용, 강제 종료 순간의 OS 디스크 상태, 사용자 환경·파일을 변경해야 하는 오류 경로는 실행하지 않았다. 제품 소스 변경과 커밋은 없다.

REVIEW BB2-FN 66de98ec3643a2cb5a395f34b236bf008c437ae1 verdict=수정 필요
