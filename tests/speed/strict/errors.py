"""Exceptions that are raised and caught often, with a text and an attribute of their own."""


class Refused(Exception):
    def __init__(self, code: int, text: str) -> None:
        super().__init__(text)
        self.code = code


def withdraw(balance: int, amount: int) -> int:
    assert balance >= 0
    if amount <= 0:
        raise ValueError("nothing to withdraw")
    if amount > balance:
        raise Refused(amount - balance, "not enough")
    return balance - amount


def step(balance: int, amount: int) -> int:
    assert balance <= 1_000_000_000_000_000_000
    return withdraw(balance, amount) + 3


def main() -> None:
    balance, refused, missing, empty = 1000, 0, 0, 0
    seed = 7
    for _ in range(3_000_000):
        seed = (seed * 1103515245 + 12345) % 2147483648
        try:
            balance = step(balance, seed % 40 - 2)
        except Refused as error:
            refused += 1
            missing += error.code
            balance += 500
        except ValueError:
            empty += 1
    print(balance, refused, missing, empty)


main()
