"""Module variables with one value for the whole program, next to code for other types."""

from collections.abc import Iterator


class D:
    def __init__(self, b: bool) -> None:
        self.b = b

    def __str__(self) -> str:
        return f"D({self.b})"


def same(d: D) -> D:
    return d


def one(d: D) -> Iterator[D]:
    yield D(d.b) if (v := d) else v


w: int | D = 1
s: str | D | int = "a"
q: str | float = 1.5
if isinstance(w, D):
    print(w.b, [w][0].b)
elif isinstance(s, str):
    print(w + 1, s.upper())
print(same(w if isinstance(w, D) else D(True)), (s if isinstance(s, D) else D(False)).b)
for d in one(w if isinstance(w, D) else D(True)):
    print(d)
print([str(x) for x in [s if isinstance(s, D) else D(False)]], w, s, q)
if isinstance(q, str):
    print(q + "a", [q], {q: 1}, f"{q}", q == "a", q in ["b"])
elif q > 1:
    print(q, w == 1, w == 1.0, s == "a", s in ["a", "b"], q in [1.5])


def inside() -> None:
    if isinstance(s, int):
        print(s + 1, w)
    elif isinstance(s, D):
        print(s.b)
    else:
        print(s * 2, w, isinstance(w, D) and w.b)


inside()
