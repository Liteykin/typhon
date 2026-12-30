"""Writes programs with tasks and generators, and runs them on Typhon and on CPython.

    python3 tests/fuzz/fuzz_waits.py <programs> [first seed] [--build]

Tasks sleep, wait for each other, cancel each other, and share queues, locks and events, while
exceptions come up everywhere. Generators get values and exceptions sent. All of them say what
they do, so the order in which things happen has to be the same.

Time limits are short, and a debug build can miss them. `TYPHON` names the build to use.
"""

import os
import random
import re
import subprocess
import sys
import tempfile
from collections import Counter
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor

from fuzz_views import TYPHON

START = '''import asyncio
import sys
from collections.abc import AsyncGenerator, AsyncIterator, Generator, Iterator
from contextlib import asynccontextmanager


class Oops(Exception):
    pass


started = 0


def tick(ahead: int) -> float:
    """A time at which nothing else happens, but in the order of these calls."""
    global started
    started += 1
    return (asyncio.get_running_loop().time() // 0.02 + ahead) * 0.02 + started * 1e-7


def wake(future: asyncio.Future[None]) -> None:
    if not future.done():
        future.set_result(None)


async def nap(ahead: int, value: int) -> int:
    loop = asyncio.get_running_loop()
    future: asyncio.Future[None] = loop.create_future()
    loop.call_at(tick(ahead), wake, future)
    await future
    return value


async def whole() -> int:
    """Ends what is left in a certain order, which `asyncio.run` doesn't."""
    try:
        return await main()
    finally:
        for _ in range(20):
            rest = [task for task in asyncio.all_tasks() if task is not asyncio.current_task()]
            for task in sorted(rest, key=lambda task: task.get_name()):
                task.cancel()
            for _ in range(40):
                await asyncio.sleep(0)


def show(value: int | BaseException) -> str:
    return repr(value) if isinstance(value, BaseException) else str(value)


@asynccontextmanager
async def managed(name: str, pause: int) -> AsyncIterator[str]:
    print("enter", name)
    for _ in range(pause):
        await asyncio.sleep(0)
    try:
        yield name + "!"
    except KeyError as error:
        print("managed", error)
    finally:
        await asyncio.sleep(0)
        print("leave", name)


class Guard:
    def __init__(self, name: str, pause: int, takes: bool) -> None:
        self.name = name
        self.pause = pause
        self.takes = takes

    async def __aenter__(self) -> str:
        print("open", self.name)
        for _ in range(self.pause):
            await asyncio.sleep(0)
        return self.name

    async def __aexit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> bool:
        print("close", self.name, repr(error))
        await asyncio.sleep(0)
        return self.takes and isinstance(error, Exception)


class Countdown:
    def __init__(self, n: int) -> None:
        self.n = n

    def __aiter__(self) -> "Countdown":
        return self

    async def __anext__(self) -> int:
        self.n -= 1
        if self.n < 0:
            raise StopAsyncIteration
        await asyncio.sleep(0)
        return self.n


n = len(sys.argv)
events = [asyncio.Event() for _ in range(2)]
locks = [asyncio.Lock() for _ in range(2)]
seats = asyncio.Semaphore(2)
queue: asyncio.Queue[int] = asyncio.Queue(2)
'''
RAISED = ["ValueError(n)", "KeyError(n)", "Oops('oops', n)", "asyncio.CancelledError()", "TimeoutError()"]
CAUGHT = ["ValueError", "KeyError", "Oops", "Exception", "(ValueError, KeyError)", "TimeoutError", "asyncio.CancelledError"]


