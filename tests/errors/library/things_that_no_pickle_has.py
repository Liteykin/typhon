"""Values that `pickle` can't write here, and classes that `issubclass` can't look at."""

import pickle


class A:
    pass


class Odd:
    def __reduce__(self) -> tuple[type, tuple[()]]:
        return (Odd, ())


def f() -> None:
    pass


print(len(pickle.dumps(Odd())))
print(len(pickle.dumps(f)))
print(issubclass(5, A))
print(issubclass(A, 5))
print(issubclass(A, "a"))
print(issubclass(A))
print((5).__name__)
