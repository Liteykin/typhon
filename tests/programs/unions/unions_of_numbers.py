"""Arithmetic with a value that is an `int` or a `float`."""


def add(a: int | float, b: int | float) -> int | float:
    return a + b


def half(a: int | float) -> float:
    return a / 2


print(add(1, 2), add(1, 2.5), add(1.5, 2), add(0.5, 0.25))
print(half(3), half(3.5))
x: int | float = 3
print(x)
x += 1
print(x)
x *= 1.5
print(x)
x = add(x, 1)
print(x, -x, abs(-x), int(x), float(x), round(x))
print(x > 2, x == 7, x == 7.0, x != 7, x <= 6.9)
y: int | float = 5
print(y // 2, y % 3, y ** 2, y - 1, 2 * y)
print(add(int(True), 1))
print(max(1, 2), bool(y))
if y:
    print("yes")
z: int | float = 0
if not z:
    print("zero")
data: list[int | float] = [1, 2.5, 3]
print(data)
total: int | float = 0
for v in data:
    total += v
print(total)
