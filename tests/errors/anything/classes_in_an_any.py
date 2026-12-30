from typing import Any


class Plugin:
    name = "plugin"

    class Inner:
        size = 1

    def run(self) -> int:
        return 1


kind: Any = Plugin
kind.name = "other"
del kind.name
setattr(kind, "name", "other")
print(kind.__mro__)
print(kind.__doc__)
print(kind.Inner.size)
print(kind.missing)
error: Any = ValueError
raise error
