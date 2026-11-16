# CSV·Params·Batch 핵심

기본 작성 형식은 CSV다. FUNC는 별도 문법/변환 fixture가 필요하다.
입력 예시의 network·ID·값은 실제 DUT/벤치에 맞춰 확정한다.

## 1. CSV 계약

~~~csv
TC#,Sequence,Command,Params,WindowTime,Description
1,1,SendCanMsgOnce,network=A;id=0x123;data=01 02,300,송신
1,1,ExpectCanRx,network=B;id=0x123;data=01 02,0,수신
~~~

| 컬럼 | 의미 |
|---|---|
| TC# | 정수 TC 번호 |
| Sequence | TC 내부 슬롯 번호 |
| Command | 등록 명령/alias, 대소문자 무시 |
| Params | key=value;key=value, 없으면 빈 셀 |
| WindowTime | ms, 빈 값은 0 |
| Description | 선택 설명, 실행 의미 변경 없음 |

같은 TC#/Sequence가 한 슬롯이다.
예시는 A 송신과 B 수신을 같은 300ms 관측 구간에 묶는다.
다른 슬롯으로 Expect를 옮기면 증거 범위가 달라진다.
같은 채널 자기 송신 확인에는 tx_echo 조건도 확인한다.
UTF-8/BOM을 읽고 빈 행과 앞 공백 제외 # 주석을 무시한다.
legacy Timeout 헤더와 WindowTime은 동시에 사용할 수 없다.
WaitTime은 시간 컬럼이 아니라 Wait 명령 alias다.
"-" 셀의 빈 값 처리와 원문 표현을 구분한다.

## 2. Params 인용과 값

~~~text
Params: command="echo a; echo b"
CSV 셀: "command=""echo a; echo b"""
값: echo a; echo b
~~~

CSV를 먼저 읽고 셀 내부 Params를 해석한다.
인용된 값의 ;/=를 구분자로 쪼개지 않는다.
key=value는 첫 번째 =로 나누며 값에 추가 =가 있을 수 있다.
키 누락/= 없는 쌍은 오류다.
생략·빈 문자열·0·false를 다른 입력 상태로 보존한다.
진법·bool·hex bytes·단위·범위는 명령별 KB 카드를 따른다.
context 참조와 논리 network/path를 임의 수치로 변환하지 않는다.

## 3. context·대기 예시

~~~csv
TC#,Sequence,Command,Params,WindowTime,Description
1,1,SetContextValue,key=counter;value=3,0,저장
1,1,ExpectContextValue,contextVar=counter;expected=3;op=EQ,0,확인
1,2,Wait,waitTime=100,0,100ms 직접 대기
~~~

첫 슬롯은 Action+Expect의 최소 관측 5ms 규칙을 적용한다.
Wait는 해당 행에서 직접 대기하며 CSV WindowTime은 cycle과 별도다.
context는 TC 경계에서 자동 초기화되지 않는다.
정의 전 참조 등 build 검사는 정적 검사와 구분한다.
T32 scalar symbol에는 직접 변수명만 쓰고 계산은 context 명령으로 표현한다.

## 4. Batch 최소 예시

~~~yaml
scripts_base_dir: .
default_report: csv
scripts:
  - path: tc/routing.csv
    bench_id: ROUTING-001
    no_prereq: true
~~~

이 예시는 자동 준비를 끄는 구조이며 실제 준비 정책을 확정한 값은 아니다.
상대 scripts_base_dir는 batch 폴더 기준, 없으면 script 상대 경로는 CWD 기준이다.
include/override/준비/옵션 전체 우선순위는 KB batch:keys를 확인한다.
no_prereq는 batch_prerequisite를 끄지 않는다.
Pipeline은 op YAML로 BenchScript Command/Params 문법과 다르다.

## 5. 편집·검사 주의

원문·주석·행 순서·alias·인용을 보존하고 저장 전 변경 비교를 제공한다.
TC/Sequence는 실행 번호와 별도 editor ID를 보관한다.
같은 슬롯 반복 명령은 tc/seq/name만으로 행을 유일하게 식별하지 못한다.
inspect command_samples는 제한된 샘플이며 전체 편집 모델이 아니다.
errors는 초기 실패 문자열 또는 위치 객체일 수 있고 잘림을 처리해야 한다.
검사 결과를 문서 revision에 연결해 오래된 결과를 구분한다.
형식 오류를 임의 기본값으로 바꾸거나 미지원 행을 삭제하지 않는다.

## 6. 수용 검사

- [ ] UTF-8/BOM·한글·주석·중첩 인용을 round-trip한다.
- [ ] 생략과 0/false를 구분한다.
- [ ] Action/Expect 순서와 context 참조를 유지한다.
- [ ] Batch 경로 기준과 script별 설정을 유지한다.
- [ ] 자체 검사와 hilbench 정적/build 검사를 구분한다.
- [ ] 저장 성공을 실행/HW PASS로 표시하지 않는다.

현재 대상 버전의 형식·명령 카드를 저장 전 확인한다.
검증 fixture에는 정상·오류·주석·인용·경로 사례를 함께 둔다.
