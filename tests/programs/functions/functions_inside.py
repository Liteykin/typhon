"""Inner functions and `nonlocal`: what they share with the function around them, and for how long."""

from collections.abc import Callable


class Node:
    def __init__(self, name: str) -> None:
        self.name = name
        self.action: Callable[[], str] | None = None

    def bind(self, times: int) -> None:
        def act() -> str:
            return self.name * times

        self.action = act


n = Node("ab")
print(n.action is None)
n.bind(3)
if n.action is not None:
    print(n.action())
n = Node("c")
n.bind(2)
act = n.action
print(act() if act else "none")


def many(a: int, b: str, c: list[int], d: float, e: tuple[int, int]) -> Callable[[int], str]:
    def all_of(x: int) -> str:
        c.append(x)
        return f"{a} {b} {c} {d} {e} {x}"

    return all_of


g = many(1, "b", [1, 2], 2.5, (3, 4))
print(g(5))
print(g(6))


def two_levels(start: int) -> Callable[[], Callable[[int], int]]:
    total = start

    def middle() -> Callable[[int], int]:
        def inner(x: int) -> int:
            nonlocal total
            total += x
            return total

        return inner

    return middle


m = two_levels(100)
x, y = m(), m()
print(x(1), y(2), x(3), y(4))


def text_acc() -> tuple[Callable[[str], None], Callable[[], str]]:
    text = ""
    parts: list[str] = []

    def add(s: str) -> None:
        nonlocal text, parts
        text += s
        parts = parts + [s]

    def get() -> str:
        return text + str(parts)

    return add, get


add, get = text_acc()
add("one")
add("two")
print(get())


def later() -> str:
    def show() -> str:
        return "it is " + name

    name = "x"
    first = show()
    name = "y"
    return first + show()


print(later())


def not_yet() -> None:
    def show() -> str:
        return "it is " + name

    try:
        print(show())
    except NameError as e:
        print("NameError", e)
    name = "x"
    print(show())


not_yet()


def names() -> None:
    found: list[Callable[[], str]] = []
    try:
        raise ValueError("inside")
    except ValueError as e:
        found.append(lambda: str(e))
        print(found[0]())
    try:
        print(found[0]())
    except NameError as e2:
        print(e2)


names()


def fact(n: int) -> int:
    def go(k: int, acc: int) -> int:
        return acc if k <= 1 else go(k - 1, acc * k)

    return go(n, 1)


print(fact(10), fact(30))


def walk(tree: dict[str, list[str]], root: str) -> list[str]:
    seen: set[str] = set()
    order: list[str] = []

    def visit(name: str) -> None:
        if name in seen:
            return
        seen.add(name)
        for child in tree.get(name, []):
            visit(child)
        order.append(name)

    visit(root)
    return order


print(walk({"a": ["b", "c"], "b": ["d"], "c": ["d", "a"]}, "a"))


def loops() -> list[int]:
    out: list[int] = []
    count = 0
    while count < 3:
        def bump(by: int) -> None:
            nonlocal count
            count += by
            out.append(count)

        bump(1)
    for i in range(3):
        f = lambda k: k * i
        out.append(f(10))
    return out


print(loops())


def choose(flag: bool) -> Callable[[int], int]:
    if flag:
        def pick(x: int) -> int:
            return x + 1
    else:
        def pick(x: int) -> int:
            return x - 1
    return pick


print(choose(True)(5), choose(False)(5))


def cycle() -> int:
    fs: list[Callable[[], int]] = []

    def me() -> int:
        return len(fs)

    fs.append(me)
    fs.append(lambda: len(fs) * 10)
    return sum(f() for f in fs)


for _ in range(50):
    assert cycle() == 22


def shadow(x: int) -> int:
    def x_plus(x: int) -> int:
        x += 1
        return x

    y = x_plus(x)
    return x * 100 + y


print(shadow(4))


def many_cells() -> tuple[int, float, str, bool, list[int]]:
    a, b, c, d = 1, 1.5, "s", True
    e: list[int] = []

    def change() -> None:
        nonlocal a, b, c, d, e
        a += 1
        b *= 2
        c += c
        d = not d
        e = e + [a]

    for _ in range(3):
        change()
    return a, b, c, d, e


print(many_cells())


def trace(depth: int) -> str:
    def down(k: int) -> str:
        if k == 0:
            raise ValueError(f"at {depth}")
        return down(k - 1)

    try:
        return down(depth)
    except ValueError as e:
        return "caught " + str(e)


print(trace(4))
total = 0


def add_all(items: list[int]) -> None:
    def add(x: int) -> None:
        global total
        total += x

    for item in items:
        add(item)


add_all([1, 2, 3])
print(total)
