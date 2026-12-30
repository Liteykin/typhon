"""What the first loop of a generator goes over is computed before the other arguments."""

from collections.abc import Iterator


def say(text: str, n: int) -> int:
    print(text, n)
    return n


def items(text: str, n: int) -> list[int]:
    print("items", text)
    return list(range(n))


def steps(n: int) -> Iterator[int]:
    print("steps start")
    for i in range(n):
        yield i


class Rows:
    def __init__(self) -> None:
        self.names = {"a": 1, "b": 2}

    def twice(self, n: int) -> int:
        return n * 2


def main() -> None:
    v = 1
    print(next((x for x in items("next", 3) if x != v and say("test", x) > 5), (v := 2)), v)
    v = 1
    print(next((x for x in [v, 5] if x != v), (v := 5)), v)
    v = 1
    print(sum((x * v for x in items("sum", 3 + v)), (v := 10)), v)
    v = 1
    print(max((x for x in items("max", v) if x > 3), default=say("default", 7)), v)
    v = 1
    print(sorted((x * v for x in items("sorted", 3)), reverse=say("reverse", 1) == 1), v)
    print(sorted(items("list", 3), reverse=say("reverse", 1) == 1), sum(items("s", 3), say("start", 2)))
    print(min(items("m", 0), default=say("default", 2)), next(iter(items("i", 2)), say("default", 3)))
    print(next((x for x in range(say("range", 3)) if x > 5), say("default", 9)))
    print(next((a + b for a, b in zip(items("a", 2), items("b", 2)) if a > 5), say("default", 9)))
    print(next((a + b for a, b in enumerate(reversed(items("a", 2)), v) if a > 5), say("default", 9)))
    print(next((x for x in steps(say("n", 2)) if x > 0), say("default", 9)), next(steps(2), say("default", 1)))
    r = Rows()
    print(next((k for k, n in r.names.items() if n == v), str(v := 2)), v)
    print(next((k for k in {v, 7} if k == v), (v := 7)), v)
    print(sum(map(r.twice, items("map", 3)), say("start", 5)), next(filter(None, items("f", 2)), say("d", 4)))
    print(next((x + y for x in items("x", 2) for y in items("y", 2) if y > v), say("default", 8)))
    xs = [1]
    print(next((x for x in xs if x > 1), say("len", len(xs))), xs)


main()
