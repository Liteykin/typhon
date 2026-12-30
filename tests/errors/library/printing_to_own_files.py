"""`print(*values, file=...)` for a file that the program wrote itself."""


class Lines:
    def __init__(self) -> None:
        self.all: list[str] = []

    def write(self, text: str) -> int:
        self.all.append(text)
        return len(text)


xs = [1, 2]
print(*xs, file=Lines())
