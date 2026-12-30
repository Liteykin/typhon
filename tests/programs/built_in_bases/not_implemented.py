"""`NotImplemented` lets the built-in type compare the two."""

import sys


class C(int):
    def __eq__(self, other: object) -> bool:
        if isinstance(other, C):
            return int(self) + 1 == int(other)
        return NotImplemented

    def __hash__(self) -> int:
        return 1


class S(str):
    def __eq__(self, other: object) -> bool:
        return NotImplemented

    def __hash__(self) -> int:
        return 1


n = len(sys.argv)
c = C(n)
print(c == n, n == c, c != n, c == C(2), c == c, c != c)
s = S("a" * n)
t = S("a" * n)
print(s == "a", "a" == s, s == t, s == s, s != t)
