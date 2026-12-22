"""Runs the tests of a Python or CSV file for hbs (ADR 0076). hbs starts it with the interpreter
of the command set's permission record; it speaks JSON lines on stdin and stdout and reaches no
device: every line of a test is asked of the engine."""
import ast
import builtins
import decimal
import functools
import json
import linecache
import math
import os
import sys
import threading
import traceback
import types

TEST = "<test>"
SLOT_MS = 5
TEXT_MAX = 4000

wire = os.fdopen(os.dup(1), "wb", buffering=0)
os.dup2(2, 1)
sys.stdout = sys.stderr


class Stopped(BaseException):
    """The engine ended the test: nothing more is taken from it."""


class State:
    parent = None  # the request the test runs under
    inside = False  # a test function runs
    row = None  # the line and the time of the CSV row
    observing = 0  # how many @expectation commands are open
    asked = 0
    slot = False


def send(message):
    data = json.dumps(dict(jsonrpc="2.0", **message), separators=(",", ":"), allow_nan=False)
    wire.write(data.encode("utf-8") + b"\n")


def receive():
    line = sys.stdin.buffer.readline()
    if not line:
        os._exit(0)
    return json.loads(line.decode("utf-8"))


def line_of_test():
    if State.row:
        return State.row[0]
    frame = sys._getframe(1)
    while frame:
        if frame.f_code.co_filename == TEST:
            return frame.f_lineno
        frame = frame.f_back
    return 1


def ask(want, **members):
    if threading.current_thread() is not threading.main_thread():
        raise RuntimeError("only the test's own thread may ask for a line")
    if State.parent is None:
        raise Stopped()
    if not State.inside:
        raise RuntimeError("a line of a test stands in its test function")
    State.asked += 1
    ticket = f"t{State.asked}"
    params = dict(parent=State.parent, line=line_of_test(), want=want, **members)
    send(dict(id=ticket, method="test.ask", params=params))
    reply = receive()
    if reply.get("id") != ticket or "result" not in reply:
        State.parent = None
        raise Stopped()
    return reply["result"]


# ----- hbstudio, what command sets and tests import -----


class Quantity(float):
    """A measured number with its unit: it computes as a float and is written with the unit."""

    def __new__(cls, number, unit):
        value = super().__new__(cls, number)
        value.text = f"{number} {unit}"
        value.unit = unit
        return value

    def __str__(self):
        return self.text

    __repr__ = __str__


def given(value):
    if isinstance(value, bool):
        return dict(bool=value)
    if isinstance(value, Quantity):
        return dict(text=value.text)
    if isinstance(value, int):
        return dict(int=str(int(value)))
    if isinstance(value, float):
        if not math.isfinite(value):
            raise ValueError(f"{value} is no number a line can take")
        return dict(number=format(decimal.Decimal(repr(value)), "f"))
    if isinstance(value, str):
        return dict(text=str(value))
    if isinstance(value, (bytes, bytearray)):
        return dict(bytes=bytes(value).hex())
    raise TypeError(f"a line takes no value of the type {type(value).__name__}")


def named(values):
    return {name: given(value) for name, value in values.items() if value is not None}


def taken(value):
    if value is None:
        return None
    if "unit" in value:
        return Quantity(value["number"], value["unit"])
    (kind, text), = value.items()
    if kind == "int":
        return int(text)
    if kind == "bytes":
        return bytes.fromhex(text)
    return text


def nanoseconds(ms, name, least=0):
    if isinstance(ms, bool) or not isinstance(ms, (int, float)):
        raise TypeError(f"{name} is a number of milliseconds")
    if not math.isfinite(ms) or round(ms * 1_000_000) < least:
        raise ValueError(f"{name} is not {ms} ms")
    return round(ms * 1_000_000)


def reading_of(role, reading, field, args):
    members = dict(role=role, reading=reading, args=named(args))
    if field is not None:
        members["field"] = field
    return members


def do(role, verb, /, **args):
    """Does the action `verb` of a role."""
    if State.observing:
        raise RuntimeError(f"{role}.{verb}: a command marked @expectation only observes")
    ask("do", role=role, verb=verb, args=named(args))


