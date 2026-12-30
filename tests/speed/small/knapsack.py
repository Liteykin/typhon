"""What fits into a bag, with a table that each thing changes."""


def best(weights: list[int], values: list[int], room: int) -> int:
    assert len(weights) == len(values)
    table = [0] * (room + 1)
    for i in range(len(weights)):
        weight = weights[i]
        value = values[i]
        for left in range(room, weight - 1, -1):
            table[left] = max(table[left], table[left - weight] + value)
    return table[room]


weights = [i * 37 % 91 + 5 for i in range(400)]
values = [i * 53 % 97 + 1 for i in range(400)]
print(best(weights, values, 100_000))
