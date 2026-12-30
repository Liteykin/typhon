"""Random changes to an array, next to the same ones on another."""

import random
import sys
from array import array

random.seed(int(sys.argv[1]))


def bound() -> int | None:
    return random.choice([None, random.randrange(-12, 13)])


def play(numbers: array[int], low: int, high: int) -> None:
    for _ in range(60):
        value = random.choice([random.randint(low, high), random.randint(0, 3), low, high, low - 1, high + 1])
        place = random.randrange(-9, 9)
        start, stop, step = bound(), bound(), random.choice([None, 1, 2, -1, -3])
        try:
            match random.randrange(17):
                case 0 | 1 | 2:
                    numbers.append(value)
                case 3:
                    numbers.insert(place, value)
                case 4:
                    print(numbers.pop(place))
                case 5:
                    numbers[place] = value
                case 6:
                    print(numbers[place])
                case 7:
                    print(numbers[start:stop:step])
                case 8:
                    numbers[start:stop:step] = numbers[: random.randrange(5)]
                case 9:
                    del numbers[start:stop:step]
                case 10:
                    numbers.extend([random.randint(low, high) for _ in range(3)])
                case 11:
                    print(numbers.index(value), numbers.count(value))
                case 12:
                    numbers.remove(value)
                case 13:
                    data = numbers.tobytes()
                    print(data)
                    numbers.frombytes(data[: random.choice([numbers.itemsize, 3])])
                case 14:
                    numbers.byteswap()
                case 15:
                    numbers[start:stop] = numbers[::2]
                case _:
                    print(value in numbers, numbers * 2 == numbers + numbers, numbers.index(value, place, 5))
        except (IndexError, ValueError, OverflowError) as error:
            print(type(error).__name__, error)
        print(numbers, len(numbers))


for _ in range(20):
    play(array("b"), -(2**7), 2**7 - 1)
    play(array("B"), 0, 2**8 - 1)
    play(array("H"), 0, 2**16 - 1)
    play(array("i"), -(2**31), 2**31 - 1)
    play(array("q"), -(2**63), 2**63 - 1)
    play(array("Q"), 0, 2**64 - 1)
    floats = array("f", [random.uniform(-1, 1) * 10 ** random.randrange(-45, 45) for _ in range(20)])
    print(floats, floats.tobytes(), array("d", floats.tolist()).tobytes())
    small = array("e", [random.uniform(-1, 1) * 10 ** random.randrange(-8, 5) for _ in range(9)])
    print(small, small.tobytes())
    floats.byteswap()
    print(floats)
