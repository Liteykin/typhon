"""What an `int | None` can't do, before and after the test for `None`."""


def use(number: int | None) -> None:
    for item in number:
        print(item)
    print([item for item in number])
    number[0]
    number.size
