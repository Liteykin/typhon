"""A class below `Random`, and names that a `Random` doesn't have."""

import random


class Loaded(random.Random):
    def random(self) -> float:
        return 0.5


r = random.Random([1])
print(r._words, r.next)
print(Loaded(1).randint(1, 6))
