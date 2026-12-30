"""A key that isn't there, in a dictionary inside of an `Any`."""

from typing import Any


def name_of(user: Any) -> Any:
    return user["address"]["city"]


print(name_of({"address": {"city": "Riga"}}))
print(name_of({"name": "Ada"}))
