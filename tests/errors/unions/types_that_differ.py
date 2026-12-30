"""What not every type of a value can do."""


class Settings:
    def __getitem__(self, key: str) -> int:
        return len(key)

    def get(self, key: str) -> int:
        return len(key)


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __add__(self, other: int) -> int:
        return self.cents + other

    def __lt__(self, other: int) -> bool:
        return self.cents < other


def read(values: dict[str, int] | Settings, more: dict[str, int] | Settings | int) -> None:
    print(more["a"])
    print(values[1])
    print(values["a", "b"])
    print(values.get("a"), values.get(5))
    print(values.keys())


def write(values: dict[str, int] | Settings) -> None:
    values["a"] = 1


def change(values: dict[str, int] | Settings) -> None:
    values["a"] += 1


def delete(values: dict[str, int] | Settings) -> None:
    del values["a"]


def look(values: dict[str, int] | Settings) -> None:
    for name in values:
        print(name)


def find(values: dict[str, int] | Settings) -> bool:
    return "a" in values


def copy(values: dict[str, int] | Settings) -> dict[str, int]:
    return dict(values)


def turn(values: dict[str, int] | Settings) -> list[str]:
    return list(reversed(values))


def calculate(money: Money | int | str, more: Money | int) -> None:
    print(money + 1)
    print(-more)


def compare(more: Money | int) -> None:
    print(more < 1, more < "a")


def best(more: Money | int) -> None:
    print(max(more, more))


read({"a": 1}, 1)
write({"a": 1})
change({"a": 1})
delete({"a": 1})
look({"a": 1})
print(find({"a": 1}), copy({"a": 1}), turn({"a": 1}))
calculate(Money(1), 1)
compare(1)
best(Money(1))
