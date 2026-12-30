"""What `isinstance` leaves of a union in loops, after `return`, with `and`, `or` and `not`."""

from dataclasses import dataclass, field
from enum import Enum


def loop(x: int | str) -> str:
    out = ""
    while isinstance(x, int):
        out += str(x)
        if x > 3:
            x = "end"
        else:
            x += 1
    return out + x


def join(flag: bool, x: int | str | None) -> int:
    if x is None:
        x = 5
    elif isinstance(x, str):
        x = len(x)
    return x + 1


def early(x: int | list[int] | None) -> int:
    if x is None:
        return 0
    if isinstance(x, list):
        x = sum(x)
    return x * 2


def count(values: list[int | str | None]) -> dict[str, int]:
    found = {"int": 0, "str": 0, "none": 0}
    for value in values:
        if value is None:
            found["none"] += 1
            continue
        if isinstance(value, str):
            found["str"] += len(value)
        else:
            found["int"] += value
    return found


print(loop(1), loop("x"), loop(7))
print(join(True, None), join(True, "abc"), join(False, 7))
print(early(None), early([1, 2, 3]), early(4))
print(count([1, "ab", None, 3, None]))


class Color(Enum):
    RED = 1
    GREEN = 2


@dataclass(frozen=True)
class Token:
    kind: Color
    value: int | float | str


@dataclass
class Tree:
    left: "Tree | int"
    right: "Tree | int"

    def total(self) -> int:
        left = self.left if isinstance(self.left, int) else self.left.total()
        right = self.right if isinstance(self.right, int) else self.right.total()
        return left + right


@dataclass
class Bag:
    items: list[int | str] = field(default_factory=list)
    last: int | str | None = None

    def add(self, item: int | str) -> None:
        self.items.append(item)
        self.last = item


tokens = [Token(Color.RED, 1), Token(Color.GREEN, 1.5), Token(Color.RED, "x")]
for token in tokens:
    print(token, hash(token) == hash(Token(token.kind, token.value)))
    match token:
        case Token(value=int(n)):
            print("int", n + 1)
        case Token(value=float(f)):
            print("float", f * 2)
        case Token(kind=kind, value=str(s)):
            print("str", s, kind)
print(Tree(Tree(1, 2), Tree(3, Tree(4, 5))).total(), Tree(1, Tree(2, 3)))
bag = Bag()
bag.add(1)
bag.add("two")
print(bag, bag == Bag([1, "two"], "two"), bag == Bag([1, "two"], 2))
seen: set[Token] = set(tokens)
print(len(seen), Token(Color.RED, 1.0) in seen, Token(Color.RED, 2) in seen)


def unused_swap(pair: tuple[int, str] | tuple[str, int]) -> str:
    first, second = 1, 2
    return f"{first} {second}"


def evaluate(tokens: list[str]) -> int | float:
    stack: list[int | float] = []
    for token in tokens:
        if token in ("+", "-", "*", "/"):
            b, a = stack.pop(), stack.pop()
            if token == "+":
                stack.append(a + b)
            elif token == "-":
                stack.append(a - b)
            elif token == "*":
                stack.append(a * b)
            else:
                stack.append(a / b)
        elif "." in token:
            stack.append(float(token))
        else:
            stack.append(int(token))
    return stack.pop()


print(evaluate("1 2 + 3 *".split()), evaluate("1 2.5 + 3 *".split()), evaluate("1 2 /".split()))
x: int | str = 1
for i in range(3):
    if isinstance(x, int):
        x = str(x + i)
    else:
        x = int(x) + i
    print(repr(x))
y: int | str
if len(tokens) > 2:
    y = 1
else:
    y = "a"
print(y)
z = 1 if len(tokens) > 5 else "many"
print(z)
w = bag.last or "nothing"
print(w)
v = None if len(tokens) > 2 else 3 if len(tokens) > 1 else "b"
print(v)


def money(x: int | float, width: int) -> str:
    return f"{x:.2f}|{x:>{width}}|{x:,}|{x:g}|{x:%}|{x!r:>6}"


print(money(3, 6), money(1234.5, 9))


def label(x: int | str) -> str:
    return f"[{x:<5}] {x:>4}"


print(label(1), label("a"))
