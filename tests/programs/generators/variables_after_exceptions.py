"""An exception that leaves a generator keeps what its variables have, and those of the functions around it."""

from collections.abc import Iterator

marks: list[str] = []


class End:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        marks.append(f"end {self.name}")


def show(what: str) -> None:
    print(what, marks)
    marks.clear()


# In the generator


def raises(n: int) -> Iterator[int]:
    end = End("in the generator")
    try:
        if n > 2:
            raise KeyError(n)
    except KeyError:
        marks.append("after")
        raise
    yield 1


def hides(n: int) -> Iterator[int]:
    end = End("in the generator")
    try:
        if n > 2:
            raise KeyError(n)
    except KeyError:
        marks.append("after")
    yield n
    marks.append("at the end")


def between(n: int) -> Iterator[int]:
    end = End("in the generator")
    yield 1
    marks.append("later")
    if n > 2:
        raise KeyError(n)
    yield 2


# In what goes over it


def goes_over(n: int) -> int:
    end = End("around it")
    total = 0
    for step in raises(n):
        total += step
    return total


def keeps(n: int) -> int:
    end = End("around it")
    total = 0
    try:
        for step in between(n):
            total += step
    except KeyError:
        marks.append("handled")
    marks.append("on")
    return total


def raises_in_the_loop(n: int) -> int:
    end = End("around it")
    for step in between(1):
        if n > 2:
            raise KeyError(step)
    return 0


def both(n: int) -> Iterator[int]:
    end = End("in the middle")
    for step in between(n):
        yield step * 2


def lists(name: str, n: int) -> list[int]:
    match name:
        case "raises":
            return list(raises(n))
        case "hides":
            return list(hides(n))
        case "between":
            return list(between(n))
        case _:
            return list(both(n))


for n in 1, 3:
    for name in "raises", "hides", "between", "both":
        try:
            print(name, lists(name, n))
        except KeyError:
            show("caught")
        show("over")
    for function in goes_over, keeps, raises_in_the_loop:
        try:
            print(function(n))
        except KeyError:
            show("caught")
        show("over")
try:
    print(list(raises(3)))
except KeyError:
    show("caught")
show("over")
try:
    print(sum(both(3)))
except KeyError:
    show("caught")
show("over")


def whole() -> None:
    end = End("in the function")
    try:
        for step in both(5):
            print(step)
    except KeyError:
        show("caught inside")
    show("still inside")


whole()
show("over")