def wait(ms):
    """Waits; the time is the run's."""
    ask("wait", length_ns=nanoseconds(ms, "wait"))


def read(role, reading, /, *, field=None, **args):
    """Reads a level once and gives its value."""
    return taken(ask("read", **reading_of(role, reading, field, args)).get("value"))


def receive_event(role, reading, /, *, within, field=None, **filters):
    """The first event within `within` ms; when none comes the line fails and gives None."""
    if State.row and not State.observing:
        raise RuntimeError(f"{role}.{reading}: a command that judges is marked @expectation")
    limit = nanoseconds(within, "within", 1)
    found = ask("receive", **reading_of(role, reading, field, filters), within_ns=limit)
    return taken(found.get("value"))


TESTS = ("equals", "differs", "at_least", "at_most", "between", "near", "contains")


def judge(want, role, reading, field, within, tolerance, conditions, filters):
    written = [(name, value) for name, value in conditions.items() if value is not None]
    if len(written) > 1:
        raise TypeError("one line has one condition: " + ", ".join(name for name, _ in written))
    if (tolerance is not None) != (bool(written) and written[0][0] == "near"):
        raise TypeError("near and tolerance stand together")
    if State.row and not State.observing:
        raise RuntimeError(f"{role}.{reading}: a command that judges is marked @expectation")
    test, values = "occurs", []
    if written:
        test, value = written[0]
        values = [value]
        if test == "between":
            values = list(value)
            if len(values) != 2:
                raise TypeError("between takes the lowest and the highest value")
        elif test == "near":
            values = [value, tolerance]
    members = reading_of(role, reading, field, filters)
    members.update(test=test, values=[given(value) for value in values])
    if within is not None:
        members["within_ns"] = nanoseconds(within, "within", 1)
    verdict = ask(want, **members).get("verdict")
    return None if State.slot else verdict == "pass"


def expect(role, reading, /, *, field=None, within=None, tolerance=None, equals=None,
           differs=None, at_least=None, at_most=None, between=None, near=None, contains=None,
           **filters):
    """The engine judges that the condition comes true. In a slot the slot's window judges it at
    its end and this gives None; elsewhere it gives whether the line passed."""
    conditions = dict(equals=equals, differs=differs, at_least=at_least, at_most=at_most,
                      between=between, near=near, contains=contains)
    return judge("expect", role, reading, field, within, tolerance, conditions, filters)


def never(role, reading, /, *, field=None, within=None, tolerance=None, equals=None,
          differs=None, at_least=None, at_most=None, between=None, near=None, contains=None,
          **filters):
    """The engine judges that the condition does not come true."""
    conditions = dict(equals=equals, differs=differs, at_least=at_least, at_most=at_most,
                      between=between, near=near, contains=contains)
    return judge("never", role, reading, field, within, tolerance, conditions, filters)


def log(label, value):
    """A note in the record. It is no measurement and judges nothing."""
    text = bytes(value).hex() if isinstance(value, (bytes, bytearray)) else str(value)
    ask("note", label=str(label), text=text)


class slot:
    """`with slot(10):` the lines inside share one window of 10 ms (5 ms when none is given)."""

    def __init__(self, ms=None):
        self.ms = SLOT_MS if ms is None else ms
        self.length = nanoseconds(self.ms, "slot", 1)
        self.passed = None

    def __enter__(self):
        ask("slot", title=f"slot {self.ms} ms", length_ns=self.length)
        State.slot = True
        return self

    def __exit__(self, kind, error, trace):
        State.slot = False
        if kind is None or not issubclass(kind, Stopped):
            verdict = ask("leave").get("verdict")
            self.passed = None if verdict is None else verdict == "pass"
        return False


def expectation(function):
    """Marks a command that observes and acts on nothing."""
    function.hbstudio_expectation = True
    return function


def row_ms():
    """The time cell of the CSV row that runs, in ms; None in a Python test."""
    return State.row[1] if State.row else None


