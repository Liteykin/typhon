"""Methods of own classes in an `Any` that have the names of built-in functions and operators."""

from typing import Any


class Query:
    def sum(self) -> int:
        return 7

    def slice(self, start: int, stop: int) -> str:
        return f"from {start} to {stop}"

    def dict(self) -> str:
        return "no dictionary"

    def mapping(self) -> int:
        return 1

    def fill(self, text: str) -> str:
        return "filled with " + text

    def least(self) -> str:
        return "nothing"

    def most(self) -> str:
        return "all"


class Poll:
    def sum(self) -> str:
        return "no sum"


class Page:
    def __init__(self, name: str) -> None:
        self.name = name

    def format(self, count: int) -> str:
        return f"{self.name} has {count}"


things: list[Any] = [Query(), Poll(), 3, [1, 2], {"a": 1}]
for thing in things[:2]:
    print(thing.sum())
query = things[0]
print(query.slice(1, 2), query.dict(), query.mapping(), query.fill("tea"), query.least(), query.most())
print(sum(things[3]), things[3][0:1], dict(things[4]), min(things[2], 2), max(things[2], 2))

page: Any = Page("this page")
print(page.format(3))
