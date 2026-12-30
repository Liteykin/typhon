"""`chr` of the first number that is no letter."""


def f(n: int) -> str:
    return chr(n)


for n in [65, 1114112]:
    print(f(n))
