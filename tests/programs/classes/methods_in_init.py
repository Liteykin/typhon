"""Attributes that `__init__` sets by calling other methods, also those of classes below."""


class Counter:
    def __init__(self, start: int) -> None:
        self.start = start
        self.reset()

    def reset(self) -> None:
        self.value = self.start
        self.history: list[int] = []
        self.names = {"a": self.value}

    def step(self) -> None:
        self.value += 1
        self.history.append(self.value)


class Loud(Counter):
    def __init__(self, start: int, word: str) -> None:
        self.word = word
        super().__init__(start)

    def reset(self) -> None:
        super().reset()
        print("reset", self.word, self.value)


class Shape:
    def __init__(self, sides: list[float]) -> None:
        self.sides = sides
        self.area = 0.0
        self._measure(2.0)
        self.label = self.describe()

    def _measure(self, factor: float) -> None:
        self.area = sum(self.sides) * factor

    def describe(self) -> str:
        return f"{len(self.sides)} sides, {self.area}"

    @staticmethod
    def helper(x: int) -> int:
        return x + 1


class Early:
    def __init__(self) -> None:
        self.first = self.helper(3)
        self.second = "x" * self.first

    @staticmethod
    def helper(x: int) -> int:
        return x + 1


c = Counter(5)
c.step()
c.step()
print(c.value, c.history, c.names)
old = c.history
c.reset()
print(c.value, c.history, old)
loud = Loud(3, "hey")
loud.step()
loud.reset()
print(loud.history)
print(Shape([1.0, 2.5]).label, Early().second)


class Tree:
    def __init__(self, depth: int) -> None:
        self.depth = depth
        self.size: int
        self.kids: list["Tree"] = []
        self.build()

    def build(self) -> None:
        self.size = 1
        if self.depth > 0:
            self.kids = [Tree(self.depth - 1), Tree(self.depth - 1)]
            self.size += sum(kid.size for kid in self.kids)


class Named:
    def __init__(self, name: str) -> None:
        self.name = name
        self.prepare()
        self.done = True

    def prepare(self) -> None:
        self.title = self.name.title()


class Long(Named):
    def __init__(self) -> None:
        super().__init__("long name")
        super().prepare()

    def prepare(self) -> None:
        super().prepare()
        self.title += "!"


print(Tree(3).size, Long().title, Named("a b").title)
