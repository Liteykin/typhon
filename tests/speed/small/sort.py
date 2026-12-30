"""`sorted` of random numbers."""


def numbers(count: int) -> list[int]:
    state = 42
    out: list[int] = []
    for _ in range(count):
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648
        out.append(state)
    return out


def run(count: int, rounds: int) -> int:
    xs = numbers(count)
    total = 0
    for i in range(rounds):
        ys = sorted(xs)
        total += ys[i]
    return total


print(run(200_000, 10))
