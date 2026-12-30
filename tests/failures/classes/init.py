"""A division by zero in `__init__`."""


class Ratio:
    def __init__(self, a: int, b: int) -> None:
        self.value = a / b


for b in [2, 0]:
    print(Ratio(1, b).value)
