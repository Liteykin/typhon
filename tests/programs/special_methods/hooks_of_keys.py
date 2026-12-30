"""Which keys a dictionary and a set compare, and in which order."""


class T:
    def __init__(self, a: int) -> None:
        self.a = a

    def __eq__(self, other: object) -> bool:
        print("eq", self.a, other.a if isinstance(other, T) else None)
        return isinstance(other, T) and self.a == other.a

    def __hash__(self) -> int:
        return self.a % 3


v = [T(1), T(2), T(4), T(5), T(3)]
d: dict[T, int] = {}
for x in v:
    print("get", x.a)
    d[x] = d.get(x, 0) + 1
print("in")
print(T(9) in d)
print("copy")
e = d.copy()
print("equal")
print(d == e)
print("pop")
d.pop(v[0])
print(len(d), v[0] in d, v[-1] in d)
print("set")
s = set(v)
print("again")
print(s == set(v[::-1]))