def command(function):
    observes = getattr(function, "hbstudio_expectation", False)

    @functools.wraps(function)
    def called(*args, **kwargs):
        shown = [repr(value) for value in args]
        shown += [f"{name}={value!r}" for name, value in kwargs.items()]
        ask("call", title=f"{function.__name__}({', '.join(shown)})"[:TEXT_MAX])
        State.observing += observes
        try:
            result = function(*args, **kwargs)
        except Stopped:
            raise
        except BaseException:
            State.observing -= observes
            ask("leave")
            raise
        State.observing -= observes
        ask("leave")
        return result

    return called


hbstudio = types.ModuleType("hbstudio")
hbstudio.__path__ = []
for function in (do, wait, read, expect, never, log, slot, expectation, row_ms, Quantity):
    setattr(hbstudio, function.__name__, function)
hbstudio.receive = receive_event
commands = types.ModuleType("hbstudio.commands")
commands.__all__ = []
hbstudio.commands = commands
sys.modules.update({"hbstudio": hbstudio, "hbstudio.commands": commands})

loaded = []


def keep_lines(name, source):
    # So that a traceback shows the lines, without the folder of this machine.
    linecache.cache[name] = (len(source), None, source.splitlines(True), name)


def load_sets(sets):
    if loaded == sets:
        return
    for place, found in enumerate(sets):
        path = os.path.join(found["folder"], found["file"])
        with open(path, "rb") as file:
            source = file.read().decode("utf-8-sig")
        sys.path.append(found["folder"])
        module = types.ModuleType(f"hbstudio_commands_{place}")
        sys.modules[module.__name__] = module
        keep_lines(found["file"], source)
        exec(compile(source, found["file"], "exec"), module.__dict__)
        for name, value in list(vars(module).items()):
            if (isinstance(value, types.FunctionType) and not name.startswith("_")
                    and value.__module__ == module.__name__):
                setattr(commands, name, command(value))
                commands.__all__.append(name)
    loaded.extend(sets)


# ----- the tests -----


def run_python(source, test):
    keep_lines(TEST, source)
    module = types.ModuleType("hbstudio_test")
    sys.modules[module.__name__] = module
    exec(compile(source, TEST, "exec"), module.__dict__)
    State.inside = True
    getattr(module, test)()


def run_row(row):
    State.row = (row["line"], row["time_ms"])
    args = {}
    for name, value in row["args"].items():
        (kind, text), = value.items()
        args[name] = int(text) if kind == "int" else float(text) if kind == "number" else text
    getattr(commands, row["command"])(**args)


def run_rows(slots):
    State.inside = True
    for found in slots:
        rows = found["calls"]
        State.row = (rows[0]["line"], rows[0]["time_ms"])
        if "length_ms" in found:
            with slot(found["length_ms"]):
                for row in rows:
                    run_row(row)
        else:
            for row in rows:
                run_row(row)


def ended(error):
    """How the test's code ended, by the exception that left it."""
    runner = run_python.__code__.co_filename
    frames = [frame for frame in traceback.extract_tb(error.__traceback__)
              if frame.filename != runner]
    line = next((frame.lineno for frame in reversed(frames) if frame.filename == TEST), None)
    if line is None:
        line = State.row[0] if State.row else getattr(error, "lineno", None) or 1
    if isinstance(error, AssertionError) and frames and frames[-1].filename == TEST:
        text = frames[-1].line + (f" ({error})" if str(error) else "")
        return dict(end="asserted", line=line, text=text[:TEXT_MAX])
    text = "".join(traceback.format_list(frames)
                   + traceback.format_exception_only(type(error), error)).rstrip()
    return dict(end="raised", line=line, text=text[-TEXT_MAX:])


def run(ticket, params):
    State.parent, State.inside, State.row = ticket, False, None
    State.observing, State.slot = 0, False
    try:
        load_sets(params["sets"])
        if "source" in params:
            run_python(params["source"], params["test"])
        else:
            run_rows(params["slots"])
        end = dict(end="returned")
    except BaseException as error:
        end = ended(error)
    State.parent = None
    return end


