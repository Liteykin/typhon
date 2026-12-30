"""`__exit__` of several classes, which see an exception, hold it back or raise another one."""

from types import TracebackType


class Timer:
    def __init__(self, name: str) -> None:
        self.name = name
        self.steps: list[str] = []

    def __enter__(self) -> "Timer":
        print("enter", self.name)
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> None:
        print("exit", self.name, error is None, kind is None, trace is None)
        if error is not None:
            print("  because of", repr(error))
        if kind is not None:
            print("  kind", kind.__name__)


class Suppress:
    def __init__(self, what: str) -> None:
        self.what = what

    def __enter__(self) -> int:
        return len(self.what)

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> bool:
        return kind is not None and issubclass(kind, (ValueError, KeyError))


class Plain:
    def __enter__(self) -> None:
        print("in")

    def __exit__(self, *args: object) -> None:
        print("out")


class Both:
    def __init__(self) -> None:
        self.inner = Timer("inner")

    def __enter__(self) -> tuple[int, str]:
        self.inner.__enter__()
        return 1, "one"

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> bool | None:
        self.inner.__exit__(kind, error, trace)
        if error is None:
            return None
        return str(error) == "fine"


def find(values: list[int], wanted: int) -> int:
    with Timer("find") as timer, Plain():
        for index, value in enumerate(values):
            with Plain():
                if value == wanted:
                    timer.steps.append("found")
                    return index
                if value < 0:
                    continue
                if value == 100:
                    break
            timer.steps.append("next")
        print(timer.steps)
    return -1


def number(text: str) -> int:
    with Suppress(text) as size:
        value = int(text)
        return value + size
    return -1


def fails(text: str) -> None:
    with Both() as (count, name):
        print(count, name)
        raise ValueError(text)
    print("went on")


print(find([1, 2, 3], 2))
print(find([1, -2, 100], 7))
print(number("12"), number("x"))
fails("fine")
try:
    fails("not fine")
except ValueError as e:
    print("caught", e)
with (Timer("a") as a, Timer("b") as b,):
    print(a.name + b.name)
with (Timer("c")) as c:
    print(c.name)
with Timer("last"):
    with Suppress("no"):
        raise KeyError("gone")
    print("still here")
    raise RuntimeError("end")
