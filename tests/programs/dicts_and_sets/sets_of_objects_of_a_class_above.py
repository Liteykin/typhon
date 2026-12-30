"""A set of objects of one class can be copied into one for a class above."""


class Coin:
    def __init__(self, value: int) -> None:
        self.value = value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Coin) and self.value == other.value

    def __hash__(self) -> int:
        return self.value


class Token(Coin):
    pass


tokens = {Token(1), Token(2)}
coins: set[Coin] = set(tokens)
coins.add(Coin(3))
more: set[Coin] = {Coin(5), *tokens}
fixed: frozenset[Coin] = frozenset(tokens)
print(len(coins), len(more), len(tokens), sorted(coin.value for coin in coins), Coin(1) in fixed, len(fixed))
