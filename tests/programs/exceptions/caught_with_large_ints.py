"""An `except` catches what a call raises, also where ints have become too large for 64 bits."""

import json


class Key:
    """Its hash changes an attribute, so every look into a set or a dict can make an int large."""

    def __init__(self, number: int) -> None:
        self.number = number

    def __hash__(self) -> int:
        self.number *= 3
        return 1

    def __eq__(self, other: object) -> bool:
        return self is other


class Gone:
    def __init__(self, seen: list[int], number: int) -> None:
        self.seen, self.number = seen, number

    def __del__(self) -> None:
        self.seen.append(self.number * 3)


def last_item(numbers: dict[str, int], n: int) -> str:
    try:
        numbers.popitem()
    except KeyError as problem:
        return f"{problem} {n * 2}"
    return "found"


def last_key(keys: set[Key], n: int) -> str:
    try:
        keys.pop()
        keys.pop()
    except KeyError as problem:
        return f"{problem} {n * 2}"
    return "found"


def without(numbers: dict[Key, int], n: int) -> str:
    result = ""
    for job in range(4):
        try:
            if job == 0:
                numbers.pop(Key(n))
            elif job == 1:
                del numbers[Key(n)]
            elif job == 2:
                result += str(numbers[Key(n)])
            else:
                set(numbers).remove(Key(n))
        except KeyError:
            result += f"{job * n} "
    return result


def smaller(n: int) -> int:
    if n % 7 == 3:
        raise ValueError(n)
    return n * n


def called(n: int) -> int:
    total = 0
    for step in range(9):
        try:
            total += smaller(n + step)
        except ValueError as problem:
            total -= problem.args[0]
        finally:
            total += 1
    return total


def forgets(seen: list[int], numbers: list[int], n: int) -> int:
    """What frees an object can run between a call and the test for its failure."""
    thing = Gone(seen, n)
    try:
        value = numbers.pop()
        del thing
        return value + n
    except IndexError:
        return n * 5


def as_text(value: object, n: int) -> str:
    try:
        return json.dumps(value)
    except ValueError:
        return f"too long {n * 2}"


for n in 1, 10, 2**62, 10**30, -(2**63):
    seen: list[int] = []
    print(last_item({}, n), last_item({"a": n}, n), last_key(set(), n), last_key({Key(n)}, n))
    print(without({}, n), without({Key(n): n}, n), called(n))
    print(forgets(seen, [], n), forgets(seen, [n], n), seen)
    print(as_text([n], n), as_text(10**5000, n))