class Writer:
    def __init__(self, seed: int) -> None:
        self.r = random.Random(seed)
        self.lines: list[str] = []
        self.names = 0
        self.functions: list[str] = []
        self.generators: list[str] = []
        self.talking: list[str] = []
        # The tasks that the function being written has.
        self.tasks: list[str] = []
        self.budget = 0
        self.in_generator = self.in_loop = self.in_finally = False

    def new(self, start: str) -> str:
        self.names += 1
        return f"{start}{self.names}"

    def number(self) -> str:
        return self.r.choice(["n", "n + 1", "total", "1", "2", "n * 2"])

    def call(self) -> str:
        """Something to wait for that gives an int."""
        r = self.r
        if not self.functions or r.random() < 0.15:
            return r.choice([f"asyncio.sleep(0, {self.number()})", f"nap({r.randint(1, 3)}, {self.number()})"])
        return f"{r.choice(self.functions)}({self.number()})"

    def items(self) -> str:
        if not self.generators or self.r.random() < 0.2:
            return f"Countdown({self.r.randint(0, 3)})"
        return f"{self.r.choice(self.generators)}({self.number()})"

    def block(self, depth: int, size: int = 0) -> list[str]:
        lines = [line for _ in range(size or self.r.randint(1, 3)) for line in self.statement(depth)]
        return ["    " + line for line in lines]

    def inner(self, depth: int, **now: bool) -> list[str]:
        """A block in which some other things are allowed."""
        before = {name: getattr(self, name) for name in now}
        vars(self).update(now)
        # What is made in there may not exist after it.
        tasks = [*self.tasks]
        lines = self.block(depth + 1)
        self.tasks = tasks
        vars(self).update(before)
        return lines

    def statement(self, depth: int) -> list[str]:
        r = self.r
        self.budget -= 1
        if self.budget < 0 or depth > 3:
            return [f"total += {self.number()}"]
        ways: list[tuple[int, Callable[[int], list[str]]]] = [
            (3, self.says), (4, self.sleeps), (4, self.waits), (3, self.starts), (4, self.uses_task),
            (2, self.fails), (4, self.tries), (3, self.manages), (3, self.loops), (2, self.gathers),
            (2, self.limits), (2, self.shares), (1, self.picks), (1, self.asks), (1, self.shields),
        ]
        if self.in_generator:
            ways.append((10, self.gives))
        if self.in_loop:
            ways.append((1, self.leaves_loop))
        if not self.in_finally:
            ways.append((1, self.returns))
        return r.choices([way for _, way in ways], [weight for weight, _ in ways])[0](depth)

    def says(self, depth: int) -> list[str]:
        return [f'print("{self.new("s")}", n, total)']

    def sleeps(self, depth: int) -> list[str]:
        return [self.r.choice(["await asyncio.sleep(0)", "await asyncio.sleep(0)", f"await nap({self.r.randint(1, 3)}, 0)"])]

    def waits(self, depth: int) -> list[str]:
        return [f"total += await {self.call()}"]

    def starts(self, depth: int) -> list[str]:
        name = self.new("t")
        self.tasks.append(name)
        lines = [f"{name} = asyncio.create_task({self.call().replace('asyncio.sleep(0, ', 'pause(')})"]
        if self.r.random() < 0.3:
            lines.append(f'{name}.add_done_callback(lambda task: print("done {name}", task.cancelled()))')
        return lines

    def uses_task(self, depth: int) -> list[str]:
        if not self.tasks:
            return self.starts(depth)
        name = self.r.choice(self.tasks)
        return self.r.choice([
            [f"total += await {name}"], [f"total += await {name}"],
            [f'print("cancel", {name}.cancel())'],
            [f'print("state", {name}.done(), {name}.cancelled())'],
            [f"await asyncio.wait([{name}])", f'print("over", {name}.cancelled() or repr({name}.exception()))'],
            [f"done, pending = await asyncio.wait([{name}], timeout={self.r.choice(['0', '5'])})", 'print("left", len(done), len(pending))'],
        ])

    def fails(self, depth: int) -> list[str]:
        test = self.r.choice(["n % 2 == 0", "total % 3 == 1", "n > 3", "True"])
        return [f"if {test}:", f"    raise {self.r.choice(RAISED)}"]

    def tries(self, depth: int) -> list[str]:
        r = self.r
        lines = ["try:", *self.inner(depth)]
        for caught in self.caught():
            lines += [f"except {caught} as error:", f'    print("{self.new("c")}", repr(error))', *self.inner(depth)]
            if r.random() < 0.3:
                lines.append(f"    raise{r.choice(['', ' Oops(total)', ' Oops(total) from error'])}")
        if len(lines) > 2 and lines[-1] and r.random() < 0.2 and any(line.startswith("except") for line in lines):
            lines += ["else:", *self.inner(depth)]
        if r.random() < 0.5 or not any(line.startswith("except") for line in lines):
            lines += ["finally:", f'    print("{self.new("f")}", total)', *self.inner(depth, in_finally=True, in_loop=False, in_generator=False)]
        return lines

    def caught(self) -> list[str]:
        """Some classes, of which none is among those before it."""
        some = self.r.sample(CAUGHT, self.r.randint(0, 2))
        if "Exception" in some:
            some = [name for name in some if name == "asyncio.CancelledError"] + ["Exception"]
        elif "(ValueError, KeyError)" in some:
            some = [name for name in some if "Error" in name and name not in ("ValueError", "KeyError")]
        return some

    def manages(self, depth: int) -> list[str]:
        r = self.r
        name = self.new("m")
        what = r.choice([
            f'managed("{name}", {r.randint(0, 2)}) as {name}', f'Guard("{name}", {r.randint(0, 1)}, {r.random() < 0.5}) as {name}',
            f"locks[{r.randint(0, 1)}]", "seats",
        ])
        return [f"async with {what}:", *self.inner(depth)]

    def loops(self, depth: int) -> list[str]:
        r, name = self.r, self.new("i")
        if r.random() < 0.3:
            return [f"for {name} in range({r.randint(1, 3)}):", *self.inner(depth, in_loop=True)]
        if r.random() < 0.3:
            return [f"total += sum([{name} async for {name} in {self.items()}{r.choice(['', f' if {name} % 2'])}])"]
        lines = [f"async for {name} in {self.items()}:", f'    print("item", {name})', *self.inner(depth, in_loop=True)]
        return lines + (["else:", *self.inner(depth)] if r.random() < 0.2 else [])

    def gathers(self, depth: int) -> list[str]:
        r, name = self.r, self.new("g")
        calls = ", ".join(self.call() for _ in range(r.randint(1, 3)))
        if r.random() < 0.5:
            return [f"{name} = await asyncio.gather({calls}, return_exceptions=True)", f"print([show(x) for x in {name}])"]
        return [f"total += sum(await asyncio.gather({calls}))"]

    def limits(self, depth: int) -> list[str]:
        r = self.r
        if r.random() < 0.5:
            return [f"total += await asyncio.wait_for({self.call()}, {r.choice(['0', 'None', '5'])})"]
        return [f"async with asyncio.{r.choice(['timeout(0)', 'timeout_at(tick(1))', 'timeout_at(tick(2))', 'timeout(None)', 'timeout(5)'])}:", *self.inner(depth)]

    def shares(self, depth: int) -> list[str]:
        r = self.r
        event = f"events[{r.randint(0, 1)}]"
        limit = f"async with asyncio.timeout_at(tick({r.randint(1, 2)})):"
        return r.choice([
            [f"{event}.set()"], [f"{event}.clear()"], [limit, f"    await {event}.wait()"],
            [limit, "    await queue.put(total)"], [limit, "    total += await queue.get()"],
            ["if not queue.full():", f"    queue.put_nowait({self.number()})"],
            ["if not queue.empty():", "    total += queue.get_nowait()"],
        ])

    def picks(self, depth: int) -> list[str]:
        # Python would start coroutines in any order.
        calls = ", ".join(f"asyncio.create_task(nap({ahead}, {self.number()}))" for ahead in self.r.sample([1, 2, 3], self.r.randint(1, 3)))
        return [f"for step in asyncio.as_completed([{calls}]):", "    total += await step", '    print("step", total)']

    def asks(self, depth: int) -> list[str]:
        name = self.new("a")
        lines = [f"{name} = aiter({self.items()})", f'print("next", await anext({name}, -1))']
        if self.r.random() < 0.5:
            lines.append(f'print("next", await anext({name}, -2))')
        return lines

    def shields(self, depth: int) -> list[str]:
        return [f"total += await asyncio.shield({self.call()})"]

    def gives(self, depth: int) -> list[str]:
        return [f"yield {self.number()}"]

    def leaves_loop(self, depth: int) -> list[str]:
        return [f"if total % {self.r.randint(2, 4)} == 1:", f"    {self.r.choice(['break', 'continue'])}"]

    def returns(self, depth: int) -> list[str]:
        value = "" if self.in_generator else f" {self.number()}"
        return [f"if total > {self.r.randint(1, 6)}:", f"    return{value}"]

    def function(self) -> None:
        self.tasks, self.budget = [], self.r.randint(4, 14)
        self.in_generator = self.r.random() < 0.3
        name = self.new("gen" if self.in_generator else "f")
        kind = "AsyncGenerator[int, None]" if self.in_generator else "int"
        body = self.block(0, self.r.randint(2, 5))
        end = "    yield total" if self.in_generator else "    return total"
        self.lines += ["", "", f"async def {name}(n: int) -> {kind}:", f'    print("{name}", n)', "    total = 0", *body, end]
        (self.generators if self.in_generator else self.functions).append(name)

    # ---- Generators that somebody talks to ----

    def talker(self) -> None:
        r, name = self.r, self.new("talk")
        self.budget = r.randint(4, 12)
        lines = [line for _ in range(r.randint(2, 4)) for line in self.speech(0, False)]
        self.lines += ["", "", f"def {name}(n: int) -> Generator[int, int | None, str]:", "    total = 0"]
        self.lines += ["    " + line for line in [*lines, "yield total", 'return f"end {total}"']]
        self.talking.append(name)

    def speech(self, depth: int, in_finally: bool) -> list[str]:
        r = self.r
        self.budget -= 1
        nested = lambda last=in_finally: ["    " + line for _ in range(r.randint(1, 2)) for line in self.speech(depth + 1, last)]
        way = "gives" if self.budget < 0 or depth > 2 else r.choice(["gives", "gives", "gives", "tries", "tries", "fails", "passes", "loops", "returns"])
        got = self.new("got")
        if way == "tries":
            lines = ["try:", *nested()]
            caught = r.sample(["ValueError", "KeyError", "Exception", "GeneratorExit", "BaseException"], r.randint(0, 1))
            for kind in caught:
                lines += [f"except {kind} as error:", f'    print("{self.new("c")}", repr(error))', *(nested() if kind not in ("GeneratorExit", "BaseException") else [])]
                if r.random() < 0.4:
                    lines.append("    raise")
            if not caught or r.random() < 0.5:
                lines += ["finally:", f'    print("{self.new("f")}", total)']
            return lines
        if way == "fails":
            return [f"if total % 3 == {r.randint(0, 2)}:", f"    raise {r.choice(['ValueError(total)', 'KeyError(total)'])}"]
        if way == "passes" and self.talking:
            return [f"{got} = yield from {r.choice(self.talking)}(n + 1)", f'print("{got}", {got})']
        if way == "loops":
            return [f"for {self.new('i')} in range({r.randint(1, 3)}):", *nested()]
        if way == "returns" and not in_finally:
            return [f"if total > {r.randint(2, 7)}:", '    return "early"']
        return [f"{got} = yield total + {r.randint(0, 9)}", f'print("{got}", {got})', f"total += {got} or 1"]

    def talks(self) -> list[str]:
        """Code that goes on with such a generator in several ways, and what comes of it."""
        r, name = self.r, self.new("it")
        lines = [f"{name} = {r.choice(self.talking)}({r.choice(['n', '2', '5'])})"]
        for _ in range(r.randint(1, 6)):
            step = r.choice([f"next({name})", f"next({name})", f"{name}.send({r.randint(0, 5)})", f"{name}.send(None)", f"{name}.throw(ValueError(7))", f"{name}.throw(KeyError('k'))"])
            lines += ["try:", f'    print("gave", {step})', "except (StopIteration, ValueError, KeyError, TypeError) as error:", "    print(type(error).__name__)"]
        last = r.choice([f"{name}.close()", f"for x in {name}:\n        print(x)"])
        return lines + ["try:", *("    " + line for line in last.split("\n")), "except (RuntimeError, ValueError, KeyError) as error:", '    print("last", repr(error))', f"{name}.close()"]

    def program(self) -> str:
        r = self.r
        self.lines += ["", "", "async def pause(value: int) -> int:", "    await asyncio.sleep(0)", "    return value"]
        for _ in range(r.randint(2, 6)):
            self.function()
        if r.random() < 0.4:
            for _ in range(r.randint(1, 3)):
                self.talker()
            body = ["", "", "def talk() -> None:", *("    " + line for _ in range(r.randint(1, 3)) for line in self.talks())]
            self.lines += body
        self.tasks, self.budget, self.in_generator = [], 20, False
        body = self.block(0, r.randint(3, 6))
        self.lines += ["", "", "async def main() -> int:", "    total = 0", *body, "    return total", "", ""]
        if self.talking:
            self.lines.append("talk()")
        if r.random() < 0.7:
            self.lines += ["try:", "    print(asyncio.run(whole()))", "except BaseException as error:", '    print("end", repr(error))']
        else:
            self.lines.append("print(asyncio.run(whole()))")
        return START + "\n".join(self.lines) + "\n"


