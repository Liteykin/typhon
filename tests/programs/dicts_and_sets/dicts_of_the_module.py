"""Dictionaries and sets as module variables, inside of each other, and with large keys."""

d = {"a": 1}
s = {1, 2}


def look(k: str) -> int:
    return d[k]


def put(k: str, n: int) -> None:
    d[k] = n
    s.add(n)


for i in range(40):
    put(str(i), i)
print(look("5"), len(d), len(s), s)
print(max(d, key=len), sorted(d.items(), key=lambda p: (p[1], p[0]))[:3])
x = {"k": {"j": {1: "deep"}}}
print(x["k"]["j"][1], x)
print({1.0, 2.0, 0.5}, {-1, -2, -3}, {2**61, 2**61 - 1, 2**62})
print({True, False}, {(1, 2), (2, 1)}, {(1.5, 2)})
print({i: {j for j in range(i)} for i in range(4)})
big = {10**18: 1, -(10**18): 2}
print(big, 10**19 in big, big.get(10**20))
print(str({"a": "b"}), repr({"q'"}), f"{ {'a': 1} }")
print([1, 2] in [[1, 2]], {"a": 1} == {"a": 1}, [{1}] == [{1}], {"a": [1]} == {"a": [1]})
m = {"b": 1, "a": 2}
n = {"a": 2, "b": 1}
print(m == n, list(m) == list(n), m != n)
