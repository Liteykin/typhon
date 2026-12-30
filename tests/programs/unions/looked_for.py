"""`in`, `get`, `index`, `count` and `remove` with a value whose type is wider than that of the items."""


class A:
    def __init__(self, n: int) -> None:
        self.n = n


class B(A):
    pass


def look(d: dict[str, int], k: str | None, e: dict[B, int], a: A, s: set[B], v: list[B]) -> None:
    print(a in e, a in s, a in v, v.count(a), e.get(a), k in d, a not in v)
    s.discard(a)
    if a in v:
        print(v.index(a), e[a])
        e[a] += 1
        v.remove(a)
        del e[a]
    print(len(v), len(s), len(e))


b = B(1)
look({"a": 1}, None, {b: 1, B(2): 2}, b, {b, B(3)}, [B(4), b])
look({"a": 1}, "a", {b: 1, B(2): 2}, A(1), {b, B(3)}, [B(4), b])
words: list[str] = ["a", "b"]
w: str | None = "b"
n: int | None = 3
numbers = [1, 2, 3]
print(words.count(w), words.index(w), numbers.count(n), numbers.index(n), w in words, n in numbers)
numbers.remove(n)
n = None
w = None
print(words.count(w), numbers.count(n), numbers)
x: float | None = 2.5
floats = [1.0, 2.5]
print(floats.count(x), floats.index(x), x in floats, x not in floats)
x = None
print(floats.count(x), x in floats, x not in floats)
t: tuple[int, int] | None = (1, 2)
pairs = [(0, 1), (1, 2)]
print(pairs.count(t), pairs.index(t), t in pairs)
t = None
print(pairs.count(t), t in pairs, t not in pairs)
