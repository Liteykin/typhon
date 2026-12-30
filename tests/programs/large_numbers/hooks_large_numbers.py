"""`__eq__`, `__lt__`, `__hash__` and `__repr__` that compute with numbers beyond 64 bits."""


class P:
    def __init__(self, a: int, b: int) -> None:
        self.a = a
        self.b = b
        self.all = [a]

    def __eq__(self, other: object) -> bool:
        return isinstance(other, P) and self.a * other.b == other.a * self.b

    def __lt__(self, other: "P") -> bool:
        return self.a * other.b < other.a * self.b

    def __hash__(self) -> int:
        return hash(self.a**5 + self.b**7)

    def __repr__(self) -> str:
        return f"{self.a**3}/{self.b}"


big = 2**62
v = [P(big, 3), P(big - 1, 3), P(5, 7), P(1, big), P(-big, 11)]
print(P(big, 3) in v, v.index(P(5, 7)), v.count(P(1, big)))
print(sorted(v), max(v), min(v))
print({p: p.a for p in v})
print(hash(v[0]), len({P(big, 3), P(big, 3)}), [v[0]] == [P(big, 3)], hash((v[1], 2)))
