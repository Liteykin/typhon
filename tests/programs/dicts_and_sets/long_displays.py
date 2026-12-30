"""When the keys of long displays are hashed, and what is left of a display that fails."""

log: list[str] = []


class Key:
    def __init__(self, number: int) -> None:
        self.number = number

    def __hash__(self) -> int:
        log.append(f"hash {self.number}")
        return self.number

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Key) and other.number == self.number


def key(number: int) -> Key:
    if number == limit:
        raise ValueError(f"no key {number}")
    log.append(f"key {number}")
    return Key(number)


def value(number: int) -> int:
    log.append(f"value {number}")
    return number


def show(name: str, length: int) -> None:
    # Each step counts once, in the order in which it is first taken.
    print(name, length, ", ".join(dict.fromkeys(log)))
    log.clear()


def short_set() -> set[Key]:
    return {
        key(0), key(1), key(2), key(3), key(4), key(5),
        key(6), key(7), key(8), key(9), key(10), key(11),
        key(12), key(13), key(14), key(15), key(16), key(17),
        key(18), key(19), key(20), key(21), key(22), key(23),
        key(24), key(25), key(26), key(27), key(28), key(29),
    }


def long_set() -> set[Key]:
    return {
        key(0), key(1), key(2), key(3), key(4), key(5),
        key(6), key(7), key(8), key(9), key(10), key(11),
        key(12), key(13), key(14), key(15), key(16), key(17),
        key(18), key(19), key(20), key(21), key(22), key(23),
        key(24), key(25), key(26), key(27), key(28), key(29),
        key(30),
    }


def short_dict() -> dict[Key, int]:
    return {
        key(0): value(0), key(1): value(1), key(2): value(2), key(3): value(3),
        key(4): value(4), key(5): value(5), key(6): value(6), key(7): value(7),
        key(8): value(8), key(9): value(9), key(10): value(10), key(11): value(11),
        key(12): value(12), key(13): value(13), key(14): value(14),
    }


def long_dict() -> dict[Key, int]:
    return {
        key(0): value(0), key(1): value(1), key(2): value(2), key(3): value(3),
        key(4): value(4), key(5): value(5), key(6): value(6), key(7): value(7),
        key(8): value(8), key(9): value(9), key(10): value(10), key(11): value(11),
        key(12): value(12), key(13): value(13), key(14): value(14), key(15): value(15),
    }


def longer_dict() -> dict[Key, int]:
    return {
        key(0): value(0), key(1): value(1), key(2): value(2), key(3): value(3),
        key(4): value(4), key(5): value(5), key(6): value(6), key(7): value(7),
        key(8): value(8), key(9): value(9), key(10): value(10), key(11): value(11),
        key(12): value(12), key(13): value(13), key(14): value(14), key(15): value(15),
        key(16): value(16), key(17): value(17), key(18): value(18), key(19): value(19),
    }


def long_list() -> list[Key]:
    return [
        key(0), key(1), key(2), key(3), key(4), key(5),
        key(6), key(7), key(8), key(9), key(10), key(11),
        key(12), key(13), key(14), key(15), key(16), key(17),
        key(18), key(19), key(20), key(21), key(22), key(23),
        key(24), key(25), key(26), key(27), key(28), key(29),
        key(30),
    ]


def long_tuple() -> tuple[Key, ...]:
    return (
        key(0), key(1), key(2), key(3), key(4), key(5),
        key(6), key(7), key(8), key(9), key(10), key(11),
        key(12), key(13), key(14), key(15), key(16), key(17),
        key(18), key(19), key(20), key(21), key(22), key(23),
        key(24), key(25), key(26), key(27), key(28), key(29),
        key(30),
    )


def spread_set() -> set[Key]:
    return {
        key(0), key(1), *some, key(2), key(3),
    }


def spread_dict() -> dict[Key, int]:
    return {
        key(0): value(0), key(1): value(1), **more, key(2): value(2), key(3): value(3),
    }


limit = -1
some = [Key(7), Key(8)]
more: dict[Key, int] = {}
log.clear()
show("short_set", len(short_set()))
show("long_set", len(long_set()))
show("short_dict", len(short_dict()))
show("long_dict", len(long_dict()))
show("longer_dict", len(longer_dict()))
show("long_list", len(long_list()))
show("long_tuple", len(long_tuple()))
show("spread_set", len(spread_set()))
show("spread_dict", len(spread_dict()))


limit = 12
try:
    print(len(short_set()))
except ValueError as error:
    show(str(error), 0)

limit = 12
try:
    print(len(long_set()))
except ValueError as error:
    show(str(error), 0)

limit = 12
try:
    print(len(short_dict()))
except ValueError as error:
    show(str(error), 0)

limit = 12
try:
    print(len(long_dict()))
except ValueError as error:
    show(str(error), 0)

limit = 12
try:
    print(len(longer_dict()))
except ValueError as error:
    show(str(error), 0)

limit = 12
try:
    print(len(long_list()))
except ValueError as error:
    show(str(error), 0)

limit = 12
try:
    print(len(long_tuple()))
except ValueError as error:
    show(str(error), 0)

numbers = [
    value(0) * 10**0, value(1) * 10**9, value(2) * 10**18, value(3) * 10**0,
    value(4) * 10**9, value(5) * 10**18, value(6) * 10**0, value(7) * 10**9,
    value(8) * 10**18, value(9) * 10**0, value(10) * 10**9, value(11) * 10**18,
    value(12) * 10**0, value(13) * 10**9, value(14) * 10**18, value(15) * 10**0,
    value(16) * 10**9, value(17) * 10**18, value(18) * 10**0, value(19) * 10**9,
    value(20) * 10**18, value(21) * 10**0, value(22) * 10**9, value(23) * 10**18,
    value(24) * 10**0, value(25) * 10**9, value(26) * 10**18, value(27) * 10**0,
    value(28) * 10**9, value(29) * 10**18, value(30) * 10**0, value(31) * 10**9,
    value(32) * 10**18,
]
print(numbers, len(log))
