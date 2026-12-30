"""`del` of an attribute that the class has a value for, too."""

import sys


class Base:
    count = 5
    name = "base"
    limit: int | None = None

    def up(self) -> None:
        self.count += 1

    def reset(self) -> None:
        del self.count


class Below(Base):
    count = 50

    def __init__(self) -> None:
        self.name = "below"


def test(it: Base) -> None:
    print(it.count, it.name, hasattr(it, "count"), vars(it))
    try:
        it.reset()
    except AttributeError as error:
        print("failed", error)
    it.up()
    it.up()
    print(it.count, vars(it))
    it.reset()
    print(it.count, vars(it), hasattr(it, "count"))
    it.count = 9
    print(it.count, vars(it))
    it.limit = 7
    print(it.limit + 1)
    del it.limit
    print(it.limit)
    it.name = "x" * len(sys.argv) + "y"
    del it.name
    print(it.name)
    try:
        del it.name
    except AttributeError as error:
        print("failed", error)


test(Base())
test(Below())
