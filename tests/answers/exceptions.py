"""Which exceptions leave a function, and which are caught in it."""


def read(text: str) -> int:
    return int(text)


def safe(text: str) -> int:
    try:
        return read(text)
    except ValueError:
        return 0


def logged(text: str) -> int:
    try:
        return read(text)
    except ValueError:
        print("bad")
        raise


def at(xs: list[int], i: int) -> int:
    return xs[i]


def part(d: dict[str, int], k: str, sep: str) -> int:
    a = d[k]
    b = len(k.split(sep)) + len(k.split(","))
    return a // b


def first(xs: list[int]) -> int:
    try:
        return at(xs, 0) + at(xs, 5)
    except (IndexError, KeyError) as e:
        print(e)
        return 0


print(safe("1"), logged("2"), first([1]), part({"a": 1}, "a", "b"))
