"""Demo 0.3 command pack. Reads a fan through host callbacks over stdio."""
import json
import sys
from decimal import Decimal
from itertools import count

CALLBACK_IDS = count(1)
MAX_LINE = 256 * 1024


def read():
    line = sys.stdin.buffer.readline(MAX_LINE + 1)
    if not line:
        raise EOFError
    if len(line) > MAX_LINE or not line.endswith(b"\n"):
        raise ValueError("invalid command frame length")
    return json.loads(line)


def send(**message):
    frame = {"jsonrpc": "2.0", **message}
    print(json.dumps(frame, ensure_ascii=False, separators=(",", ":")), flush=True)


def callback(parent, method, **args):
    key = f"rpc:{next(CALLBACK_IDS)}"
    send(id=key, method=method, params={"parent": parent, **args})
    reply = read()
    if reply.get("id") != key or "result" not in reply:
        raise ValueError(f"callback refused: {reply}")
    return reply["result"]


def sample(parent, args):
    if args["command"] != "demo.spin_sample@1" or set(args["roles"]) != {"fan"}:
        raise ValueError("wrong command or role")
    delay = args["args"]["delay"]
    scales = {"ns": 1, "us": 1000, "ms": 1000000, "s": 1000000000, "min": 60000000000}
    ns = Decimal(delay["value"]) * scales[delay["unit"]]
    if not ns.is_finite() or ns < 0 or ns != ns.to_integral_value() or ns > 2**64 - 1:
        raise ValueError("unrepresentable delay")
    taken = callback(parent, "host.invoke", role="fan", member="speed", args={})
    if taken["outcome"] != "done":
        raise ValueError("reading did not finish")
    speed = taken["values"]["speed"]
    callback(parent, "host.wait", duration_ns=int(ns))
    annotation = {k: v for k, v in speed.items() if k in ("value", "unit", "as")}
    callback(parent, "host.record", label="first_sample", value=annotation)
    return {"outcome": "done", "outputs": {"speed": speed}}


def serve():
    ready = False
    while True:
        message = read()
        request = message["id"]
        method = message["method"]
        if method == "initialize" and not ready:
            params = message["params"]
            if params["protocol"] != 1:
                raise ValueError("unsupported protocol")
            ready = True
            send(id=request, result={"protocol": 1, "adapter": {"name": "demo", "version": "0.3.0"},
                                     "manifest_sha256": params["manifest_sha256"]})
        elif method == "shutdown":
            send(id=request, result={})
            return
        elif ready and method == "command.run":
            try:
                result = sample(request, message["params"])
            except (ValueError, KeyError, ArithmeticError) as error:
                send(id=request, error={"code": 2, "message": "rejected", "data": {"kind": "rejected", "detail": str(error)}})
            else:
                send(id=request, result=result)
        else:
            send(id=request, error={"code": 5, "message": "unsupported", "data": {"kind": "unsupported", "detail": "unknown request"}})


if __name__ == "__main__":
    try:
        serve()
    except EOFError:
        pass
