"""`Class(**options)` where functions make the values of the fields that are left out."""

from dataclasses import dataclass, field


def fresh(tags: str = "own", more: str = "own") -> list[str]:
    return [tags, more]


@dataclass
class Settings:
    more: list[str] = field(default_factory=list)
    kept: list[str] = field(default_factory=fresh)
    tags: list[str] = field(default_factory=lambda: ["none"])
    last: list[str] = field(default_factory=fresh)


@dataclass
class Named(Settings):
    names: list[str] = field(default_factory=list)


given: list[dict[str, list[str]]] = [{}, {"tags": ["x"]}, {"last": ["y"], "more": ["z"]}, {"kept": []}]
for options in given:
    print(Settings(**options))
    print(Named(["first"], **{name: value for name, value in options.items() if name != "more"}))
rows: list[list[str]] = [["a"], ["b"]]
for count in range(3):
    print(Settings(*rows[:count], **{"last": ["c"]}), Named(*rows[:count], **{"names": ["d"]}))
