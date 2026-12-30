"""Module variables, attributes and captured variables with several types, which functions change."""

from collections.abc import Callable, Iterator


class Account:
    limit: int | str = "none"

    def __init__(self) -> None:
        self.state: int | str = 0

    def change(self) -> None:
        self.state = "changed"


shared: int | str = 5


def change() -> None:
    global shared
    shared = "new"


def use() -> str:
    if isinstance(shared, int):
        return f"int {shared + 1}"
    return shared.upper()


print(use())
change()
print(use())
a = Account()
print(a.state, Account.limit, a.limit)
if isinstance(a.state, int):
    print(a.state + 1)
    a.state += 1
    print(a.state)
a.change()
print(a.state)


def twice(f: Callable[[int | str], str], x: int | str) -> str:
    return f(x) + f(x)


print(twice(lambda x: str(x) + "!", 3), twice(repr, "a"))


def numbers(n: int) -> Iterator[int | str]:
    for i in range(n):
        if i % 3 == 0:
            yield "fizz"
        else:
            yield i


print(list(numbers(7)))
for item in numbers(4):
    if isinstance(item, str):
        print(item.title())
    else:
        print(item * 10)


def fact(n: int | str) -> int | str:
    if isinstance(n, str):
        return n
    if n <= 1:
        return 1
    rest = fact(n - 1)
    if isinstance(rest, int):
        return rest * n
    return "?"


print(fact(5), fact("x"), fact(20))


def outer(x: int | str) -> Callable[[], str]:
    y: int | str = x

    def inner() -> str:
        nonlocal y
        if isinstance(y, int):
            y += 1
            if y > 3:
                y = "big"
        return str(y)

    return inner


f = outer(2)
print(f(), f(), f())


def many(a: int | str = 1, *rest: int | str, key: int | None | str = None) -> str:
    return f"{a} {rest} {key}"


print(many(), many("x", 1, "2"), many(1, key="k"), many(1, key=3))
t: tuple[int, str] | int = (1, "a")
if isinstance(t, tuple):
    x, y = t
    print(x, y)
t = 5
print(t)
total: int | float = 0
for i in range(5):
    total += i if i % 2 == 0 else i / 2
print(total)
while isinstance(total, float) and total > 1:
    total = total / 2
print(total)
assert isinstance(a.state, str)
print(a.state.upper())
