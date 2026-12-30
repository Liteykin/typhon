"""Seeds of `random` that are no whole numbers, and states that a program keeps."""
import random
import sys

one = len(sys.argv)
for version in (one, one + 1):
    for text in ("abc", "", "é€"):
        random.seed(text, version=version)
        print(random.random())
    random.seed(b"ab\xff", version)
    print(random.random())
random.seed(bytearray(b"abc"))
print(random.random())
for number in (3.5, -3.5, 3.0):
    random.seed(number)
    print(random.random())
random.seed(a=3, version=2)
print(random.random())
random.seed(True)
print(random.random(), random.Random("x").random(), random.Random(b"x").random(), random.Random(2.25).random())
print(random.Random(7).random(), random.Random(x=7).random(), random.Random(bytearray(b"x")).random())
try:
    random.seed(bytearray(b"abc"), one)
except TypeError as error:
    print(error)

random.seed(7)
state = random.getstate()
print(state[0], len(state[1]), state[1][:3], state[1][-1], state[2])
first = [random.random(), random.gauss(), random.gauss()]
random.setstate(state)
print(first == [random.random(), random.gauss(), random.gauss()], random.gauss())
state = random.getstate()
print(state[2], state == random.getstate())
other = random.Random(5)
other.setstate(state)
print(other.random() == random.random(), other.gauss() == random.gauss())
other.setstate((2, tuple(word - 2**32 if word > 2**31 else word for word in state[1]), None))
print(other.random())
states: list[tuple[int, tuple[int, ...], float | None]] = [
    (1, state[1], None),
    (3, state[1][1:], None),
    (3, state[1][:-1] + (700,), None),
    (3, (-1,) + state[1][1:], None),
]
for wrong in states:
    try:
        other.setstate(wrong)
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)


class Counted(random.Random):
    def __init__(self, x: int) -> None:
        super().__init__(x)
        self.count = 0

    def randint(self, a: int, b: int) -> int:
        self.count += 1
        return super().randint(a, b)


counted = Counted(3)
print(counted.randint(1, 100), counted.count, counted.binomialvariate(100, 0.5))
system = random.SystemRandom("abc")
system.seed(3)
print(0 <= system.random() < 1, 0 <= system.binomialvariate(5) <= 5)
try:
    system.getstate()
except NotImplementedError as error:
    print(error)
