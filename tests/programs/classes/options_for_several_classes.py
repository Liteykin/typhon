"""`**options` for a method that several classes have, and that calls others."""


def note(text: str = "") -> str:
    return text


def own(a: str = "own", **rest: str) -> str:
    return a + str(sorted(rest))


class A:
    def go(self, a: str = "a") -> str:
        return note() + a + own()

    def must(self, a: str, b: str = "b") -> str:
        return note() + a + b

    def __call__(self, a: str = "a") -> str:
        return note() + own() + a

    @staticmethod
    def still(a: str = "a") -> str:
        return note() + own() + a

    @classmethod
    def of(cls, a: str = "a") -> str:
        return note() + own() + a


class B(A):
    def go(self, a: str = "b") -> str:
        return note() + a

    def must(self, a: str, b: str = "c") -> str:
        return note() + a + b

    def __call__(self, a: str = "b") -> str:
        return own() + a

    @staticmethod
    def still(a: str = "b") -> str:
        return own() + a

    @classmethod
    def of(cls, a: str = "b") -> str:
        return own() + a


class C(A):
    pass


def count(**more: str) -> str:
    return str(len(more))


none: dict[str, str] = {}


class Outer:
    def pass_on(self, a: str = "a", **rest: str) -> str:
        return count(**none) + a + count(**rest) + str(rest)

    def with_must(self, a: str, *others: str, b: str = "b", **rest: str) -> str:
        return count(**rest) + a + b + str(others) + str(rest)


class Inner(Outer):
    def pass_on(self, a: str = "b", **rest: str) -> str:
        return count(z="1", **rest) + a + super().pass_on(**rest)

    def with_must(self, a: str, *others: str, b: str = "c", **rest: str) -> str:
        return super().with_must(a, *others, b=b, **rest) + count(**none) + a + b + str(rest)


things: list[A] = [A(), B(), C(), B(), A()]
for options in [{"a": "given"}, dict[str, str]()]:
    for x in things:
        print(x.go(**options), x(**options), x.still(**options), x.of(**options))
        print(x.must("m", **{"b": "given"}), x.must(**{"a": "n", "b": "o"}))


for outer in [Outer(), Inner(), Outer()]:
    print(outer.pass_on(**{"a": "given", "y": "1"}), outer.pass_on(**none), outer.pass_on("a", **{"y": "2"}))
    print(outer.with_must(**{"a": "given", "y": "1"}), outer.with_must("a", "o", **{"b": "given"}))


def either(x: A | int) -> None:
    if isinstance(x, A):
        print(x.go(**{"a": "either"}))


either(B())
either(A())
