"""`(name := value) is not None` says something about both names."""


def show(number: int | None, text: str | None) -> None:
    if (found := number) is not None:
        print(found + 1)
    if (word := text) is None or len(word) > 1:
        return
    print(word)
    while (last := number) is not None and last < 3:
        number = last + 1
    print(number)


show(1, "a")
show(None, None)
show(None, "b")
