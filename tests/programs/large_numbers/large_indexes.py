"""Numbers beyond 64 bits as an index or as a byte. The exception depends on which of them it is."""

import sys

one = len(sys.argv)
big = 2**64 * one
xs = [big, 1]
small = [1, 2, 3]


def sure(x: int) -> str:
    kept = [x]
    try:
        assert 0 <= x < 10
        return "inside"
    except AssertionError:
        return f"outside {kept}"


def told(x: int) -> str:
    kept = [str(x)]
    assert 0 <= x < 10, "too large"
    return kept[0]


print(sure(big), sure(5), 0 <= big < 10, [0 <= x < 10 for x in xs])
is_in = 0 <= xs[0] < 3
print(is_in, 0 <= xs[1] < 3, xs[0] in range(10), xs[1] in range(10), xs[0] in range(0, 10, 3))
for step in range(6):
    kept = [step, big]
    try:
        match step:
            case 0:
                print(told(big))
            case 1:
                print(small[xs[0]])
            case 2:
                small[xs[0]] = 1
            case 3:
                print("abc"[xs[0]])
            case 4:
                print(small.pop(xs[0]))
            case _:
                del small[xs[0]]
    except (AssertionError, IndexError, ValueError, OverflowError) as error:
        print(type(error).__name__, error, kept)
data = bytearray(b"abc")
for step in range(6):
    try:
        match step:
            case 0:
                data.append(xs[0])
            case 1:
                data[1] = xs[0]
            case 2:
                data[xs[0]] = 1
            case 3:
                print(xs[0] in data)
            case 4:
                print(bytes([1, xs[0]]))
            case _:
                data.insert(0, xs[0])
    except (AssertionError, IndexError, ValueError, OverflowError) as error:
        print(type(error).__name__, error)
print(data, small)