def run(command: list[str]) -> tuple[int, str, str]:
    try:
        done = subprocess.run(command, capture_output=True, text=True, timeout=30)
    except subprocess.TimeoutExpired:
        return -1, "", "it never ends"
    # Python says at any time that nobody looked at the exception of a task.
    if done.returncode > 1:
        return done.returncode, done.stdout, done.stderr.strip().splitlines()[-1]
    ends = re.findall(r"^(?!future: )[\w.]+(?:: .*)?$(?!\n\n(?:The above|During handling))", done.stderr, re.M)
    return done.returncode, done.stdout, "\n".join(sorted(ends)) if done.returncode else ""


def compare(text: str, seed: int, build: bool) -> tuple[str, str]:
    with tempfile.TemporaryDirectory() as folder:
        path, out = os.path.join(folder, "program.py"), os.path.join(folder, "program")
        with open(path, "w") as file:
            file.write(text)
        ways = [[TYPHON, "run", path]]
        if build and not subprocess.run([TYPHON, "build", path, "-o", out], capture_output=True).returncode:
            ways.append([out])
        # Tasks can overtake each other on a machine that does a lot else.
        seen = []
        for _ in range(4):
            seen.append(python := run([sys.executable, path]))
            odd = [typhon for way in ways if (typhon := run(way)) not in seen]
            if not odd:
                return "same", ""
            if odd[0][0] == 2:
                errors = subprocess.run([TYPHON, "check", path], capture_output=True, text=True).stderr
                titles = [line for line in errors.splitlines() if line.startswith("error[")]
                return "refused", titles[0] if titles else errors
            if odd[0][0] == 3 and python[1].startswith(odd[0][1]):
                return "stopped", odd[0][2]
    if any(python != seen[0] for python in seen):
        return "unclear", ""
    code, printed, last = odd[0]
    return "different", f"seed {seed}\n{text}\n--- Python {python[0]}\n{python[1]}{python[2]}\n--- Typhon {code}\n{printed}{last}"


def main() -> None:
    args = [arg for arg in sys.argv[1:] if not arg.startswith("--")]
    count, first = int(args[0]) if args else 100, int(args[1]) if len(args) > 1 else 0
    kinds, titles = Counter(), Counter()
    with ThreadPoolExecutor(int(os.environ.get("JOBS", "4"))) as pool:
        one = lambda seed: compare(Writer(seed).program(), seed, "--build" in sys.argv)
        for kind, what in pool.map(one, range(first, first + count)):
            kinds[kind] += 1
            if kind == "different":
                print(what, "\n", flush=True)
            elif what:
                titles[what] += 1
    for title, times in titles.most_common(12):
        print(f"{times:5} × {title}")
    print(", ".join(f"{times} {kind}" for kind, times in kinds.most_common()))
    sys.exit(kinds["different"] > 0)


if __name__ == "__main__":
    main()
