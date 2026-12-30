"""Calling what `__getattr__` finds."""


class Open:
    def __init__(self) -> None:
        self.count = 0

    def __getattr__(self, name: str) -> int:
        return len(name)


class Early:
    def __init__(self) -> None:
        print(self.missing)
        self.count = self.other
        self.count += 1

    def __getattr__(self, name: str) -> int:
        return len(name)


print(Open().missing(5))
print(Early().count)
