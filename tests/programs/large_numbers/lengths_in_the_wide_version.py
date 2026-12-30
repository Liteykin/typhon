"""A length that is known from another list, in code that goes on with large numbers."""


def many(n: int) -> int:
    first = [i * 0.5 for i in range(n % 8 + 2)]
    total = 1
    for x in first:
        if x > 0.5:
            total += 1
    second = [i for _ in first for i in range(2)]
    third = [total for _ in first]
    big = 3 ** (n * 10)
    fourth = [total for _ in first]
    return big + sum(second) + sum(third) + sum(fourth)


for size in (1, 5, 9):
    print(many(size))
