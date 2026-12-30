"""Asking for a class with type parameters among the bases, without saying which types."""


class Repo[T]:
    def __init__(self) -> None:
        self.items: list[T] = []


class Named:
    pass


class NamedRepo[T](Named, Repo[T]):
    pass


for named in (NamedRepo[int](), NamedRepo[str]()):
    print(isinstance(named, Repo))
