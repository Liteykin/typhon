"""Arrays of numbers and letters: limits, slices, bytes, files, and what doesn't fit."""

import copy
import io
import sys
from array import array

n = len(sys.argv)

numbers = array("i", [1, 2, 3, 4, 5])
print(numbers, len(numbers), numbers[0], numbers[-n], numbers.itemsize, numbers.typecode)
print(numbers[1:4], numbers[::-2], numbers[10:], [value * 2 for value in numbers])
numbers.append(6)
numbers.insert(1, 50)
numbers.insert(-100, 7)
numbers.insert(99, 8)
print(numbers, numbers.pop(), numbers.pop(0), numbers.index(50), numbers.count(3), 4 in numbers, 40 in numbers)
numbers[0] = 9
numbers[1:3] = array("i", [70, 80, 90])
print(numbers)
numbers[::3] = array("i", [0, 0, 0])
del numbers[1]
del numbers[-2:]
print(numbers, numbers.tolist(), sum(numbers), sorted(numbers, reverse=True))
numbers.reverse()
numbers.extend(array("i", [1, 2]))
numbers.extend([3, 4])
numbers.extend(value for value in range(n))
numbers.fromlist([5])
print(numbers + array("i", [1]), array("i", [1, 2]) * 2, 2 * array("i", [3]), array("i", [1]) * -1)
numbers += array("i", [77])
numbers.remove(77)
print(numbers, bool(array("i")), array("d"), array("w"))
print(array("i", [1]) == array("i", [1]), array("i", [1, 2]) < array("i", [1, 3]), array("i", [1]) != array("i", []))
print(array("d", [1.5, 2.0, -0.0, 1e300]), array("f", [0.1, 1e40, 2.5]), array("d", range(3)), array("e", [1.0, 0.1]))
print(array("w", "añ€"), array("w", "abc")[1], array("w", ["x", "y"]).tounicode())
word = array("w", "a")
word.fromunicode("bc")
print(word, word.tounicode())

for code, low, high in (("b", -128, 127), ("B", 0, 255), ("h", -(2**15), 2**15 - 1), ("H", 0, 2**16 - 1)):
    print(low, high, code)
limits = [-(2**63) - 1, -(2**63), -(2**31) - 1, -(2**31), -129, -1, 0, 128, 2**31, 2**32, 2**63 - 1, 2**63, 2**64, 2**70]
for array_of in (
    array("b"), array("B"), array("h"), array("H"), array("i"), array("I"), array("l"), array("L"), array("q"), array("Q"),
):
    for limit in limits:
        try:
            array_of.append(limit)
        except OverflowError as error:
            print(array_of.typecode, limit, error)
    print(array_of, array_of.tobytes())
    other = array_of[:0]
    other.frombytes(array_of.tobytes())
    print(other == array_of, len(other))
    other.byteswap()
    print(other)

steps = [
    lambda: numbers[99],
    lambda: numbers.pop(99),
    lambda: array("i").pop(),
    lambda: numbers.index(1234),
    lambda: numbers.index(9, 5, -1),
]
for step in steps:
    try:
        print(step())
    except (IndexError, ValueError) as error:
        print(type(error).__name__, error)
for place in (99, -99):
    try:
        numbers[place] = 1
    except IndexError as error:
        print(error)
    try:
        del numbers[place]
    except IndexError as error:
        print(error)
try:
    numbers.remove(1234)
except ValueError as error:
    print(error)
try:
    numbers[::2] = array("i", [1])
except ValueError as error:
    print(error)
every = array("i", [1, 2, 3, 4])
every[::2] = array("i")
print(every)
try:
    numbers.frombytes(b"abc")
except ValueError as error:
    print(error)
try:
    numbers.extend([1, 2**40])
except OverflowError as error:
    print(error, numbers)
try:
    numbers.fromlist([1, 2**40])
except OverflowError as error:
    print(error, len(numbers))
try:
    numbers.extend(array("h", [1]))
except TypeError as error:
    print(error)
try:
    word.append("two")
except TypeError as error:
    print(error)

file = io.BytesIO()
array("H", [1, 2, 65535]).tofile(file)
print(file.getvalue())
file.seek(0)
read = array("H")
read.fromfile(file, 2)
try:
    read.fromfile(file, 2)
except EOFError as error:
    print(error, read)
print(array("h", b"\x01\x00\xff\xff"), array("d", array("d", [0.5]).tobytes()), array("h", bytearray(b"\x02\x00")))
twin = copy.copy(numbers)
twin.append(1)
deep = copy.deepcopy(numbers)
deep.clear()
print(len(twin) - len(numbers), deep)
