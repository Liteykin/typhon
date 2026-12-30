"""`print(file=...)` needs something with a `write` that takes a text."""


class Numbers:
    def write(self, x: int) -> None:
        pass


class Nothing:
    pass


class Lines:
    def write(self, text: str) -> int:
        return len(text)

    def flush(self, now: bool) -> None:
        pass


class Shown:
    def __str__(self) -> str:
        return "shown"


def show(xs: list[Shown]) -> None:
    print(*xs)


print("a", file=Numbers())
print("a", file=Nothing())
print("a", file=5)
print("a", file=Lines(), flush=True)
print("a", end=5, sep=1.5)
show([Shown()])
