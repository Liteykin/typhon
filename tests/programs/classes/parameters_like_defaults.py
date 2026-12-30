"""Parameters with the name of an attribute that all objects of the class share."""

import sys


class Page:
    title = "none"
    size: int = 3
    note: str | None = None

    def __init__(self, title: str = title) -> None:
        self.title = title

    def show(self, size: int, *note: str, **title: int) -> None:
        print(size, note, title, self.size, self.note, self.title)

    @classmethod
    def named(cls, title: str) -> str:
        return title * 2

    @staticmethod
    def twice(size: int) -> int:
        inner = lambda size: size * 2
        return inner(size)


n = len(sys.argv)
Page().show(n, "a", b=2)
Page("own").show(size=n + 1)
print(Page.named("x"), Page.twice(n), Page.size)
