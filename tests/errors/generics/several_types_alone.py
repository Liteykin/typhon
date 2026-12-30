"""What stands for several types needs a `*`, and a class has only one of them."""


class Two[*Ts, *Us]:
    def __init__(self, a: tuple[*Ts]) -> None:
        self.a = a


def alone[*Ts](a: tuple[Ts], b: Ts) -> None:
    print(a, b)
