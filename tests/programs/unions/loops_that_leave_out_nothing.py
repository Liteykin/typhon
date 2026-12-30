"""Tests inside of loops and comprehensions that sort out what is `None`, wherever the values come from."""


def total(ages: dict[str, int | None], counts: list[int | None]) -> int:
    result = 0
    for age in ages.values():
        if age:
            result += age
    for place, count in enumerate(counts):
        if count is not None:
            result += count + place
    for left, right in zip(counts, ages.values()):
        if left and right:
            result += left * right
    for _, age in sorted(ages.items(), key=lambda pair: pair[0]):
        if age is None:
            continue
        result += age
    return result


def largest(ages: dict[str, int | None], counts: list[int | None]) -> int:
    most = max(count for _, count in enumerate(counts) if count)
    return most + sum(age for age in ages.values() if age) + sum(count for count, _ in zip(counts, ages) if count)


ages: dict[str, int | None] = {"a": 1, "b": None, "c": 3}
print(total(ages, [1, None, 5]), largest(ages, [1, None, 5]))
numbers = [1, 0, 2]
print([place + number for place, number in enumerate(n or None for n in numbers) if number])
print([left + right for left, right in zip((n or None for n in numbers), numbers) if left])
