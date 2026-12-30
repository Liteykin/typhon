"""Loops, branches, calls and the order in which things happen."""


def say(n: int) -> int:
    print("say", n)
    return n


def yes(n: int) -> bool:
    print("yes", n)
    return True


def no(n: int) -> bool:
    print("no", n)
    return False


def collect(a: int, b: int = 10, c: float = -1.5, d: bool = True) -> None:
    print(a, b, c, d)


def search(limit: int, wanted: int) -> int:
    for i in range(limit):
        if i * i == wanted:
            print("found")
            break
    else:
        print("nothing")
        return -1
    return i


def nested(n: int) -> int:
    total = 0
    for i in range(n):
        for j in range(i, n):
            if j == 3:
                continue
            if j > 5:
                break
            total += i * j
        else:
            total += 1000
    return total


def forever() -> int:
    n = 0
    while True:
        n += 1
        if n % 7 == 0 and n % 5 == 0:
            return n


def even(n: int) -> bool:
    return True if n == 0 else odd(n - 1)


def odd(n: int) -> bool:
    return False if n == 0 else even(n - 1)


def fib(n: int) -> int:
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


def early(n: int) -> None:
    if n > 2:
        print("big")
        return
    print("small")


def total(step: int) -> int:
    result = 0
    for i in range(20, -20, step):
        result = result * 2 - i
    return result


collect(1)
collect(1, 2)
collect(d=False, a=say(1), b=say(2))
collect(say(3), c=2.5)
print(say(1) + say(2) * say(3), yes(1) or yes(2), no(1) and yes(2), not no(3))
print(yes(1) and no(2) or yes(3), say(0) or say(4), say(5) and say(6))
print(1 < say(2) < 3, 1 < say(5) < say(3) < say(9), say(1) == say(1) == say(1))
if no(1) or not (yes(2) and no(3)):
    print("branch")
if 3 and 0.5 and yes(4):
    print("mixed truth")
print(search(10, 49), search(5, 49))
print(nested(9), forever(), even(100), odd(7), fib(20))
early(1)
early(5)
print(total(-1), total(-7), total(-39), total(-40), total(-100), total(1))
i = 0
for i in range(5):
    i *= 10
    print(i, end=" ")
print(i)
for i in range(9223372036854775800, 9223372036854775807, 5):
    print(i)
for i in range(-9223372036854775800, -9223372036854775808, -3):
    print(i)
for i in range(3, 0):
    print("never")
n = 3
while n:
    n -= 1
    if n == 1:
        continue
    print("n", n)
else:
    print("done")
x = y = say(7)
x += y
x -= 1; x *= 2
x //= 3
x %= 5
x <<= 3
x |= 1
x ^= 2
x &= 0xFF
x >>= 1
x **= 2
z = 1.0
z /= 3
z += 1
print(x, y, z)
print()
print("tab\there", 'single \'quoted\'', "unicode: é 漢字 \u00e9 \x41 \101", r"raw\n", "joined " "text", """three
lines""", sep="~", end="!\n")
print("no newline", end="")
print(1, 2.0, True, sep="")
if __name__ == "__main__":
    print("main")
assert x > -1, "not shown"
