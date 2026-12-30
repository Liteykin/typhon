"""`==`, `hash`, `bool`, `str` and `+` of a class, called through a union."""


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Money) and self.cents == other.cents

    def __hash__(self) -> int:
        return hash(self.cents)

    def __str__(self) -> str:
        return f"{self.cents / 100:.2f}"

    def __repr__(self) -> str:
        return f"Money({self.cents})"

    def __bool__(self) -> bool:
        return self.cents != 0

    def __add__(self, other: "Money | int") -> "Money":
        if isinstance(other, int):
            return Money(self.cents + other)
        return Money(self.cents + other.cents)


def pay(x: Money | int | str) -> str:
    if x:
        return f"pay {x} {x!r}"
    return "free"


print(pay(Money(5)), pay(Money(0)), pay(0), pay(3), pay(""), pay("x"))


def any(x: Money | int) -> Money | int:
    return x


a = any(Money(3))
b = any(3)
c = any(Money(3))
print(a == b, a == c, b == 3, a != c, a == Money(3), Money(3) == c)
print(Money(1) + 5, Money(1) + Money(2))
both: list[Money | int] = [Money(1), 2]
for x in both:
    print(Money(1) + x)
print({Money(1): 1, 2: 2} == {2: 2, Money(1): 1}, len({Money(1), 1, Money(1), 1}))
calls = 0


class Loud:
    def __repr__(self) -> str:
        global calls
        calls += 1
        return "loud"


items: list[Loud | int] = [Loud(), 1, Loud()]
for i in range(2):
    before = calls
    text = f"{items[0]} {items}"
    print(text, calls - before)
state: int | str = 0


def step() -> None:
    global state
    if isinstance(state, int):
        state = state + 1 if state < 2 else "done"
    else:
        state = 0


for i in range(5):
    step()
    print(state, end=" ")
print()
big = 2 ** 62
n: int | str = big
if isinstance(n, int):
    n = n * 4
    print(n, n // 3, n == big * 4)
wide: list[int | str] = [big, "x"]
print(wide, wide[0] == big)
try:
    raise ValueError("bad") if isinstance(n, int) else KeyError("k")
except (ValueError, KeyError) as e:
    print(type(e).__name__, e)


def risky(x: int | str) -> int:
    return int(x)


for value in [5, "7", "z"]:
    try:
        print(risky(value))
    except ValueError as e:
        print("error:", e)
with_none: dict[str, int | str | None] = {"a": 1, "b": None}
print(with_none.get("a"), with_none.get("b"), with_none.get("c"), with_none["b"] is None)
print(with_none.pop("a"), with_none.setdefault("z", "zz"), with_none)
