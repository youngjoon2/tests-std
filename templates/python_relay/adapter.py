"""Reference relay adapter. The CRLF commands and single contact are invented."""
import hashlib
import ipaddress
import json
import os
import queue
import select
import socket
import sys
import threading
import time
from pathlib import Path

MAX_LINE = 256 * 1024
IO_LIMIT = 0.2
TUNNEL = "tunnel:conformance"
ERRORS = {"not_sent": 1, "rejected": 2, "outcome_unknown": 3, "io": 4, "unsupported": 5, "out_of_range": 6}
COMMANDS = {"open": b"relay off 1\r\n", "close": b"relay on 1\r\n", "state": b"relay read 1\r\n"}


class Fault(Exception):
    def __init__(self, kind, detail):
        self.kind = kind
        super().__init__(detail)


def require(condition, detail):
    if not condition:
        raise Fault("rejected", detail)


def millis(value, maximum):
    require(type(value) is int and 0 <= value <= maximum, "milliseconds outside budget")
    return value


def unique(pairs):
    obj = {}
    for key, value in pairs:
        require(key not in obj, "duplicate JSON member")
        obj[key] = value
    return obj


def pack_hash():
    root = Path(__file__).resolve().parent
    lines = []
    for name in ("adapter.py", "pack.toml"):
        digest = hashlib.sha256((root / name).read_bytes()).hexdigest()
        lines.append(f"file {name} sha256:{digest}\n")
    return hashlib.sha256("".join(sorted(lines)).encode()).hexdigest()


def diagnostic(text):
    try:
        sys.stderr.buffer.write((text + "\n").encode("utf-8", errors="backslashreplace"))
        sys.stderr.buffer.flush()
    except OSError:
        pass  # A closed diagnostic pipe must not interrupt a saved plan.


