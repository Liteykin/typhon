"""`contextmanager` with exceptions, `return`, `break` and `continue` in its block."""

from collections.abc import Generator, Iterator
from contextlib import closing, contextmanager, nullcontext, suppress


class Connection:
    def __init__(self, name: str) -> None:
        self.name = name
        self.log: list[str] = []

    def execute(self, what: str) -> int:
        if "bad" in what:
            raise ValueError(f"{self.name}: {what}")
        self.log.append(what)
        return len(what)

    def close(self) -> None:
        print("close", self.name, self.log)

    @contextmanager
    def transaction(self, level: int = 1) -> Generator[int, None, None]:
        self.log.append(f"begin {level}")
        try:
            yield level + 1
        except ValueError as error:
            self.log.append(f"rollback {error}")
            raise
        else:
            self.log.append("commit")
        finally:
            self.log.append("end")


@contextmanager
def connect(name: str) -> Iterator[Connection]:
    connection = Connection(name)
    try:
        yield connection
    finally:
        connection.close()


@contextmanager
def both(name: str) -> Iterator[Connection]:
    with connect(name) as connection, connection.transaction() as level:
        connection.execute(f"level {level}")
        yield connection
    print("both done")


@contextmanager
def translate() -> Iterator[None]:
    try:
        yield
    except ValueError as error:
        raise RuntimeError("translated") from error


def early(n: int) -> str:
    with connect("early") as c:
        if n == 1:
            return "one"
        c.execute("not one")
        with c.transaction():
            if n == 2:
                return "two"
            c.execute("not two")
    return "end " + str(len(c.log))


def loops() -> list[int]:
    found: list[int] = []
    for i in range(6):
        with connect(f"loop {i}") as c:
            if i == 1:
                continue
            if i == 4:
                break
            for j in range(3):
                if j == 1:
                    continue
                if j == 2:
                    break
                found.append(c.execute("x" * i))
    return found


for n in range(4):
    print(early(n))
print(loops())
with both("b") as c:
    c.execute("inside")
try:
    with both("worse") as c:
        c.execute("inside")
        c.execute("bad")
except ValueError as error:
    print("caught", error)
try:
    with translate():
        with both("t") as c:
            c.execute("bad thing")
except RuntimeError as error:
    print("caught", error)

with suppress(ValueError, KeyError):
    print("before")
    raise KeyError("x")
    print("never")
print("after suppress")

with closing(Connection("closing")) as c, suppress(ZeroDivisionError), nullcontext(5) as five:
    print(five, c.execute("hello"))
    print(1 // (five - 5))
with nullcontext():
    print("nothing")
