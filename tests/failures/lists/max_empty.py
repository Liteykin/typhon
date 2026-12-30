"""`max` of an empty list."""


def largest(xs: list[int]) -> int:
    return max(xs)


for count in [2, 0]:
    print(largest([3] * count))
