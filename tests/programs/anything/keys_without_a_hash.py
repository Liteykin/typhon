"""An `Any` can be something without a hash, where only its class knows that."""

import json
import sys
from typing import Any


class D:
    __hash__ = None


def attempt(go: int, any: Any) -> object:
    if go == 0:
        return any in {"a": 1}
    if go == 1:
        return any in {1, 2}
    if go == 2:
        return any in {1.5: 1}
    if go == 3:
        return {1: 2}.get(any)
    return None


for bad in json.loads('[[1], {"a": 1}, "a", 1, 1.5]'):
    for go in range(4):
        try:
            print(go, attempt(go, bad))
        except TypeError as error:
            print(go, error)
for go in range(4):
    try:
        print(go, attempt(go, D()))
    except TypeError as error:
        print(go, error)


def of_set(go: int, any: Any) -> object:
    s = {1, 2}
    if go == 0:
        s.discard(any)
    if go == 1:
        s.remove(any)
    if go == 2:
        return any in {"a", "b"}
    return len(s)


for bad in [*json.loads('[[1], {"a": 1}, "a", 1]'), D()]:
    for go in range(4):
        try:
            print(go, of_set(go, bad))
        except (KeyError, TypeError) as error:
            print(go, error)


def of_any(any: Any, whole: Any) -> object:
    return any in whole


for whole in [{1: 2}, {1, 2}]:
    for bad in json.loads("[[1], 1]"):
        try:
            print(of_any(bad, whole))
        except TypeError as error:
            print(error)
