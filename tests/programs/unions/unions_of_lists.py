"""Lists, tuples, texts and dictionaries of different types in the same place."""


class Box:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        return f"Box({self.n})"


def total(xs: list[int] | list[float]) -> float:
    result = 0.0
    for x in xs:
        result += x
    return result


def show(xs: list[int] | list[str] | tuple[int, ...]) -> str:
    out: list[str] = []
    for i, x in enumerate(xs):
        out.append(f"{i}={x!r}")
    return ", ".join(out)


def letters(xs: str | list[str]) -> list[str]:
    return [x.upper() for x in xs]


def first(xs: list[Box] | list[int]) -> Box | int:
    return xs[0]


def last(xs: str | list[str]) -> str:
    return xs[-1]


def part(xs: str | list[int]) -> str | list[int]:
    return xs[1:3]


def keys(xs: dict[str, int] | list[str] | set[str]) -> list[str]:
    return sorted(xs)


def has(xs: list[int] | dict[int, str] | set[int], x: int) -> bool:
    return x in xs


def value(xs: dict[str, int] | dict[str, str], key: str) -> int | str:
    return xs[key]


def back(xs: list[int] | str) -> str:
    return "".join(str(x) for x in reversed(xs))


def grow(xs: list[int] | list[str]) -> int:
    count = 0
    for x in xs:
        count += 1
        if count < 3 and isinstance(x, int):
            numbers.append(x + 10)
    return count


numbers = [1, 2]
print(total([1, 2, 3]), total([0.5, 0.25]), total([]))
print(show([1, 2]), show(["a"]), show((7, 8, 9)), show([]), sep=" | ")
print(letters("abc"), letters(["x", "yz"]))
print(first([Box(1), Box(2)]), first([5]))
print(last("abc"), last(["x", "yz"]))
print(part("abcdef"), part([1, 2, 3, 4]))
print(keys({"b": 1, "a": 2}), keys(["z", "y"]), keys({"q"}))
print(has([1, 2], 2), has({1: "a"}, 2), has({3, 4}, 4), has([], 1))
print(value({"a": 1}, "a"), value({"a": "x"}, "a"))
print(back([1, 2, 3]), back("abc"))
print(grow(numbers), numbers, grow(["a"]))
print(list(zip([1, 2], ["a", "b"])), len(show([1])), max(letters("hello")), tuple(letters("hi")))


def changes(d: dict[str, int] | list[str]) -> None:
    for key in d:
        print(key)
        if isinstance(d, dict):
            d[key + "!"] = 1


changes(["a", "b"])
try:
    changes({"a": 1})
except RuntimeError as e:
    print(e)
try:
    print(first([]))
except IndexError as e:
    print(e)
try:
    print(value({"a": "x"}, "b"))
except KeyError as e:
    print(e)
try:
    print(last(""))
except IndexError as e:
    print(e)
