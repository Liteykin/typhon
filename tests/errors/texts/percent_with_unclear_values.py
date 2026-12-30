"""`%d` with a value that could be anything."""

from typing import Any


def of_anything(value: Any) -> str:
    return "%(count)d %(name)s" % {"count": value, "name": "a"}
