"""A list or something else in one place, without any `Any`."""


def small(xs: list[str] | tuple[str, ...]) -> str:
    return min(xs)


def large(xs: list[float] | set[float]) -> float:
    return max(xs, default=0.5)


def total(xs: list[float] | tuple[float, ...]) -> float:
    return sum(xs)


def letters(xs: str | list[str]) -> tuple[str, bool, bool]:
    return max(xs), any(xs), all(xs)


def ordered(xs: str | list[str] | dict[str, int]) -> list[str]:
    return sorted(xs)


def longest(xs: list[str] | tuple[str, ...]) -> str:
    return max(xs, key=len)


print(small(["b", "a"]), small(("d", "c")))
print(large([1.5, 2.5]), large({3.5, 1.0}), large([]))
print(total([1.5, 2.5]), total((1.0, 0.25)))
print(letters("abc"), letters(["x", ""]))
print(ordered("cab"), ordered(["b", "a"]), ordered({"z": 1, "y": 2}))
print(longest(["b", "aa"]), longest(("ddd", "c")))
