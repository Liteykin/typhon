"""What fits into a bag, with a table that each thing changes."""


def best(weights: list[int], values: list[int], room: int) -> int:
    assert len(weights) == len(values)
    assert 0 <= room <= 1_000_000_000
    table = [0] * (room + 1)
    for i in range(len(weights)):
        weight = weights[i]
        value = values[i]
        assert 0 < weight <= 1_000_000 and 0 <= value <= 1_000_000
        for left in range(room, weight - 1, -1):
            before = table[left - weight]
            assert 0 <= before <= 1_000_000_000_000
            table[left] = max(table[left], before + value)
    return table[room]


weights = [i * 37 % 91 + 5 for i in range(400)]
values = [i * 53 % 97 + 1 for i in range(400)]
print(best(weights, values, 100_000))
