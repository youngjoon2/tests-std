"""Multi-profile fixture only: read a value through the declared host role.

No run of the fixture starts this program: a simulation run refuses the host-only command
before any process (the expectation of the fixture's tests).
"""
import json
import sys


def read():
    line = sys.stdin.buffer.readline(262145)
    if not line:
        raise EOFError
    if len(line) > 262144 or not line.endswith(b"\n"):
        raise ValueError("invalid frame")
    return json.loads(line)


def send(**fields):
    print(json.dumps({"jsonrpc": "2.0", **fields}), flush=True)


def serve():
    while True:
        message = read()
        key, method = message["id"], message["method"]
        if method == "initialize":
            params = message["params"]
            if params["protocol"] != 1:
                raise ValueError("unsupported protocol")
            send(id=key, result={"protocol": 1, "adapter": {"name": "lab", "version": "0.1.0"},
                                 "manifest_sha256": params["manifest_sha256"]})
        elif method == "command.run" and message["params"]["command"] == "lab.sample@1":
            send(id="read-1", method="host.invoke",
                 params={"parent": key, "role": "cell", "member": "pressure", "args": {}})
            reply = read()
            if reply.get("id") != "read-1" or reply.get("result", {}).get("outcome") != "done":
                raise ValueError("no pressure reading")
            send(id=key, result={"outcome": "done", "outputs": {
                "pressure": reply["result"]["values"]["pressure"]}})
        elif method == "shutdown":
            send(id=key, result={})
            return
        else:
            send(id=key, error={"code": 5, "message": "unsupported",
                                "data": {"kind": "unsupported", "detail": method}})


if __name__ == "__main__":
    try:
        serve()
    except EOFError:
        pass
