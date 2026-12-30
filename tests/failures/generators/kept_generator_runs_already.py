"""A generator that asks itself for its next item."""

from collections.abc import Iterator


class Machine:
    def __init__(self) -> None:
        self.steps: list[Iterator[int]] = []

    def run(self) -> Iterator[int]:
        yield 1
        yield next(self.steps[0])


machine = Machine()
machine.steps.append(machine.run())
print(next(machine.steps[0]))
print(next(machine.steps[0]))
