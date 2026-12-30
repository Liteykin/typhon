# What a class in an `Any` has: its attributes and its methods.
import sys
from typing import Any, Callable


class Plugin:
    name = "plugin"
    level: int = 1
    made: int

    def __init__(self, text: str = "") -> None:
        self.text = text
        self.made = 1

    def run(self) -> str:
        return f"{self.name} {self.text}"

    @classmethod
    def build(cls, text: str) -> "Plugin":
        return cls(text)

    @staticmethod
    def double(number: int) -> int:
        return number * 2


class Loud(Plugin):
    name = "loud"

    def run(self) -> str:
        return super().run().upper()


more = len(sys.argv)
kinds: list[Any] = [Plugin, Loud]
for kind in kinds:
    print(kind.name, kind.level, kind.double(more + 1), kind.build("x").run(), kind("y").run())
    print(getattr(kind, "name"), hasattr(kind, "missing"), getattr(kind, "missing", None), hasattr(kind, "level"))
    wanted = "name" if more == 1 else "level"
    print(getattr(kind, wanted), getattr(kind, wanted + "s", "nothing"))
    try:
        print(kind.made)
    except AttributeError as error:
        print(error)
    try:
        print(getattr(kind, wanted * 2))
    except AttributeError as error:
        print(error)


class Registry:
    def __init__(self) -> None:
        self.known: dict[str, Any] = {}

    def add(self, kind: Any) -> Any:
        self.known[kind.name] = kind
        return kind

    def make(self, name: str, text: str) -> str:
        return self.known[name](text).run()


registry = Registry()
registry.add(Plugin)
registry.add(Loud)
print(registry.make("plugin", "one"), registry.make("loud", "two"), sorted(registry.known))


class Holder:
    def __init__(self, kind: Any, maker: Callable[[str], Any]) -> None:
        self.kind = kind
        self.maker = maker


holder = Holder(Loud, Plugin)
print(holder.kind("h").run(), holder.maker("m").run(), holder.kind.name, holder.kind is Loud)
