"""`try`, `except` and `finally` with the exceptions that Python itself raises."""


def parse(s: str) -> int:
    try:
        return int(s)
    except ValueError:
        return -1


def div(a: int, b: int) -> int:
    try:
        return a // b
    except ZeroDivisionError as e:
        print("caught:", e, repr(e))
        return 0
    finally:
        print("done", a, b)


print(parse("12"), parse("x"), parse("-7"))
print(div(7, 2), div(1, 0))

xs = [1, 2, 3]
for i in range(-5, 5):
    try:
        print(i, xs[i])
    except IndexError as e:
        print(i, e)
    else:
        print("fine")
d = {"a": 1}
for k in ["a", "b"]:
    try:
        print(d[k])
    except KeyError as e:
        print("no key", e, repr(e))
