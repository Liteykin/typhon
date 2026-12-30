"""`UserDict` and `UserList`, and classes below them."""
import sys
from collections import UserDict, UserList


class Lower(UserDict[str, int]):
    def __setitem__(self, key: str, item: int) -> None:
        super().__setitem__(key.lower(), item)

    def __getitem__(self, key: str) -> int:
        return super().__getitem__(key.lower())

    def __contains__(self, key: object) -> bool:
        return isinstance(key, str) and key.lower() in self.data


class Limited(UserList[int]):
    def __init__(self, limit: int) -> None:
        super().__init__()
        self.limit = limit

    def append(self, item: int) -> None:
        if len(self) >= self.limit:
            raise OverflowError(f"only {self.limit}")
        super().append(item)


n = len(sys.argv)
d = Lower({"A": n, "B": 2})
d["C"] = 3
d.update({"D": 4})
d.update([("E", 5)])
d.update(F=6)
print(d, d["a"], "A" in d, "z" in d, len(d), list(d), d.get("E"), d.get("zz"), d.get("zz", 7), d.pop("a"), d.pop("A", 0))
print(d.setdefault("Q", 9), d.setdefault("q", 10), d.popitem(), list(d.items()), list(d.keys()), list(d.values()), sorted(d))
d |= {"m": 1}
print(d, d == Lower(d), d.data, isinstance(d, dict), isinstance(d, UserDict))
try:
    d["nope"]
except KeyError as e:
    print("missing", e)
d.clear()
print(d, bool(d))
u: UserDict[int, str] = UserDict({1: "a"})
print(u | {2: "b"}, u.copy(), u == {1: "a"})
b = Limited(2)
b.append(n)
b.append(2)
try:
    b.append(3)
except OverflowError as e:
    print(e)
print(b, len(b), b[0], b[-1], 2 in b, list(reversed(b)), b.index(2), b.data, [x for x in b])
b += [7]
b.sort(reverse=True)
b.insert(0, 5)
b.extend([1, 1])
print(b, b.count(1), b.pop(), b == [5, 7, 2, 1, 1], b == [5, 7, 2, 1], max(b), sum(b))
c = UserList([3, 1])
print(c + [4], [0] + c, c * 2, c + UserList([9]), c.copy(), c < UserList([4]))
