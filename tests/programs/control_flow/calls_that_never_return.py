"""Methods that only raise, below a class whose method returns."""

from typing import NoReturn


class Base:
    def run(self) -> None:
        print("fine")


class Bad(Base):
    def run(self) -> NoReturn:
        raise ValueError("bad")


class Worse:
    def run(self) -> NoReturn:
        raise KeyError("worse")


def go(x: Base) -> str:
    x.run()
    return "after"


def both(x: Base | Worse) -> str:
    x.run()
    return "after both"


def end(x: Worse) -> str:
    x.run()


print(go(Base()), both(Base()))
for each in (Bad(), Base()):
    try:
        print(go(each))
    except ValueError as e:
        print(e)
try:
    print(both(Worse()))
except KeyError as e:
    print(e)
try:
    print(end(Worse()))
except KeyError as e:
    print(e)
