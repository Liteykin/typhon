"""The types of these come from how they are used."""

square = lambda x: x * x
add = lambda a, b=10, *c: a + b + len(c)
ops = {"add": lambda a, b: a + b, "sub": lambda a, b: a - b, "mul": lambda a, b: a * b}
steps = [lambda v: v + 1, lambda v: v * 2]
nothing = lambda: 42
hello = lambda who, mark="!": "hi " + who + mark


def use(n: int) -> int:
    return square(n) + 1


print(square(5), use(3), add(1), add(1, 2), add(1, 2, 3, 4), nothing())
for name in ["add", "sub", "mul"]:
    print(name, ops[name](7, 3))
v = 5
for step in steps:
    v = step(v)
print(v, hello("you"), hello("me", mark="?"), hello(mark=".", who="x"))
print((lambda a, b: a * b)(6, 7), (lambda: "now")())


def local(flag: bool) -> list[int]:
    out: list[int] = []
    op = lambda a, b: a + b
    if flag:
        op = lambda a, b: a - b
    pick = (lambda q: q + 1) if flag else (lambda q: q - 1)
    for i in range(3):
        f = lambda k: k * i
        out.append(f(10) + op(i, 1) + pick(i))
    return out


print(local(True), local(False))
pairs = [(1, "b"), (2, "a")]
print(sorted(pairs, key=lambda p: p[1]), max(pairs, key=lambda p: p[0]), min([4, -5], key=lambda z: abs(z)))
words = lambda text: text.split()
print(len(words("a b c")), [w.upper() for w in words("a b")])