class Relay:
    def __init__(self):
        self.input = queue.Queue(16)
        self.eof = threading.Event()
        self.output = queue.Queue(128)
        self.failed = threading.Event()
        self.finished = threading.Event()
        self.normal_shutdown = False
        self.round_start = None
        self.exit_code = 0
        self.ready = False
        self.handle = None
        self.generation = 0
        self.port = None
        self.safe_only = False
        self.pending = None
        self.tainted = False
        self.plan = None
        self.revision = -1
        self.hash = pack_hash()

    def read_host(self):
        try:
            while True:
                data = sys.stdin.buffer.readline(MAX_LINE + 2)
                if not data:
                    return
                if len(data) > MAX_LINE + 1 or not data.endswith(b"\n"):
                    raise Fault("rejected", "truncated or oversized line")
                self.input.put_nowait((time.monotonic(), json.loads(data.decode("utf-8"), object_pairs_hook=unique)))
        except Exception as error:
            self.failed.set()
            self.signal_eof()
            diagnostic(f"reference adapter input: {error}")
        finally:
            self.signal_eof()

    def signal_eof(self):
        self.eof.set()
        try:
            self.input.put_nowait(None)
        except queue.Full:
            pass  # A consumer of a full queue is already runnable.

    def enforce_exit(self):
        self.eof.wait()
        if not self.finished.wait(2):
            os._exit(72)

    def write_host(self):
        try:
            while True:
                message = self.output.get()
                if message is None:
                    return
                sys.stdout.buffer.write(message)
                sys.stdout.buffer.flush()
        except OSError as error:
            self.failed.set()
            self.signal_eof()
            diagnostic(f"reference adapter output: {error}")

    def send(self, **members):
        data = json.dumps(dict(jsonrpc="2.0", **members), separators=(",", ":"), allow_nan=False)
        try:
            self.output.put_nowait((data + "\n").encode("utf-8"))
        except queue.Full as error:
            self.failed.set()
            self.signal_eof()
            raise Fault("io", "protocol output full") from error

    def reject(self, ticket, error):
        if ticket is not None:
            self.send(id=ticket, error=dict(code=ERRORS[error.kind], message=error.kind,
                                           data=dict(kind=error.kind, detail=str(error))))

    def write_relay(self, verb, deadline):
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise Fault("not_sent", "deadline expired before write")
        data = COMMANDS[verb]
        if self.port is None:
            self.send(method="tunnel.write", params=dict(tunnel=TUNNEL, bytes=data.hex()))
        else:
            try:
                self.port.settimeout(min(IO_LIMIT, remaining))
                self.port.sendall(data)
            except OSError as error:
                self.tainted = True
                raise Fault("outcome_unknown", str(error)) from error

    def open(self, p, deadline):
        require(self.handle is None and p.get("driver") == "example.python_relay", "wrong driver or already open")
        require(not p.get("settings") and not p.get("target") and "unit" not in p, "no settings or unit declared")
        require(p.get("mode") in ("safe_only", "normal"), "unknown open mode")
        address = p.get("address")
        if address != TUNNEL:
            require(isinstance(address, str) and address.startswith("tcp:"), "explicit TCP address required")
            host, sep, port = address[4:].rpartition(":")
            require(bool(sep) and port.isascii() and port.isdecimal(), "explicit IPv4 port required")
            host = str(ipaddress.IPv4Address(host))
            require(1 <= int(port) <= 65535, "port out of range")
            opened = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            try:
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    raise TimeoutError("open deadline expired")
                opened.settimeout(min(IO_LIMIT, remaining))
                opened.connect((host, int(port)))
            except OSError:
                opened.close()
                raise
            self.port = opened
        self.safe_only = p["mode"] == "safe_only"
        self.generation += 1
        self.handle = f"d{self.generation}"
        self.tainted = False
        self.plan = None
        self.revision = -1
        endpoint = dict(id="relay", type="relay@1", groups=["readback"], channels=["1"], ratings={})
        return dict(device=self.handle, identity=None, endpoints=[endpoint], sent=[])

    def safety(self, started, deadline, ending=False):
        if self.plan is None and ending:
            self.exit_code = 70
            if not self.normal_shutdown:
                diagnostic(f"hbs-adapter: eof-safe {self.handle} no plan")
            return
        require(self.plan is not None, "no stored safety plan")
        if self.round_start is None:
            self.round_start = started
        channels = []
        for index, item in enumerate(self.plan, 1):
            grace = item["grace_ms"] if self.pending is not None else 0
            due = self.round_start + max(item["delay_ms"], grace) / 1000
            remaining = max(0, min(due, deadline) - time.monotonic())
            if ending:
                time.sleep(remaining)
            elif self.eof.wait(remaining):
                raise Fault("not_sent", "EOF takes over the active safety round")
            try:
                self.write_relay(item["target"], deadline)
                channel = dict(endpoint=item["endpoint"], channel=item["channel"], commanded=True)
                result = "commanded"
            except Fault as error:
                reason = dict(kind="io", detail=str(error))
                channel = dict(endpoint=item["endpoint"], channel=item["channel"], commanded=False, reason=reason)
                result = f"not commanded (io): {error}"
                if ending:
                    self.exit_code = 71
            channels.append(channel)
            if ending and not self.normal_shutdown:
                diagnostic(f"hbs-adapter: eof-safe {self.handle} {index} {item['target']} {result}")
        if ending and not channels and not self.normal_shutdown:
            diagnostic(f"hbs-adapter: eof-safe {self.handle} empty plan")
        return dict(channels=channels)

    def store(self, p):
        items = p.get("plan")
        rev = p.get("revision")
        if type(rev) is not int or not self.revision < rev < 2**64:
            raise Fault("out_of_range", "invalid safety revision")
        require(isinstance(items, list) and len(items) <= 1, "invalid plan length")
        for item in items:
            self.endpoint(item)
            require(item.get("target") in ("open", "close"), "unknown safety target")
            for field in ("delay_ms", "grace_ms"):
                millis(item.get(field), 500)
        self.revision, self.plan = rev, items
        self.round_start = None
        return dict(stored=rev)

    @staticmethod
    def endpoint(p):
        require(p.get("endpoint") == "relay" and p.get("channel") == "1", "unknown endpoint or channel")

    def fail_pending(self, detail):
        if self.pending is not None:
            ticket, _, _, _ = self.pending
            self.pending = None
            self.tainted = True
            self.reject(ticket, Fault("outcome_unknown", detail))

    def received(self, data):
        if self.pending is None:
            self.tainted = True
            raise Fault("outcome_unknown", f"unsolicited reply {data.hex()}")
        ticket, _, started, deadline = self.pending
        ended = time.monotonic_ns()
        if ended >= deadline or data not in (b"on\r\n", b"off\r\n"):
            self.fail_pending(f"late or malformed response {data.hex()}")
            return
        self.pending = None
        state = "closed" if data == b"on\r\n" else "open"
        value = dict(value=state, origin="setpoint_readback", t=[started, ended], clock="adapter")
        self.send(id=ticket, result=dict(outcome="done", values=dict(state=value)))

    def dispatch(self, msg, started):
        ticket = msg.get("id")
        method, p = msg.get("method"), msg.get("params", {})
        require(msg.get("jsonrpc") == "2.0" and isinstance(p, dict), "invalid request")
        if method == "initialize":
            require(ticket is not None and not self.ready and p.get("protocol") == 1 and p.get("manifest_sha256") == self.hash,
                    "protocol or pack identity mismatch")
            self.ready = True
            return dict(protocol=1, adapter=dict(name="python-relay", version="1.0.0"),
                        manifest_sha256=self.hash, eof_deadline_ms=2000, latency_bound_ms=250)
        require(self.ready, "initialize first")
        if method not in ("device.cancel", "device.kick", "tunnel.read"):
            require(ticket is not None, "request ID required")
        if method in ("device.open", "device.safe", "device.invoke"):
            deadline = started + millis(p.get("deadline_ms"), 2**32-1) / 1000
            if time.monotonic() >= deadline:
                raise Fault("not_sent", "request expired in queue")
        if method in ("device.open", "device.close", "device.invoke", "device.health", "device.subscribe"):
            self.round_start = None
        if method == "device.open":
            return self.open(p, deadline)
        if method == "shutdown":
            self.normal_shutdown = True
            self.signal_eof()
            return {}
        if method == "device.cancel":
            if self.pending is not None and self.pending[1] == p.get("call"):
                self.fail_pending("cancelled after sending query")
            return None
        if method == "tunnel.read":
            require(self.handle is not None and self.port is None and p.get("tunnel") == TUNNEL, "wrong tunnel")
            self.received(bytes.fromhex(p["bytes"]))
            return None
        require(self.handle is not None and p.get("device") == self.handle, "unknown device")
        if method == "device.health":
            require(not self.safe_only, "health unavailable in safe-only mode")
            return dict(status="unknown", detail="no declared health query")
        if method == "device.safe_plan":
            return self.store(p)
        if method == "device.safe":
            result = self.safety(started, deadline)
            self.fail_pending("preempted by safe request")
            return result
        if method == "device.close":
            self.fail_pending("device closed with outstanding query")
            if self.port is not None:
                self.port.close()
            self.handle = self.port = self.plan = None
            return {}
        if method != "device.invoke":
            raise Fault("unsupported", "unknown method")
        self.endpoint(p)
        verb = p.get("verb")
        require(self.pending is None and not self.tainted, "an outstanding or lost reply requires close")
        require(verb in COMMANDS and not p.get("args"), "undeclared relay call")
        require(not self.safe_only or (verb == "state" and self.plan), "safe-only read requires a stored channel")
        budget = millis(p.get("deadline_ms"), 2**32-1)
        require(budget > 0 and bool(p.get("call")), "expired or unnamed call")
        started = time.monotonic_ns()
        self.write_relay(verb, deadline)
        if verb != "state":
            return dict(outcome="done", values={})
        self.pending = ticket, p["call"], started, min(started + 200_000_000, int(deadline*1e9))
        return None

    def run(self):
        writer = threading.Thread(target=self.write_host, daemon=True)
        threading.Thread(target=self.enforce_exit, daemon=True).start()
        writer.start()
        threading.Thread(target=self.read_host, daemon=True).start()
        partial = bytearray()
        try:
            while not self.eof.is_set():
                if self.pending is None:
                    partial.clear()
                elif time.monotonic_ns() >= self.pending[3]:
                    self.fail_pending(f"response deadline; received {partial.hex()}")
                elif self.port is not None:
                    if select.select([self.port], [], [], 0)[0]:
                        part = self.port.recv(512)
                        partial.extend(part)
                        if not part or b"\n" in partial or len(partial) >= 512:
                            self.received(bytes(partial))
                            continue
                try:
                    wait = None if self.pending is None else min(0.01, max(0, (self.pending[3]-time.monotonic_ns())/1e9))
                    incoming = self.input.get(timeout=wait)
                except queue.Empty:
                    continue
                if incoming is None or self.eof.is_set():
                    break
                started, message = incoming
                if not isinstance(message, dict):
                    raise Fault("rejected", "expected one JSON-RPC object")
                try:
                    answer = self.dispatch(message, started)
                    if answer is not None and "id" in message:
                        self.send(id=message["id"], result=answer)
                except (KeyError, ValueError, TypeError, OSError, Fault) as error:
                    reason = error if isinstance(error, Fault) else Fault("io" if isinstance(error,OSError) else "rejected", str(error))
                    self.reject(message.get("id"), reason)
        except (OSError, Fault) as error:
            self.failed.set()
            self.signal_eof()
            diagnostic(f"reference adapter control: {error}")
        finally:
            self.signal_eof()
            try:
                if self.handle is not None:
                    started = time.monotonic()
                    self.safety(started, started + 2, ending=True)
                if not self.normal_shutdown:
                    diagnostic("hbs-adapter: eof-safe end")
            finally:
                if self.port is not None:
                    self.port.close()
                try:
                    self.output.put(None, timeout=0.5)
                except queue.Full:
                    self.failed.set()
                writer.join(timeout=0.5)
        self.finished.set()
        return self.exit_code or (74 if self.failed.is_set() or writer.is_alive() else 0)


if __name__ == "__main__":
    # A blocked daemon reader owns stdin. Output is flushed explicitly above.
    os._exit(Relay().run())
