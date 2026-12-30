"""Keys and items that can be `None` or of a wider type, where they are written and not only read."""


class A:
    pass


class B(A):
    pass


def f(d: dict[str, int], k: str | None, e: dict[B, int], a: A, s: set[B], v: list[B]) -> None:
    d[k] = 1
    d[k] += 1
    d.setdefault(k, 2)
    e[a] = 1
    e[a] += 1
    e.setdefault(a, 3)
    print(e[a], a in e, a in s, a in v, v.count(a), v.index(a), e.get(a), k in d, d[k])
    s.add(a)
    s.discard(a)
    v.remove(a)
    v.append(a)
    del e[a]
    del d[k]
