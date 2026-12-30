# An `Any` keeps the class of an object that is based on a text, so that somebody can ask for it.
from typing import Any

class Title(str):
    name: str

    def shown(self) -> str:
        return f"{self.name}: {self}"

class Heading(Title):
    pass

def made(text: str) -> Title:
    title = Heading(text)
    title.name = "title"
    return title

def pick(which: int) -> Any:
    if which == 0:
        return "text"
    if which == 1:
        return made("first")
    return 5

def field() -> tuple[str, Any]:
    return "field", made("second")

def show(value: Any) -> str:
    if isinstance(value, Title):
        return value.shown()
    return "something else"

print([show(pick(which)) for which in range(3)])
kept: Any = made("third")
print(isinstance(kept, Title), kept.name, type(kept).__name__, show(kept), show(field()[1]))
print(isinstance(pick(0), Heading), isinstance(pick(1), Heading), isinstance(pick(1), str))
print(isinstance(pick(1), (int, Title)), pick(1).upper(), pick(1) == "first", len(kept))
