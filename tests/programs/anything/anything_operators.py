"""Every operator, method and function with every pair of values in an `Any`."""

from collections.abc import Callable
from typing import Any


def values() -> list[Any]:
    more: list[Any] = [0, 3, -2, 2.5, -0.5, True, "a", "", "bc", [1], [], [1, "a"], (1, 2), (), {"a": 1}, {}, None]
    return more


def same() -> list[Any]:
    return values()


def op0(a: Any, b: Any) -> Any:
    return a + b


def set0(a: Any, b: Any) -> Any:
    a += b
    return a


def op1(a: Any, b: Any) -> Any:
    return a - b


def set1(a: Any, b: Any) -> Any:
    a -= b
    return a


def op2(a: Any, b: Any) -> Any:
    return a * b


def set2(a: Any, b: Any) -> Any:
    a *= b
    return a


def op3(a: Any, b: Any) -> Any:
    return a / b


def set3(a: Any, b: Any) -> Any:
    a /= b
    return a


def op4(a: Any, b: Any) -> Any:
    return a // b


def set4(a: Any, b: Any) -> Any:
    a //= b
    return a


def op5(a: Any, b: Any) -> Any:
    return a % b


def set5(a: Any, b: Any) -> Any:
    a %= b
    return a


def op6(a: Any, b: Any) -> Any:
    return a ** b


def set6(a: Any, b: Any) -> Any:
    a **= b
    return a


def op7(a: Any, b: Any) -> Any:
    return a & b


def set7(a: Any, b: Any) -> Any:
    a &= b
    return a


def op8(a: Any, b: Any) -> Any:
    return a | b


def set8(a: Any, b: Any) -> Any:
    a |= b
    return a


def op9(a: Any, b: Any) -> Any:
    return a ^ b


def set9(a: Any, b: Any) -> Any:
    a ^= b
    return a


def op10(a: Any, b: Any) -> Any:
    return a << b


def set10(a: Any, b: Any) -> Any:
    a <<= b
    return a


def op11(a: Any, b: Any) -> Any:
    return a >> b


def set11(a: Any, b: Any) -> Any:
    a >>= b
    return a


def op12(a: Any, b: Any) -> Any:
    return a @ b


def set12(a: Any, b: Any) -> Any:
    a @= b
    return a


def cmp0(a: Any, b: Any) -> Any:
    return a < b


def cmp1(a: Any, b: Any) -> Any:
    return a <= b


def cmp2(a: Any, b: Any) -> Any:
    return a > b


def cmp3(a: Any, b: Any) -> Any:
    return a >= b


def cmp4(a: Any, b: Any) -> Any:
    return a == b


def cmp5(a: Any, b: Any) -> Any:
    return a != b


def cmp6(a: Any, b: Any) -> Any:
    return a in b


def cmp7(a: Any, b: Any) -> Any:
    return a not in b


def item(a: Any, b: Any) -> Any:
    return a[b]


def put(a: Any, b: Any) -> Any:
    a[b] = 7
    return a


def drop(a: Any, b: Any) -> Any:
    del a[b]
    return a


def grow(a: Any, b: Any) -> Any:
    a[b] += 1
    return a


def cut(a: Any, b: Any) -> Any:
    return a[b:]


def cut_back(a: Any, b: Any) -> Any:
    return a[::b]


def digits(a: Any, b: Any) -> Any:
    return round(a, b)


def least(a: Any, b: Any) -> Any:
    return min(a, b)


def most(a: Any, b: Any) -> Any:
    return max(a, b)


def total(a: Any, b: Any) -> Any:
    return sum(a, b)


def pop(a: Any, b: Any) -> Any:
    return a.pop(b)


def get(a: Any, b: Any) -> Any:
    return a.get(b, "no")


def index(a: Any, b: Any) -> Any:
    return a.index(b)


def count(a: Any, b: Any) -> Any:
    return a.count(b)


def append(a: Any, b: Any) -> Any:
    a.append(b)
    return a


def neg(a: Any) -> Any:
    return -a


def pos(a: Any) -> Any:
    return +a


def invert(a: Any) -> Any:
    return ~a


def size(a: Any) -> Any:
    return abs(a)


def whole(a: Any) -> Any:
    return int(a)


def real(a: Any) -> Any:
    return float(a)


def rounded(a: Any) -> Any:
    return round(a)


def length(a: Any) -> Any:
    return len(a)


def text(a: Any) -> Any:
    return str(a)


def shown(a: Any) -> Any:
    return repr(a)


def truth(a: Any) -> Any:
    return bool(a)


def negated(a: Any) -> Any:
    return not a


def kind(a: Any) -> Any:
    return type(a).__name__


def loop(a: Any) -> Any:
    all: list[Any] = []
    for each in a:
        all.append(each)
    return all


def order(a: Any) -> Any:
    return sorted(a)


def back(a: Any) -> Any:
    return sorted(a, reverse=True)


def lowest(a: Any) -> Any:
    return min(a)


def highest(a: Any) -> Any:
    return max(a)


def summed(a: Any) -> Any:
    return sum(a)


def joined(a: Any) -> Any:
    return "-".join(a)


