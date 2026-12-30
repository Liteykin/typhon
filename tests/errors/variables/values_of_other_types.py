"""Values that don't fit their variables, and operators between types that have none."""


def f(a: bytes, b: bytearray, items: list[int], pair: tuple[int, int], n: int) -> None:
    print(-a, ~b, a * a, n @ n)
    print(pair < items, (1, "a") < (1, 2), [(1, "a")] < [(1, 2)])
    numbers: set[int] = items
    others: list[int] = {1}
    data: bytes = "ü"
    either: list[int] = items if n else pair
    text: str = a + a
    minus: str = -n
    more: str = n if n else 5
    print(numbers, others, data, either, text, minus, more)


f(b"", bytearray(), [], (1, 2), 1)
