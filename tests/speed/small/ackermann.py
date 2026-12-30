"""Calls that go very deep and do almost nothing else."""


def ackermann(m: int, n: int) -> int:
    if m == 0:
        return n + 1
    if n == 0:
        return ackermann(m - 1, 1)
    return ackermann(m - 1, ackermann(m, n - 1))


total = 0
for n in range(300, 450):
    total += ackermann(2, n)
print(total, ackermann(3, 6))
