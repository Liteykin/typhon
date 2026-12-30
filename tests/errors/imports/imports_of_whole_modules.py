"""`enum.ReprEnum`, `typing.Foo` and `print(enum)`."""

import typing
import enum


class F(enum.ReprEnum):
    A = 1


x: typing.Foo = 1
print(enum)
