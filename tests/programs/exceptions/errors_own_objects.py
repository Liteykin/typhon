"""Exceptions that own lists and other exceptions, which outlive the `except` or don't."""


class Bag(Exception):
    def __init__(self, items: list[str]) -> None:
        super().__init__("bag")
        self.items = items
        self.more: list[list[str]] = [items, ["own" + str(len(items))]]


def make(n: int) -> list[str]:
    return [str(i) * 3 for i in range(n)]


def f(n: int) -> str:
    try:
        raise Bag(make(n))
    except Bag as e:
        xs = e.more[1]
        ys = e.items
    zs = make(3)
    return xs[0] + "".join(ys) + zs[2]


def g(n: int) -> str:
    last = "none"
    for i in range(n):
        try:
            if i % 2 == 0:
                raise Bag(make(i))
            raise ValueError(str(i) + "v")
        except Bag as e:
            item = e.more[1][0]
            last = item
            e.items = make(1)
            e.more.clear()
        except ValueError as e:
            last = last + str(e)
    return last


def h(n: int) -> int:
    keep: list[Exception] = []
    for i in range(n):
        try:
            try:
                raise Bag(make(i))
            finally:
                if i == 2:
                    raise KeyError(str(i) + "k")
        except Exception as e:
            keep.append(e)
    total = 0
    for k in keep:
        total += len(str(k))
        if isinstance(k, Bag):
            total += len(k.more[0])
    return total


def deep(n: int) -> int:
    if n == 0:
        raise Bag(make(4))
    try:
        return deep(n - 1)
    except KeyError:
        return 1
    finally:
        make(n)


print(f(3), g(6), h(5))
try:
    deep(50)
except Bag as e:
    b = e
    print(b.items, b.more)


class Cyc(Exception):
    def __init__(self, text: str) -> None:
        super().__init__(text)
        self.me: Cyc | None = None


def cyc(k: int) -> None:
    for i in range(k):
        try:
            c = Cyc(str(i))
            c.me = c
            raise c
        except Cyc as e:
            pass


cyc(100)


def ctx(k: int) -> None:
    old: Exception | None = None
    for i in range(k):
        try:
            try:
                raise ValueError(str(i))
            except ValueError as e:
                raise KeyError(str(i)) from ValueError(i)
        except KeyError as e:
            old = e
    if old is not None:
        print(repr(old), old)


ctx(30)
