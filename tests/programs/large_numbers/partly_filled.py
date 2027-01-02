"""Large integers in a growing collection and in entries that are still being filled."""


def fill(n: int, big: int) -> None:
    low = -(2**63)
    made = [big + i if i % 2 else low + i for i in range(n)]
    print(made[0], made[-1], sum(made))

    items: list[int] = []
    table: dict[int, int] = {}
    for i in range(n):
        items.append(i)
        table[i] = i
    items.insert(n, big)
    table[big] = low
    for i in range(n):
        items[i] = big + i
        table[i] = big - i
    print(sum(items), table.pop(big), sum(table.values()))

    triples: list[tuple[int, int, int]] = []
    for i in range(n):
        triples.append((big + i, low + i, big - i))
    print(sum(a + b + c for a, b, c in triples), triples[-1])


def short(base: int) -> int:
    items = [base * i for i in range(13)]
    return sum(items)


print(short(7), short(2**61))
for count in [128, 193, 513]:
    fill(count, 2**90)
