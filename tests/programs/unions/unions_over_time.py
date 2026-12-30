"""Variables and attributes whose type is another one after each step."""


def both(flag: bool, x: int | str | list[int] | None) -> int | str:
    if x is None:
        x = 5
    elif isinstance(x, list):
        x = "list" if flag else "none"
    return x


def later(flag: bool) -> str:
    x: int | str | float
    if flag:
        x = 1
    else:
        x = "a"
    return x if isinstance(x, str) else str(x + 1)


print(both(True, None), both(True, [1]), both(False, 3), later(True), later(False))


class Machine:
    def __init__(self) -> None:
        self.state: int | str = 0
        self.log: list[str] = []

    def note(self, text: str) -> None:
        self.log.append(text)

    def step(self) -> None:
        if isinstance(self.state, int):
            self.note("int")
            self.state += 1
            self.note(str(self.state))
            if isinstance(self.state, int) and self.state > 2:
                self.state = "done"
        else:
            self.note(self.state.upper())

    def run(self) -> list[str]:
        self.state = 0
        while isinstance(self.state, int):
            self.step()
        for _ in range(2):
            self.step()
            print(self.state)
        return self.log


print(Machine().run())