def as_list(a: Any) -> Any:
    return list(a)


def parts(a: Any) -> Any:
    x, y = a
    return [y, x]


def upper(a: Any) -> Any:
    return a.upper()


def keys(a: Any) -> Any:
    return [key for key in a.keys()]


def items(a: Any) -> Any:
    return [[key, value] for key, value in a.items()]


def pop_last(a: Any) -> Any:
    return a.pop()


def same_again(a: Any) -> Any:
    return a.copy()


def empty(a: Any) -> Any:
    a.clear()
    return a


def form0(a: Any) -> Any:
    return f"{a:5}"


def form1(a: Any) -> Any:
    return f"{a:<5}"


def form2(a: Any) -> Any:
    return f"{a:>5}"


def form3(a: Any) -> Any:
    return f"{a:^5}"


def form4(a: Any) -> Any:
    return f"{a:=5}"


def form5(a: Any) -> Any:
    return f"{a:+}"


def form6(a: Any) -> Any:
    return f"{a:d}"


def form7(a: Any) -> Any:
    return f"{a:f}"


def form8(a: Any) -> Any:
    return f"{a:.2f}"


def form9(a: Any) -> Any:
    return f"{a:s}"


def form10(a: Any) -> Any:
    return f"{a:,}"


def form11(a: Any) -> Any:
    return f"{a:_}"


def form12(a: Any) -> Any:
    return f"{a:x}"


def form13(a: Any) -> Any:
    return f"{a:#x}"


def form14(a: Any) -> Any:
    return f"{a:c}"


def form15(a: Any) -> Any:
    return f"{a:%}"


def form16(a: Any) -> Any:
    return f"{a:e}"


def form17(a: Any) -> Any:
    return f"{a:g}"


def form18(a: Any) -> Any:
    return f"{a:.3}"


def form19(a: Any) -> Any:
    return f"{a:#}"


def form20(a: Any) -> Any:
    return f"{a:05}"


def form21(a: Any) -> Any:
    return f"{a:b}"


def form22(a: Any) -> Any:
    return f"{a:_x}"


def two(name: str, f: Callable[[Any, Any], Any]) -> None:
    for a in range(17):
        for b in range(17):
            x, y = values()[a], same()[b]
            if name in ("op6", "set6") and a in (2, 4) and b in (3, 4):
                continue
            if name == "put" and a in (14, 15) and b in (0, 1, 2, 3, 4, 5, 12, 13, 16):
                continue
            try:
                found = f(x, y)
                print(name, a, b, found, type(found).__name__)
            except Exception as e:
                print(name, a, b, type(e).__name__, e)


def one(name: str, f: Callable[[Any], Any]) -> None:
    for a in range(17):
        try:
            found = f(values()[a])
            print(name, a, found, type(found).__name__)
        except Exception as e:
            print(name, a, type(e).__name__, e)


two("op0", op0)
two("set0", set0)
two("op1", op1)
two("set1", set1)
two("op2", op2)
two("set2", set2)
two("op3", op3)
two("set3", set3)
two("op4", op4)
two("set4", set4)
two("op5", op5)
two("set5", set5)
two("op6", op6)
two("set6", set6)
two("op7", op7)
two("set7", set7)
two("op8", op8)
two("set8", set8)
two("op9", op9)
two("set9", set9)
two("op10", op10)
two("set10", set10)
two("op11", op11)
two("set11", set11)
two("op12", op12)
two("set12", set12)
two("cmp0", cmp0)
two("cmp1", cmp1)
two("cmp2", cmp2)
two("cmp3", cmp3)
two("cmp4", cmp4)
two("cmp5", cmp5)
two("cmp6", cmp6)
two("cmp7", cmp7)
two("item", item)
two("put", put)
two("drop", drop)
two("grow", grow)
two("cut", cut)
two("cut_back", cut_back)
two("digits", digits)
two("least", least)
two("most", most)
two("total", total)
two("pop", pop)
two("get", get)
two("index", index)
two("count", count)
two("append", append)
one("neg", neg)
one("pos", pos)
one("invert", invert)
one("size", size)
one("whole", whole)
one("real", real)
one("rounded", rounded)
one("length", length)
one("text", text)
one("shown", shown)
one("truth", truth)
one("negated", negated)
one("kind", kind)
one("loop", loop)
one("order", order)
one("back", back)
one("lowest", lowest)
one("highest", highest)
one("summed", summed)
one("joined", joined)
one("as_list", as_list)
one("parts", parts)
one("upper", upper)
one("keys", keys)
one("items", items)
one("pop_last", pop_last)
one("same_again", same_again)
one("empty", empty)
one("form0", form0)
one("form1", form1)
one("form2", form2)
one("form3", form3)
one("form4", form4)
one("form5", form5)
one("form6", form6)
one("form7", form7)
one("form8", form8)
one("form9", form9)
one("form10", form10)
one("form11", form11)
one("form12", form12)
one("form13", form13)
one("form14", form14)
one("form15", form15)
one("form16", form16)
one("form17", form17)
one("form18", form18)
one("form19", form19)
one("form20", form20)
one("form21", form21)
one("form22", form22)
