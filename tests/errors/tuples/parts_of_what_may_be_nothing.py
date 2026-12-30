"""Parts of a value that might be missing, or that has another number of them."""


def show(pair: tuple[int, int] | None, items: list[int] | None, number: int | None) -> None:
    first, second = pair
    third, fourth = items
    for item in items:
        print(item)
    for item in number:
        print(item)
    for item in pair:
        print(item)
    print(first, second, third, fourth)
    print({key: value for key, value in items})
    print(*items, *number)


def either(value: list[int] | int, other: list[int] | dict[str, int]) -> None:
    for item in value:
        print(item)
    for item in other:
        print(item)
