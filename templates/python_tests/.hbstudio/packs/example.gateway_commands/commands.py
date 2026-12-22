"""CAN과 전원 명령. 파이썬 테스트와 CSV 테스트가 같은 함수를 부른다.

이름이 _로 시작하지 않는 최상위 함수 하나가 명령 하나다. 인자에는 타입(int, float, str, bool)을
적는다. 장비에는 hbstudio의 함수로만 닿고, 판정은 엔진이 한다.
"""
from hbstudio import do, expect, expectation, never, row_ms, wait


def Wait(waitTime: int | None = None):
    """waitTime ms 동안 기다린다. CSV에서 생략하면 그 행의 시간이다."""
    wait(row_ms() if waitTime is None else waitTime)


def SendCanMsgOnce(network: str, id: int, data: str):
    """CAN 메시지를 한 번 보낸다. data는 16진수 두 자리씩이다."""
    do(network, "send", id=id, data=bytes.fromhex(data))


@expectation
def ExpectCanRx(network: str, id: int, data: str):
    """이 id와 데이터의 메시지가 온다."""
    expect(network, "frame", id=id, equals=bytes.fromhex(data))


@expectation
def ExpectNotRxCan(network: str, id: int):
    """이 id의 메시지가 오지 않는다."""
    never(network, "frame", id=id)


def PsuOn():
    """전원을 12 V, 전류 한계 2 A로 맞추고 켠다."""
    do("main", "set", voltage="12 V", limit="2 A")
    do("main", "on")


def PsuOff():
    """전원을 끈다."""
    do("main", "off")
