"""Going over an enum, and what `sorted`, `zip`, `join` and `*` make of it."""

from enum import Enum, StrEnum


class S(StrEnum):
    A = "a"
    B = "b"


class C(Enum):
    X = 1
    Y = 2


print(list(S), [s for s in S], sorted(S), len(S), tuple(C))
print(",".join(S))
print({s: 1 for s in S}, set(C) == {C.X, C.Y}, max(S), min(S, key=len), list(reversed(C)))
print([*S], list(enumerate(C)), list(zip(S, C)), sum(c.value for c in C), any(S), dict(zip(S, C)))
for s in S:
    print(s)
print(*C)
a, b = S
print(a, b, S.A in S, C.X in C)
first, *rest = C
print(first, rest)
xs = [C.Y]
xs.extend(C)
ys = {S.A}
ys.update(S)
print(xs, len(ys), S.A.join(S), "-".join(s.upper() for s in S))