# ----- the syntax of a test file, read without running it -----


def literal(node):
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.USub, ast.UAdd)):
        node = node.operand
    return type(node.value).__name__ if isinstance(node, ast.Constant) else None


def outline(source):
    empty = dict(tests=[], calls=[], imports=[], unbound=[])
    try:
        tree = ast.parse(source, TEST)
    except (SyntaxError, ValueError) as error:
        return dict(empty, error=dict(line=getattr(error, "lineno", None) or 1,
                                      text=str(getattr(error, "msg", error))))
    found = empty
    bound, taken_from, modules, star, other_star = set(dir(builtins)), {}, set(), False, False
    for node in ast.walk(tree):
        if isinstance(node, ast.ImportFrom):
            for name in node.names:
                here = name.asname or name.name
                if node.module == "hbstudio.commands" and not node.level:
                    if name.name == "*":
                        star = True
                    else:
                        taken_from[here] = name.name
                        found["imports"].append(dict(line=node.lineno, text=name.name))
                elif name.name == "*":
                    other_star = True
                else:
                    bound.add(here)
                    if node.module == "hbstudio" and name.name == "commands":
                        modules.add(here)
        elif isinstance(node, ast.Import):
            for name in node.names:
                bound.add(name.asname or name.name.split(".")[0])
                if name.name == "hbstudio.commands" and name.asname:
                    modules.add(name.asname)
        elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            bound.add(node.name)
        elif isinstance(node, ast.Name) and isinstance(node.ctx, ast.Store):
            bound.add(node.id)
        elif isinstance(node, ast.arg):
            bound.add(node.arg)
        elif isinstance(node, ast.ExceptHandler) and node.name:
            bound.add(node.name)
        elif isinstance(node, (ast.MatchAs, ast.MatchStar)) and node.name:
            bound.add(node.name)
        elif isinstance(node, ast.MatchMapping) and node.rest:
            bound.add(node.rest)
    for node in tree.body:
        if isinstance(node, ast.FunctionDef) and node.name.startswith("test_"):
            title = (ast.get_docstring(node) or node.name).splitlines()[0]
            found["tests"].append(dict(name=node.name, line=node.lineno, title=title))
    for node in ast.walk(tree):
        if not isinstance(node, ast.Call):
            continue
        called = node.func
        if isinstance(called, ast.Name):
            if called.id in taken_from:
                name = taken_from[called.id]
            elif called.id in bound or other_star:
                continue
            elif star:
                name = called.id
            else:
                found["unbound"].append(dict(line=node.lineno, text=called.id))
                continue
        elif (isinstance(called, ast.Attribute) and isinstance(called.value, ast.Name)
              and called.value.id in modules):
            name = called.attr
        else:
            continue
        starred = next((at for at, value in enumerate(node.args)
                        if isinstance(value, ast.Starred)), len(node.args))
        literals = [dict(at=at, type=literal(value))
                    for at, value in enumerate(node.args[:starred]) if literal(value)]
        literals += [dict(name=value.arg, type=literal(value.value))
                     for value in node.keywords if value.arg and literal(value.value)]
        found["calls"].append(dict(
            line=node.lineno, name=name, positional=starred,
            open=starred < len(node.args) or any(value.arg is None for value in node.keywords),
            named=[value.arg for value in node.keywords if value.arg], literals=literals))
    return found


def main():
    while True:
        message = receive()
        ticket, method, params = message.get("id"), message.get("method"), message.get("params")
        if ticket is None:
            continue
        if method == "initialize":
            result = dict(protocol=params["protocol"],
                          adapter=dict(name="hbs test runner", version=params["host"]["version"]),
                          manifest_sha256=params["manifest_sha256"])
        elif method == "test.outline":
            result = outline(params["source"])
        elif method == "test.run":
            result = run(ticket, params)
        else:
            detail = dict(kind="unsupported", detail=str(method))
            send(dict(id=ticket, error=dict(code=5, message="unsupported", data=detail)))
            continue
        send(dict(id=ticket, result=result))


main()
