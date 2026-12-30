"""`isinstance` takes the types that `typing` has under a name of its own."""

from typing import Dict, List, Set, Tuple


def kind(thing: object) -> str:
    if isinstance(thing, List):
        return "a list"
    if isinstance(thing, (Dict, Set)):
        return "a dictionary or a set"
    return "a tuple" if isinstance(thing, Tuple) else "something else"


print(kind([1]), kind({1: 2}), kind({1}), kind((1,)), kind(5), sep=", ")
