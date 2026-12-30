"""Each kind of collection has its own number of types."""


def show(
    three: tuple[int, int, int], one: dict[int], two: list[int, str], also: set[int, int], none: tuple[()]
) -> None:
    print(three, one, two, also, none)


def both(*args: *tuple[int, str]) -> None:
    print(args)


both(1, "a")
both(1)
