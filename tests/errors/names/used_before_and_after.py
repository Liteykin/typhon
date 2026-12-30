"""Names of functions and classes that the module takes away, or that belong to a loop."""


def f() -> int:
    return 1


class A:
    pass


print(f(), A)
del f
del A
print(f(), A())

for i in [1]:
    pass
del i
print(i)
