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


things: list[A] = [A(), B(), C(), B(), A()]
for options in [{"a": "given"}, dict[str, str]()]:
    for x in things:
        print(x.go(**options), x(**options), x.still(**options), x.of(**options))
        print(x.must("m", **{"b": "given"}), x.must(**{"a": "n", "b": "o"}))


def either(x: A | int) -> None:
    if isinstance(x, A):
        print(x.go(**{"a": "either"}))


either(B())
either(A())
