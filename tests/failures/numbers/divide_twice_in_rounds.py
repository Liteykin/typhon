"""Two divisions in a loop: the first one that fails is the one that counts, although the other one
would fail in the next round.
"""


def both(top: list[float], bottom: list[float], sums: list[float]) -> None:
    for i in range(len(top)):
        sums[0] += top[i] / bottom[i]
        sums[1] += (
            bottom[i] / top[i]
        )


sums = [0.0, 0.0]
both([1.0, 2.0], [4.0, 8.0], sums)
print(sums)
both([1.0, 0.0, 2.0], [0.0, 1.0, 5.0], sums)
print(sums)
