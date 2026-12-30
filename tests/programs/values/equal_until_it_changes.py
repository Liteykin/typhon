"""A call can set something to None again that was equal to a text or a number before."""


class Job:
    def __init__(self) -> None:
        self.state: str | None = "new"

    def finish(self) -> None:
        self.state = None

    def step(self) -> None:
        self.state = None if self.state == "old" else "old"

    def show(self) -> str:
        return "shown"

    @property
    def closing(self) -> bool:
        self.finish()
        return True

    def run(self) -> str:
        if self.state == "new":
            self.finish()
            return f"state {self.state}"
        return "-"

    def steps(self) -> list[str | None]:
        seen: list[str | None] = []
        if self.state == "new":
            seen.append(self.state)
            self.step()
            seen.append(self.state)
            self.step()
            seen.append(self.state)
        return seen

    def rounds(self) -> list[str | None]:
        seen: list[str | None] = []
        if self.state in ("new", "old"):
            for _ in range(3):
                seen.append(self.state)
                self.step()
        return seen

    def by_property(self) -> str:
        if self.state == "new" and self.closing:
            return str(self.state)
        return "-"

    def unchanged(self) -> int:
        if self.state != "new":
            return -1
        print(self.show(), len(self.state))
        return len(self.state)


number: int | None = 7


def later() -> None:
    global number
    number = None


def of_a_global() -> str:
    if number == 7:
        before = number + 1
        later()
        return f"{before} {number}"
    return "?"


def of_its_own(text: str | None) -> int:
    if text == "abc":
        later()
        return len(text)
    return 0


print(Job().run(), Job().steps(), Job().rounds(), Job().by_property(), Job().unchanged())
print(of_a_global(), of_a_global(), of_its_own("abc"), of_its_own(None))
