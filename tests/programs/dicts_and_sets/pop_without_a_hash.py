"""Without any entries, `pop` doesn't ask for the hash of the key."""

from collections import defaultdict


class C:
    pass


class D(C):
    __hash__ = None


x = D()
d: dict[C, int] = {}
for go in range(4):
    try:
        if go == 0:
            print(d.pop(x, 1))
        if go == 1:
            print(d.pop(x))
        if go == 3:
            print(defaultdict[C, int](int).pop(x, 1))
    except (TypeError, KeyError) as e:
        print(go, type(e).__name__, e if isinstance(e, TypeError) else "")
