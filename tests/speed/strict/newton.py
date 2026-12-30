"""Square roots by better and better guesses."""


def root(n: float) -> float:
    assert n > 0.0
    guess = n
    for _ in range(30):
        guess = 0.5 * (guess + n / guess)
    return guess


def total(limit: int) -> float:
    result = 0.0
    for n in range(1, limit):
        result += root(float(n))
    return result


print(total(400_000))
