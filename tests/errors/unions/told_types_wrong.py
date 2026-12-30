"""What `TypeIs` and `assert_type` say about a value has to be right."""

from typing import Annotated, TypeIs, assert_type


def is_text(value: object) -> TypeIs[str]:
    return isinstance(value, str)


def show(value: int | str | None) -> str:
    assert_type(value, int | str)
    if not is_text(value):
        assert_type(value, int | None)
        return value + 1
    assert_type(value, bytes)
    return value
