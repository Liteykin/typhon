"""Properties with setters that check, call each other, and get overridden."""


class Temperature:
    """A setter that `__init__` uses, and one that uses another one."""

    def __init__(self, celsius: float = 0.0) -> None:
        self.celsius = celsius

    @property
    def celsius(self) -> float:
        return self._celsius

    @celsius.setter
    def celsius(self, value: float) -> None:
        if value < -273.15:
            raise ValueError(f"{value} is below absolute zero")
        self._celsius = value

    @property
    def fahrenheit(self) -> float:
        return self._celsius * 9 / 5 + 32

    @fahrenheit.setter
    def fahrenheit(self, value: float) -> None:
        self.celsius = (value - 32) * 5 / 9


class Named:
    def __init__(self, name: str, tags: list[str]) -> None:
        self.count = 0
        self.name = name
        self.tags = tags

    @property
    def name(self) -> str:
        return self._name

    @name.setter
    def name(self, value: str) -> None:
        self.count += 1
        self._name = value.strip()

    @property
    def tags(self) -> list[str]:
        print("read tags")
        return self._tags

    @tags.setter
    def tags(self, value: list[str]) -> None:
        print("set tags", value)
        self._tags = value

    @property
    def first(self) -> str | None:
        return self._tags[0] if self._tags else None

    @first.setter
    def first(self, value: str | None) -> None:
        if value is None:
            self._tags.clear()
            return
        self._tags.insert(0, value)


class Loud(Named):
    @property
    def name(self) -> str:
        return self._name.upper()

    @name.setter
    def name(self, value: str) -> None:
        self.count += 10
        self._name = value + "!"


class Plain:
    size = 3

    @property
    def nothing(self) -> int:
        return 1

    @nothing.setter
    def nothing(self, value: int) -> None:
        print("ignored", value)


t = Temperature(25.0)
print(t.fahrenheit)
t.fahrenheit = 212.0
print(t.celsius)
t.celsius += 1.0
print(round(t.fahrenheit, 2))
try:
    t.celsius = -300.0
except ValueError as e:
    print(e)
try:
    Temperature(-300.0)
except ValueError as e:
    print(e)

n = Named(" ab ", ["x"])
print(n.name, n.count, n.first)
n.tags += ["y"]
n.tags.append("z")
n.name += " cd "
n.first = "w"
print(n.tags, n.count, repr(n.name))
n.first = None
print(n.first)
many: list[Named] = [n, Loud("lo", [])]
for one in many:
    one.name = "same"
    one.name += "?"
    print(one.name, one.count)
a = b = Plain()
a.nothing = b.nothing = 4
a.nothing -= 5
Plain().nothing, x = 7, 8
