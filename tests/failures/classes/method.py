"""A division by zero in a method."""


class Counter:
    def __init__(self, step: int) -> None:
        self.step = step

    def rounds(self, size: int) -> int:
        return size // self.step


counters = [Counter(2), Counter(0)]
for counter in counters:
    print(counter.rounds(10))
