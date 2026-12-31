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


class Loud:
    def __init__(self, number: int) -> None:
        self.number = number

    def __hash__(self) -> int:
        print("hash", self.number, end=" ")
        return self.number


a, b, c = Loud(1), Loud(2), Loud(3)
for order in ((a, b, c), (c, b, a), (b, a, c)):
    found = {a: 1, b: 2, c: 3}
    for key in order:
        del found[key]
    # Everything was removed, which is as good as nothing.
    print(len(found), found.pop(a, 0), found.pop(b, 0))
