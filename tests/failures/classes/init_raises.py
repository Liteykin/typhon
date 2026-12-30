"""An exception that leaves `__init__` before the object has all of its attributes."""


class Base:
    def name(self) -> str:
        return "base"


class Early(Base):
    def __init__(self, n: int, text: str | None) -> None:
        if n > 3:
            raise ValueError(f"no {n}")
        self.text = text
        if n > 2:
            raise ValueError(f"not {n} with {self.text}")
        self.items = [n] * n
        self.inner = Base()
        self.other = ""
        self.other = self.change("x" * n)

    def change(self, text: str) -> str:
        if len(text) == 2:
            raise KeyError(text)
        return text + "!"


class Late(Early):
    def __init__(self, n: int) -> None:
        self.first = [str(n)]
        self.last: dict[int, Late] = {}
        super().__init__(n, None)
        self.last[n] = self


class Holder:
    def __init__(self, n: int) -> None:
        self.child = Early(n, "held")
        self.names: list[str] = [self.child.name()]


for n in range(6):
    try:
        print(Early(n, "text").other)
        late = Late(n)
        print(late.first, late.items, late.last[n].other)
        print(Holder(n).names)
    except (ValueError, KeyError) as e:
        print(type(e).__name__, e)
Holder(4)
