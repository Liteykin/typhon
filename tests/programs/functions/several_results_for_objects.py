"""Functions with different results that all take an `object`."""




def a(x: object) -> int:
    return 7


def b(x: object) -> str:
    return "?"


for f in (a, b):
    print(f({"a": 1}), f(3))
