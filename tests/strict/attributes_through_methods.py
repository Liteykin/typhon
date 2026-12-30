"""`__getattr__` can fail for every name, and what it gives can be an `Any`."""

import sys
from typing import Any


class Settings:
    def __init__(self) -> None:
        self.size = 1

    def __getattr__(self, name: str) -> int:
        if name != "width":
            raise AttributeError(name)
        return 5


class Proxy:
    def __init__(self, inner: Settings) -> None:
        self._inner = inner

    def __getattr__(self, name: str) -> Any:
        try:
            return getattr(self._inner, name)
        except AttributeError:
            return "nothing"


settings = Settings()
print(settings.size, settings.width)
proxy = Proxy(settings)
number: int = proxy.width
print(number, proxy.size)
