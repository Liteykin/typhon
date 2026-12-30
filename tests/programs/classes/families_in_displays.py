"""Objects of a class and of one below it in the same set or list."""


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        return f"{type_name(self)}({self.n})"

    def __eq__(self, other: object) -> bool:
        return isinstance(other, A) and self.n == other.n

    def __hash__(self) -> int:
        return hash(self.n)

    def __lt__(self, other: "A") -> bool:
        return self.n < other.n


class B(A):
    pass


def type_name(a: A) -> str:
    return "B" if isinstance(a, B) else "A"


s = {A(1), A(2)}
print(sorted(s | {B(3)}), sorted({B(4)} | s), len(s & {B(1)}), sorted(s - {B(2)}), sorted(s ^ {B(1)}))
v = [A(1)]
print(v + [B(2)], [B(0)] + v, v if len(v) > 3 else [B(7)])
print(B(1) == A(1), A(1) in [B(1)], B(1) in s, max(A(1), B(2)), max(B(3), A(2)))
d = {A(1): "a"} | {B(1): "b"}
print(d)
