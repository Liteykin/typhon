"""After the division by zero, a sum in a later round needs more than 64 bits."""


def run(xs: list[float], count: int, sums: list[float]) -> int:
    for i in range(len(xs)):
        sums[0] += 1.0 / xs[i]
        count += count
    return count


sums = [0.0]
print(run([1.0, 2.0, 4.0], 2**60, sums), sums)
print(run([1.0, 0.0, 4.0, 5.0, 6.0], 2**60, sums), sums)
