"""What isn't a field of a data class stays none, and a loop over nothing needs no types."""
from dataclasses import dataclass


@dataclass
class Counter:
    name: str
    total = 0
    log = []
    best = None

    def add(self, amount):
        self.total += amount
        self.log.append(amount)


class Plain:
    total = 0
    log = []
    best = None

    def add(self, amount):
        self.total += amount
        self.log.append(amount)


def steps(count):
    for i in range(count):
        print("step", i)
        yield


a = Counter("a")
a.add(2)
Counter.best = 3
b = Plain()
b.add(4)
Plain.best = 5
print(a, a == Counter("a"), a.total, a.log, a.best)
print(b.total, b.log, b.best)
for _ in steps(2):
    print("after")
for nothing in steps(1):
    print(nothing)
