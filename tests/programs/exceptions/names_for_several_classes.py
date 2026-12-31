"""A name for several exceptions after `except`."""
import dbm

ERRORS = (ValueError, KeyError)
LOOKUPS: tuple[type[Exception], ...] = (KeyError, IndexError)


def read(text: str, table: dict[str, int]) -> int:
    try:
        return table[text] + int(text)
    except ERRORS as error:
        print(type(error).__name__, error)
        return -1


def find(items: list[int], at: int, LOOKUPS: str) -> int:
    # The parameter hides nothing here, because it isn't what stands after `except`.
    try:
        return items[at]
    except IndexError:
        return len(LOOKUPS)


def first(items: list[int]) -> int:
    try:
        return items[0]
    except LOOKUPS:
        return 0
    finally:
        print("done")


def nested(number: int) -> str:
    try:
        try:
            return str(10 // number)
        except ERRORS:
            return "inner"
    except (ZeroDivisionError, OverflowError) as error:
        return f"outer {error}"


def unhandled() -> None:
    try:
        try:
            raise ValueError("nobody takes it here")
        except LOOKUPS:
            print("never")
    except ERRORS as error:
        print("later", error)


print(read("1", {"1": 2}), read("x", {"x": 2}), read("y", {}))
print(find([1], 5, "four"), first([]), first([7]))
print(nested(0), nested(3))
unhandled()

try:
    dbm.open("/nothing/here/at/all", "r")
except dbm.error as error:
    print(type(error).__name__)

try:
    raise ERRORS[1]("as a value")
except ERRORS as error:
    print(repr(error))
