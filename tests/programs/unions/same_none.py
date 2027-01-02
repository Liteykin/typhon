"""`is` between two values that can both be `None`."""

import enum


class Color(enum.Enum):
    RED = 1
    BLUE = 2


class Level(enum.IntEnum):
    LOW = 1
    HIGH = 2


class Plain:
    pass


FIRST, SECOND = Plain(), Plain()


def color(n: int) -> Color | None:
    return None if n == 0 else Color(n)


def level(n: int) -> Level | None:
    return None if n == 0 else Level(n)


def flag(n: int) -> bool | None:
    return None if n == 0 else n == 1


def number(n: int) -> int | None:
    return None if n == 0 else n


def real(n: int) -> float | None:
    return None if n == 0 else n / 1


def plain(n: int) -> Plain | None:
    return None if n == 0 else FIRST if n == 1 else SECOND


def wide(n: int) -> Color | int | None:
    return None if n == 0 else Color.RED if n == 1 else n


def named(n: int) -> Color | str | None:
    return None if n == 0 else Color.RED if n == 1 else "a" * n


def pair(n: int) -> Plain | tuple[int, int] | None:
    return None if n == 0 else FIRST if n == 1 else (1, n)


def there_is_one() -> None:
    """There is one `True`, one of each member, and an object is the same as itself."""
    for x in range(3):
        print(x, [color(x) is color(y) for y in range(3)], [color(x) is not color(y) for y in range(3)])
        print(x, [level(x) is level(y) for y in range(3)], [level(x) is not level(y) for y in range(3)])
        print(x, [flag(x) is flag(y) for y in range(3)], [flag(x) is not flag(y) for y in range(3)])
        print(x, [plain(x) is plain(y) for y in range(3)], [plain(x) is not plain(y) for y in range(3)])
        print(x, [wide(x) is color(y) for y in range(3)], [color(x) is not wide(y) for y in range(3)])


def not_equal() -> None:
    """Numbers and texts that aren't equal are never the same, and nothing but `None` is `None`."""
    for x in range(4):
        others = [y for y in range(4) if y == 0 or y != x]
        print(x, [number(x) is number(y) for y in others], [number(x) is not number(y) for y in others])
        print(x, [real(x) is real(y) for y in others], [real(x) is not real(y) for y in others])
        print(x, [named(x) is named(y) for y in others], [color(x % 3) is not named(y) for y in others])
        print(x, [pair(x) is plain(y) for y in others], [plain(x) is not pair(y) for y in others])


class Setting:
    def __init__(self, default: int | None) -> None:
        self.default = default
        self.value = default

    def is_changed(self, old: int | None) -> bool:
        return self.value is not old


def attributes() -> None:
    setting = Setting(None)
    print(setting.value is setting.default, setting.is_changed(None), setting.is_changed(3))
    setting.value = 5
    print(setting.is_changed(None), setting.is_changed(3))


there_is_one()
not_equal()
attributes()
