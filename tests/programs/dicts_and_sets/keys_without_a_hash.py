"""Python says what a key without a hash was for, and which one it was."""

import sys


class C:
    def __init__(self, x: int) -> None:
        self.x = x

    def __repr__(self) -> str:
        return f"{type(self).__name__}({self.x})"


class D(C):
    __hash__ = None


class E(C):
    def __hash__(self) -> int:
        raise TypeError("own", 1)


class V(C):
    def __hash__(self) -> int:
        raise ValueError("bad")


class S(TypeError):
    pass


class F(C):
    def __hash__(self) -> int:
        raise S("below")


def tries(x: C) -> None:
    d: dict[C, int] = {}
    s: set[C] = set()
    for go in range(24):
        try:
            if go == 0:
                print({x: 1} != {})
            elif go == 1:
                d[x] = 1
            elif go == 2:
                print(x in d)
            elif go == 3:
                print(d[x])
            elif go == 4:
                print(d.get(x))
            elif go == 5:
                print(d.pop(x, 1))
            elif go == 6:
                print(d.setdefault(x, 1))
            elif go == 7:
                del d[x]
            elif go == 8:
                s.add(x)
            elif go == 9:
                print(x in s)
            elif go == 10:
                s.discard(x)
            elif go == 11:
                s.remove(x)
            elif go == 12:
                print(len({x}))
            elif go == 13:
                print(len({y for y in [x]}))
            elif go == 14:
                print(len({y: 1 for y in [x]}))
            elif go == 15:
                print(len(set([x])))
            elif go == 16:
                print(len(frozenset([x])))
            elif go == 17:
                print(len(dict([(x, 1)])))
            elif go == 18:
                print(len(dict.fromkeys([x])))
            elif go == 19:
                s.update([x])
            elif go == 20:
                print(hash(x) != 0)
            elif go == 21:
                print(hash((x, 1)) != 0)
            elif go == 22:
                print(len({(x, 1): 1}))
            elif go == 23:
                d[x] += 1
            print(go, "fine")
        except Exception as e:
            print(go, type(e).__name__, e)


for x in [C(len(sys.argv)), D(1), E(1), V(1), F(1)]:
    print(type(x).__name__)
    tries(x)
