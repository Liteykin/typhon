"""What `__getattr__` and `__setattr__` take and give, where the program sets and reads attributes."""


class Ints:
    def __setattr__(self, name: str, value: int) -> None:
        super().__setattr__(name, value)


class Count:
    def __getattr__(self, name: str) -> int:
        return 1

    def __setattr__(self, name: str, value: int) -> None:
        print(name, value)


i = Ints()
i.x = "text"
c = Count()
c.other += 1
c.other = 5
print(c.other.missing)
object.__setattr__(c, "x")
Count.__setattr__(c, "x", "y")


class Plain:
    def set(self, name: str) -> None:
        super().__setattr__(name, 5)
        super().__getattr__(name)


Plain().set("a")
