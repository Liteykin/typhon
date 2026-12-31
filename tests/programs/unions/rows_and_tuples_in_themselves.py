"""Types that contain themselves in tuples of a known length and in others of any length."""

type Rows = int | tuple[Rows, ...]
type Both = int | tuple[int, str, Both] | tuple[Both, ...]
type Nested = int | tuple[tuple[int, int], str, Nested] | tuple[Nested, ...]
type Pairs = int | tuple[int, Pairs]


def rows(n: int) -> Rows:
    return n if n < 2 else (rows(n - 1), rows(n - 2)) if n < 4 else ()


def both(n: int) -> Both:
    return n if n < 2 else (1, "a", both(n - 1)) if n < 4 else (both(n - 2), 1)


def nested(n: int) -> Nested:
    return n if n < 2 else ((1, 1), "a", nested(n - 1)) if n < 4 else (nested(n - 2), 1)


def pairs(n: int) -> Pairs:
    return n if n < 2 else (1, pairs(n - 1))


for n in range(6):
    a, b, c, d = rows(n), both(n), nested(n), pairs(n)
    for m in range(6):
        e, f, g, h = rows(m), both(m), nested(m), pairs(m)
        print(n, m, a == e, b == f, c == g, d == h, b != f, a == b, d == a, a == h)
        print(a in (e, 1), b in (f, 1), c in (g, 1), d in (h, 1), a in [e], b in [f], c in [g], d in [h])
        print(hash(a) == hash(e), {b: 1} == {f: 1}, {c} == {g}, {d: 1}.get(h))
