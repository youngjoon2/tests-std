from hbstudio import expect, log, read, slot
from hbstudio.commands import *


def power_up():
    PsuOn()
    Wait(20)


def test_gateway():
    """게이트웨이가 메시지를 넘긴다"""
    power_up()
    for _ in range(3):
        with slot(10):
            SendCanMsgOnce(network="BUS_A", id=0x100, data="0102")
            ExpectCanRx(network="BUS_B", id=0x100, data="0102")
            ExpectNotRxCan(network="BUS_B", id=0x200)
    PsuOff()


def test_power():
    """전원이 12 V로 나온다"""
    power_up()
    expect("main", "voltage", between=("11.6 V", "12.4 V"), within=100)
    volts = read("main", "voltage")
    error = abs(volts - 12) / 12 * 100
    log("오차 %", round(error, 2))
    if error > 1:
        log("전압", volts)
    PsuOff()
