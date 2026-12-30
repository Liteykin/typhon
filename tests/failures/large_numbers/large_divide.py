"""A sum beyond 64 bits is divided by zero."""


def middle(low: int, high: int, parts: int) -> int:
    return (low + high) // parts


for parts in [2, 0]:
    print(middle(2**63 - 1, 2**63 - 1, parts))
