"""What works for a list and for a text isn't supported for either of them yet."""


def use(either: list[int] | str) -> None:
    print(either * 2)
    print(either + either)
    print(sorted(either))
