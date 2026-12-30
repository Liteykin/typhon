"""`super()` in a function inside of a method, where Python doesn't find the object."""


class A:
    def who(self) -> str:
        return "A"


class B(A):
    def who(self) -> str:
        def inner() -> str:
            return super().who()

        by_lambda = lambda: super().who()
        return inner() + by_lambda()


def outside() -> str:
    by_lambda = lambda: super().who()
    return by_lambda()


print(B().who(), outside())
