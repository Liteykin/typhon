"""Calls that go very deep and do almost nothing else."""


def ackermann(m: int, n: int) -> int:
    assert m >= 0 and 0 <= n <= 1_000_000_000
    if m == 0:
        return n + 1
    if n == 0:
        return ackermann(m - 1, 1)
    return ackermann(m - 1, ackermann(m, n - 1))


total = 0
for n in range(300, 450):
    found = ackermann(2, n)
    assert 0 <= found <= 1_000_000 and total <= 1_000_000_000
    total += found
print(total, ackermann(3, 6))
