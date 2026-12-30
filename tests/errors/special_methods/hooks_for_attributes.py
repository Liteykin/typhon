"""What the hooks for attributes give can't be called, and `__dir__` belongs to the class."""


class Late:
    def __getattr__(self, name: str) -> int:
        return len(name)

    def __setattr__(self, name: str, value: int) -> None:
        print(name, value)

    def names(self) -> list[str]:
        return super().__dir__()


class Plain:
    pass


late = Late()
print(late.size, late.size())
late.size = "a"
print(object.__dir__(late), Plain().__dir__())
