"""Values of a class that an object replaces by a name from the run time."""

import sys
from typing import Any


class Config:
    debug = False
    port = 80
    name: str = "none"
    table = {"a": 1}

    def __init__(self, **values: Any) -> None:
        for name, value in values.items():
            if not hasattr(self, name):
                raise TypeError(f"unknown option {name}")
            setattr(self, name, value)

    def address(self) -> str:
        return f"{self.name}:{self.port}"


class Special(Config):
    port = 443


c = Config(port=8080, debug=True)
print(c.port, c.debug, c.name, c.address(), Config.port, vars(c))
s = Special(name="s")
print(s.port, s.address(), s.table, Config().address(), vars(s))
try:
    Config(prot=5)
except TypeError as error:
    print(error)
setattr(s, "port" * len(sys.argv), 5)
print(s.port, Special.port, vars(s))
delattr(s, "name" * len(sys.argv))
print(s.name, vars(s))
