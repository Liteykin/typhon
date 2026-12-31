"""An attribute can have a `lambda` without a written type, also if only the module calls it."""

from collections.abc import Callable, Iterable


class Button:
    def __init__(self, label: int | str, names: Iterable[str]) -> None:
        self.width = 7
        self.click = lambda: "clicked"
        self.show = lambda: print(label)
        self.wide = lambda: self.width * 2
        self.names = lambda: sorted(names)


button = Button("ok", {"b": 1, "a": 2})
print(button.click(), button.wide(), button.names())
button.show()
button.width += 1
print(button.wide())
Button(5, ("d", "c")).show()
print(Button(5, ("d", "c")).names())


class Submit(Button):
    pass


submit = Submit("send", ["x"])
click = submit.click
print(click(), submit.wide())


class Several:
    def __init__(self, start: int) -> None:
        self.one, self.two = (lambda: start), (lambda: start + 1)
        self.same = self.other = lambda: [start]
        self.nothing = lambda: None
        self.inner = lambda: (lambda: start * 3)
        self.any_number = lambda *numbers: len(numbers)


several = Several(4)
print(several.one(), several.two(), several.same(), several.other(), several.nothing(), several.inner()())
print(several.any_number())


class Unused:
    def __init__(self) -> None:
        self.never = lambda: 1


Unused()


def run(action: Callable[[], str]) -> str:
    return action() + "!"


print(run(button.click))


class Later:
    """What the `lambda` gives is only known after the class below."""

    def __init__(self) -> None:
        self.part = Part()
        self.size = lambda: self.part.size

    def twice(self) -> int:
        return self.size() * 2


class Part:
    def __init__(self) -> None:
        self.size = make_size()


def make_size() -> int:
    return 21


print(Later().size(), Later().twice())
later = Later()
later.size = lambda: 3
print(later.size(), later.twice())
