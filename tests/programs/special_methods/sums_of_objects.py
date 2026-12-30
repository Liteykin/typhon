"""`sum` of objects starts with `0 + object`, which is `__radd__`."""


class V:
    def __init__(self, x: int) -> None:
        self.x = x

    def __add__(self, other: "V") -> "V":
        return V(self.x + other.x)

    def __radd__(self, other: int) -> "V":
        return V(self.x + other + 100)


print(sum([V(1), V(2)]).x, sum(V(i) for i in range(4)).x)
