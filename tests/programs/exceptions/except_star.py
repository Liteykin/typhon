"""`except*`: each part handles what it knows, and the rest goes on."""

from collections.abc import Callable


class Low(ValueError):
    pass


class Pair(Exception):
    def __init__(self, a: int, b: int) -> None:
        super().__init__(f"{a} and {b}")
        self.a = a
        self.b = b


def several() -> None:
    raise ExceptionGroup(
        "several",
        [ValueError(1), ExceptionGroup("inner", [TypeError(2), Low(3), Pair(4, 5)]), OSError(6)],
    )


def one() -> None:
    raise Pair(7, 8)


def fine() -> None:
    print("fine")


def handles(action: Callable[[], None]) -> str:
    said = "nothing"
    try:
        action()
    except* ValueError as group:
        said = f"values {group!r}"
        for error in group.exceptions:
            if isinstance(error, ExceptionGroup):
                break
            print("  value", error)
    except* (TypeError, OSError) as group:
        print("  two kinds", repr(group))
        said += " and more"
    except* Pair as group:
        for error in group.exceptions:
            if isinstance(error, Pair):
                print("  pair", error.a, error.b)
    else:
        said = "all is well"
    finally:
        print("  finally")
    return said


def tells(action: Callable[[], None]) -> None:
    try:
        action()
    except Exception as error:
        print(type(error).__name__, error, repr(error))


def left() -> None:
    try:
        several()
    except* TypeError:
        print("  a type")


def again() -> None:
    try:
        several()
    except* TypeError:
        raise
    except* OSError as group:
        print("  handled", group)


def replaced() -> None:
    try:
        several()
    except* TypeError as group:
        raise KeyError("new") from group
    except* Exception as group:
        print("  the others", repr(group))


def both() -> None:
    try:
        several()
    except* TypeError:
        raise KeyError("new")
    except* OSError as group:
        raise group


def alone() -> None:
    try:
        one()
    except* Pair as group:
        print("  alone", repr(group), group.exceptions[0])
        raise


def not_handled() -> None:
    try:
        one()
    except* ValueError:
        print("never")


def nested() -> None:
    try:
        try:
            several()
        except* ValueError as group:
            print("  inside", repr(group))
            raise RuntimeError("inside")
    except* RuntimeError as group:
        print("  outside", repr(group))
    except* Exception as group:
        print("  the rest", repr(group))


for action in several, one, fine:
    print(action.__name__, handles(action))
for action in left, again, replaced, both, alone, not_handled, nested:
    print(action.__name__)
    tells(action)

for number in range(3):
    try:
        if number == 1:
            raise ExceptionGroup("loop", [KeyError(number)])
        print("round", number)
    except* KeyError as group:
        for error in group.exceptions:
            if str(error) == "1":
                continue
            print("not here")
        print("caught", number)

try:
    several()
except* Exception as everything:
    print(everything)

# An exit isn't an error, so it goes past `except* Exception`.
try:
    try:
        raise SystemExit(4)
    except* Exception:
        print("never")
    finally:
        print("finally")
except SystemExit as leaves:
    print(leaves.code)
