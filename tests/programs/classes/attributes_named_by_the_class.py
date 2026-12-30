"""`__dir__` says what `dir` lists."""

import sys
from typing import Any


class A:
    def __init__(self) -> None:
        self.x = 1

    def __dir__(self) -> list[str]:
        return ["b", "a"]


class B:
    def __init__(self) -> None:
        self.y = 1

    def method(self) -> None:
        pass

    def __getattr__(self, name: str) -> Any:
        if name == "extra":
            return 7
        raise AttributeError(name)

    def __dir__(self) -> list[str]:
        return ["extra", *super().__dir__()]


class C(B):
    def __dir__(self) -> list[str]:
        return super().__dir__() + ["c"]


class D:
    def __dir__(self) -> list[str]:
        return [name for name in object.__dir__(self) if not name.startswith("_")]


print(dir(A()), A().__dir__())
print([name for name in dir(B()) if not name.startswith("__")])
print([name for name in dir(C()) if not name.startswith("__")])
print(dir(D()))
